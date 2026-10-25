"""Analytical trie shape for ordinal u64 keys; not a Store/IC benchmark.

XXH64's eight-byte seed-zero specialization matches the frozen StableHash
projection. The independent 100123 vector was checked against upstream XXH64
by the benchmark lane. Counts omit allocator metadata, slab slack and entries.
"""
import json
from collections import Counter

MASK = (1 << 64) - 1
P1, P2 = 0x9E3779B185EBCA87, 0xC2B2AE3D27D4EB4F
P3, P4, P5 = 0x165667B19E3779F9, 0x85EBCA77C2B2AE63, 0x27D4EB2F165667C5


def rotate(value, bits):
    return ((value << bits) | (value >> (64 - bits))) & MASK


def ordinal_hash(value):
    acc = (P5 + 8) ^ ((rotate((value * P2) & MASK, 31) * P1) & MASK)
    acc = (rotate(acc, 27) * P1 + P4) & MASK
    acc ^= acc >> 33
    acc = (acc * P2) & MASK
    acc ^= acc >> 29
    acc = (acc * P3) & MASK
    return acc ^ (acc >> 32)


def shape(hashes, capacity):
    nodes, leaf_depths = Counter(), Counter()

    def visit(values, depth):
        if len(values) <= capacity:
            rounded = max(2, 1 << (len(values) - 1).bit_length())
            nodes[f"leaf_capacity_{rounded}"] += 1
            leaf_depths[depth] += len(values)
            return
        nodes["branch"] += 1
        children = [[] for _ in range(16)]
        for value in values:
            children[(value >> (depth * 4)) & 15].append(value)
        for child in children:
            if child:
                visit(child, depth + 1)

    visit(hashes, 0)
    return {
        "entries": len(hashes),
        "leaf_capacity": capacity,
        "nodes_including_root": sum(nodes.values()),
        "private_nodes": sum(nodes.values()) - 1,
        "node_capacities": dict(sorted(nodes.items())),
        "mean_leaf_depth": sum(d * n for d, n in leaf_depths.items()) / len(hashes),
    }


if __name__ == "__main__":
    assert ordinal_hash(100123) == 10255392382711063537
    hashes = [ordinal_hash(i) for i in range(100_000)]
    print(json.dumps({
        "kind": "analytical shape model; no IC instructions or allocated-memory measurement",
        "cases": [shape(hashes[:n], cap) for n in (100, 10_000, 100_000) for cap in (16, 64)],
    }, indent=2))
