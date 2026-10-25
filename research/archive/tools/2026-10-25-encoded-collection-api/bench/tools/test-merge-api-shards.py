#!/usr/bin/env python3
"""Focused host merger tests; no canister builds or measurements."""
from copy import deepcopy
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import shutil
import unittest
from unittest.mock import patch

from json_io import encode_gzip, load_json

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("merge_api", HERE / "merge-api-shards.py")
merge = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(merge)
TEMP = HERE.parent / "tmp"
TEMP.mkdir(exist_ok=True)


def contract():
    return {"full_suite": {"kinds": ["map"], "placements": ["retained", "stable"], "sizes": [100, 10000], "trials": 2},
        "case_catalog": {"map": [{"operation": "populate", "methods": []}, {"operation": "get", "methods": ["Map::get"]}]}}


def sample(placement, size, trial, operation):
    return {"kind": "map", "placement": placement, "size": size, "trial": trial, "operation": operation,
        "methods": [] if operation == "populate" else ["Map::get"], "operations": 1, "unit": "call",
        "verified": True, "instructions": 100 + size + trial, "loop_instructions": 90 + size + trial,
        "messages": 1, "output": {"value": size}}


def samples(placement, size, trials=2):
    return [sample(placement, size, trial, operation) for trial in range(1, trials + 1) for operation in ("populate", "get")]


class MergeTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(dir=TEMP)
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        manifest = {str(path.relative_to(merge.BENCH)): merge.sha_file(path) for path in (merge.REPORTER, merge.INVENTORY, merge.BENCH / "tools/check-api-coverage.py", merge.JSON_IO)}
        self.provenance = {"source_manifest": manifest, "runner_sha256": "a" * 64, "pocketic_sha256": "b" * 64, "toolchain": "frozen compiler", "pocketic_version": "frozen server"}
        self.contract_patch = patch.object(merge, "load_contract", return_value=contract())
        self.contract_patch.start()
        self.addCleanup(self.contract_patch.stop)
        self.gate_patch = patch.object(merge, "run_publication_gate", return_value="unit fixture publication gate passed")
        self.gate = self.gate_patch.start()
        self.addCleanup(self.gate_patch.stop)
        complete = samples("retained", 100) + samples("stable", 100)
        self.baseline_rows = complete + samples("stable", 10000)[:1]
        self.baseline = self.write_run("baseline", complete, status="running", placements=["retained", "stable"], sizes=[100, 10000])
        self.journal = self.baseline.with_suffix(".jsonl")
        self.journal.write_text("".join(merge.encoded(row) + "\n" for row in self.baseline_rows))
        self.shards = [self.write_run("retained", samples("retained", 10000), placements=["retained"], sizes=[10000]),
                       self.write_run("stable", samples("stable", 10000), placements=["stable"], sizes=[10000])]
        control_rows = samples("retained", 100, 1) + samples("stable", 100, 1)
        self.control = self.write_run("control", control_rows, placements=["retained", "stable"], sizes=[100], trials=1)
        self.attestation = self.root / "control-attestation.json"
        self.write_attestation()

    def write_attestation(self):
        self.attestation.write_text(json.dumps({"status": "pass", "baseline_sha256": merge.sha_file(self.baseline),
            "baseline_journal_sha256": merge.sha_file(self.journal), "control_path": str(self.control),
            "control_sha256": merge.sha_file(self.control), "compared_samples": 4}))

    def write_run(self, name, rows, status="complete", placements=None, sizes=None, trials=2):
        directory = self.root / name
        directory.mkdir()
        (directory / "artifacts").mkdir()
        artifacts = {}
        for placement in placements:
            content = f"wasm {placement}".encode()
            path = directory / "artifacts" / f"map-{placement}.wasm"
            path.write_bytes(content)
            artifacts[f"map-{placement}"] = {"path": str(path.relative_to(directory)), "sha256": hashlib.sha256(content).hexdigest(), "bytes": len(content), "target": "wasm64", "original_path": str(path.relative_to(directory)), "original_sha256":hashlib.sha256(content).hexdigest(), "observer":{"memory64":True}}
        cases = {}
        for row in rows:
            case = {field: row[field] for field in (*merge.CASE_FIELDS, "methods", "operations", "unit")}
            cases[tuple(case[field] for field in merge.CASE_FIELDS)] = case
        data = {"schema_version": 1, "status": status, "started_unix_ms": 1000, "sizes": sizes, "placements": placements,
            "kinds": ["map"], "trials": trials, "metric": "body/inner", "memory_metric": "committed", "fixture": "frozen fixture",
            "workload": {"batch": 512}, "provenance": deepcopy(self.provenance), "expected_cases": list(cases.values()),
            "coverage": {"methods": {}, "classifications": {}}, "artifacts": artifacts, "samples": rows}
        if status == "complete":
            data["finished_unix_ms"] = 2000
        path = directory / "api.json"
        path.write_text(json.dumps(data))
        return path

    def execute(self, **kwargs):
        return merge.merge(self.baseline, self.journal, self.shards, self.root / "merged", control_attestation=self.attestation, **kwargs)

    def mutate(self, path, callback):
        data = json.loads(path.read_text())
        callback(data)
        path.write_text(json.dumps(data))

    def test_merge_preserves_partial_seed_and_selects_exact_disjoint_matrix(self):
        baseline_bytes, journal_bytes = self.baseline.read_bytes(), self.journal.read_bytes()
        result = self.execute()
        self.assertEqual((result["samples"], result["cohorts"]), (16, 4))
        self.assertEqual(result["discarded"][0]["observed_samples"], 1)
        self.assertEqual(result["discarded"][0]["cohort"], ["map", "stable", 10000])
        self.assertEqual(self.baseline.read_bytes(), baseline_bytes)
        self.assertEqual(self.journal.read_bytes(), journal_bytes)
        aggregate = load_json(result["path"])
        self.assertEqual(aggregate["status"], "complete")
        self.assertEqual(len({merge.identity(row) for row in aggregate["samples"]}), 16)
        self.assertEqual(gzip.decompress((self.root / "merged/inputs/baseline/api.json.gz").read_bytes()), baseline_bytes)
        self.assertEqual((self.root / "merged/inputs/baseline/api.jsonl").read_bytes(), journal_bytes)
        provenance = aggregate["provenance"]["orchestration"]
        self.assertEqual(provenance["source_inputs"][0]["original_status"], "running")
        self.assertEqual(provenance["parallel_control"]["compared_samples"], 4)
        self.assertTrue((self.root / "merged/control/attestation.json").exists())
        self.assertEqual((self.root / "merged/control/artifacts/map-retained.wasm").read_bytes(), b"wasm retained")
        self.assertFalse((self.root / "merged/spool").exists())
        self.gate.assert_called_once()

    def test_complete_parallel_shards_need_no_fake_baseline(self):
        seed = self.write_run("complete-seed", samples("retained", 100) + samples("stable", 100), placements=["retained", "stable"], sizes=[100])
        result = merge.merge(None, None, [seed, *self.shards], self.root / "merged")
        self.assertEqual((result["samples"], result["cohorts"], result["discarded"]), (16, 4, []))
        self.assertIsNone(load_json(result["path"])["provenance"]["orchestration"]["parallel_control"])

    def test_merge_gzip_is_deterministic_and_hashes_stored_bytes(self):
        seed = self.write_run("complete-seed", samples("retained", 100) + samples("stable", 100), placements=["retained", "stable"], sizes=[100])
        with patch.object(merge.time, "time", return_value=1234):
            first = merge.merge(None, None, [seed, *self.shards], self.root / "first")
            second = merge.merge(None, None, [seed, *self.shards], self.root / "second")
        raw = Path(first["path"])
        self.assertEqual(raw.name, "api.json.gz")
        self.assertEqual(raw.read_bytes(), Path(second["path"]).read_bytes())
        self.assertFalse(raw.with_suffix("").exists())
        proof = json.loads((raw.parent / "merge-provenance.json").read_text())
        self.assertEqual(proof["aggregate_sha256"], merge.sha_file(raw))

    def test_compressed_shards_control_and_baseline_keep_exact_archive_bytes(self):
        def compress(path):
            target = path.with_suffix(".json.gz")
            target.write_bytes(encode_gzip(path.read_bytes()))
            return target
        self.baseline = compress(self.baseline)
        self.control = compress(self.control)
        self.shards = [compress(path) for path in self.shards]
        self.write_attestation()
        result = self.execute()
        merged = Path(result["path"]).parent
        data = load_json(result["path"])
        self.assertEqual(data["status"], "complete")
        for record in data["provenance"]["orchestration"]["source_inputs"]:
            archived = merged / record["archive_path"]
            self.assertTrue(archived.name.endswith(".json.gz"))
            self.assertEqual(archived.read_bytes(), Path(record["source_path"]).read_bytes())
            self.assertEqual(merge.sha_file(archived), record["sha256"])
            self.assertEqual(record["archive_sha256"], record["sha256"])
            self.assertEqual(record["archive_bytes"], record["bytes"])
            self.assertEqual((record["source_encoding"], record["archive_encoding"]), ("gzip", "gzip"))
        self.assertEqual((merged / "control/api.json.gz").read_bytes(), self.control.read_bytes())
        self.assertEqual((merged / "inputs/baseline/api.jsonl").read_bytes(), self.journal.read_bytes())

    def test_truncated_compressed_shard_never_publishes(self):
        source = self.shards[0].with_suffix(".json.gz")
        source.write_bytes(encode_gzip(self.shards[0].read_bytes())[:-8])
        self.shards[0] = source
        with self.assertRaises(EOFError):
            self.execute()
        self.assertFalse((self.root / "merged").exists())
        self.gate.assert_not_called()

    def test_plain_archive_preserves_whitespace_and_distinguishes_hashes(self):
        source = self.root / "spaced.json"
        original = b' {\r\n  "samples" : [] \r\n}\r\n  '
        source.write_bytes(original)
        first, second = self.root / "first.json.gz", self.root / "second.json.gz"
        record = merge.archive_json(source, first)
        merge.archive_json(source, second)
        self.assertEqual(first.read_bytes(), second.read_bytes())
        self.assertEqual(gzip.decompress(first.read_bytes()), original)
        self.assertEqual((record["sha256"], record["bytes"]), (hashlib.sha256(original).hexdigest(), len(original)))
        self.assertEqual((record["archive_sha256"], record["archive_bytes"]), (merge.sha_file(first), first.stat().st_size))
        self.assertNotEqual(record["archive_sha256"], record["sha256"])
        self.assertEqual((record["source_encoding"], record["archive_encoding"]), ("json", "gzip"))

    def test_archived_shards_replay_with_restored_artifact_paths(self):
        seed = self.write_run("complete-seed", samples("retained", 100) + samples("stable", 100), placements=["retained", "stable"], sizes=[100])
        first = merge.merge(None, None, [seed, *self.shards], self.root / "first")
        first_path = Path(first["path"])
        original = load_json(first_path)
        replay = []
        for index, record in enumerate(original["provenance"]["orchestration"]["source_inputs"]):
            archived = first_path.parent / record["archive_path"]
            self.assertEqual(hashlib.sha256(gzip.decompress(archived.read_bytes())).hexdigest(), record["sha256"])
            self.assertEqual(merge.sha_file(archived), record["archive_sha256"])
            restored = self.root / "replay" / str(index) / "api.json.gz"
            restored.parent.mkdir(parents=True)
            shutil.copyfile(archived, restored)
            for name, artifact in load_json(restored)["artifacts"].items():
                target = restored.parent / artifact["path"]
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(first_path.parent / "artifacts" / f"{name}.wasm", target)
                original_target = restored.parent / artifact["original_path"]
                original_target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(first_path.parent / "artifacts" / f"{name}.original.wasm", original_target)
            replay.append(restored)
        second = merge.merge(None, None, replay, self.root / "second")
        rebuilt = load_json(second["path"])
        for field in ("samples", "expected_cases", "coverage", "artifacts", "kinds", "placements", "sizes", "trials"):
            self.assertEqual(original[field], rebuilt[field])
        self.assertFalse(list((first_path.parent / "inputs").rglob("api.json")))

    def test_explicit_focused_matrix_works_and_is_archived(self):
        focused = self.write_run("focused", samples("retained", 100, 1), placements=["retained"], sizes=[100], trials=1)
        plan = self.root / "plan.json"
        plan.write_text(json.dumps({"configuration": {"kinds": ["map"], "placements": ["retained"], "sizes": [100], "trials": 1}}))
        result = merge.merge(None, None, [focused], self.root / "merged", matrix=plan, allow_subset=True)
        self.assertEqual((result["samples"], result["cohorts"]), (2, 1))
        data = load_json(result["path"])
        self.assertEqual((data["placements"], data["sizes"], data["trials"]), (["retained"], [100], 1))
        matrix = data["provenance"]["orchestration"]["requested_matrix"]
        self.assertFalse(matrix["full_default_matrix"])
        self.assertTrue(matrix["allow_subset"])
        self.assertEqual(matrix["plan"]["sha256"], merge.sha_file(plan))
        self.assertEqual((self.root / "merged" / matrix["plan"]["archive_path"]).read_bytes(), plan.read_bytes())

    def test_subset_requires_explicit_plan_and_permission(self):
        plan = self.root / "plan.json"
        plan.write_text(json.dumps({"configuration": {"kinds": ["map"], "placements": ["retained"], "sizes": [100], "trials": 1}}))
        with self.assertRaisesRegex(ValueError, "requires explicit --allow-subset"):
            merge.merge(None, None, self.shards, self.root / "merged", matrix=plan)
        with self.assertRaisesRegex(ValueError, "requires an explicit --matrix"):
            merge.merge(None, None, self.shards, self.root / "merged", allow_subset=True)

    def test_focused_matrix_rejects_omitted_selected_cohort(self):
        focused = self.write_run("focused", samples("retained", 100, 1), placements=["retained"], sizes=[100], trials=1)
        plan = self.root / "plan.json"
        plan.write_text(json.dumps({"configuration": {"kinds": ["map"], "placements": ["retained"], "sizes": [100, 10000], "trials": 1}}))
        with self.assertRaisesRegex(ValueError, "aggregate missing cohorts"):
            merge.merge(None, None, [focused], self.root / "merged", matrix=plan, allow_subset=True)

    def test_focused_matrix_rejects_unknown_and_wrong_configuration(self):
        plan = self.root / "plan.json"
        configuration = {"kinds": ["map"], "placements": ["retained"], "sizes": [100], "trials": 1}
        for field, value in (("kinds", ["unknown"]), ("placements", ["unknown"]), ("sizes", [0]), ("sizes", [100, 100]), ("trials", 0), ("trials", 11)):
            with self.subTest(field=field, value=value):
                plan.write_text(json.dumps({"configuration": dict(configuration, **{field: value})}))
                with self.assertRaises(ValueError):
                    merge.merge(None, None, self.shards, self.root / "merged", matrix=plan, allow_subset=True)
        plan.write_text(json.dumps({"configuration": configuration}))
        with self.assertRaisesRegex(ValueError, "outside requested cohort matrix"):
            merge.merge(None, None, self.shards, self.root / "merged", matrix=plan, allow_subset=True)

    def test_checkpoint_must_be_exact_journal_prefix(self):
        self.mutate(self.baseline, lambda data: data["samples"][0].update(instructions=99))
        with self.assertRaisesRegex(ValueError, "prefix differs"):
            self.execute()

    def test_duplicate_or_conflicting_samples_rejected(self):
        self.mutate(self.shards[0], lambda data: data["samples"].append(deepcopy(data["samples"][0])))
        with self.assertRaisesRegex(ValueError, "duplicate sample"):
            self.execute()

    def test_overlapping_complete_cohort_rejected(self):
        duplicate = self.write_run("duplicate", samples("retained", 10000), placements=["retained"], sizes=[10000])
        self.shards.append(duplicate)
        with self.assertRaisesRegex(ValueError, "overlapping complete cohort"):
            self.execute()

    def test_missing_ordinary_shard_sample_rejected(self):
        self.mutate(self.shards[0], lambda data: data["samples"].pop())
        with self.assertRaisesRegex(ValueError, "incomplete ordinary shard"):
            self.execute()

    def test_missing_final_cohort_rejected(self):
        self.shards.pop()
        with self.assertRaisesRegex(ValueError, "aggregate missing cohorts"):
            self.execute()

    def test_workload_and_frozen_provenance_must_match(self):
        for field, value in (("metric", "changed metric"), ("fixture", "changed fixture"), ("workload", {"batch": 1}), ("provenance", {"source_manifest": {}})):
            with self.subTest(field=field):
                original = self.shards[0].read_bytes()
                self.mutate(self.shards[0], lambda data: data.update({field: value}))
                with self.assertRaisesRegex(ValueError, "provenance/workload/metrics differ"):
                    self.execute()
                self.shards[0].write_bytes(original)

    def test_changed_artifact_rejected(self):
        (self.shards[0].parent / "artifacts/map-retained.wasm").write_bytes(b"different bytes")
        with self.assertRaisesRegex(ValueError, "artifact changed"):
            self.execute()

    def test_incomplete_seed_can_only_be_final_cohort(self):
        rows = samples("retained", 100)[:1] + samples("stable", 100)
        self.journal.write_text("".join(merge.encoded(row) + "\n" for row in rows))
        self.mutate(self.baseline, lambda data: data.update(samples=[]))
        with self.assertRaisesRegex(ValueError, "only the final incomplete"):
            self.execute()

    def test_unterminated_journal_rejected(self):
        self.journal.write_bytes(self.journal.read_bytes().rstrip(b"\n"))
        with self.assertRaisesRegex(ValueError, "incomplete trailing"):
            self.execute()

    def test_control_cannot_silently_differ(self):
        self.mutate(self.control, lambda data: data["samples"][0].update(instructions=1))
        self.write_attestation()
        with self.assertRaisesRegex(ValueError, "parallel control differs"):
            self.execute()

    def test_failed_control_and_missing_control_rejected(self):
        self.mutate(self.attestation, lambda data: data.update(status="failed"))
        with self.assertRaisesRegex(ValueError, "control comparison did not pass"):
            self.execute()
        with self.assertRaisesRegex(ValueError, "requires a control"):
            merge.merge(self.baseline, self.journal, self.shards, self.root / "merged")

    def test_control_requires_actual_matching_artifact_bytes(self):
        (self.control.parent / "artifacts/map-retained.wasm").write_bytes(b"tampered control")
        with self.assertRaisesRegex(ValueError, "control artifact bytes changed"):
            self.execute()

    def test_control_requires_both_advertised_artifacts(self):
        self.mutate(self.control, lambda data: data["artifacts"].pop("map-stable"))
        self.write_attestation()
        with self.assertRaisesRegex(ValueError, "control artifact matrix differs"):
            self.execute()

    def test_publication_gate_failure_leaves_no_published_output(self):
        self.gate.side_effect = ValueError("frozen publication gate rejected aggregate")
        with self.assertRaisesRegex(ValueError, "publication gate rejected"):
            self.execute()
        self.assertFalse((self.root / "merged").exists())

    def test_streaming_json_handles_small_chunk_boundaries(self):
        path = self.root / "stream.json"
        expected = {"schema_version": 1, "text": "quote\\\" and unicode λ", "large": 12345678901,
            "samples": [{"values": [1, 2, 3], "text": "abc\\def"}, {"number": 1.234e+30}], "status": "complete"}
        path.write_text(json.dumps(expected))
        compressed = path.with_suffix(".json.gz")
        compressed.write_bytes(encode_gzip(path.read_bytes()))
        for chunk_size in (1, 2, 7, 32):
            with self.subTest(chunk_size=chunk_size):
                for source in (path, compressed):
                    decoded = {"samples": []}
                    for key, value in merge.document(source, chunk_size):
                        if key == "sample":
                            decoded["samples"].append(value)
                        else:
                            decoded[key] = value
                    self.assertEqual(decoded, expected)

    def test_streaming_reader_rejects_trailing_commas_in_both_formats(self):
        for payload in (b'{"samples":[{"x":1},]}', b'{"samples":[],}'):
            for suffix in (".json", ".json.gz"):
                with self.subTest(payload=payload, suffix=suffix):
                    source = self.root / ("malformed" + suffix)
                    source.write_bytes(encode_gzip(payload) if suffix.endswith("gz") else payload)
                    with self.assertRaisesRegex(ValueError, "trailing comma"):
                        list(merge.document(source, chunk_size=1))


if __name__ == "__main__":
    unittest.main()
