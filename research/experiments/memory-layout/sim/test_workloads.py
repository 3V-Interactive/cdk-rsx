"""Small semantic/lifetime checks independent of any placement policy."""

from collections import Counter
import copy
import hashlib
import json
import unittest

import workloads


def tiny(**changes):
    return {**workloads.DEFAULTS, "canisters": 2, "workflows": 8,
            "active_limit": 3, "admit_batch": 2, "steps_per_turn": 8,
            "reducer_records": 32, "shards": 2, **changes}


def inspect_trace(config, seed=7):
    """Validate local identity, bounds and final semantic state while streaming."""
    live = {}
    allocations = {}
    lifetimes = {}
    counters = Counter()
    phases = Counter()
    writes = Counter()
    final_controls = Counter()
    local_steps = Counter()
    active = Counter()
    current = None
    previous_time = 0
    seen_executions = set()
    digest = hashlib.sha256()
    outgoing_at_completion = False
    delayed_receive = False
    for event in workloads.events(config, seed):
        digest.update(json.dumps(event, sort_keys=True, separators=(",", ":")).encode())
        kind = event["kind"]
        if kind == "begin":
            assert current is None, "nested execution"
            current = event
            assert event["time"] >= previous_time
            previous_time = event["time"]
            identity = (event["canister"], event["execution"])
            assert identity not in seen_executions
            seen_executions.add(identity)
            phases[event["phase"]] += 1
            if event["phase"] == "setup":
                assert event["measure"] is False
            else:
                assert event["measure"] is True
        elif kind == "end":
            assert current is not None
            current = None
        else:
            assert current is not None, "operation outside execution"
            canister = current["canister"]
            if kind == "alloc":
                key = (canister, event["id"])
                assert key not in live, key
                assert event["size"] > 0
                assert all(k in event for k in ("owner", "collection", "role", "lifetime", "arena", "pool"))
                live[key] = event
                if event["id"].startswith("wf:") and event["id"].endswith(":head"):
                    active[canister] += 1
                    assert active[canister] <= config["active_limit"], "admission concurrency exceeded"
                allocations[key] = (current["time"], current["phase"])
                lifetimes[key] = event["lifetime"]
            elif kind in ("read", "write"):
                key = (canister, event["id"])
                assert key in live, f"access to dead or other-canister object: {key}"
                assert 0 <= event["offset"] <= live[key]["size"]
                assert 0 <= event["size"] <= live[key]["size"] - event["offset"]
                if kind == "write" and event["id"].startswith("record:"):
                    writes[key] += 1  # A synthetic commit increments one logical value.
                if event["id"] == "route:root":
                    assert kind == "read", "shared routing is immutable"
                if event["id"].startswith("block:") or (event["id"].startswith("out:") and event["id"].endswith(":body")):
                    assert kind == "read", "saved payload/history was mutated"
            elif kind == "free":
                key = (canister, event["id"])
                assert key in live, f"double free or other-canister free: {key}"
                if event["id"].startswith("out:"):
                    assert current["phase"] == "ack", "sender retired before ACK"
                if event["id"].startswith("in:"):
                    born_at, born_phase = allocations[key]
                    assert born_phase == "receive"
                    assert current["phase"] == "turn", "receive is not consumption"
                    assert current["time"] >= born_at + config["consume_delay"]
                    delayed_receive = True
                if event["id"].startswith("wf:") and event["id"].endswith(":head"):
                    active[canister] -= 1
                del live[key]
            elif kind == "work":
                assert event["count"] >= 0
                counters[event["name"]] += event["count"]
                if event["name"] == "steps":
                    local_steps[(canister, current["execution"])] += event["count"]
                if event["name"] == "workflow_completions":
                    outgoing_at_completion |= any(k[0] == canister and k[1].startswith("out:") for k in live)
            else:
                raise AssertionError(f"unexpected event kind {kind}")
    assert current is None
    assert not any(active.values())
    for key, expected in workloads.expected_work(config).items():
        assert counters[key] == expected, (key, counters[key], expected)
    assert sum(writes.values()) == counters["reducer_commits"]
    assert sum(1 for key in live if key[1].startswith("block:")) == counters["reducer_commits"]
    assert sum(1 for key in live if key[1].startswith("result:")) == counters["retained_results"]
    for key, obj in live.items():
        assert obj["lifetime"] in ("root", "history", "retained-result"), key
        if obj["lifetime"] == "root":
            final_controls[obj["collection"]] += 1
    return {"work": counters, "live": live, "digest": digest.hexdigest(),
            "phases": phases, "writes": writes, "steps_per_execution": local_steps,
            "outgoing_at_completion": outgoing_at_completion,
            "delayed_receive": delayed_receive, "final_controls": final_controls}


class WorkloadTests(unittest.TestCase):
    def test_deterministic_and_does_not_mutate_configuration(self):
        config = tiny()
        saved = copy.deepcopy(config)
        a = inspect_trace(config, 31)
        b = inspect_trace(config, 31)
        c = inspect_trace(config, 32)
        self.assertEqual(a["digest"], b["digest"])
        self.assertNotEqual(a["digest"], c["digest"])
        self.assertEqual(a["work"], c["work"])
        self.assertEqual(config, saved)

    def test_local_steps_share_one_execution_and_queues_drain(self):
        result = inspect_trace(tiny(fanout=0, local_steps=6, local_commits=False))
        self.assertGreater(max(result["steps_per_execution"].values()), 1)
        self.assertEqual(result["work"]["steps"], 48)
        self.assertEqual(result["phases"]["send"], 0)

    def test_receive_consumption_and_ack_have_distinct_lifetimes(self):
        config = tiny(ack_delay=64, consume_delay=3, retain_every=3)
        result = inspect_trace(config)
        self.assertTrue(result["delayed_receive"])
        self.assertTrue(result["outgoing_at_completion"])
        self.assertEqual(result["work"]["retained_results"], 3)
        self.assertEqual(result["work"]["frames_acknowledged"], 32)

    def test_ack_can_precede_consumption_without_losing_receiver_objects(self):
        result = inspect_trace(tiny(ack_delay=1, consume_delay=12))
        self.assertTrue(result["delayed_receive"])
        self.assertEqual(result["work"]["frames_received"], result["work"]["frames_consumed"])

    def test_remote_commit_counts_the_original_effect_exactly_once(self):
        result = inspect_trace(tiny(remote_mode="commit", fanout=3, local_steps=1))
        self.assertEqual(result["work"]["reducer_commits"], 8 + 24)
        self.assertEqual(result["work"]["observations"], 0)
        self.assertEqual(result["work"]["workflow_completions"], 8)

    def test_batching_changes_boundaries_but_preserves_semantic_totals(self):
        slow = inspect_trace(tiny(batch_items=1, steps_per_turn=1))
        batched = inspect_trace(tiny(batch_items=16, steps_per_turn=32))
        for name in workloads.expected_work(tiny()):
            self.assertEqual(slow["work"][name], batched["work"][name], name)
        self.assertGreater(slow["work"]["send_batches"], batched["work"]["send_batches"])
        self.assertGreater(slow["phases"]["turn"], batched["phases"]["turn"])

    def test_setup_map_and_final_business_state_are_not_dropped(self):
        config = tiny(workflows=0, reducer_records=257, reducer_operations=19)
        result = inspect_trace(config)
        self.assertEqual(result["final_controls"]["reducer.records"], 514)
        self.assertEqual(sum(result["writes"].values()), 19)
        self.assertEqual(result["work"]["workflow_completions"], 0)

    def test_independent_canister_ids_and_no_implicit_initialization_writes(self):
        trace = list(workloads.events(tiny(workflows=0, reducer_operations=0), 7))
        roots = [event for event in trace if event["kind"] == "alloc" and event["id"] == "engine:control"]
        self.assertEqual(len(roots), 2)
        self.assertFalse(any(event["kind"] == "write" for event in trace))
        inspect_trace(tiny(workflows=0, reducer_operations=0))

    def test_explicit_pool_roles_and_transient_scratch_lifetimes(self):
        live_scratch = set()
        tree_nodes = scratch_allocations = 0
        for event in workloads.events(tiny(), 7):
            if event["kind"] == "alloc":
                is_node = event["id"].startswith("index:")
                self.assertEqual(event["pool"], "tree" if is_node else "shared")
                tree_nodes += is_node
                scratch = event["role"] == "scratch"
                self.assertEqual(event["arena"], "transient" if scratch else "retained")
                if scratch:
                    self.assertEqual(event["lifetime"], "execution")
                    live_scratch.add(event["id"])
                    scratch_allocations += 1
            elif event["kind"] == "free":
                live_scratch.discard(event["id"])
            elif event["kind"] == "end":
                self.assertFalse(live_scratch, "codec scratch escaped its physical entry")
        self.assertGreater(tree_nodes, 0)
        self.assertGreater(scratch_allocations, 0)

    def test_public_ingress_baseline_admits_one_workflow_per_execution(self):
        config = tiny(admit_batch=1)
        current = None
        for event in workloads.events(config, 7):
            if event["kind"] == "begin":
                current = 0
            elif event["kind"] == "work" and event["name"] == "admissions":
                current += event["count"]
            elif event["kind"] == "end":
                self.assertLessEqual(current, 1)

    def test_frame_packing_obeys_both_item_and_byte_limits(self):
        config = tiny(workflows=4, fanout=6, payload_bytes=262_144, batch_items=16,
                      admit_batch=4, steps_per_turn=64)
        sizes = [event["size"] for event in workloads.events(config, 7)
                 if event["kind"] == "alloc" and event["id"].startswith("encode:")]
        self.assertTrue(sizes)
        self.assertLessEqual(max(sizes), config["batch_bytes"])
        inspect_trace(config)

    def test_shared_records_and_size_boundaries(self):
        result = inspect_trace(tiny(workflows=2, payload_bytes=65_504, shared_fraction=1,
                                    shared_counter=True, reducer_records=64))
        self.assertGreater(result["work"]["copied_bytes"], 4 * 65_504)

    def test_scenario_configs_are_independent_and_json_serializable(self):
        cases = workloads.scenarios()
        json.dumps(cases)
        self.assertEqual(cases["reducer-large"]["canisters"] * cases["reducer-large"]["reducer_records"], 100_000)
        cases["mixed-batched"]["batch_items"] = 3
        self.assertEqual(workloads.scenarios()["mixed-batched"]["batch_items"], 16)

    def test_cleanup_batch_preserves_operation_order_due_ticks_and_final_state(self):
        def projected(config):
            result = []
            current = None
            cleanup_frees = []
            count = 0
            for event in workloads.events(config, 7):
                if event["kind"] == "begin":
                    current = (event["canister"], event["time"], event["phase"], event["measure"])
                    count = 0
                elif event["kind"] == "end":
                    if current[2] == "cleanup":
                        cleanup_frees.append(count)
                    current = None
                else:
                    result.append((current, event))
                    count += event["kind"] == "free"
            return result, cleanup_frees

        for config in (tiny(), tiny(workflows=0, reducer_operations=24)):
            with self.subTest(workflows=config["workflows"]):
                batched = {**config, "cleanup_batch": 4}
                original = inspect_trace(config)
                grouped = inspect_trace(batched)
                logical_a, frees_a = projected(config)
                logical_b, frees_b = projected(batched)
                self.assertEqual(logical_a, logical_b)
                for name in ("work", "live", "writes", "final_controls"):
                    self.assertEqual(original[name], grouped[name], name)
                self.assertLess(len(frees_b), len(frees_a))
                self.assertLessEqual(max(frees_b), 2 * batched["cleanup_batch"])
                self.assertGreater(max(frees_b), 2)
                for phase in set(original["phases"]) - {"cleanup"}:
                    self.assertEqual(original["phases"][phase], grouped["phases"][phase])

    def test_bad_or_accidentally_huge_settings_are_rejected(self):
        for changes in ({"canisters": 0}, {"steps_per_turn": 0}, {"key_skew": 2},
                        {"index_fanout": 1}, {"payload_bytes": 10_000_000},
                        {"payload_bytes": 65_504, "batch_bytes": 1024},
                        {"cleanup_batch": 0}, {"cleanup_batch": 257},
                        {"reducer_records": 200_001}, {"bogus": 3}):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                next(workloads.events(tiny(**changes), 7))


if __name__ == "__main__":
    unittest.main()
