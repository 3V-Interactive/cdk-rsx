#!/usr/bin/env python3
"""Source identity and coordinate guards; no compilation or network access."""
import base64
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("symbolize", Path(__file__).resolve().parents[2] / "cdk-rsx/ver1/tools/wasm-symbolize.py")
symbolize = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(symbolize)


class SymbolizeTests(unittest.TestCase):
    def test_symbolizer_uses_dwarf_short_names_instead_of_inexact_linkage_lookup(self):
        from subprocess import CompletedProcess
        result = {"Address": "0x20", "Symbol": [{"FunctionName": "exact_function", "Line": 0}]}
        with patch.object(symbolize.subprocess, "run", return_value=CompletedProcess([], 0, json.dumps(result) + "\n")) as run:
            output = symbolize.symbolize_points("raw.wasm", [32], "llvm-symbolizer", {}, "")
        self.assertIn("--functions=short", run.call_args.args[0])
        self.assertEqual(output[32][0]["function"], "exact_function")

    def test_body_offsets_use_each_raw_body_not_installed_code_offset(self):
        origin = {"functions": [{"function_index": 7, "installed_body_start": "200",
            "installed_body_end": "210", "raw_code_relative_start": "42", "kind": "rust"}]}
        self.assertEqual(symbolize.raw_pc(origin, 7, "3"), 45)
        self.assertIsNone(symbolize.raw_pc(origin, 7, "10", allow_end=True))
        for index, offset in ((7, "10"), (7, "-1"), (8, "0")):
            with self.subTest(index=index, offset=offset), self.assertRaises(ValueError):
                symbolize.raw_pc(origin, index, offset)

    def test_line_zero_and_unknown_compiler_sources_stay_unmapped(self):
        source = {"/rust-src/library/core/src/lib.rs": {"contents": b"exact source\n", "sha256": "pinned"}}
        frame = {"FileName": "/rustc/abc/library/core/src/lib.rs", "Line": 1,
                 "FunctionName": "core::example", "Column": 4, "Discriminator": 2}
        matched = symbolize.source_frame(frame, source, "commit-hash: abc\n")
        self.assertEqual(matched["source"], "exact source")
        self.assertEqual(matched["source_sha256"], "pinned")
        self.assertEqual(matched["discriminator"], 2)
        self.assertIsNone(symbolize.source_frame(frame, source, "commit-hash: different\n")["source_sha256"])
        self.assertIsNone(symbolize.source_frame(dict(frame, Line=0), source, "commit-hash: abc\n")["line"])

    def test_wrong_execution_module_is_rejected_before_symbolization(self):
        with tempfile.TemporaryDirectory() as temporary:
            trace = Path(temporary) / "trace.json"
            trace.write_text(json.dumps({"executions": [{"module_hash": "wrong",
                "module_hash_kind": "installed_uncompressed_sha256", "instruction_profile": {}}]}))
            # An empty dictionary is not a captured profile; use a nonempty one.
            data = json.loads(trace.read_text())
            data["executions"][0]["instruction_profile"] = {"version": 1}
            trace.write_text(json.dumps(data))
            with patch.object(symbolize, "load_bundle", return_value=({}, None, {"installed_sha256": "exact"}, {})):
                with self.assertRaisesRegex(ValueError, "trace module hash mismatch"):
                    symbolize.analyze("unused", trace, "unused")

    def test_source_archive_contents_are_hash_checked(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            raw, installed = root / "app.raw.wasm", root / "app.wasm"
            raw.write_bytes(b"raw exact module")
            installed.write_bytes(b"installed exact module")
            origin = {"format": "cdk-rsx-sdk-origin-v1", "raw_sha256": symbolize.digest(raw),
                      "installed_sha256": symbolize.digest(installed)}
            (root / "app.origin.json").write_text(json.dumps(origin))
            (root / "app.wasm-tool").write_bytes(b"exact tool")
            (root / "app.debug-sources.json.gz").write_text(json.dumps({"format": "cdk-rsx-debug-sources-v1",
                "installed_sha256": symbolize.digest(installed), "files": [{"path": "/icrustmem/src.rs",
                "bytes": 5, "sha256": hashlib.sha256(b"right").hexdigest(),
                "contents_base64": base64.b64encode(b"wrong").decode()}]}))
            outputs = [{"path": str(path), "bytes": path.stat().st_size, "sha256": symbolize.digest(path)}
                       for path in root.iterdir()]
            manifest = root / "app.manifest.json"
            manifest.write_text(json.dumps({"canonicalBuild": {"debug_artifacts": True},
                "wasmSha256": symbolize.digest(installed), "outputs": outputs}))

            def run(arguments, **_):
                Path(arguments[-1]).write_text(json.dumps(origin))

            with patch.object(symbolize.subprocess, "run", side_effect=run):
                with self.assertRaisesRegex(ValueError, "source hash mismatch"):
                    symbolize.load_bundle(manifest)


if __name__ == "__main__":
    unittest.main()
