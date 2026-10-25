"""Archive-integrity tests; fixtures are data contracts, never measured reports."""
import copy
import hashlib
import io
from pathlib import Path
import tarfile
import tempfile
import unittest

import validate_suite as validation

HERE = Path(__file__).resolve().parent
HELPER = HERE.parent / "bench/tooling-overlay/bench/tools/json_io.py"
BASELINE = validation.ROOT / "bench/results/2026-10-17-014045/merged/api.json"


class ArchiveContracts(unittest.TestCase):
    def test_gzip_preserves_cardinality_and_stored_identity(self):
        helper = validation.module(HELPER)
        original = b'{"counting_entries":17,"bloom_entries":null}\n'
        with tempfile.TemporaryDirectory(dir=HERE) as temporary:
            directory = Path(temporary)
            path = directory / "contract.json.gz"
            path.write_bytes(helper.encode_gzip(original))
            record = dict(archive_path=path.name, source_encoding="json", archive_encoding="gzip",
                          sha256=hashlib.sha256(original).hexdigest(), bytes=len(original),
                          archive_sha256=validation.sha(path), archive_bytes=path.stat().st_size)
            self.assertEqual(validation.verify_record(directory, record), path)
            decoded = helper.load_json(path)
            self.assertEqual(decoded["counting_entries"], 17)
            self.assertIsNone(decoded["bloom_entries"])
            self.assertNotEqual(record["sha256"], record["archive_sha256"])
            self.assertEqual(path.read_bytes()[4:8], b"\0\0\0\0")
            changed = dict(record, sha256="0" * 64)
            with self.assertRaisesRegex(ValueError, "restored source identity"):
                validation.verify_record(directory, changed)
            path.write_bytes(path.read_bytes()[:-4])
            with self.assertRaises((EOFError, OSError)):
                helper.load_json(path)

    def test_source_archive_requires_exact_bytes_and_members(self):
        content = b"pub struct Frozen;\n"
        manifest = {"../ver1/source.rs": hashlib.sha256(content).hexdigest()}
        with tempfile.TemporaryDirectory(dir=HERE) as temporary:
            path = Path(temporary) / "source-inputs.tar.gz"
            with tarfile.open(path, "w:gz") as archive:
                member = tarfile.TarInfo("inputs/_parent/ver1/source.rs")
                member.size = len(content)
                archive.addfile(member, io.BytesIO(content))
            self.assertEqual(validation.source_archive(path, manifest), {"../ver1/source.rs": content})
            with self.assertRaisesRegex(ValueError, "archived source changed"):
                validation.source_archive(path, {"../ver1/source.rs": "0" * 64})
            with tarfile.open(path, "w:gz") as archive:
                for _ in range(2):
                    archive.addfile(member, io.BytesIO(content))
            with self.assertRaisesRegex(ValueError, "source archive closure"):
                validation.source_archive(path, manifest)

    def test_archive_paths_cannot_escape(self):
        with self.assertRaisesRegex(ValueError, "invalid archive path"):
            validation.archive_path(HERE, "../../outside.json")

    def test_entries_contract_rejects_missing_or_invented_counts(self):
        def boundary(entries):
            return {"memory_before": {"state": {"entries": entries}},
                    "memory_after": {"state": {"entries": entries}}}

        def contract(kind, entries):
            return {"samples": [dict(boundary(entries), kind=kind, steps=[boundary(entries)])]}

        validation.check_entries(contract("hash-map", 17))
        validation.check_entries(contract("bloom-filter", None))
        for kind, entries in (("hash-map", None), ("hash-set", True), ("radix-map", -1), ("bloom-filter", 0)):
            with self.subTest(kind=kind, entries=entries), self.assertRaises(ValueError):
                validation.check_entries(contract(kind, entries))


class AcceptedBaseline(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.before = validation.sha(BASELINE)
        cls.data, cls.groups, cls.inventory, cls.evidence = validation.load_suite(BASELINE, validation.BASELINE_KINDS)

    def test_actual_pinned_baseline_is_complete_and_unchanged(self):
        self.assertEqual(len(self.groups), 2004)
        self.assertEqual(len(self.data["samples"]), 6012)
        self.assertEqual(len([path for path in self.evidence if path.suffix == ".wasm"]), 18)
        self.assertEqual(len([path for path in self.evidence if path.suffix == ".d"]), 18)
        self.assertEqual(validation.sha(BASELINE), self.before)
        self.assertTrue(all(path.is_file() for path in self.evidence))

    def test_archived_reporter_rejects_removed_trial(self):
        reporter = validation.module(BASELINE.parent / "report-api.py")
        incomplete = dict(self.data, samples=self.data["samples"][:-1])
        with self.assertRaisesRegex(ValueError, "incomplete trial matrix"):
            reporter.validate(incomplete)

    def test_archived_source_scan_rejects_catalog_declaration_drift(self):
        sources = validation.source_archive(BASELINE.parent.parent / "source-inputs.tar.gz", self.data["provenance"]["source_manifest"])
        altered = copy.deepcopy(self.inventory)
        altered["source_declarations"][0]["method"] += "_invented"
        checker = validation.module(BASELINE.parent / "check-api-coverage.py")
        with self.assertRaisesRegex(ValueError, "source declarations differ"):
            validation.inventory_classes(checker, altered, sources)


if __name__ == "__main__":
    unittest.main()
