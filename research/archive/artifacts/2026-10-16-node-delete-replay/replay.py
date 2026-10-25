#!/usr/bin/env python3
"""Replay B+ tree topology/key work; this is not an IC instruction profiler.

Run from any directory. Frozen inputs are verified against source-identities.json.
The program writes only JSON to stdout and creates no build/cache files.
"""

from bisect import bisect_left, bisect_right
from collections import Counter
import hashlib
import json
from pathlib import Path
import tarfile


HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
SIZE = 100_000
LEAF_CAPACITY = 32


class Node:
    def __init__(self, keys=None, children=None):
        self.keys = keys or []
        self.children = children or []

    def is_leaf(self):
        return not self.children


def insert_sequential(node, key, branch_capacity):
    """Sorted insert: only the rightmost path changes, with production split sizes."""
    if node.is_leaf():
        node.keys.append(key)
        if len(node.keys) <= LEAF_CAPACITY:
            return None
        middle = len(node.keys) // 2
        right = Node(node.keys[middle:])
        node.keys = node.keys[:middle]
        return right.keys[0], right
    split = insert_sequential(node.children[-1], key, branch_capacity)
    if split is None:
        return None
    separator, right = split
    node.keys.append(separator)
    node.children.append(right)
    if len(node.keys) <= branch_capacity:
        return None
    middle = len(node.keys) // 2
    right = Node(node.keys[middle + 1 :], node.children[middle + 1 :])
    separator = node.keys[middle]
    node.keys = node.keys[:middle]
    node.children = node.children[: middle + 1]
    return separator, right


def replay(branch_capacity, packed_descent, targets):
    root = Node()
    for key in range(SIZE):
        split = insert_sequential(root, key, branch_capacity)
        if split is not None:
            separator, right = split
            root = Node([separator], [root, right])

    counts = Counter()

    def load(node):
        counts["loads_leaf" if node.is_leaf() else "loads_branch"] += 1
        counts["decoded_leaf_entries" if node.is_leaf() else "decoded_branch_keys"] += len(
            node.keys
        )

    def save(node):
        counts["saves_leaf" if node.is_leaf() else "saves_branch"] += 1
        counts["encoded_leaf_entries" if node.is_leaf() else "encoded_branch_keys"] += len(
            node.keys
        )

    def rebalance(parent, index, child):
        minimum = LEAF_CAPACITY // 2 if child.is_leaf() else branch_capacity // 2
        if index > 0:
            left = parent.children[index - 1]
            load(left)
            if len(left.keys) > minimum:
                if child.is_leaf():
                    child.keys.insert(0, left.keys.pop())
                    parent.keys[index - 1] = child.keys[0]
                else:
                    child.keys.insert(0, parent.keys[index - 1])
                    parent.keys[index - 1] = left.keys.pop()
                    child.children.insert(0, left.children.pop())
                save(child)
                save(left)
                counts["borrows"] += 1
                return
        if index + 1 < len(parent.children):
            right = parent.children[index + 1]
            load(right)
            if len(right.keys) > minimum:
                if child.is_leaf():
                    child.keys.append(right.keys.pop(0))
                    parent.keys[index] = right.keys[0]
                else:
                    child.keys.append(parent.keys[index])
                    parent.keys[index] = right.keys.pop(0)
                    child.children.append(right.children.pop(0))
                save(child)
                save(right)
                counts["borrows"] += 1
                return
        left_index = index - 1 if index > 0 else index
        left = parent.children[left_index]
        right = parent.children[left_index + 1]
        # Production reloads the selected sibling when neither can lend a key.
        load(left if index > 0 else right)
        separator = parent.keys.pop(left_index)
        if left.is_leaf():
            left.keys += right.keys
        else:
            left.keys += [separator] + right.keys
            left.children += right.children
        parent.children.pop(left_index + 1)
        save(left)
        counts["merges_leaf" if left.is_leaf() else "merges_branch"] += 1

    def delete(node, key):
        if not packed_descent or node.is_leaf():
            load(node)
        else:
            # Routing compares a bounded selection of packed separators. These
            # comparisons are deliberately not counted as full decoded keys.
            counts["routes_branch"] += 1
        if node.is_leaf():
            index = bisect_left(node.keys, key)
            assert node.keys[index] == key
            node.keys.pop(index)
            minimum = node.keys[0] if index == 0 and node.keys else None
            save(node)
            return minimum, len(node.keys) < LEAF_CAPACITY // 2
        index = bisect_right(node.keys, key)
        minimum, underflow = delete(node.children[index], key)
        if packed_descent and not underflow and not (index > 0 and minimum is not None):
            return minimum, len(node.keys) < branch_capacity // 2
        if packed_descent:
            load(node)
        if index > 0 and minimum is not None:
            node.keys[index - 1] = minimum
            minimum = None
        if not packed_descent or underflow:
            load(node.children[index])
        if underflow:
            rebalance(node, index, node.children[index])
        save(node)
        return minimum, len(node.keys) < branch_capacity // 2

    for key in targets:
        delete(root, key)
        # These two fixtures never collapse the root. This model is intentionally
        # limited to them rather than being a replacement Map implementation.
        assert root.keys

    # Each merged leaf releases its index and payload slab; each merged branch
    # releases one index. Completed sorted-insert leaves retain a grown 512-byte
    # payload allocation in both snapshots. The index footprints are determined
    # by the codec geometry and buddy rounding, not the IC page geometry.
    leaf_merges = counts["merges_leaf"]
    branch_merges = counts["merges_branch"]
    block_header = 64 if packed_descent else 96
    branch_bytes = 48 + 16 + branch_capacity * (18 + 8)
    branch_allocation = 256
    while branch_allocation < block_header + branch_bytes:
        branch_allocation *= 2
    counts["freed_blocks"] = 2 * leaf_merges + branch_merges
    counts["freed_block_bytes"] = 1536 * leaf_merges + branch_allocation * branch_merges
    return dict(sorted(counts.items()))


def verified_sources():
    sources = json.loads((HERE / "source-identities.json").read_text())
    for source in sources:
        archive = REPO / source["archive"]
        with archive.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == source["archive_sha256"]
        with tarfile.open(archive) as snapshot:
            for member in source["members"]:
                data = snapshot.extractfile(member["path"]).read()
                assert hashlib.sha256(data).hexdigest() == member["sha256"]
    return sources


def checked_measurements(sources, cases):
    """Cross-check modeled frees against every recorded trial, independently."""
    output = []
    for source in sources:
        for artifact in source["measurements"]:
            data = (REPO / artifact["path"]).read_bytes()
            assert hashlib.sha256(data).hexdigest() == artifact["sha256"]
            samples = json.loads(data)["samples"]
            for case in cases:
                if case["snapshot"] != source["name"]:
                    continue
                for placement in ["retained", "stable"]:
                    selected = [
                        sample
                        for sample in samples
                        if sample.get("size") == SIZE
                        and sample.get("operation") == case["operation"]
                        and sample.get("placement") == placement
                    ]
                    if not selected:
                        continue
                    assert len(selected) == 3
                    for sample in selected:
                        assert sample["verified"]
                        before = dict(sample["memory_before"]["state"]["counters"])
                        after = dict(sample["memory_after"]["state"]["counters"])
                        for field, count in [
                            ("allocated_blocks", "freed_blocks"),
                            ("allocated_block_bytes", "freed_block_bytes"),
                        ]:
                            assert before[field] - after[field] == case["counts"][count]
                    output.append(
                        {
                            "snapshot": source["name"],
                            "operation": case["operation"],
                            "placement": placement,
                            "trials": 3,
                            "modeled_free_counts_match_all_trials": True,
                            "measured_instructions": [s["instructions"] for s in selected],
                            "measured_loop_instructions": [s["loop_instructions"] for s in selected],
                        }
                    )
    assert len(output) == 8
    return output


def main():
    sources = verified_sources()
    cases = []
    for operation, targets in [
        ("remove-single", [SIZE // 2]),
        ("remove-batch", [i * (SIZE - 1) // 31 for i in range(32)]),
    ]:
        for source in sources:
            geometry = source["geometry"]
            cases.append(
                {
                    "snapshot": source["name"],
                    "operation": operation,
                    "targets": targets,
                    "counts": replay(
                        geometry["branch_capacity"], geometry["packed_delete_descent"], targets
                    ),
                }
            )
    print(
        json.dumps(
            {
                "scope": "Structural replay of two sorted-insert NodeStore<u64> deletion fixtures",
                "not_measured": "Counts are modeled topology/key work, not IC instruction attribution, backend I/O or page faults",
                "population": SIZE,
                "sources_verified": True,
                "cases": cases,
                "independent_measurements": checked_measurements(sources, cases),
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
