"""Reproduce ordinal insertion geometry; no Store/compiler/IC execution."""
import json
import runpy
from collections import Counter
from pathlib import Path

ordinal_hash = runpy.run_path(str(Path(__file__).parent / "geometry64/shape-model.py"))["ordinal_hash"]
assert ordinal_hash(100123) == 10255392382711063537
hashes = [(key, ordinal_hash(key)) for key in range(100_000)]


def insertion(size, key, capacity):
    target = ordinal_hash(key)
    candidates, path = hashes[:size], []
    while len(candidates) > capacity:
        depth = len(path)
        index = (target >> (depth * 4)) & 15
        candidates = [(k, h) for k, h in candidates if (h >> (depth * 4)) & 15 == index]
        path.append(index)
    count = len(candidates)
    old_capacity = max(2, 1 << (count - 1).bit_length()) if count else 0
    new_capacity = max(2, 1 << count.bit_length()) if count < capacity else None
    children = Counter()
    if count == capacity:
        for _, value in candidates + [(key, target)]:
            children[(value >> (len(path) * 4)) & 15] += 1
    return {
        "entries_before": size,
        "key": key,
        "hash": target,
        "leaf_limit": capacity,
        "path_nibbles": path,
        "groups_before": count,
        "groups_after": count + 1,
        "old_capacity": old_capacity,
        "new_capacity": new_capacity,
        "split_child_group_counts": dict(sorted(children.items())),
        "existing_keys": [key for key, _ in candidates],
    }


if __name__ == "__main__":
    print(json.dumps({
        "kind": "analytical insertion shape; not instruction attribution",
        "cases": [insertion(n, key, cap) for n in (100, 10_000, 100_000)
                  for key in (n, 100_123) for cap in (16, 64)],
    }, indent=2))
