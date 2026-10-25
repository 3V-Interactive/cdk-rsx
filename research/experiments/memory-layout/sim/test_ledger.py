"""Independent small-population/state/content oracles for ledger traces."""

from collections import Counter
import hashlib
import json
import random
import unittest

import ledger as l
from model import Allocator, Execution, Parameters, policy_named, replay


def finish(iterator):
    events = []
    while True:
        try:
            events.append(next(iterator))
        except StopIteration as result:
            return events, result.value


def explicit_base(spec):
    """Build every base node bottom-up from its actual children's first key."""
    nodes = {}
    leaves = []
    keys = list(range(0, spec.records*4, 4))
    for index, start in enumerate(range(0, len(keys), spec.leaf_items)):
        ref = (0, index)
        entries = [(key, spec.value_prefix+str(key//4)) for key in keys[start:start+spec.leaf_items]]
        nodes[ref] = l.Node(ref, entries)
        leaves.append(ref)
    for i, ref in enumerate(leaves):
        nodes[ref].previous = leaves[i-1] if i else None
        nodes[ref].next = leaves[i+1] if i+1 < len(leaves) else None
    previous, level = leaves, 1
    while len(previous) > 1:
        following = []
        for index, start in enumerate(range(0, len(previous), spec.branch_items)):
            ref = (level, index)
            children = previous[start:start+spec.branch_items]
            nodes[ref] = l.Node(ref, [(nodes[child].entries[0][0], child) for child in children])
            following.append(ref)
        previous, level = following, level+1
    return nodes, previous[0]


def tree_values(tree):
    result = {}
    leaves = []
    def walk(ref):
        node = tree.node(ref)
        assert len(node.entries) <= tree.spec.capacity
        assert [k for k, _ in node.entries] == sorted(k for k, _ in node.entries)
        if ref[0] == 0:
            leaves.append(ref)
            for key, identity in node.entries:
                assert key not in result
                result[key] = tree.values.get(identity, tree.spec.initial_value)
        else:
            for _, child in node.entries:
                assert child[0] == ref[0]-1
                walk(child)
    walk(tree.root)
    for i, ref in enumerate(leaves):
        assert tree.node(ref).previous == (leaves[i-1] if i else None)
        assert tree.node(ref).next == (leaves[i+1] if i+1 < len(leaves) else None)
    assert list(result) == sorted(result)
    assert len(result) == tree.records
    return result


def check_trace(events):
    """Resolve resident ranges independently, without materializing their slots."""
    live, runs, retired = {}, {}, set()
    current = None
    phases, work = Counter(), Counter()
    for event in events:
        kind = event["kind"]
        if kind == "begin":
            assert current is None
            current = event
            phases[event["phase"]] += 1
            continue
        assert current is not None
        canister = current["canister"]
        if kind == "end":
            current = None
            continue
        def extent(identity):
            key = (canister, identity)
            assert key not in retired
            if key in live:
                return live[key]
            for (actor, prefix), run in runs.items():
                if actor == canister and identity.startswith(prefix):
                    suffix = identity[len(prefix):]
                    assert suffix == str(int(suffix)) and 0 <= int(suffix) < run["count"]
                    return run["size"]
            raise AssertionError("missing object: "+identity)
        if kind == "populate":
            assert current["measure"] is False
            assert event["arena"] == "retained"
            key = (canister, event["id_prefix"])
            assert key not in runs
            runs[key] = event
        elif kind == "alloc":
            key = (canister, event["id"])
            assert key not in live and key not in retired
            live[key] = event["size"]
        elif kind in ("read", "write"):
            assert 0 <= event["offset"] <= event["offset"]+event["size"] <= extent(event["id"])
        elif kind == "copy":
            for side in ("src", "dst"):
                offset = event.get(side+"_offset", 0)
                assert 0 <= offset <= offset+event["size"] <= extent(event[side])
        elif kind == "free":
            extent(event["id"])
            key = (canister, event["id"])
            live.pop(key, None)
            retired.add(key)
        elif kind == "work":
            work[event["name"]] += event["count"]
        else:
            raise AssertionError(kind)
    assert current is None
    return phases, work


class PopulatedTreeTests(unittest.TestCase):
    def test_implicit_base_matches_independent_materialized_tree_and_paths(self):
        for records in (2, 4, 5, 17, 65, 129):
            spec = l.MapSpec("oracle", records, 64, 128, 4, 3, 100)
            sparse = l.BTree(spec)
            oracle, root = explicit_base(spec)
            self.assertEqual(sparse.root, root)
            for ref, node in oracle.items():
                self.assertEqual(sparse.node(ref), node)
            for ordinal in range(records):
                trace, value = finish(sparse.load(4*ordinal))
                self.assertEqual(value, (spec.value_prefix+str(ordinal), 100))
                expected_refs = []
                ref = root
                while True:
                    expected_refs.append(ref)
                    if ref[0] == 0:
                        break
                    children = oracle[ref].entries
                    selected = max(i for i, (fence, _) in enumerate(children) if fence <= 4*ordinal)
                    ref = children[selected][1]
                actual = [e["id"] for e in trace if e["kind"] == "read"
                          and e["id"].startswith("ledger:oracle:node:") and e["offset"] == 0]
                self.assertEqual(actual, [spec.node_id(ref) for ref in expected_refs])

    def test_population_expands_to_identical_objects_and_order(self):
        spec = l.MapSpec("oracle", 65, 64, 128, 4, 3)
        tree = l.BTree(spec)
        expanded = []
        for event in tree.population():
            if event["kind"] == "populate":
                attrs = {k:v for k,v in event.items() if k not in ("kind", "id_prefix", "count")}
                expanded.extend(dict(kind="alloc", id=event["id_prefix"]+str(i), **attrs)
                                for i in range(event["count"]))
            else:
                expanded.append(event)
        self.assertEqual(expanded, list(tree.population(materialized=True)))
        self.assertEqual(len(expanded), spec.describe()["resident_objects"])

    def test_amounts_fit_their_eight_byte_writes(self):
        spec = l.MapSpec("amount", 4, 64, 128, 4, 4, 7)
        tree = l.BTree(spec)
        _, token = finish(tree.load(0))
        original = tree.snapshot()
        for value in (-1, True, 1.5, 2**64):
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    l.MapSpec("amount", 4, 64, 128, 4, 4, value)
                with self.assertRaises(ValueError): finish(tree.insert(1,value))
                with self.assertRaises(ValueError): finish(tree.store(token,value))
                self.assertEqual(tree.snapshot(),original)
        finish(tree.store(token,2**64-1))
        _, loaded = finish(tree.load(0))
        self.assertEqual(loaded[1],2**64-1)
        finish(tree.insert(1,2**64-1))
        _, inserted = finish(tree.load(1))
        self.assertEqual(inserted[1],2**64-1)

    def test_allocator_sparse_and_explicit_population_addresses_effects_match(self):
        config = {**l.DEFAULTS, "record_counts":[65,33,65], "node_bytes":128,
                  "leaf_fill":1, "branch_fill":1, "commits":16, "insert_every":1,
                  "delete_reservations":True, "runtime_overlay":True}
        for policy in ("dense", "segmented", "hybrid"):
            allocators = []
            for materialized in (False, True):
                allocator = Allocator(policy_named(policy), Parameters())
                execution = Execution(dict(canister=0, execution="oracle-setup", measure=False))
                ledger = l.Ledger({**config,"population":"materialized" if materialized else "sparse"})
                for number, event in enumerate(ledger.population()):
                    if event["kind"] == "populate":
                        allocator.populate(event, execution)
                    else:
                        allocator.allocate(event, execution, number)
                allocators.append(allocator)
            sparse, explicit = allocators
            for spec in l.specs(config):
                identities = [spec.control, spec.value_prefix+"0",
                              spec.value_prefix+str(spec.records//2), spec.value_prefix+str(spec.records-1)]
                for level,count in enumerate(spec.levels):
                    identities.extend(spec.node_id((level,i)) for i in {0,count//2,count-1})
                for identity in identities:
                    self.assertEqual(sparse.get(identity).address, explicit.get(identity).address, (policy,identity))
            a = replay(l.events(config,7), policy)
            b = replay(l.events({**config,"population":"materialized"},7), policy)
            for key in ("logical_final_state_digest", "payload_placement_digest", "work", "measured_work", "executions"):
                self.assertEqual(a[key],b[key],(policy,key))
            # Only host materialization diagnostics differ; all physical memory fields agree.
            host = {"materialized_objects", "population_objects"}
            self.assertEqual({k:v for k,v in a["summary"]["memory"].items() if k not in host},
                             {k:v for k,v in b["summary"]["memory"].items() if k not in host})

    def test_insert_delete_cascades_and_sparse_materialized_state_match(self):
        spec = l.MapSpec("oracle", 64, 64, 128, 4, 4, 100)
        sparse, full = l.BTree(spec), l.BTree(spec, materialized=True)
        reference = {i*4:100 for i in range(spec.records)}
        keys = [i*4+1 for i in range(64)]
        random.Random(13).shuffle(keys)
        work = Counter()
        for number, key in enumerate(keys):
            a, _ = finish(sparse.insert(key, number))
            b, _ = finish(full.insert(key, number))
            self.assertEqual(a, b)
            for event in a:
                if event["kind"] == "work": work[event["name"]] += event["count"]
            reference[key] = number
            self.assertEqual(tree_values(sparse), reference)
            self.assertEqual(sparse.snapshot(), full.snapshot())
        self.assertGreater(work["ledger_leaf_splits"], 0)
        self.assertGreater(work["ledger_internal_splits"], 0)
        self.assertGreater(work["ledger_root_splits"], 0)
        for key in keys[::2] + list(range(0, 256, 8)):
            a, _ = finish(sparse.delete(key)); b, _ = finish(full.delete(key))
            self.assertEqual(a, b)
            del reference[key]
            self.assertEqual(tree_values(sparse), reference)
            self.assertEqual(sparse.snapshot(), full.snapshot())
        for key in range(256):
            _, token = finish(sparse.load(key))
            self.assertEqual(None if token is None else token[1], reference.get(key))

    def test_split_copy_contents_at_left_middle_and_end(self):
        """A byte-array oracle catches copying source slots after overwriting them."""
        def entry_bytes(entry):
            key, identity = entry
            marker = hashlib.sha256(str(identity).encode()).digest()[:8]
            return key.to_bytes(8, "little", signed=True)+marker
        for key in (0, 1, 5, 9, 13):
            spec = l.MapSpec("bytes", 4, 64, 128, 4, 4)
            tree = l.BTree(spec)
            if key == 0:
                # Keep a full leaf with minimum key 1, so Nat key 0 inserts at position zero.
                finish(tree.delete(0))
                finish(tree.insert(1))
            original = tree.node((0,0))
            memory = {spec.node_id((0,0)):bytearray(bytes(64)+b"".join(entry_bytes(e) for e in original.entries))}
            trace, _ = finish(tree.insert(key, 7))
            final_nodes = {spec.node_id(ref):node for ref,node in tree.nodes.items()}
            for event in trace:
                if event["kind"] == "alloc" and event["id"] in final_nodes:
                    memory[event["id"]] = bytearray(event["size"])
                elif event["kind"] == "copy":
                    source = bytes(memory[event["src"]][event["src_offset"]:event["src_offset"]+event["size"]])
                    self.assertEqual(len(source), event["size"])
                    memory[event["dst"]][event["dst_offset"]:event["dst_offset"]+event["size"]] = source
                elif event["kind"] == "write" and event["id"] in final_nodes and event["offset"] >= 64:
                    node = final_nodes[event["id"]]
                    start = (event["offset"]-64)//16
                    memory[event["id"]][event["offset"]:event["offset"]+event["size"]] = b"".join(
                        entry_bytes(e) for e in node.entries[start:start+event["size"]//16])
            for identity,node in final_nodes.items():
                self.assertEqual(bytes(memory[identity][64:64+16*len(node.entries)]),
                                 b"".join(entry_bytes(e) for e in node.entries), (key,identity))


class LedgerWorkloadTests(unittest.TestCase):
    def test_transactions_match_materialized_state_and_conserve_funds(self):
        config = {**l.DEFAULTS, "record_counts":[65,33,65], "node_bytes":128,
                  "leaf_fill":1, "branch_fill":1, "insert_every":1,
                  "insert_pattern":"hot-leaf", "delete_reservations":True}
        sparse = l.Ledger(config, 7)
        full = l.Ledger({**config, "population":"materialized"}, 7)
        for i in range(64):
            a, _ = finish(sparse.apply(i)); b, _ = finish(full.apply(i))
            self.assertEqual(a, b)
            self.assertEqual(sparse.state_digest(), full.state_digest())
            self.assertEqual(sparse.maps["balances"].total()+sparse.maps["reservations"].total(), 65_000_000)
        self.assertFalse(sparse.pending)
        self.assertEqual(sparse.maps["reservations"].records, 65)

    def test_large_geometry_is_populated_bounded_and_sparse(self):
        for target in (2*1024**3, 4*1024**3):
            config = {**l.DEFAULTS, "target_bytes":target, "commits":8}
            description = l.describe(config)
            nominal = description["business_per_canister"]["nominal_slot_bytes"]
            self.assertLessEqual(nominal, target)
            self.assertLess(target-nominal, 64*1024)
            self.assertGreater(description["business_per_canister"]["resident_objects"], 1_000_000)
            ledger = l.Ledger(config)
            setup = list(ledger.population())
            self.assertLess(len(setup), 32)
            self.assertFalse(any(t.nodes or t.values for t in ledger.maps.values()))
            phases, work = check_trace(l.events(config))
            for name, expected in l.expected_work(config).items(): self.assertEqual(work[name], expected)

    def test_single_batched_and_overlay_preserve_business_effects(self):
        config = {**l.DEFAULTS, "record_counts":[257,129,129], "commits":64,
                  "insert_every":1, "delete_reservations":True}
        business = []
        for batch, overlay in ((1,False),(32,False),(32,True)):
            c = {**config,"batch_size":batch,"runtime_overlay":overlay}
            phases, work = check_trace(l.events(c,11))
            for name, expected in l.expected_work(c).items(): self.assertEqual(work[name],expected,name)
            self.assertEqual(phases["turn"], (64+batch-1)//batch)
            self.assertEqual(phases["reply"], 2 if overlay else 0)
            business.append({k:v for k,v in work.items() if k.startswith("ledger_")})
        self.assertEqual(business[0],business[1]);self.assertEqual(business[1],business[2])

    def test_unreleased_reservation_remains_live_and_scenarios_are_independent(self):
        c = {**l.DEFAULTS,"record_counts":[4,4,4]}
        ledger = l.Ledger(c)
        for number in range(3): finish(ledger.apply(number))
        self.assertEqual(ledger.maps["reservations"].total(),1)
        self.assertEqual(ledger.maps["balances"].total(),3_999_999)
        self.assertEqual(len(ledger.pending),1)
        cases = l.scenarios()
        cases["ledger-smoke"]["value_sizes"][0] = 999
        self.assertEqual(cases["ledger-growth"]["value_sizes"][0],128)
        self.assertEqual(l.DEFAULTS["value_sizes"][0],128)

    def test_growth_and_churn_force_leaf_and_internal_splits_at_large_target(self):
        for deleting in (False,True):
            c = {**l.scenarios()["ledger-growth"], "target_bytes":4*1024**3,
                 "branch_fill":1, "delete_reservations":deleting}
            _, work = check_trace(l.events(c,3))
            self.assertGreater(work["ledger_leaf_splits"],0)
            self.assertGreater(work["ledger_internal_splits"],0)
            for name, expected in l.expected_work(c).items():self.assertEqual(work[name],expected,name)

    def test_invalid_or_accidentally_giant_materialization_rejected(self):
        for changes in ({"commits":0},{"batch_size":0},{"key_pattern":"bad"},
                        {"record_counts":[0,2,2]},{"target_bytes":8*1024**3},
                        {"target_bytes":4*1024**3,"population":"materialized"}):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                l.describe({**l.DEFAULTS,**changes})
        tree = l.BTree(l.MapSpec("nat", 4, 64, 128, 4, 4))
        for key in (-1, True, 1.5, 2**64):
            with self.subTest(key=key), self.assertRaises(ValueError):
                finish(tree.insert(key))


if __name__ == "__main__":
    unittest.main()
