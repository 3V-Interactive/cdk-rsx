#!/usr/bin/env python3
"""Select a new u64 key that splits a full HashMap leaf; no Store internals.

The selected population is every integer key in [0, n). Final hash-trie
partitioning is independent of insertion order. This workload selector uses
XXH64's documented eight-byte path and does not serve as a correctness oracle.
"""
import json

MASK = (1 << 64) - 1
P1 = 0x9e3779b185ebca87
P2 = 0xc2b2ae3d27d4eb4f
P3 = 0x165667b19e3779f9
P4 = 0x85ebca77c2b2ae63
P5 = 0x27d4eb2f165667c5


def rotate(value, shift):
    return ((value << shift) | (value >> (64 - shift))) & MASK


def stable_hash(key):
    lane = rotate(key * P2 & MASK, 31) * P1 & MASK
    value = ((rotate((P5 + 8) ^ lane, 27) * P1) + P4) & MASK
    value ^= value >> 33
    value = value * P2 & MASK
    value ^= value >> 29
    value = value * P3 & MASK
    return value ^ (value >> 32)


def partition(hashes, depth=0):
    if len(hashes) <= 16:
        return hashes
    children = {}
    for hash_value in hashes:
        children.setdefault((hash_value >> (4 * depth)) & 15, []).append(hash_value)
    return {slot: partition(group, depth + 1) for slot, group in children.items()}


def leaf(root, hash_value):
    depth = 0
    while isinstance(root, dict):
        root = root.get((hash_value >> (4 * depth)) & 15, [])
        depth += 1
    return root, depth


def select(n):
    root = partition([stable_hash(key) for key in range(n)])
    for key in range(n, n + 1_000_000):
        group, depth = leaf(root, stable_hash(key))
        if len(group) == 16 and stable_hash(key) not in group:
            return {"population": n, "key": key, "leaf_groups_before": 16,
                    "directory_levels": depth, "hash": stable_hash(key)}
    return {"population": n, "key": None, "reason": "no existing full leaf"}


if __name__ == "__main__":
    print(json.dumps([select(n) for n in (100, 10_000, 100_000)], indent=2))
