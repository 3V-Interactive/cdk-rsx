"""Populated ledger B+trees with an implicit bulk-loaded base and sparse deltas.

This is a logical memory trace, not financial/runtime qualification. Population
runs declare every resident node/value slot; reads reveal an existing identity.
"""

from dataclasses import asdict, dataclass
import hashlib
import json
import math
import random


NAMES = ("balances", "allowances", "reservations")
DEFAULTS = dict(canisters=1, target_bytes=16 * 1024**2, commits=64, batch_size=32,
                key_pattern="uniform", hot_probability=.9, hot_fraction=.001,
                node_bytes=4032, leaf_fill=.75, branch_fill=.75,
                value_sizes=[128, 192, 64], map_weights=[.60, .25, .15],
                record_counts=None, insert_every=0, insert_pattern="uniform",
                delete_reservations=False, runtime_overlay=False, population="sparse")


def _work(name, count=1):
    return dict(kind="work", name=name, count=count)


def _read(identity, size, offset=0):
    return dict(kind="read", id=identity, size=size, offset=offset)


def _write(identity, size, offset=0):
    return dict(kind="write", id=identity, size=size, offset=offset)


def _free(identity):
    return dict(kind="free", id=identity)


def _attributes(size, collection, *, pool="shared", arena="retained", role="state", lifetime="root"):
    return dict(size=size, owner="business" if collection.startswith("ledger.") else "engine",
                collection=collection, role=role, lifetime=lifetime, arena=arena, pool=pool)


def _alloc(identity, size, collection, **kwargs):
    return dict(kind="alloc", id=identity, **_attributes(size, collection, **kwargs))


def slot_bytes(size):
    """The shared model's 16-byte object header and power-of-two slot class."""
    return max(32, 1 << (size + 16 - 1).bit_length())


def _counts(records, leaf_items, branch_items):
    result = [math.ceil(records / leaf_items)]
    while result[-1] > 1:
        result.append(math.ceil(result[-1] / branch_items))
    return tuple(result)


@dataclass(frozen=True)
class MapSpec:
    name: str
    records: int
    value_bytes: int
    node_bytes: int = 4032
    leaf_items: int = 186
    branch_items: int = 186
    initial_value: int = 0

    def __post_init__(self):
        if any(type(value) is not int for value in (self.records, self.value_bytes, self.node_bytes,
                                                   self.leaf_items, self.branch_items, self.initial_value)):
            raise ValueError("B+tree geometry and initial values must be integers")
        capacity = (self.node_bytes - 64) // 16
        if (type(self.name) is not str or not self.name or type(self.records) is not int or self.records < 1
            or type(self.value_bytes) is not int or self.value_bytes < 32
            or not 0 <= self.initial_value < 2**64 or capacity < 4 or not 2 <= self.leaf_items <= capacity
            or not 2 <= self.branch_items <= capacity):
            raise ValueError("invalid populated B+tree geometry")

    @property
    def levels(self):
        return _counts(self.records, self.leaf_items, self.branch_items)

    @property
    def capacity(self):
        return (self.node_bytes - 64) // 16

    @property
    def control(self):
        return f"ledger:{self.name}:control"

    def node_id(self, ref):
        return f"ledger:{self.name}:node:{ref[0]}:{ref[1]}"

    @property
    def value_prefix(self):
        return f"ledger:{self.name}:value:"

    def describe(self):
        nodes = sum(self.levels)
        children = sum(self.levels[:-1])
        return {**asdict(self), "level_counts_leaf_first": list(self.levels),
                "height": len(self.levels), "entry_capacity": self.capacity,
                "key_bytes": 8, "link_bytes": 8, "search": "Nat64 comparison; binary search reads exact 8-byte keys then chosen 8-byte link",
                "leaf_key_bytes": self.records * 8,
                "populated_entry_bytes": 16 * (self.records + children),
                "value_payload_bytes": self.records * self.value_bytes,
                "node_extent_bytes": nodes * self.node_bytes,
                "unused_node_entry_capacity_bytes": 16 * (nodes * self.capacity - self.records - children),
                "resident_objects": nodes + self.records + 1,
                "nominal_slot_bytes": nodes * slot_bytes(self.node_bytes)
                    + self.records * slot_bytes(self.value_bytes) + slot_bytes(64)}


def _config(config):
    if set(config) - set(DEFAULTS):
        raise ValueError(f"unknown ledger settings: {sorted(set(config)-set(DEFAULTS))}")
    c = {**DEFAULTS, **config}
    for key in ("canisters", "target_bytes", "commits", "batch_size", "node_bytes"):
        if type(c[key]) is not int or c[key] <= 0:
            raise ValueError(f"{key} must be a positive integer")
    if (c["canisters"] > 16 or not 4096 <= c["target_bytes"] <= 4 * 1024**3
        or c["commits"] > 4096 or c["batch_size"] > 256
        or not 128 <= c["node_bytes"] <= 32752):
        raise ValueError("ledger configuration exceeds bounded trace limits")
    for key in ("hot_probability", "hot_fraction", "leaf_fill", "branch_fill"):
        if type(c[key]) not in (int, float) or not 0 < c[key] <= 1:
            raise ValueError(f"{key} must be in (0,1]")
    if c["key_pattern"] not in ("uniform", "hot") or c["insert_pattern"] not in ("uniform", "hot-leaf"):
        raise ValueError("invalid ledger key pattern")
    if c["population"] not in ("sparse", "materialized"):
        raise ValueError("population must be sparse or materialized")
    if type(c["insert_every"]) is not int or c["insert_every"] < 0:
        raise ValueError("insert_every must be a nonnegative integer")
    for key in ("runtime_overlay", "delete_reservations"):
        if type(c[key]) is not bool:
            raise ValueError(f"{key} must be boolean")
    if (not isinstance(c["value_sizes"], (list, tuple)) or len(c["value_sizes"]) != 3
        or any(type(n) is not int or not 32 <= n <= 4096 for n in c["value_sizes"])):
        raise ValueError("three bounded value sizes are required")
    if (not isinstance(c["map_weights"], (list, tuple)) or len(c["map_weights"]) != 3
        or any(type(n) not in (int, float) or n <= 0 for n in c["map_weights"])):
        raise ValueError("three positive map weights are required")
    if c["record_counts"] is not None and (
        not isinstance(c["record_counts"], (list, tuple)) or len(c["record_counts"]) != 3
        or any(type(n) is not int or n < 2 for n in c["record_counts"])):
        raise ValueError("record_counts must contain three counts >=2")
    return c


def specs(config):
    c = _config(config)
    capacity = (c["node_bytes"] - 64) // 16
    leaf = max(2, int(capacity * c["leaf_fill"]))
    branch = max(2, int(capacity * c["branch_fill"]))
    initial = (1_000_000, 1_000_000, 0)
    result = []
    for i, name in enumerate(NAMES):
        def make(n):
            return MapSpec(name, n, c["value_sizes"][i], c["node_bytes"], leaf, branch, initial[i])
        if c["record_counts"] is not None:
            count = c["record_counts"][i]
        else:
            budget = int(c["target_bytes"] * c["map_weights"][i] / sum(c["map_weights"]))
            low, high = 2, max(3, budget // slot_bytes(c["value_sizes"][i]) + 1)
            if make(low).describe()["nominal_slot_bytes"] > budget:
                raise ValueError("target too small for populated maps")
            while low + 1 < high:
                middle = (low + high) // 2
                if make(middle).describe()["nominal_slot_bytes"] <= budget:
                    low = middle
                else:
                    high = middle
            count = low
        result.append(make(count))
    if c["population"] == "materialized" and sum(m.records for m in result) > 100_000:
        raise ValueError("materialized oracle is limited to 100000 values")
    return result


def describe(config):
    c = _config(config)
    maps = [m.describe() for m in specs(c)]
    totals = {key: sum(m[key] for m in maps) for key in (
        "nominal_slot_bytes", "value_payload_bytes", "node_extent_bytes",
        "leaf_key_bytes", "resident_objects", "populated_entry_bytes",
        "unused_node_entry_capacity_bytes")}
    return {"target_bytes_per_canister": c["target_bytes"],
            "target_interpretation": "occupied power-of-two slots including 16-byte object headers; not reserved heap or logical payload",
            "maps": maps, "business_per_canister": totals,
            "canisters": c["canisters"], "runtime_overlay": c["runtime_overlay"],
            "initial_population_order": "map order; control, root-to-leaf level pools, then values; sorted bulk load",
            "limits": ["synthetic B+tree, not measured Rust layout", "delete shifts entries but does not merge nodes",
                       "initial slots populated implicitly; dynamic inserts/splits explicitly allocated",
                       "no invented Store ownership/authority fees", "runtime overlay is a synthetic self-call batch, not exact RRT"]}


@dataclass
class Node:
    ref: tuple
    entries: list
    previous: tuple | None = None
    next: tuple | None = None


class BTree:
    """B+tree with explicit 16-byte key/link entries and separately owned values."""
    def __init__(self, spec, *, materialized=False):
        self.spec = spec
        self.root = (len(spec.levels) - 1, 0)
        self.next_node = list(spec.levels)
        self.nodes = {}
        self.values = {}
        self.removed_values = set()
        self.new_values = 0
        self.records = spec.records
        if materialized:
            for level, count in enumerate(spec.levels):
                for index in range(count):
                    self.nodes[(level, index)] = self._base_node((level, index))
            self.values.update((spec.value_prefix + str(i), spec.initial_value) for i in range(spec.records))

    def _base_node(self, ref):
        level, index = ref
        if level == 0:
            start = index * self.spec.leaf_items
            entries = [(4 * key, self.spec.value_prefix + str(key))
                       for key in range(start, min(start+self.spec.leaf_items, self.spec.records))]
            return Node(ref, entries, (0, index-1) if index else None,
                        (0, index+1) if index+1 < self.spec.levels[0] else None)
        start = index * self.spec.branch_items
        width = self.spec.leaf_items * self.spec.branch_items**(level-1)
        return Node(ref, [(4 * child * width, (level-1, child))
                         for child in range(start, min(start+self.spec.branch_items, self.spec.levels[level-1]))])

    def node(self, ref):
        if ref not in self.nodes:
            level, index = ref
            if not 0 <= level < len(self.spec.levels) or not 0 <= index < self.spec.levels[level]:
                raise ValueError("unknown tree node")
            self.nodes[ref] = self._base_node(ref)
        return self.nodes[ref]

    def population(self, *, materialized=False):
        yield _alloc(self.spec.control, 64, f"ledger.{self.spec.name}.controls", role="control")
        runs = []
        for level in reversed(range(len(self.spec.levels))):
            runs.append(dict(kind="populate", id_prefix=f"ledger:{self.spec.name}:node:{level}:",
                             count=self.spec.levels[level], **_attributes(self.spec.node_bytes,
                             f"ledger.{self.spec.name}.nodes.{level}", pool="tree", role="index")))
        runs.append(dict(kind="populate", id_prefix=self.spec.value_prefix, count=self.spec.records,
                         **_attributes(self.spec.value_bytes, f"ledger.{self.spec.name}.values")))
        for run in runs:
            if materialized:
                attrs = {k: v for k, v in run.items() if k not in ("kind", "id_prefix", "count")}
                for index in range(run["count"]):
                    yield dict(kind="alloc", id=run["id_prefix"]+str(index), **attrs)
            else:
                yield run

    def locate(self, key):
        if type(key) is not int or not 0 <= key < 2**64:
            raise ValueError("B+tree keys must be Nat64 integers")
        yield _read(self.spec.control, 32)
        ref, path = self.root, []
        while True:
            node = self.node(ref)
            identity = self.spec.node_id(ref)
            yield _read(identity, 32)
            low, high = 0, len(node.entries)
            # Read actual comparator-key ranges, not an invented whole-node scan.
            while low < high:
                middle = (low+high)//2
                yield _read(identity, 8, 64+16*middle)
                if node.entries[middle][0] <= key:
                    low = middle+1
                else:
                    high = middle
            index = low-1
            if ref[0] == 0:
                match = index >= 0 and node.entries[index][0] == key
                if match:
                    yield _read(identity, 8, 72+16*index)
                yield _work("ledger_lookups")
                return path, node, index if match else low, match
            index = max(0, index)
            yield _read(identity, 8, 72+16*index)
            path.append((ref, index))
            ref = node.entries[index][1]

    def load(self, key):
        _, leaf, index, found = yield from self.locate(key)
        if not found:
            return None
        identity = leaf.entries[index][1]
        if identity in self.removed_values:
            raise AssertionError("tree references a retired value")
        yield _read(identity, min(32, self.spec.value_bytes))
        return identity, self.values.get(identity, self.spec.initial_value)

    def store(self, token, value):
        identity, _ = token
        if type(value) is not int or not 0 <= value < 2**64 or identity in self.removed_values:
            raise ValueError("invalid ledger value update")
        self.values[identity] = value
        yield _write(identity, 8)
        yield _work("ledger_value_writes")

    def _new_node(self, level, entries):
        while len(self.next_node) <= level:
            self.next_node.append(0)
        ref = (level, self.next_node[level])
        self.next_node[level] += 1
        node = Node(ref, entries)
        self.nodes[ref] = node
        return node

    def _insert_entry(self, node, position, entry):
        """Insert/split one node; return a new right sibling and its fence key."""
        identity = self.spec.node_id(node.ref)
        old_count = len(node.entries)
        node.entries.insert(position, entry)
        if len(node.entries) <= self.spec.capacity:
            # Shift old entries with an overlapping memmove, then save the new entry.
            if position < old_count:
                yield dict(kind="copy", src=identity, dst=identity, src_offset=64+16*position,
                           dst_offset=80+16*position, size=16*(old_count-position))
            yield _write(identity, 16, 64+16*position)
            yield _write(identity, 8)
            return None
        middle = len(node.entries)//2
        right = self._new_node(node.ref[0], node.entries[middle:])
        node.entries = node.entries[:middle]
        right_id = self.spec.node_id(right.ref)
        yield _alloc(right_id, self.spec.node_bytes, f"ledger.{self.spec.name}.nodes.{node.ref[0]}",
                     pool="tree", role="index")
        # Right entries excluding the new entry map to at most two contiguous old runs.
        runs = []
        for old in range(old_count):
            merged = old + (old >= position)
            if merged >= middle:
                destination = merged-middle
                if runs and runs[-1][0]+runs[-1][2] == old and runs[-1][1]+runs[-1][2] == destination:
                    a, b, n = runs[-1]; runs[-1] = (a, b, n+1)
                else:
                    runs.append((old, destination, 1))
        for source, destination, count in runs:
            yield dict(kind="copy", src=identity, dst=right_id, src_offset=64+source*16,
                       dst_offset=64+destination*16, size=count*16)
        # Right copies read old bytes before an inserted left entry can overwrite them.
        if position < middle:
            shifted = middle-position-1
            if shifted:
                yield dict(kind="copy", src=identity, dst=identity,
                           src_offset=64+16*position, dst_offset=80+16*position,
                           size=shifted*16)
            yield _write(identity, 16, 64+16*position)
        if position >= middle:
            yield _write(right_id, 16, 64+(position-middle)*16)
        yield _write(identity, 32)
        yield _write(right_id, 32)
        if node.ref[0] == 0:
            right.previous, right.next = node.ref, node.next
            node.next = right.ref
            yield _write(identity, 16, 16)
            yield _write(right_id, 16, 16)
            if right.next is not None:
                following = self.node(right.next)
                following.previous = right.ref
                yield _read(self.spec.node_id(following.ref), 16, 16)
                yield _write(self.spec.node_id(following.ref), 8, 16)
        yield _work("ledger_leaf_splits" if node.ref[0] == 0 else "ledger_internal_splits")
        return right.ref, right.entries[0][0]

    def insert(self, key, value=0):
        if type(value) is not int or not 0 <= value < 2**64:
            raise ValueError("B+tree values must be Nat64 integers")
        path, leaf, position, found = yield from self.locate(key)
        if found:
            raise ValueError("duplicate B+tree key")
        identity = f"ledger:{self.spec.name}:new-value:{self.new_values}"
        self.new_values += 1
        yield _alloc(identity, self.spec.value_bytes, f"ledger.{self.spec.name}.values")
        self.values[identity] = value
        yield _write(identity, 8)
        yield _work("ledger_value_writes")
        split = yield from self._insert_entry(leaf, position, (key, identity))
        left = leaf
        while split is not None and path:
            parent_ref, index = path.pop()
            parent = self.node(parent_ref)
            split = yield from self._insert_entry(parent, index+1, (split[1], split[0]))
            left = parent
        if split is not None:
            root = self._new_node(left.ref[0]+1,
                                  [(left.entries[0][0], left.ref), (split[1], split[0])])
            self.root = root.ref
            yield _alloc(self.spec.node_id(root.ref), self.spec.node_bytes,
                         f"ledger.{self.spec.name}.nodes.{root.ref[0]}", pool="tree", role="index")
            yield _write(self.spec.node_id(root.ref), 32, 64)
            yield _work("ledger_root_splits")
        self.records += 1
        yield _write(self.spec.control, 24)
        yield _work("ledger_inserts")
        return identity

    def delete(self, key):
        _, leaf, index, found = yield from self.locate(key)
        if not found:
            raise ValueError("delete missing B+tree key")
        identity = leaf.entries[index][1]
        yield _read(identity, min(32, self.spec.value_bytes))
        leaf.entries.pop(index)
        if index < len(leaf.entries):
            identity_node = self.spec.node_id(leaf.ref)
            yield dict(kind="copy", src=identity_node, dst=identity_node,
                       src_offset=80+16*index, dst_offset=64+16*index,
                       size=16*(len(leaf.entries)-index))
        yield _write(self.spec.node_id(leaf.ref), 8)
        yield _free(identity)
        self.values.pop(identity, None)
        self.removed_values.add(identity)
        self.records -= 1
        yield _write(self.spec.control, 8, 16)
        yield _work("ledger_deletes")

    def total(self):
        base = self.spec.value_prefix
        return (self.spec.records*self.spec.initial_value
                + sum(v-self.spec.initial_value if identity.startswith(base) else v for identity, v in self.values.items())
                - sum(self.spec.initial_value for identity in self.removed_values if identity.startswith(base)))

    def snapshot(self):
        changes = []
        for ref, node in sorted(self.nodes.items()):
            is_base = ref[0] < len(self.spec.levels) and ref[1] < self.spec.levels[ref[0]]
            if not is_base or node != self._base_node(ref):
                changes.append((ref, node.entries, node.previous, node.next))
        values = [(k, v) for k, v in sorted(self.values.items())
                  if not k.startswith(self.spec.value_prefix) or v != self.spec.initial_value]
        return dict(spec=asdict(self.spec), root=self.root, records=self.records,
                    next_node=self.next_node, nodes=changes, values=values,
                    removed_values=sorted(self.removed_values), new_values=self.new_values)


class Ledger:
    def __init__(self, config, seed=1):
        self.config = _config(config)
        self.maps = {m.name: BTree(m, materialized=self.config["population"] == "materialized") for m in specs(config)}
        self.rng = random.Random(seed)
        self.pending = []
        self.inserted = set()
        self.commits = 0

    def population(self):
        yield _alloc("ledger:control", 128, "ledger.controls", role="control")
        for tree in self.maps.values():
            yield from tree.population(materialized=self.config["population"] == "materialized")
        if self.config["runtime_overlay"]:
            yield _alloc("runtime:control", 128, "runtime.controls", role="control")

    def _index(self, count):
        if self.config["key_pattern"] == "hot" and self.rng.random() < self.config["hot_probability"]:
            count = max(2, math.ceil(count*self.config["hot_fraction"]))
        return self.rng.randrange(count)

    def _new_reservation_key(self):
        tree = self.maps["reservations"]
        count = tree.spec.records
        if self.config["insert_pattern"] == "hot-leaf":
            count = min(count, tree.spec.leaf_items)
        ordinal = self.rng.randrange(count)
        # Initial keys are multiples of four; the gaps represent genuine new keys.
        for probe in range(3*count):
            key = 4*((ordinal+probe//3) % count)+1+probe%3
            if key not in self.inserted:
                self.inserted.add(key)
                return key
        key = 4*(tree.spec.records+len(self.inserted))+1
        self.inserted.add(key)
        return key

    def apply(self, number):
        balances, allowances, reservations = (self.maps[n] for n in NAMES)
        yield _read("ledger:control", 32)
        mode = number % 4
        if mode in (0, 1):
            source = self._index(balances.spec.records)
            destination = self._index(balances.spec.records)
            if destination == source:
                destination = (source+1) % balances.spec.records
            a = yield from balances.load(4*source)
            b = yield from balances.load(4*destination)
            allowance = None
            if mode == 1:
                allowance = yield from allowances.load(4*(source % allowances.spec.records))
            assert a is not None and b is not None and a[1] >= 1
            assert allowance is None or allowance[1] >= 1
            yield _work("ledger_validations")
            yield from balances.store(a, a[1]-1)
            yield from balances.store(b, b[1]+1)
            if allowance is not None:
                yield from allowances.store(allowance, allowance[1]-1)
                yield _work("ledger_allowance_transfers")
            yield _work("ledger_transfers")
        elif mode == 2:
            insertion = bool(self.config["insert_every"] and (number//4) % self.config["insert_every"] == 0)
            key = self._new_reservation_key() if insertion else 4*self._index(reservations.spec.records)
            if insertion:
                yield from reservations.insert(key)
            account = (key//4) % balances.spec.records
            a = yield from balances.load(4*account)
            r = yield from reservations.load(key)
            assert a is not None and r is not None and a[1] >= 1
            yield _work("ledger_validations")
            yield from balances.store(a, a[1]-1)
            yield from reservations.store(r, r[1]+1)
            self.pending.append((key, account, insertion))
            yield _work("ledger_reserves")
        else:
            key, account, insertion = self.pending.pop(0)
            a = yield from balances.load(4*account)
            r = yield from reservations.load(key)
            assert a is not None and r is not None and r[1] >= 1
            yield _work("ledger_validations")
            yield from balances.store(a, a[1]+1)
            yield from reservations.store(r, r[1]-1)
            if insertion and self.config["delete_reservations"]:
                assert r[1] == 1
                yield from reservations.delete(key)
            yield _work("ledger_releases")
        self.commits += 1
        yield _write("ledger:control", 16)
        yield _work("ledger_commits")
        assert balances.total()+reservations.total() == balances.spec.records*balances.spec.initial_value

    def snapshot(self):
        return dict(commits=self.commits, pending=self.pending,
                    maps={name: tree.snapshot() for name, tree in self.maps.items()})

    def state_digest(self):
        return hashlib.sha256(json.dumps(self.snapshot(), sort_keys=True,
                                        separators=(",", ":")).encode()).hexdigest()


def expected_work(config):
    c = _config(config)
    modes = [sum(i % 4 == k for i in range(c["commits"])) for k in range(4)]
    insertions = sum(i % 4 == 2 and c["insert_every"] and (i//4) % c["insert_every"] == 0 for i in range(c["commits"]))
    deletions = sum(i % 4 == 3 and c["insert_every"] and ((i-1)//4) % c["insert_every"] == 0
                    and c["delete_reservations"] for i in range(c["commits"]))
    result = dict(ledger_commits=c["commits"], ledger_validations=c["commits"],
                  ledger_transfers=modes[0]+modes[1], ledger_allowance_transfers=modes[1],
                  ledger_reserves=modes[2], ledger_releases=modes[3],
                  ledger_inserts=insertions, ledger_deletes=deletions,
                  ledger_value_writes=2*c["commits"]+modes[1]+insertions,
                  ledger_lookups=2*c["commits"]+modes[1]+insertions+deletions)
    if c["runtime_overlay"]:
        result.update(workflow_admissions=math.ceil(c["commits"]/c["batch_size"]),
                      workflow_completions=math.ceil(c["commits"]/c["batch_size"]))
    return {name: int(count)*c["canisters"] for name, count in result.items()}


def _runtime_start(batch):
    yield _read("runtime:control", 32)
    yield _write("runtime:control", 16)
    for name, size in (("head", 128), ("progress", 192), ("ready", 40), ("request", 256)):
        yield _alloc(f"runtime:{batch}:{name}", size, "runtime."+name, lifetime="workflow")
    yield _alloc(f"runtime:{batch}:encode", 512, "runtime.scratch", arena="transient", lifetime="execution")
    yield _read(f"runtime:{batch}:request", 256)
    yield _write(f"runtime:{batch}:encode", 512)
    yield _free(f"runtime:{batch}:encode")
    yield _work("workflow_admissions")


def _runtime_enter(batch):
    yield _read(f"runtime:{batch}:ready", 40)
    yield _free(f"runtime:{batch}:ready")
    yield _read(f"runtime:{batch}:request", 256)
    yield _alloc(f"runtime:{batch}:decode", 512, "runtime.scratch", arena="transient", lifetime="execution")
    yield _read(f"runtime:{batch}:decode", 512)
    yield _free(f"runtime:{batch}:decode")


def _runtime_reply(batch):
    yield _read(f"runtime:{batch}:result", 96)
    yield _read(f"runtime:{batch}:head", 64)
    for name in ("result", "request", "head", "progress"):
        yield _free(f"runtime:{batch}:{name}")
    yield _work("workflow_completions")


def events(config, seed=1):
    c = _config(config)
    if type(seed) is not int:
        raise ValueError("seed must be an integer")
    ledgers = [Ledger(c, seed+canister*0x9e3779b9) for canister in range(c["canisters"])]
    for canister, ledger in enumerate(ledgers):
        yield dict(kind="begin", canister=canister, execution="ledger-setup", phase="setup", measure=False, time=0)
        yield from ledger.population()
        yield dict(kind="end")
    clock = 0
    for batch, first in enumerate(range(0, c["commits"], c["batch_size"])):
        for canister, ledger in enumerate(ledgers):
            def begin(phase):
                return dict(kind="begin", canister=canister, execution=f"ledger-{batch}-{phase}",
                            phase=phase, measure=True, time=clock)
            if c["runtime_overlay"]:
                clock += 1
                yield begin("ingress")
                yield from _runtime_start(batch)
                yield dict(kind="end")
            clock += 1
            yield begin("turn")
            if c["runtime_overlay"]:
                yield from _runtime_enter(batch)
            for number in range(first, min(c["commits"], first+c["batch_size"])):
                if c["runtime_overlay"]:
                    yield _read(f"runtime:{batch}:head", 64)
                    yield _read(f"runtime:{batch}:progress", 128)
                    yield _write(f"runtime:{batch}:progress", 16, 64)
                yield from ledger.apply(number)
            if c["runtime_overlay"]:
                yield _alloc(f"runtime:{batch}:result", 96, "runtime.result", lifetime="callback")
            yield dict(kind="end")
            if c["runtime_overlay"]:
                clock += 1
                yield begin("reply")
                yield from _runtime_reply(batch)
                yield dict(kind="end")


def scenarios():
    result = {"ledger-smoke": dict(DEFAULTS)}
    for gib in (2, 4):
        for pattern in ("uniform", "hot"):
            for batch in (1, 32):
                result[f"ledger-{gib}g-{pattern}-batch{batch}"] = {
                    **DEFAULTS, "target_bytes": gib*1024**3, "commits": 256,
                    "batch_size": batch, "key_pattern": pattern}
    result["ledger-growth"] = {**DEFAULTS, "leaf_fill": 1, "insert_every": 1,
                               "insert_pattern": "hot-leaf", "commits": 256}
    result["ledger-churn"] = {**result["ledger-growth"], "delete_reservations": True}
    result["ledger-mixed-2g"] = {**result["ledger-2g-uniform-batch32"], "runtime_overlay": True}
    result["ledger-mixed-4g"] = {**result["ledger-4g-hot-batch32"], "runtime_overlay": True}
    # Callers may override nested size/weight/count arrays independently.
    return json.loads(json.dumps(result))
