#!/usr/bin/env python3
"""Checks that scale reports reject tampering and incomparable marginal costs."""
import copy
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("scale_report", Path(__file__).with_name("report.py"))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)


def row(tables):
    return {"id": str(tables), "tables": tables, "totalBytes": 100 + 50 * tables,
            "codeBytes": 40 + 20 * tables, "ordinaryIndexes": 4 * tables,
            "foreignKeys": tables, "status": "canonical-prepared", "engine": "nyxus",
            "rowShapes": "varied", "version": "v1", "ordinaryIndexesPerTable": 4,
            "relationships": "on", "builderSha256": "same-builder", "buildConfiguration": {},
            "source": {"sdkHead": "same-sdk", "newstackHead": "same-app"},
            "publicApi": {"methods": 6, "declaredRustDtos": 7, "publishedWireDefinitions": 7, "protocolSha256": "same-protocol",
                          "provenance": "canonical publication"}}


class EvidenceBoundaries(unittest.TestCase):
    def test_hash_mismatch_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "input"
            path.write_bytes(b"exact input")
            evidence = report.record(path)
            path.write_bytes(b"changed input")
            with self.assertRaisesRegex(ValueError, "hash mismatch"):
                report.record(path, evidence["sha256"])

    def test_wabt_ranges_and_counts(self):
        parsed = report.sections('''  Function start=0x0b end=0x0e (size=0x03) count: 2
 Code start=0x10 end=0x20 (size=0x10) count: 2
 Custom start=0x22 end=0x2a (size=0x08) "name"''')
        self.assertEqual(parsed[0]["count"], 2)
        self.assertEqual(parsed[-1]["name"], "name")
        with self.assertRaisesRegex(ValueError, "invalid WABT range"):
            report.sections('Code start=0x10 end=0x21 (size=0x10) count: 2')

    def test_matched_marginal_includes_added_work(self):
        result = report.marginals([row(1), row(10)])
        self.assertEqual(len(result), 1)
        self.assertEqual(result[0]["totalBytesPerAddedTable"], 50)
        self.assertEqual(result[0]["addedOrdinaryIndexes"], 36)
        self.assertEqual(result[0]["addedForeignKeys"], 9)

    def test_changed_public_contract_never_becomes_table_cost(self):
        before, after = row(1), row(10)
        after["publicApi"].update(methods=7, declaredRustDtos=8, publishedWireDefinitions=8, protocolSha256="new-protocol")
        self.assertEqual(report.marginals([before, after]), [])
        # Equal method/type counts also cannot hide changed field contracts.
        after["publicApi"].update(methods=6, declaredRustDtos=7, publishedWireDefinitions=7)
        self.assertEqual(report.marginals([before, after]), [])

    def test_status_or_sdk_change_never_becomes_table_cost(self):
        for field, value in (("status", "linked-unprepared"), ("engine", "hylix")):
            before, after = row(1), row(10)
            after[field] = value
            self.assertEqual(report.marginals([before, after]), [])
        before, after = row(1), row(10)
        after["source"]["sdkHead"] = "another-sdk"
        self.assertEqual(report.marginals([before, after]), [])

    def test_unknown_wire_contract_is_not_inferred(self):
        before, after = row(1), row(10)
        before["publicApi"]["protocolSha256"] = None
        self.assertEqual(report.marginals([before, after]), [])

    def test_declared_dtos_and_actual_definitions_are_reported_independently(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "wire.json"
            path.write_text(json.dumps({"format": "cdk-rsx-wire-v1", "methods": [],
                                        "types": {f"Type{i}": {"k": "unit"} for i in range(20)}}))
            actual = report.interface(path, "explicit test descriptor", 208, "fixture declaration")
            self.assertEqual(actual["declaredRustDtos"], 208)
            self.assertEqual(actual["publishedWireDefinitions"], 20)
            unknown = report.interface(path, "historical receipt without declared count")
            self.assertIsNone(unknown["declaredRustDtos"])
            self.assertEqual(unknown["publishedWireDefinitions"], 20)

    def test_counts_alone_do_not_establish_wire_equivalence(self):
        before, after = row(1), row(10)
        after["publicApi"].update(publishedWireDefinitions=3, protocolSha256="different-descriptor")
        self.assertEqual(report.marginals([before, after]), [])

    def test_duplicate_population_rejected(self):
        before = row(1)
        after = copy.deepcopy(before)
        after["id"] = "repeat"
        with self.assertRaisesRegex(ValueError, "duplicate comparable"):
            report.marginals([before, after])


if __name__ == "__main__":
    unittest.main()
