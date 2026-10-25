"""Independent Linux heap-transition checks using saved IC calibration only.

No IC execution, stable-memory emulation or complete instruction prediction.
Byte enumeration deliberately does not reuse the model's range/set helpers.
"""

import json
from pathlib import Path
import random
import unittest

import model


PRICE = 80_000
PAGE_SIZES = (4096, 65_536)
ROOT = Path(__file__).resolve().parents[3]
CALIBRATION = (
    "calibration/pic16-results.json",
    "calibration/pic161-results.json",
    "calibration-followup/boundary-results.json",
    "calibration-followup/high-results.json",
    "calibration-followup/copy-results.json",
)


class ByteOracle:
    def __init__(self):
        self.state = {size: {mode: set() for mode in ("read", "access", "dirty")}
                      for size in PAGE_SIZES}

    def touch(self, address, length, write):
        for page_size, sets in self.state.items():
            for byte in range(address, address + length):
                page = byte // page_size
                sets["access"].add(page)
                sets["dirty" if write else "read"].add(page)

    def counts(self):
        return {str(size): {mode: len(pages) for mode, pages in sets.items()}
                for size, sets in self.state.items()}

    def charge(self):
        sets = self.state[65_536]
        return PRICE * (len(sets["access"]) + len(sets["dirty"]))


def execution(name="entry", canister=0, measure=True):
    return model.Execution({"kind": "begin", "canister": canister,
                            "execution": name, "measure": measure})


class ICHeapProjectionTests(unittest.TestCase):
    def check_operations(self, operations):
        actual, oracle, increments = execution(), ByteOracle(), []
        for address, length, write, category in operations:
            before = oracle.charge()
            oracle.touch(address, length, write)
            actual.touch(address, length, write, category)
            row = actual.record(PRICE)
            self.assertEqual(row["pages"], oracle.counts())
            self.assertEqual(row["modeled_heap_page_charge"], oracle.charge())
            increments.append(oracle.charge() - before)
        return increments

    def test_independent_byte_ranges_and_wasm_offsets(self):
        cases = (
            [(65_536, 1, False, "payload"), (69_632, 1, False, "payload"),
             (131_072, 1, False, "payload")],
            [(4095, 2, False, "payload")],
            [(4095, 2, True, "payload")],
            [(65_535, 2, False, "payload")],
            [(65_535, 2, True, "payload")],
            [(65_536, 65_536, False, "payload")],
            [(65_535, 0, False, "payload"), (65_535, 0, True, "payload")],
            [(2**32 + 65_535, 2, False, "payload"),
             (2**32 + 65_536, 1, True, "payload")],
        )
        for operations in cases:
            with self.subTest(operations=operations):
                self.check_operations(operations)
        rng = random.Random(271828)
        self.check_operations([
            (rng.choice((0, 4095, 65_535, 2**32 + 65_535)) + rng.randrange(8),
             rng.randrange(65), bool(rng.randrange(2)),
             rng.choice(("payload", "metadata", "copy")))
            for _ in range(300)
        ])

    def test_transition_price_not_read_count(self):
        self.assertEqual(self.check_operations([
            (65_536, 1, False, "payload"),
            (69_632, 1, False, "payload"),
            (65_536, 1, True, "payload"),
            (69_632, 1, True, "payload"),
            (65_536, 1, False, "payload"),
        ]), [80_000, 0, 80_000, 0, 0])
        self.assertEqual(self.check_operations([
            (65_536, 1, True, "payload"),
            (65_536, 1, False, "payload"),
        ]), [160_000, 0])

    def test_metadata_and_all_heap_arenas_share_one_union(self):
        # Disjoint extents/categories within one Wasm region are still one set.
        self.assertEqual(self.check_operations([
            (65_536, 32, False, "allocator_metadata"),
            (65_568, 16, True, "retained_payload"),
            (69_632, 128, True, "transient_payload"),
            (131_072, 1, False, "retained_payload"),
        ]), [80_000, 80_000, 0, 80_000])

    def test_complete_entry_reset_and_no_internal_dts_reset(self):
        entries = ("update", "timer", "heartbeat", "self-call-receiver",
                   "reply", "reject", "cleanup")
        for write, expected in ((False, 80_000), (True, 160_000)):
            totals = []
            for name in entries:
                actual = execution(name)
                # These work labels describe in-entry work, not a new begin.
                for label in ("body", "ordinary-call", "future-poll", "DTS-resume"):
                    actual.touch(65_536, 1, write, label)
                totals.append(actual.record(PRICE)["modeled_heap_page_charge"])
            self.assertEqual(totals, [expected] * len(entries))
        left, right = execution("same", 0), execution("same", 1)
        for actual in (left, right):
            actual.touch(65_536, 1, False, "payload")
        self.assertEqual(sum(actual.record(PRICE)["modeled_heap_page_charge"]
                             for actual in (left, right)), 160_000)

    def test_setup_excludes_touches_not_future_entries(self):
        setup = execution("setup", measure=False)
        setup.touch(65_536, 65_536, True, "payload")
        self.assertEqual(setup.record(PRICE)["modeled_heap_page_charge"], 0)
        later = execution("later")
        later.touch(65_536, 1, False, "payload")
        self.assertEqual(later.record(PRICE)["modeled_heap_page_charge"], 80_000)

    def test_replay_uses_fresh_sets_for_real_begin_end_boundaries(self):
        trace = [
            {"kind": "begin", "canister": 0, "execution": "setup", "measure": False},
            {"kind": "alloc", "id": "x", "size": 128,
             "arena": "retained", "pool": "shared"},
            {"kind": "end"},
        ]
        names = ("update", "timer", "self-call", "reply", "reject", "cleanup")
        for name in names:
            trace.append({"kind": "begin", "canister": 0, "execution": name})
            for marker in ("body", "ordinary-call", "future-poll", "DTS-resume"):
                trace.extend(({"kind": "read", "id": "x", "size": 1},
                              {"kind": "work", "name": marker}))
            trace.append({"kind": "end"})
        result = model.replay(trace, "dense", capture_executions=True)
        self.assertEqual([row["modeled_heap_page_charge"] for row in result["executions"]],
                         [80_000] * len(names))
        self.assertEqual(result["summary"]["modeled_heap_page_charge"], 80_000 * len(names))

    def test_saved_ic_calibration_and_exact_copy_exception(self):
        rows = matches = known_exceptions = 0
        for relative in CALIBRATION:
            saved = json.loads((ROOT / "research/page-profiling" / relative).read_text())
            for row in saved["results"]:
                if row["case"].startswith("stable_"):
                    continue
                with self.subTest(file=relative, case=row["case"], entry=row["entry"]):
                    operations, counts = [], []
                    for opcode, address, length, other in row["work"]:
                        opcode, address, length, other = map(int, (opcode, address, length, other))
                        current = []
                        if opcode in (0, 6):
                            current.append((address, 8 if opcode == 6 else length, False, "payload"))
                        elif opcode in (1, 3, 7):
                            current.append((address, 8 if opcode == 7 else length, True, "payload"))
                        elif opcode == 2:
                            current.extend(((address, length, False, "copy"),
                                            (other, length, True, "copy")))
                        else:
                            self.fail(f"unsupported calibration opcode: {opcode}")
                        operations.extend(current)
                        counts.append(len(current))
                    increments = iter(self.check_operations(operations))
                    per_work = [sum(next(increments) for _ in range(n)) for n in counts]
                    modeled = [per_work[i] - per_work[i + 1]
                               for i in range(0, len(per_work), 2)]
                    observed = [int(row["bodyInstructions"][i]) - int(row["bodyInstructions"][i + 1])
                                for i in range(0, len(per_work), 2)]
                    rows += 1
                    if row["case"] == "heap_copy_identical":
                        self.assertEqual(modeled, [160_000, 0, 160_000])
                        self.assertEqual(observed, [80_000, 0, 80_000])
                        known_exceptions += 1
                    else:
                        self.assertEqual(modeled, observed)
                        matches += 1
        self.assertEqual((rows, matches, known_exceptions), (44, 42, 2))


if __name__ == "__main__":
    unittest.main()
