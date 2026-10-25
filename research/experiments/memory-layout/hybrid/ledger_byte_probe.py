"""Independent encoded-node replay for split, shift and sibling mutations."""

from hashlib import sha256
import json
from pathlib import Path
import random
import struct
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
SIM = HERE.parent / "sim"
sys.path.insert(0, str(SIM))
from ledger import BTree, MapSpec


def token(value):
    return int.from_bytes(sha256(repr(value).encode()).digest()[:8], "little") if value is not None else 0


class EncodedReplay:
    def __init__(self, tree, inject_old_order=False):
        self.tree, self.memory = tree, {}
        self.inject_old_order, self.injected = inject_old_order, False
        self.counts = {}
        for event in tree.population(materialized=True):
            self.apply(event)

    def ref(self, identity):
        prefix = f"ledger:{self.tree.spec.name}:node:"
        if identity.startswith(prefix):
            return tuple(map(int, identity[len(prefix):].split(":")))
        return None

    def image(self, identity, length):
        data = bytearray(length)
        ref = self.ref(identity)
        if identity == self.tree.spec.control:
            struct.pack_into("<QQQ", data, 0, token(self.tree.root), 0, self.tree.records)
        elif ref is not None:
            node = self.tree.node(ref)
            struct.pack_into("<QQQQ", data, 0, len(node.entries), ref[0], token(node.previous), token(node.next))
            for index, (key, pointer) in enumerate(node.entries):
                struct.pack_into("<qQ", data, 64+16*index, key, token(pointer))
        elif identity in self.tree.values or identity.startswith(self.tree.spec.value_prefix):
            struct.pack_into("<Q", data, 0, self.tree.values.get(identity, self.tree.spec.initial_value))
        return data

    def apply(self, event):
        kind = event["kind"]
        self.counts[kind] = self.counts.get(kind, 0)+1
        if kind == "alloc":
            assert event["id"] not in self.memory
            # alloc initializes a fresh logical payload under the public contract.
            self.memory[event["id"]] = self.image(event["id"], event["size"])
        elif kind == "write":
            identity, offset, size = event["id"], event.get("offset", 0), event["size"]
            image = self.image(identity, len(self.memory[identity]))
            assert offset+size <= len(image)
            self.memory[identity][offset:offset+size] = image[offset:offset+size]
        elif kind == "copy":
            src, dst = event["src"], event["dst"]
            a, b, n = event.get("src_offset", 0), event.get("dst_offset", 0), event["size"]
            if self.inject_old_order and not self.injected and src != dst and self.ref(src) is not None:
                # Reproduce the reviewed old ordering: left's final prefix was
                # written before preserving old boundary entries in the right.
                left = self.tree.node(self.ref(src))
                self.memory[src][64:64+16*len(left.entries)] = self.image(src, len(self.memory[src]))[64:64+16*len(left.entries)]
                self.injected = True
            assert a+n <= len(self.memory[src]) and b+n <= len(self.memory[dst])
            self.memory[dst][b:b+n] = bytes(self.memory[src][a:a+n])
        elif kind == "read":
            assert event.get("offset", 0)+event["size"] <= len(self.memory[event["id"]])
        elif kind == "free":
            del self.memory[event["id"]]

    def drain(self, operation):
        while True:
            try:
                self.apply(next(operation))
            except StopIteration as result:
                return result.value

    def verify(self, reference):
        found, chain, visited = {}, [], set()
        control = self.tree.spec.control
        assert self.memory[control][:24] == self.image(control, 64)[:24]

        def visit(ref):
            assert ref not in visited
            visited.add(ref)
            node = self.tree.node(ref)
            identity = self.tree.spec.node_id(ref)
            wanted = self.image(identity, self.tree.spec.node_bytes)
            actual = self.memory[identity]
            n = 64+16*len(node.entries)
            assert actual[:n] == wanted[:n], ("physical node mismatch", ref, node.entries)
            assert [key for key, _ in node.entries] == sorted(key for key, _ in node.entries), ("unordered node", ref, node.entries)
            if ref[0]:
                for _, child in node.entries:
                    visit(child)
            else:
                chain.append(node)
                for key, identity_value in node.entries:
                    assert key not in found
                    found[key] = int.from_bytes(self.memory[identity_value][:8], "little")

        visit(self.tree.root)
        assert found == reference
        assert self.tree.records == len(reference)
        for index, node in enumerate(chain):
            assert node.previous == (chain[index-1].ref if index else None)
            assert node.next == (chain[index+1].ref if index+1 < len(chain) else None)


def mixed_case(materialized, seed):
    tree = BTree(MapSpec("audit", 17, 64, 128, 3, 3, 7), materialized=materialized)
    replay = EncodedReplay(tree)
    reference = {4*i: 7 for i in range(17)}
    rng = random.Random(seed)
    for step in range(220):
        key = rng.randrange(0, 300)
        if key not in reference:
            value = step+100
            replay.drain(tree.insert(key, value))
            reference[key] = value
        elif step % 3:
            replay.drain(tree.delete(key))
            del reference[key]
        else:
            old = replay.drain(tree.load(key))
            assert old[1] == reference[key]
            value = reference[key]+1
            replay.drain(tree.store(old, value))
            reference[key] = value
        replay.verify(reference)
        for checked in rng.sample(list(reference), min(3, len(reference))):
            assert replay.drain(tree.load(checked))[1] == reference[checked]
    return {"materialized_base": materialized, "seed": seed, "operations": 220,
            "final_records": len(reference), "height": tree.root[0]+1,
            "events": replay.counts, "snapshot": sha256(json.dumps(tree.snapshot(), sort_keys=True).encode()).hexdigest()}


if __name__ == "__main__":
    source = SIM / "ledger.py"
    before = sha256(source.read_bytes()).hexdigest()
    rows = [mixed_case(materialized, seed) for materialized in (False, True) for seed in (1, 17)]
    for seed in (1, 17):
        assert rows[seed == 17]["snapshot"] == rows[2+(seed == 17)]["snapshot"]
    tree = BTree(MapSpec("regression", 4, 64, 128, 4, 4))
    bad = EncodedReplay(tree, inject_old_order=True)
    bad.drain(tree.insert(1, 5))
    try:
        bad.verify({0: 0, 1: 5, 4: 0, 8: 0, 12: 0})
    except AssertionError as error:
        regression = {"old_split_order_rejected": True, "message": str(error)}
    else:
        raise AssertionError("old split corruption escaped the independent byte oracle")
    assert before == sha256(source.read_bytes()).hexdigest()
    (HERE / "ledger-byte-results.json").write_text(json.dumps({"ledger_sha256": before,
        "probe_sha256": sha256(Path(__file__).read_bytes()).hexdigest(), "rows": rows,
        "regression": regression}, sort_keys=True, separators=(",", ":")) + "\n")
    print(json.dumps({"mixed_cases": len(rows), "mutations_verified": sum(row["operations"] for row in rows), **regression}))
