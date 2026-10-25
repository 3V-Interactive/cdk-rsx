"""Logical Hash geometry only; no Store, compiler or IC execution.

Run from this directory: python3 -B shape-model.py > results.json
The independent reviewer checks the hash projection and the two shape algorithms.
"""

from collections import Counter
import hashlib
import json
from pathlib import Path
import random
import subprocess

ROOT = Path(__file__).resolve().parents[4]
BASELINE = "cf3cede"
MASK = (1 << 64) - 1
P1, P2 = 0x9E3779B185EBCA87, 0xC2B2AE3D27D4EB4F
P3, P4, P5 = 0x165667B19E3779F9, 0x85EBCA77C2B2AE63, 0x27D4EB2F165667C5
SIZES = (100, 10_000, 100_000)
PROFILES = ((4, 16), (4, 32), (4, 64), (6, 32), (6, 64), (8, 64))
SHUFFLE_SEED = 0x52535807


def rotate(value, bits):
    return ((value << bits) | (value >> (64 - bits))) & MASK


def ordinal_hash(value):
    """Current XXH64 seed-zero projection of one little-endian u64.

    This is the entire eight-byte-input algorithm, not truncated identity bits.
    Longer-input XXH64 paths are irrelevant to this specific modeled fixture.
    """
    acc = (P5 + 8) ^ ((rotate((value * P2) & MASK, 31) * P1) & MASK)
    acc = (rotate(acc, 27) * P1 + P4) & MASK
    acc ^= acc >> 33
    acc = (acc * P2) & MASK
    acc ^= acc >> 29
    acc = (acc * P3) & MASK
    return acc ^ (acc >> 32)


def digit(value, consumed, bits):
    assert 0 <= consumed < 64
    width = min(bits, 64 - consumed)
    return (value >> consumed) & ((1 << width) - 1), width


def summarize(root, bits, capacity):
    counts, depths, occupancy = Counter(), Counter(), Counter()

    def walk(node, depth):
        if isinstance(node, set):
            counts["leaves"] += 1
            depths[depth] += len(node)
            occupancy[len(node)] += 1
        else:
            counts["branches"] += 1
            for child in node.values():
                walk(child, depth + 1)

    walk(root, 0)
    groups = sum(depths.values())
    nodes = counts["branches"] + counts["leaves"]
    # Kind/count plus an inline-group bitmap. Keep eight-byte alignment.
    header = 8 if capacity <= 32 else 16
    extent = max(header + (1 << bits) * 8, header + capacity * 24)
    stride = max(64, (extent + 7) // 8 * 8)
    per_slab = 3968 // stride
    assert per_slab > 0
    private = nodes - 1  # root is an ordinary allocation, excluded below
    return {
        "fanout": 1 << bits,
        "leaf_capacity": capacity,
        "distinct_full_hashes": groups,
        "branches": counts["branches"],
        "leaves": counts["leaves"],
        "nodes_including_root": nodes,
        "private_nodes": private,
        "mean_branch_depth": sum(d * n for d, n in depths.items()) / groups,
        "mean_groups_per_leaf": groups / counts["leaves"],
        "leaf_occupancy_histogram": dict(sorted(occupancy.items())),
        "hash_groups_by_branch_depth": dict(sorted(depths.items())),
        "modeled_header_bytes": header,
        "uniform_node_extent": extent,
        "private_slot_stride": stride,
        "slots_per_4096_byte_slab": per_slab,
        "modeled_private_node_slab_bytes": ((private + per_slab - 1) // per_slab) * 4096,
    }


def recursive_partition(hashes, bits, capacity):
    def visit(values, consumed):
        if len(values) <= capacity:
            return values
        children = {}
        for value in values:
            index, width = digit(value, consumed, bits)
            children.setdefault(index, set()).add(value)
        return {index: visit(child, consumed + width) for index, child in children.items()}

    return visit(set(hashes), 0)


def incremental_insert(hashes, bits, capacity):
    """Separate insertion simulation: split only upon overflow, no presorting."""
    def insert(node, value, consumed):
        if isinstance(node, dict):
            index, width = digit(value, consumed, bits)
            node[index] = insert(node.get(index, set()), value, consumed + width)
            return node
        node.add(value)
        if len(node) <= capacity:
            return node
        children = {}
        for old in node:
            index, width = digit(old, consumed, bits)
            children[index] = insert(children.get(index, set()), old, consumed + width)
        return children

    root = set()
    for value in hashes:
        root = insert(root, value, 0)
    return root


def pinned_source(relative):
    data = subprocess.check_output(["git", "show", f"{BASELINE}:{relative}"], cwd=ROOT)
    return {"path": relative, "sha256": hashlib.sha256(data).hexdigest()}


def main():
    assert ordinal_hash(100123) == 10255392382711063537
    hashes = [ordinal_hash(i) for i in range(max(SIZES))]
    assert len(set(hashes)) == len(hashes)
    cases, validations = [], []
    for size in SIZES:
        ordinal = hashes[:size]
        shuffled = ordinal.copy()
        random.Random(SHUFFLE_SEED).shuffle(shuffled)
        for bits, capacity in PROFILES:
            logical = recursive_partition(ordinal, bits, capacity)
            expected = summarize(logical, bits, capacity)
            for label, values in (("ordinal", ordinal), ("shuffled", shuffled)):
                inserted = incremental_insert(values, bits, capacity)
                assert inserted == logical  # group set and exact directory, not just counts
                assert summarize(inserted, bits, capacity) == expected
            cases.append({"entries": size, **expected})
            validations.append({"entries": size, "fanout": 1 << bits,
                                "leaf_capacity": capacity, "ordinal_and_shuffle_match": True})
    # Exercise the final partial six-bit digit and duplicated exact hashes.
    directed = [0, 1 << 60, 2 << 60, 15 << 60, 0, 1 << 60]
    a = recursive_partition(directed, 6, 1)
    assert a == incremental_insert(list(reversed(directed)), 6, 1)
    assert sum(summarize(a, 6, 1)["hash_groups_by_branch_depth"].values()) == 4
    result = {
        "kind": "analytical logical shape and hypothetical uniform-slot arithmetic; not benchmark",
        "baseline": subprocess.check_output(["git", "rev-parse", BASELINE], cwd=ROOT, text=True).strip(),
        "population": "u64 keys 0..n, XXH64 seed0 of eight little-endian bytes, no deletions",
        "shuffle_seed": SHUFFLE_SEED,
        "hash_vector_100123": ordinal_hash(100123),
        "source_pins": [pinned_source(p) for p in (
            "ver1/crates/cdk-rsx-collections/src/hashing.rs",
            "ver1/crates/cdk-rsx-collections/src/hash_map.rs",
            "ver1/crates/cdk-rsx-store/src/storage/pool.rs")],
        "model_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "exclusions": ["ordinary root", "pool controls", "Store/resource metadata",
                       "entry slots or exact-hash collision chains", "allocator fragmentation",
                       "allocation order/addresses", "split peak/scratch", "Wasm/stable capacity",
                       "IC accessed/dirty regions", "instructions"],
        "model_assumptions": ["one fixed extent for all nodes of each profile",
                              "per-node inline-group bitmap stored in header",
                              "one private node class, packed with current stride/slab formula",
                              "no adaptive capacity promotions or compact branch allocations"],
        "validations": validations,
        "directed_partial_digit_and_duplicate_hashes": True,
        "cases": cases,
    }
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
