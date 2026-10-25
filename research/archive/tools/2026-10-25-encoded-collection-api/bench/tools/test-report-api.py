#!/usr/bin/env python3
"""Small report fixtures: fail closed and keep memory accounting honest."""
from copy import deepcopy
import csv
import hashlib
import importlib.util
import json
import re
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from json_io import encode_gzip, load_json

SCRIPT = Path(__file__).with_name("report-api.py")
TEMP = SCRIPT.parents[1] / "tmp"
TEMP.mkdir(exist_ok=True)
spec = importlib.util.spec_from_file_location("report_api", SCRIPT)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
REAL_CHECK_COVERAGE = report.check_coverage


def memory(allocated=100, capacity=65536, extra=True):
    counters = [["allocated_block_bytes", allocated]]
    if extra:
        counters.append(["live_resources", 2])
    return {"wasm_capacity_bytes": capacity, "stable_capacity_bytes": 0,
        "total_capacity_bytes": capacity,
        "state": {"entries": 100, "counters": counters}}


def fixture():
    before, middle, after = memory(100), memory(180, 131072), memory(90, 131072)
    case = {"kind": "map", "placement": "retained", "size": 100,
        "operation": "entry-update", "methods": ["Map::entry", "Entry::and_modify"],
        "operations": 2, "unit": "entry"}
    steps = [
        {"instructions": 120, "loop_instructions": 100, "output": {"value": 1}, "verified": True,
         "memory_before": before, "memory_after": middle},
        {"instructions": 80, "loop_instructions": 60, "output": {"value": 2}, "verified": True,
         "memory_before": middle, "memory_after": after},
    ]
    sample = dict(case, trial=1, instructions=200, loop_instructions=160,
        messages=2, verified=True, memory_before=before, memory_after=after, steps=steps,
        whole={"before":[10,1,10,5,1,5],"after":[610,3,300,105,2,100],"instructions":600,"calls":2,"noop_instructions":100},
        observed_cycle_debit="10000", diagnostic_replay=True, original_observed_identity=True)
    return {"schema_version": 1, "status": "complete", "started_unix_ms": 1000, "finished_unix_ms": 2000,
        "sizes": [100], "kinds": ["map"], "placements": ["retained"], "trials": 1,
        "expected_cases": [case], "samples": [sample],
        "coverage": {"methods": {method: ["map/entry-update"] for method in case["methods"]},
            "classifications": {"Map::new": "lifecycle; population setup"}},
        "provenance": {"source_manifest": {"src.rs": "a" * 64}, "runner_sha256": "b" * 64,
            "pocketic_sha256": "c" * 64, "pocketic_version": "pocket-ic-server fixture", "toolchain": "fixture compiler"},
        "artifacts": {"map-retained": {"path": "fixture.wasm", "sha256": hashlib.sha256(b"fixture wasm").hexdigest(), "bytes": 12, "target": "wasm64", "original_path":"fixture.wasm", "original_sha256":hashlib.sha256(b"fixture wasm").hexdigest(),
            "observer":{"memory64":True,"input_sha256":hashlib.sha256(b"fixture wasm").hexdigest(),"output_sha256":hashlib.sha256(b"fixture wasm").hexdigest(),"original_function_bodies_unchanged":True,"import_data_memory_table_custom_sections_unchanged":True,"redirected_exports":["canister_update api_measure","canister_update fill","canister_update benchmark_warmup"]}}}}


def coverage_fixture(data, input_sha256):
    """Publisher unit fixtures deliberately omit the full external API catalog."""
    inventory = {"methods": [], "outside_scoped_timing": [{"methods": ["fixture lifecycle"],
        "category": "fixture_exclusion", "reason": "Explicit mocked external coverage boundary."}]}
    inventory_bytes = json.dumps(inventory).encode()
    checker_bytes = b"fixture external coverage checker"
    return {"inventory": inventory, "inventory_bytes": inventory_bytes, "checker_bytes": checker_bytes, "json_io_bytes": report.JSON_IO.read_bytes(),
        "summary": {"status": "pass", "scope": "explicit subset/custom configuration", "input_sha256": input_sha256,
            "inventory_sha256": hashlib.sha256(inventory_bytes).hexdigest(), "checker_sha256": hashlib.sha256(checker_bytes).hexdigest()}}


class ApiReportTest(unittest.TestCase):
    def setUp(self):
        self.coverage_patch = patch.object(report, "check_coverage", side_effect=coverage_fixture)
        self.coverage = self.coverage_patch.start()
        self.addCleanup(self.coverage_patch.stop)

    def test_complete_matrix_has_exact_normalization(self):
        data = fixture()
        grouped = report.validate(data)
        instructions, _, _ = report.summaries(grouped)
        self.assertEqual(instructions[0]["body_instructions"], 200)
        self.assertEqual(instructions[0]["loop_instructions"], 160)
        self.assertEqual(instructions[0]["body_instructions_per_unit"], 100)
        self.assertEqual(instructions[0]["loop_instructions_per_unit"], 80)
        self.assertEqual(instructions[0]["messages"], 2)
        self.assertEqual(instructions[0]["whole_instructions"], 600)
        self.assertEqual(instructions[0]["whole_instructions_per_message"], 300)
        self.assertEqual(instructions[0]["whole_instructions_per_unit"], 300)

    def test_incomplete_zero_unverified_and_missing_are_rejected(self):
        def delete_case(data):
            data["samples"].clear()
        mutations = {
            "running": lambda d: d.update(status="running"),
            "zero body": lambda d: d["samples"][0].update(instructions=0),
            "zero inner": lambda d: d["samples"][0].update(loop_instructions=0),
            "negative count": lambda d: d["expected_cases"][0].update(operations=-1),
            "sample unverified": lambda d: d["samples"][0].update(verified=False),
            "step unverified": lambda d: d["samples"][0]["steps"][0].update(verified=False),
            "missing output": lambda d: d["samples"][0]["steps"][0].pop("output"),
            "missing case": delete_case,
            "missing trial": lambda d: d.update(trials=2),
            "extra trial": lambda d: d["samples"][0].update(trial=2),
            "missing size": lambda d: d["sizes"].append(10000),
            "missing placement": lambda d: d["placements"].append("stable"),
            "unexpected operation": lambda d: d["samples"][0].update(operation="unknown"),
            "bad unit": lambda d: d["samples"][0].update(unit="message"),
            "inner exceeds body": lambda d: d["samples"][0].update(loop_instructions=201),
            "bad messages": lambda d: d["samples"][0].update(messages=1),
            "wrong sum": lambda d: d["samples"][0].update(instructions=201),
            "missing IC metric": lambda d: d["samples"][0]["memory_before"].pop("stable_capacity_bytes"),
            "invalid total capacity": lambda d: d["samples"][0]["memory_before"].update(total_capacity_bytes=9),
            "duplicate counter": lambda d: d["samples"][0]["memory_before"]["state"]["counters"].append(["live_resources", 4]),
            "unmeasured coverage": lambda d: d["coverage"]["methods"]["Map::entry"].append("map/unmeasured"),
            "missing method coverage": lambda d: d["coverage"]["methods"].pop("Map::entry"),
            "invalid hash": lambda d: d["provenance"].update(runner_sha256="unknown"),
            "missing artifact": lambda d: d["artifacts"].clear(),
            "missing whole": lambda d: d["samples"][0].pop("whole"),
            "whole count": lambda d: d["samples"][0]["whole"].update(calls=3),
            "whole sum": lambda d: d["samples"][0]["whole"].update(instructions=599),
            "wrong observed methods": lambda d: d["artifacts"]["map-retained"]["observer"].update(redirected_exports=[]),
            "wrong target": lambda d: d["artifacts"]["map-retained"].update(target="wasm32"),
            "unmatched artifact": lambda d: d["artifacts"].update(unexpected=d["artifacts"]["map-retained"]),
        }
        for label, mutate in mutations.items():
            with self.subTest(label=label):
                data = fixture()
                mutate(data)
                with self.assertRaises((ValueError, KeyError)):
                    report.validate(data)

    def test_duplicate_trial_rejected(self):
        data = fixture()
        data["samples"].append(deepcopy(data["samples"][0]))
        with self.assertRaisesRegex(ValueError, "duplicate trial"):
            report.validate(data)

    def test_unknown_kind_and_placement_rejected_even_when_consistent(self):
        for field, value in (("kind", "unknown-collection"), ("placement", "unknown-storage")):
            with self.subTest(field=field):
                data = fixture()
                data[field + "s"] = [value]
                data["expected_cases"][0][field] = value
                data["samples"][0][field] = value
                artifact = data["artifacts"].pop("map-retained")
                data["artifacts"][f'{data["kinds"][0]}-{data["placements"][0]}'] = artifact
                with self.assertRaisesRegex(ValueError, "unknown"):
                    report.validate(data)

    def test_new_kinds_are_supported_without_claiming_cross_structure_equivalence(self):
        for kind in ("radix-map", "hash-map", "hash-set", "bloom-filter"):
            with self.subTest(kind=kind):
                data = fixture()
                data["kinds"] = [kind]
                data["expected_cases"][0]["kind"] = kind
                data["samples"][0]["kind"] = kind
                data["artifacts"][f"{kind}-retained"] = data["artifacts"].pop("map-retained")
                data["artifacts"][f"{kind}-retained"]["observer"]["redirected_exports"][1] = "canister_update measure"
                data["coverage"]["methods"] = {method: [f"{kind}/entry-update"] for method in data["coverage"]["methods"]}
                self.assertEqual(len(report.validate(data)), 1)

    def test_unknown_cardinality_is_omitted_not_zero_filled(self):
        snapshot = memory()
        snapshot["state"]["entries"] = None
        self.assertNotIn(("state", "entries"), report.flatten_memory(snapshot, "unknown"))
        snapshot["state"].pop("entries")
        with self.assertRaisesRegex(ValueError, "missing state.entries"):
            report.flatten_memory(snapshot, "missing")

    def test_bloom_observations_count_each_trial_and_reject_missing_outputs(self):
        sample = {"kind": "bloom-filter", "operation": "contains_miss_batch4096", "placement": "stable",
            "size": 100000, "trial": 1, "operations": 4096,
            "steps": [{"request": {"operation": "contains", "keys": list(range(4096))},
                "output": {"values": [1] * 7 + [0] * 4089, "visited": 0}}]}
        data = {"samples": [sample, dict(sample, trial=2)]}
        rows = report.bloom_false_positive_rows(data)
        self.assertEqual([row["trial"] for row in rows], [1, 2])
        self.assertTrue(all(row["false_positives"] == 7 and row["probes"] == 4096 and row["rate"] == 7 / 4096 for row in rows))
        no_request = deepcopy(sample)
        no_request["steps"][0].pop("request")
        self.assertEqual(report.bloom_false_positive_rows({"samples": [no_request]}), rows[:1])
        mismatched_request = deepcopy(sample)
        mismatched_request["steps"][0]["request"]["keys"].pop()
        with self.assertRaisesRegex(ValueError, "request/observation count mismatch"):
            report.bloom_false_positive_rows({"samples": [mismatched_request]})
        for values in ([0] * 4095, [None] * 4096, [True] * 4096, [2] * 4096):
            with self.subTest(values=values[:1]):
                broken = deepcopy(sample)
                broken["steps"][0]["output"]["values"] = values
                with self.assertRaises(ValueError):
                    report.bloom_false_positive_rows({"samples": [broken]})

    def test_consecutive_steps_must_have_contiguous_memory(self):
        data = fixture()
        data["samples"][0]["steps"][1]["memory_before"] = memory(179, 131072)
        with self.assertRaisesRegex(ValueError, "memory discontinuity"):
            report.validate(data)

    def test_only_default_dimensions_get_full_default_label(self):
        data = fixture()
        self.assertFalse(report.full_default_matrix(data))
        data.update(kinds=list(report.KINDS), placements=["retained", "stable"], sizes=[100000, 100, 10000], trials=3)
        self.assertTrue(report.full_default_matrix(data))
        for field, value in (("kinds", ["map"]), ("placements", ["retained"]), ("sizes", [100]), ("trials", 1)):
            with self.subTest(field=field):
                focused = dict(data, **{field: value})
                self.assertFalse(report.full_default_matrix(focused))

    def test_memory_net_and_committed_max_are_distinct(self):
        rows = report.memory_rows(fixture()["samples"][0])
        allocated = next(row for row in rows if row["metric"] == "allocated_block_bytes")
        self.assertEqual((allocated["before"], allocated["after"], allocated["net"]), (100, 90, -10))
        self.assertEqual(allocated["max_observed_committed_snapshot"], 180)
        wasm = next(row for row in rows if row["metric"] == "wasm_capacity_bytes")
        self.assertEqual(wasm["net"], 65536)
        self.assertEqual(wasm["max_observed_committed_snapshot"], 131072)

    def test_absent_counter_is_unavailable_never_zero(self):
        sample = fixture()["samples"][0]
        sample["memory_after"]["state"]["counters"] = [["allocated_block_bytes", 90]]
        rows = report.memory_rows(sample)
        live = next(row for row in rows if row["metric"] == "live_resources")
        self.assertEqual(live["before"], 2)
        self.assertIsNone(live["after"])
        self.assertIsNone(live["net"])
        self.assertEqual(live["max_observed_committed_snapshot"], 2)

    def test_memory_summary_uses_median_of_net_not_net_of_medians(self):
        data = fixture()
        data["trials"] = 3
        first = data["samples"][0]
        data["samples"] = []
        # Medians: before=100, after=200, net=10. Difference of medians=100.
        for trial, (start, finish) in enumerate(((0, 200), (100, 110), (1000, 1001)), 1):
            sample = deepcopy(first)
            sample["trial"] = trial
            sample["memory_before"] = memory(start)
            sample["memory_after"] = memory(finish)
            sample["steps"][0]["memory_before"] = sample["memory_before"]
            sample["steps"][-1]["memory_after"] = sample["memory_after"]
            data["samples"].append(sample)
        _, _, summaries = report.summaries(report.validate(data))
        allocated = next(row for row in summaries if row["metric"] == "allocated_block_bytes")
        self.assertEqual(allocated["before"], 100)
        self.assertEqual(allocated["after"], 200)
        self.assertEqual(allocated["net"], 10)

    def test_publish_verifies_artifact_and_writes_exhaustive_csv(self):
        with tempfile.TemporaryDirectory(dir=TEMP) as directory:
            root = Path(directory)
            data = fixture()
            (root / "fixture.wasm").write_bytes(b"fixture wasm")
            source = root / "input.json"
            source.write_text(json.dumps(data))
            outputs = report.publish(source, root / "results", root / "bench.md")
            self.assertEqual(len(outputs), 4)
            self.assertIn("not an intra-call memory peak", (root / "bench.md").read_text())
            self.assertIn("Focused configuration", (root / "bench.md").read_text())
            self.assertFalse(json.loads((root / "results/provenance.json").read_text())["full_default_matrix"])
            self.assertIn("fixture lifecycle", (root / "bench.md").read_text())
            archived_coverage = json.loads((root / "results/coverage.json").read_text())
            self.assertEqual(archived_coverage["input_sha256"], hashlib.sha256(source.read_bytes()).hexdigest())
            self.assertEqual(archived_coverage["inventory_sha256"], hashlib.sha256((root / "results/api-coverage.json").read_bytes()).hexdigest())
            self.assertEqual(archived_coverage["checker_sha256"], hashlib.sha256((root / "results/check-api-coverage.py").read_bytes()).hexdigest())
            self.coverage.assert_called_once()
            self.assertEqual((root / "results/api.json").read_bytes(), source.read_bytes())
            with (root / "results/memory.csv").open() as stream:
                rows = list(csv.DictReader(stream))
            self.assertEqual(len(rows), 6)
            self.assertEqual(next(row for row in rows if row["metric"] == "allocated_block_bytes")["net"], "-10")
            with (root / "results/samples.csv").open() as stream:
                row = next(csv.DictReader(stream))
            self.assertEqual(row["whole_instructions"], "600")
            self.assertEqual(row["whole_instructions_per_message"], "300.0")
            self.assertEqual(row["whole_instructions_per_unit"], "300.0")
            self.assertEqual(row["noop_instructions"], "100")
            self.assertEqual(row["observed_cycle_debit"], "10000")
            self.assertEqual(row["body_instructions"], "200")
            self.assertIn("Actual artifact targets: wasm64", (root / "bench.md").read_text())
            with (root / "results/steps.csv").open() as stream:
                self.assertEqual(len(list(csv.DictReader(stream))), 2)
            with self.assertRaisesRegex(ValueError, "overwrite"):
                report.publish(source, root / "results", root / "bench.md")
            (root / "fixture.wasm").write_bytes(b"changed wasm")
            with self.assertRaisesRegex(ValueError, "hash changed"):
                report.publish(source, root / "other", root / "other.md")

    def test_workload_trace_notes_are_visible_in_the_report(self):
        data = fixture()
        data["fixture"] = "Module-owned fixture composition."
        data["workload"] = {"new_collection_trace": "Different numeric-key population.",
            "radix_auxiliary_trace": "Separate 32-key auxiliary corpus.",
            "hash_split_probe": "Only the 100000 population splits."}
        instructions, _, memory_summary = report.summaries(report.validate(data))
        text = report.render(data, instructions, memory_summary, Path("results"), Path("bench.md"),
            "a" * 64, "b" * 64, coverage_fixture(data, "a" * 64), "api.json.gz")
        for value in [data["fixture"], *data["workload"].values()]:
            self.assertIn(value, text)

    def test_gzip_raw_is_archived_exactly_and_linked_without_plain_duplicate(self):
        with tempfile.TemporaryDirectory(dir=TEMP) as directory:
            root = Path(directory)
            (root / "fixture.wasm").write_bytes(b"fixture wasm")
            source = root / "input.json.gz"
            source.write_bytes(encode_gzip(json.dumps(fixture()).encode()))
            source_hash = hashlib.sha256(source.read_bytes()).hexdigest()
            report.publish(source, root / "results", root / "bench.md")
            archive = root / "results/api.json.gz"
            self.assertEqual(archive.read_bytes(), source.read_bytes())
            self.assertEqual(load_json(archive), fixture())
            self.assertFalse((root / "results/api.json").exists())
            proof = json.loads((root / "results/provenance.json").read_text())
            self.assertEqual((proof["input_file"], proof["input_encoding"], proof["input_sha256"]), ("api.json.gz", "gzip", source_hash))
            helper = root / "results/json_io.py"
            self.assertEqual(helper.read_bytes(), report.JSON_IO.read_bytes())
            self.assertEqual(proof["json_io_sha256"], hashlib.sha256(helper.read_bytes()).hexdigest())
            self.assertIn("[api.json.gz](results/api.json.gz)", (root / "bench.md").read_text())
            self.assertIn("stored gzip bytes", (root / "bench.md").read_text())
            self.coverage.assert_called_once_with(fixture(), source_hash)

    def test_default_archive_layout_keeps_raw_bytes_and_resolves_report_links(self):
        with tempfile.TemporaryDirectory(dir=TEMP) as directory:
            root = Path(directory)
            inputs = root / "saved-run"
            inputs.mkdir()
            artifact = inputs / "fixture.wasm"
            artifact.write_bytes(b"fixture wasm")
            source = inputs / "input.json.gz"
            raw = encode_gzip(json.dumps(fixture()).encode())
            source.write_bytes(raw)
            with patch.object(report, "REPO", root):
                outputs = report.publish(source)
            document = root / "research/archive/benchmarks/reports/bench-1970-01-01-000002.md"
            saved = root / "research/archive/benchmarks/results/1970-01-01-000002"
            self.assertEqual(outputs[0], document)
            self.assertEqual((saved / "api.json.gz").read_bytes(), raw)
            self.assertEqual(source.read_bytes(), raw)
            self.assertEqual(artifact.read_bytes(), b"fixture wasm")
            for document_path in (document, saved / "REPORT.md"):
                for target in re.findall(r"\[[^\]]*\]\(([^)]+)\)", document_path.read_text()):
                    self.assertTrue((document_path.parent / target).is_file(), target)
            self.assertFalse((root / "bench-1970-01-01-000002.md").exists())
            self.coverage.assert_called_once_with(fixture(), hashlib.sha256(raw).hexdigest())

    def test_truncated_gzip_rejected_before_any_publication(self):
        with tempfile.TemporaryDirectory(dir=TEMP) as directory:
            root = Path(directory)
            source = root / "broken.json.gz"
            source.write_bytes(encode_gzip(json.dumps(fixture()).encode())[:-8])
            with self.assertRaises(EOFError):
                report.publish(source, root / "results", root / "bench.md")
            self.assertFalse((root / "results").exists())
            self.assertFalse((root / "bench.md").exists())
            self.coverage.assert_not_called()

    def test_runner_output_can_be_reported_in_its_existing_directory(self):
        with tempfile.TemporaryDirectory(dir=TEMP) as directory:
            root = Path(directory)
            (root / "artifacts").mkdir()
            (root / "artifacts/fixture.wasm").write_bytes(b"fixture wasm")
            data = fixture()
            data["artifacts"]["map-retained"]["path"] = "artifacts/fixture.wasm"
            data["artifacts"]["map-retained"]["original_path"] = "artifacts/fixture.wasm"
            source = root / "api.json"
            source.write_text(json.dumps(data))
            original = source.read_bytes()
            report.publish(source, root, root / "bench.md")
            self.assertEqual(source.read_bytes(), original)
            self.assertTrue((root / "REPORT.md").exists())
            self.assertIn("artifacts/fixture.wasm", (root / "REPORT.md").read_text())

    def test_check_only_writes_nothing(self):
        with tempfile.TemporaryDirectory(dir=TEMP) as directory:
            root = Path(directory)
            (root / "fixture.wasm").write_bytes(b"fixture wasm")
            source = root / "input.json"
            source.write_text(json.dumps(fixture()))
            self.assertEqual(report.publish(source, root / "results", root / "bench.md", check_only=True), [])
            self.coverage.assert_called_once()
            self.assertFalse((root / "results").exists())
            self.assertFalse((root / "bench.md").exists())

    def test_publisher_requires_external_coverage_success(self):
        with tempfile.TemporaryDirectory(dir=TEMP) as directory:
            root = Path(directory)
            source = root / "input.json"
            source.write_text(json.dumps(fixture()))
            self.coverage.side_effect = ValueError("missing reviewed catalog case")
            for check_only in (False, True):
                with self.subTest(check_only=check_only):
                    with self.assertRaisesRegex(ValueError, "missing reviewed catalog case"):
                        report.publish(source, root / "results", root / "bench.md", check_only=check_only)
            self.assertEqual(self.coverage.call_count, 2)
            self.assertFalse((root / "results").exists())
            self.assertFalse((root / "bench.md").exists())

    def test_real_coverage_boundary_rejects_unbound_checker_inputs(self):
        with self.assertRaisesRegex(ValueError, "coverage source differs from measured input"):
            REAL_CHECK_COVERAGE(fixture(), "a" * 64)

    def test_real_coverage_boundary_requires_the_json_loader_hash(self):
        data = fixture()
        bench = report.REPO / "bench"
        data["provenance"]["source_manifest"] = {
            name: hashlib.sha256((bench / name).read_bytes()).hexdigest()
            for name in ("tools/check-api-coverage.py", "api-coverage.json")}
        for loader_hash in (None, "0" * 64):
            with self.subTest(loader_hash=loader_hash):
                if loader_hash is not None:
                    data["provenance"]["source_manifest"]["tools/json_io.py"] = loader_hash
                with self.assertRaisesRegex(ValueError, "coverage source differs from measured input: tools/json_io.py"):
                    REAL_CHECK_COVERAGE(data, "a" * 64)


if __name__ == "__main__":
    unittest.main()
