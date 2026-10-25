"""Small sparse/materialized physical oracle for the current combined model."""

from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
SIM = HERE.parent / "sim"
sys.path.insert(0, str(SIM))
import model


def begin(name, measure=True):
    return {"kind": "begin", "canister": 0, "execution": name, "measure": measure}


END = {"kind": "end"}


def allocation(identity, size, **extra):
    return {"kind": "alloc", "id": identity, "size": size,
            "owner": "audit", "collection": "same-class", "role": "state",
            "lifetime": "retained", "arena": "retained", "pool": "shared", **extra}


def population(prefix, count, size, **extra):
    event = allocation("unused", size, **extra)
    event.pop("id")
    return {**event, "kind": "populate", "id_prefix": prefix, "count": count}


def expanded(trace):
    result = []
    for event in trace:
        if event["kind"] == "populate":
            for ordinal in range(event["count"]):
                item = {key: value for key, value in event.items() if key not in ("id_prefix", "count")}
                result.append({**item, "kind": "alloc", "id": event["id_prefix"] + str(ordinal)})
        else:
            result.append(dict(event))
    return result


def observe(trace, policy, parameters, checkpoint_identity=None):
    original = model.Allocator.get
    first_memory = []
    addresses = {}

    def get(allocator, identity, *args, **kwargs):
        if not first_memory and (checkpoint_identity is None or identity == checkpoint_identity):
            first_memory.append(deepcopy(allocator.memory()))
        obj = original(allocator, identity, *args, **kwargs)
        addresses[identity] = (obj.address, obj.size, obj.stride)
        return obj

    model.Allocator.get = get
    try:
        result = model.replay(trace, policy, parameters)
    finally:
        model.Allocator.get = original
    return result, addresses, first_memory[0]


def compare_pair(trace, policy, parameters, checkpoint_identity=None):
    sparse, addresses, before = observe(trace, policy, parameters, checkpoint_identity)
    full, full_addresses, full_before = observe(expanded(trace), policy, parameters, checkpoint_identity)
    assert addresses == full_addresses, (policy, "reuse addresses")
    assert sparse["executions"] == full["executions"], (policy, "reuse traffic")
    for key in ("logical_final_state_digest", "payload_placement_digest"):
        assert sparse[key] == full[key], (policy, key)
    ignored = {"materialized_objects", "materialized_segments", "population_objects"}
    def physical(item):
        return {key: physical(value) if isinstance(value, dict) else value
                for key, value in item.items() if key not in ignored
                and (isinstance(value, dict) or type(value) in (int, float))}
    assert physical(before) == physical(full_before), (policy, "reuse occupancy before materialization")
    assert physical(sparse["canisters"]["0"]) == physical(full["canisters"]["0"]), (policy, "reuse final memory")
    return {"policy": policy, "parameters": parameters, "addresses": len(addresses),
            "charge": sparse["summary"]["modeled_heap_page_charge"], "passed": True}


def reuse_cases():
    result = []
    for policy, old_size, new_size, pool in (("dense", 4032, 128, "shared"),
            ("segmented", 20000, 10000, "shared"), ("hybrid", 4032, 128, "tree")):
        trace = [begin("setup", False), allocation("old", old_size, pool=pool),
                 {"kind": "free", "id": "old"}, population("cold:", 19, new_size, pool=pool), END,
                 begin("catalog", False)]
        trace += [{"kind": "read", "id": f"cold:{i}", "size": 0} for i in range(19)]
        trace += [END, begin("reuse"), {"kind": "free", "id": "cold:0"},
                  allocation("replacement", new_size, pool=pool),
                  {"kind": "read", "id": "cold:1", "size": 1},
                  {"kind": "read", "id": "replacement", "size": 1}, END]
        for offset in (0, 61440):
            row = compare_pair(trace, policy, {"arena_offset": offset}, "cold:0")
            result.append({"case": "empty_segment_cross_class_reuse", **row})
    for policy in ("dense", "segmented", "hybrid"):
        trace = [begin("setup", False), allocation("a", 128), allocation("b", 128), allocation("c", 128),
                 {"kind": "free", "id": "b"}, population("cold:", 21, 128), END,
                 begin("catalog", False)]
        trace += [{"kind": "read", "id": f"cold:{i}", "size": 0} for i in range(21)]
        trace += [END, begin("free-and-refill"), {"kind": "free", "id": "cold:0"},
                  allocation("replacement", 128), {"kind": "read", "id": "a", "size": 1},
                  {"kind": "read", "id": "c", "size": 1}, END]
        result.append({"case": "population_fills_existing_free_holes",
                       **compare_pair(trace, policy, {"arena_offset": 4096}, "cold:0")})
    return result


def trace_case(node_size, count):
    nodes = [f"cold-a:{i}" for i in range(count)] + [f"cold-b:{i}" for i in range(count + 3)]
    trace = [begin("setup", False), allocation("ordinary-before", node_size, pool="tree"),
             population("cold-a:", count, node_size, pool="tree"),
             allocation("interleaved-control", 40),
             population("cold-b:", count + 3, node_size, pool="tree"),
             population("values:", 71, 128), END,
             begin("catalog", False)]
    # Zero-range reads reveal all existing addresses without adding traffic.
    trace += [{"kind": "read", "id": identity, "size": 0} for identity in ["ordinary-before", "interleaved-control", *nodes, *[f"values:{i}" for i in range(71)]]]
    trace += [END, begin("mutation"),
              {"kind": "read", "id": nodes[0], "size": 16},
              {"kind": "write", "id": nodes[-1], "offset": node_size - 16, "size": 16},
              {"kind": "copy", "src": nodes[1], "dst": nodes[-2], "size": min(80, node_size)},
              {"kind": "free", "id": nodes[0]},
              {"kind": "free", "id": nodes[count // 2]},
              allocation("replacement-a", node_size, pool="tree"),
              allocation("replacement-b", node_size, pool="tree"), END,
              begin("after-reuse"),
              {"kind": "read", "id": "replacement-a", "size": 1},
              {"kind": "read", "id": "replacement-b", "size": 1},
              {"kind": "read", "id": nodes[-1], "size": 1},
              allocation("scratch", 97, arena="transient", lifetime="execution"),
              {"kind": "write", "id": "scratch", "size": 97},
              {"kind": "free", "id": "scratch"}, END]
    return trace


def check_case(policy, offset, node_size, count):
    trace = trace_case(node_size, count)
    sparse, sparse_addresses, sparse_before = observe(trace, policy, {"arena_offset": offset})
    full, full_addresses, full_before = observe(expanded(trace), policy, {"arena_offset": offset})
    assert sparse_addresses == full_addresses, (policy, offset, "addresses")
    assert sparse["executions"] == full["executions"], (policy, offset, "measured traffic")
    for diagnostic in ("logical_final_state_digest", "payload_placement_digest"):
        assert sparse[diagnostic] == full[diagnostic], (policy, offset, diagnostic)
    # Host materialization counters are deliberately not physical occupancy.
    ignored = {"materialized_objects", "materialized_segments", "population_objects"}
    def numeric(value):
        return {key: numeric(item) if isinstance(item, dict) else item
                for key, item in value.items() if key not in ignored
                and (isinstance(item, dict) or type(item) in (int, float))}
    assert numeric(sparse_before) == numeric(full_before), (policy, offset, "pre-materialization memory", sparse_before, full_before)
    assert numeric(sparse["canisters"]["0"]) == numeric(full["canisters"]["0"]), (policy, offset, "final memory")
    pages = sparse["summary"]["pages"]["65536"]
    assert sparse["summary"]["modeled_heap_page_charge"] == 80000 * (pages["access"] + pages["dirty"])
    return {"policy": policy, "offset": offset, "node_size": node_size, "population_count_each": count,
            "resolved_addresses": len(sparse_addresses), "before": numeric(sparse_before),
            "pages64": pages, "charge": sparse["summary"]["modeled_heap_page_charge"],
            "sparse_trace_digest": sparse["trace_digest"], "expanded_trace_digest": full["trace_digest"]}


def root_pointer_probe():
    from policies import POLICIES
    allocator = model.Allocator(POLICIES["hybrid"], model.Parameters(arena_offset=61440))
    setup = model.Execution(begin("setup", False))
    allocator.allocate(allocation("a", 128), setup)
    allocator.allocate(allocation("b", 128), setup)
    arena = allocator.arenas["retained"]
    assert arena.control // 65536 != arena.table.root // 65536
    measured = model.Execution(begin("free-nonfull"))
    original, touches = model.Execution.touch, []
    def observed(ex, address, size, write, category):
        if ex is measured:
            touches.append((address, size, write))
        original(ex, address, size, write, category)
    model.Execution.touch = observed
    try:
        allocator.free("a", measured)
    finally:
        model.Execution.touch = original
    assert any(not write and address <= arena.control+32 and address+size >= arena.control+40
               for address, size, write in touches), "unpaid directory root pointer"
    accessed, dirty = set(), set()
    for address, size, write in touches:
        for byte in range(address, address+size):
            accessed.add(byte//65536)
            if write:
                dirty.add(byte//65536)
    counts = measured.record(80000)["pages"]["65536"]
    assert counts["access"] == len(accessed) == 2
    assert counts["dirty"] == len(dirty) == 1
    return {"arena_offset": 61440, "control": arena.control, "directory_root": arena.table.root,
            "pages64": counts, "charge": measured.record(80000)["modeled_heap_page_charge"],
            "root_field_read_paid": True}


if __name__ == "__main__":
    files = [SIM / "model.py", SIM / "policies.py", Path(__file__)]
    receipt = {path.name: sha256(path.read_bytes()).hexdigest() for path in files}
    rows = [check_case(policy, offset, size, count)
            for policy in ("dense", "segmented", "hybrid")
            for offset in (0, 4096, 16384)
            for size, count in ((128, 173), (4032, 53))]
    rows += [check_case(policy, offset, 4032, 1025)
             for policy in ("dense", "segmented", "hybrid")
             for offset in (0, 61440)]
    assert receipt == {path.name: sha256(path.read_bytes()).hexdigest() for path in files}
    root_pointer = root_pointer_probe()
    reuse = reuse_cases()
    assert receipt == {path.name: sha256(path.read_bytes()).hexdigest() for path in files}
    (HERE / "physical-results.json").write_text(json.dumps({"source_sha256": receipt, "rows": rows,
        "directory_root_pointer": root_pointer, "reuse": reuse}, sort_keys=True, separators=(",", ":")) + "\n")
    print(json.dumps({"sparse_materialized_pairs": len(rows)+len(reuse), "all_passed": True}))
