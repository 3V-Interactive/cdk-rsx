"""Contract tests for measured populations, evidence identity and exact costs."""
from decimal import Decimal
import importlib.util
import copy
import base64
import json
from pathlib import Path
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("benchmark-table.py")
SPEC = importlib.util.spec_from_file_location("benchmark_table", SCRIPT)
report = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = report
SPEC.loader.exec_module(report)


def staged(case="sha256-optimized", **params):
    row = dict(case_id=case, message_len=256, batch=100, pattern="valid", distinct=True,
               context="fresh-message", mode=0, seed="1", label="r000000")
    row.update(params)
    count = row["batch"]
    return {
        "row": row, "status": "measured", "samples": [{
            "sample": 0, "ok": True,
            "endpoint": {"instructions": "1234567", "heapPageInstructions": "400000", "moduleHash": "a" * 64},
            "reply": {"ok": True, "batch": count, "group_len": count, "iterations": 1,
                      "checksums": ["99"], "body_instructions": "800000"},
            "endpointPerOperation": {"numerator": "1234567", "denominator": str(count)},
        }],
    }


def fresh():
    def sample(pattern, index, instructions):
        return {"pattern": pattern, "sample": index, "instructions": str(instructions),
                "heapPageInstructions": "400000", "requestBytes": 16403,
                "reply": {"ok": True, "logical_operations": 100, "verified": [True] * 100,
                          "body_instructions": "700000"}}
    return {
        "population": "many-keys-distinct", "logicalOperations": 100,
        "backend": "packed-window8", "backendId": 8, "encoding": "uncompressed", "hintMode": "hinted",
        "samples": [sample("valid", 0, 9007199254740993), sample("valid", 1, 9007199254740995), sample("mixed", 0, 25)],
        "control": sample("control", 0, 10), "wrongHints": sample("wrong-hint", 0, 30),
    }


def schnorr(count=100):
    def sample(pattern, index=0, control=False):
        verdicts = [not control and (pattern == "valid" or pattern == "mixed" and i % 2 == 0) for i in range(count)]
        accepted, malformed = all(verdicts), pattern == "invalid-s" and not control
        return dict(pattern=pattern, sample=index, instructions=str(1000000 + index), heapPageInstructions="960000",
                    requestBytes=19503, requestSha256="1" * 64, tracePath="traces/schnorr/trace.json.gz",
                    reply=dict(ok=True, logical_operations=count, body_instructions="900000", backend=4, control=control,
                               verified=verdicts, item_errors=[2 if malformed else 0] * count,
                               aggregate_attempts=0 if control else 1, aggregate_accepted=None if control else {"some": accepted},
                               aggregate_error_code=2 if malformed else 0, aggregate_error_index={"some": 0} if malformed else None,
                               individual_checks=0 if control or accepted else count, fallback_used=not control and not accepted,
                               prior_call_preparation=False, supplied_public_hints=count, supplied_nonce_hints=count,
                               workspace_terms=0 if control else 2 * count + 1, workspace_encodings=0 if control else 2 * (2 * count + 1),
                               workspace_buckets=0 if control else 64, workspace_bytes="0" if control else "45322"))
    return dict(logicalOperations=count, messageBytes=32, population="many-keys-distinct", backend="jacobian-glv-w7",
                backendId=4, hintMode="public-and-nonce-y", samples=[sample(p, i) for p in ["valid", "invalid", "mixed"] for i in range(3)],
                control=sample("valid", control=True), diagnostics=[sample("invalid-s")])


def symmetric(layout="records"):
    count, size = 100, 2
    def blob(value):
        return dict(encoding="base64", bytes=len(value), base64=base64.b64encode(value).decode())
    def sample(pattern, index=0, control=False):
        flags = [not control and (pattern == "valid" or pattern == "mixed" and i % 2 == 0) for i in range(count)]
        bodies = [b"ab" if flag else b"\0\0" for flag in flags]
        stats = dict(ok=True, error="", logical_operations=count, body_instructions="700000",
                     config=dict(algorithm=0, backend=1, buffer_mode=0, control=control),
                     key_contexts_built=0 if control else count, key_contexts_dropped=0 if control else count,
                     within_call_key_reuses=0, cohort_calls=0, cohort_key_inputs=0, cohort_workspace_allocations=0,
                     cohort_workspace_bytes="0", cohort_uniform_groups=0, scratch_allocations=0, scratch_bytes="0",
                     copied_body_bytes="0", ciphertext_bytes=str(count * size), aad_bytes=str(count * 32))
        reply = (dict(stats=stats, outputs=[dict(authenticated=f, body=blob(b)) for f, b in zip(flags, bodies)]) if layout == "records"
                 else dict(stats=stats, authenticated=blob(bytes(flags)), body_lengths=[size] * count, plaintext=blob(b"".join(bodies))))
        return dict(pattern=pattern, sample=index, instructions=str(1234567 + index), heapPageInstructions="880000",
                    requestBytes=4096, requestSha256="2" * 64, responseBytes=1024, responseSha256="3" * 64,
                    responsePath="output.reply.wire", requestPath="input.wire", reply=reply)
    return dict(algorithm="chachapoly", logicalOperations=count, messageBytes=size, population="distinct-keys",
                backend="optimized", backendId=1, layout=layout, buffer="inplace",
                samples=[sample(p, i) for p in ["valid", "invalid", "mixed"] for i in range(3)], control=sample("valid", control=True))


def hss_summary():
    rows = []
    for i, (scheme, encoding, profile, cost) in enumerate([
        ("hss", "ast96", "paper", 97804515),
        ("hss", "ast96", "author", 100896608),
        ("hss", "rec65", "paper", 112431683),
        ("nmvr", "ast96", "not-applicable", 99218651),
        ("ordinary-compact64+hint", "ordinary-compact64", None, 151039816),
    ]):
        ordinary = scheme.startswith("ordinary-")
        pages = 2160000 if ordinary else 880000
        stats = lambda value: {"samples": [str(value)] * 3, "min": value, "median": value, "max": value}
        rows.append({
            "method": "ordinary_ecdsa" if ordinary else "research_equation", "scheme": scheme,
            "signatureFormat": encoding, "profile": profile,
            "halfImplementation": None if ordinary else "fixed320" if scheme == "hss" else "not-applicable",
            "inverse": "hinted", "ordinaryBackend": "packed" if ordinary else None,
            "msm": None if ordinary else "jacobian-glv", "count": 100,
            "population": "100 distinct synthetic signing keys/messages/signatures", "keyEncoding": "SEC1-65",
            "requestBytes": 19502 if ordinary else 22806, "responseBytes": 109 if ordinary else 74,
            "wholeInstructions": stats(cost), "bodyInstructions": stats(cost - 10), "pageInstructions": stats(pages),
            "aggregateEquationHolds": None if ordinary else True, "individualTrueVerdicts": 100 if ordinary else None,
            "callerBackingBytes": None if ordinary else "32956", "descriptorBytes": None if ordinary else "8800",
            "transcriptHash": None if ordinary else "f" * 64, "benchmarkU": None if ordinary else "01",
            "reportedCryptoWork": None if ordinary else {"publicKeyParses": 100, "nonceParses": 100,
                                                        "checkedHints": 100, "halfCalls": 100 if scheme == "hss" else 0},
            "evidence": [{"tracePath": f"traces/r{i}-s{j}/trace.json.gz", "traceSha256": f"{i * 3 + j:064x}",
                          "requestSha256": f"{i:064x}", "logicalExecutionId": str(i * 3 + j + 1),
                          "instructions": str(cost), "pageInstructions": str(pages)} for j in range(3)],
        })
    return {"format": "hss2026-positive-ic-summary-v1", "status": "PASS", "primaryCount": 100,
            "rows": rows, "calls": 15, "artifact": {
                "wasmSha256": "a" * 64, "manifestSha256": "b" * 64, "factoryCommit": "c" * 40,
                "canonicalBuild": {"target": "wasm64-unknown-unknown", "toolchain": "pinned"}, "archivedSourceFiles": 9121,
            },
            "artifactSourcePins": {"privateCommit": "c" * 40, "SDKRevisionFromArchivedNativeReceipt": "d" * 40},
            "corpusSha256": "e" * 64, "audit": {"committedTraceExecutions": 15, "distinctIncomingKeysPerCall": 100,
                                                   "allKnownPositiveInputsRevalidated": True},
            "scope": "Positive-input equation cost only; general soundness unestablished; all setup is measured.",
            "coefficients": "Deterministic public transcript policy; not fresh IC entropy or a general soundness proof."}


class ReportTests(unittest.TestCase):
    def test_prepared_type_names_do_not_imply_prior_call_setup(self):
        for case in ["ghash-blocks-prepared64-fresh", "polyval-blocks-prepared64-fresh", "dhkem.x25519.recipient.import", "secp256k1.ecdsa.fresh-hint-direct-decode-once"]:
            self.assertEqual(report.boundary(case, "construct prepared or cached object now; no prepared cache"), "STAGED / raw")

    def test_user_key_context_reuse_is_inside_call(self):
        for case in ["hkdf-sha256-user-key-master-reused", "hkdf-sha256-user-key-distinct-salt-reused", "user-key.blake3-derive.distinct-secret.fixed-public-domain-simd4"]:
            self.assertEqual(report.category(case), report.CATEGORIES[2])
            self.assertEqual(report.boundary(case, "prepared public context, no prior secret state"), "STAGED / in-call")

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)

    def source(self, name, rows, kind="staged", planned=None):
        directory = self.root / "benches/crypto/results" / name
        directory.mkdir(parents=True)
        artifact = {"wasmSha256": "a" * 64, "manifestSha256": "b" * 64, "factoryCommit": "c" * 40,
                    "canonicalBuild": {"target": "wasm64-unknown-unknown", "toolchain": "pinned"}}
        (directory / "artifact.json").write_text(json.dumps(artifact))
        (directory / "host-receipt.json").write_text(json.dumps({"source": {"sdkCommit": "d" * 40}, "corpusSha256": "e" * 64}))
        if kind in ("fresh-schnorr", "fresh-symmetric"):
            host = {"source": {"sdkCommit": "d" * 40}, "corpusSha256": "e" * 64,
                    "sources": {"host-runner.mjs": {"sha256": "f" * 64, "path": "/archived/host-runner.mjs"}}}
            (directory / "host-receipt.json").write_text(json.dumps(host))
        (directory / "results.json").write_text(json.dumps({"status": "PASS", "results" if kind == "staged" else "rows": rows}))
        (directory / "rows.jsonl").write_text("\n".join(json.dumps(row) for row in rows) + "\n")
        if planned is not None:
            (directory / "plan.json").write_text(json.dumps({"selectedRows": planned, "registeredCases": []}))
        return directory

    def collect(self, *sources):
        return report.collect([("staged", source) for source in sources])

    def hss_source(self, name, document):
        source = self.source(name, [], kind="hss-research")
        path = source / "measurement-summary.json"
        path.write_text(json.dumps(document))
        return path

    def test_exact_work_count_and_unscaled_totals(self):
        source = self.source("one", [staged(batch=8)])
        sources, rows = self.collect(source)
        document = report.render(sources, rows, self.root)
        self.assertIn("| 8 | 1,234,567 | 154,320.88 |", document)
        bad = staged()
        bad["samples"][0]["reply"]["iterations"] = 100
        with self.assertRaisesRegex(ValueError, "actual grouped work"):
            self.collect(self.source("bad-count", [bad]))

    def test_dedup_same_run_json_and_jsonl_without_pooling_separate_runs(self):
        first = self.source("first", [staged()])
        second = self.source("second", [staged()])
        sources, rows = self.collect(first / "results.json", first / "rows.jsonl", first, second)
        self.assertEqual(len(sources), 2)
        self.assertEqual(len(rows), 2)
        self.assertEqual(len(rows[0].samples), 1)
        self.assertEqual(len(sources[0].files), 4)

    def test_different_parameters_and_rejection_evidence_are_retained(self):
        rejected = staged("chachapoly-seal-prepared-records")
        rejected.update(status="setup-rejected", samples=[], setup={"reply": {"error": "requires distinct=false"}})
        variants = [rejected, staged("chachapoly-seal-prepared-records", distinct=False),
                    staged(message_len=32), staged(mode=1, context="same-message-warm"), staged(seed="2")]
        sources, rows = self.collect(self.source("params", variants))
        self.assertEqual(len(rows), 5)
        document = report.render(sources, rows, self.root)
        self.assertIn("setup-rejected", document)
        self.assertIn("requires distinct=false", document)
        self.assertIn("size 32 B", document)
        self.assertIn("same-message-warm; mode 1", document)
        self.assertIn("seed 2", document)

    def test_same_parameters_do_not_erase_a_failure(self):
        rejected = staged()
        rejected.update(status="setup-rejected", samples=[], setup={"reply": {"error": "failed admission"}})
        _, rows = self.collect(self.source("outcomes", [rejected, staged()]))
        self.assertEqual({row.status for row in rows}, {"measured", "setup-rejected"})

    def test_conflicting_success_duplicate_raises_instead_of_overwriting(self):
        bad = staged()
        bad["samples"][0]["reply"]["body_instructions"] = "999999"
        with self.assertRaisesRegex(ValueError, "conflicting duplicate"):
            self.collect(self.source("conflict", [staged(), bad]))

    def test_duplicate_sample_is_not_reported_as_an_independent_call(self):
        raw = staged()
        raw["samples"].append(copy.deepcopy(raw["samples"][0]))
        _, rows = self.collect(self.source("sample-copy", [raw]))
        self.assertEqual(len(rows[0].samples), 1)
        raw["samples"][1]["reply"]["body_instructions"] = "999999"
        with self.assertRaisesRegex(ValueError, "conflicting duplicate sample index"):
            self.collect(self.source("sample-conflict", [raw]))

    def test_module_pin_and_success_disposition_validation(self):
        raw = staged()
        raw["samples"][0]["endpoint"]["moduleHash"] = "f" * 64
        with self.assertRaisesRegex(ValueError, "module hash differs"):
            self.collect(self.source("wrong-module", [raw]))
        raw = staged()
        raw["samples"][0]["endpoint"]["disposition"] = {"state": "aborted"}
        with self.assertRaisesRegex(ValueError, "committed disposition"):
            self.collect(self.source("aborted", [raw]))

    def test_fresh_patterns_diagnostics_and_integer_precision(self):
        source = self.source("fresh", [fresh()], kind="fresh-ecdsa")
        sources, rows = report.collect([("fresh-ecdsa", source)])
        self.assertEqual(len(rows), 4)
        valid = next(row for row in rows if row.params["pattern"] == "valid")
        self.assertEqual(report.mean(valid.samples, "whole"), Decimal(9007199254740994))
        self.assertEqual(len(valid.samples), 2)
        self.assertEqual(report.mean(valid.samples, "request_bytes"), 16403)
        document = report.render(sources, rows, self.root)
        self.assertIn("9,007,199,254,740,994", document)
        self.assertIn("FULL request / control", document)
        self.assertIn("wrong-hint diagnostic", document)
        self.assertIn("Corpus SHA256", document)

    def test_full_request_counts_are_validated(self):
        raw = fresh()
        raw["samples"][0]["reply"]["logical_operations"] = 99
        with self.assertRaisesRegex(ValueError, "operation count mismatch"):
            report.collect([("fresh-ecdsa", self.source("bad-fresh", [raw], kind="fresh-ecdsa"))])

    def test_schnorr_full_request_preserves_patterns_hints_and_aggregate_policy(self):
        source = self.source("schnorr", [schnorr()], kind="fresh-schnorr")
        sources, rows = report.collect([("fresh-schnorr", source)])
        primary = [r for r in rows if r.role == "primary"]
        self.assertEqual(len(primary), 3)
        self.assertTrue(all(len(r.samples) == 3 for r in primary))
        valid = next(r for r in primary if r.params["pattern"] == "valid")
        self.assertEqual(valid.params["encoding"], "BIP340 x-only32/signature64")
        self.assertEqual(valid.params["hintMode"], "public-and-nonce-y")
        self.assertEqual(valid.params["reportedCryptoWork"]["individual_checks"], 0)
        self.assertEqual(report.mean(valid.samples, "whole"), 1000001)
        document = report.render(sources, rows, self.root)
        self.assertIn("Full incoming-request Schnorr", document)
        self.assertIn("FULL request / control", document)
        self.assertIn("prototype transcript-weighted aggregate acceptance", document)
        self.assertIn("--fresh-schnorr benches/crypto/results/schnorr/results.json", document)
        self.assertIn("Host source `host-runner.mjs`", document)
        self.assertEqual(report.category(valid.case), report.CATEGORIES[0])
        self.assertEqual(report.boundary(valid.case, "prepared cached points"), "FULL request")

    def test_schnorr_rejects_wrong_counts_missing_checks_and_prior_call_state(self):
        changes = [
            (lambda r: r["samples"][0]["reply"].update(logical_operations=99), "operation count mismatch"),
            (lambda r: r["samples"][0]["reply"].pop("supplied_public_hints"), "missing required fields"),
            (lambda r: r["samples"][0]["reply"].update(prior_call_preparation=True), "scope validation"),
            (lambda r: r["samples"][3]["reply"].update(individual_checks=1), "fallback validation"),
            (lambda r: r["samples"][0].pop("heapPageInstructions"), "missing required fields"),
        ]
        for index, (change, error) in enumerate(changes):
            raw = schnorr(); change(raw)
            with self.subTest(error=error), self.assertRaisesRegex(ValueError, error):
                report.collect([("fresh-schnorr", self.source(f"schnorr-bad{index}", [raw], kind="fresh-schnorr"))])

    def test_independent_schnorr_scratch_is_not_aggregate_work(self):
        def independent(count, workspace):
            raw = schnorr(count)
            raw.update(backend="individual", backendId=0)
            for sample in [*raw["samples"], raw["control"], *raw["diagnostics"]]:
                reply = sample["reply"]
                reply.update(backend=0, aggregate_attempts=0, aggregate_accepted=None,
                             aggregate_error_code=0, aggregate_error_index=None, fallback_used=False,
                             individual_checks=0 if reply["control"] else count,
                             workspace_terms=0, workspace_encodings=0, workspace_buckets=0,
                             workspace_bytes=0 if reply["control"] else workspace)
            return raw
        for size in (0, 12000):
            report.collect([("fresh-schnorr", self.source(f"independent-{size}", [independent(100, size)], kind="fresh-schnorr"))])
        with self.assertRaisesRegex(ValueError, "workspace validation"):
            report.collect([("fresh-schnorr", self.source("independent-one", [independent(1, 12000)], kind="fresh-schnorr"))])
        raw = independent(100, 12000)
        raw["samples"][0]["reply"]["aggregate_attempts"] = 1
        with self.assertRaisesRegex(ValueError, "fallback validation"):
            report.collect([("fresh-schnorr", self.source("independent-fake-aggregate", [raw], kind="fresh-schnorr"))])

    def test_single_record_mixed_schnorr_accepts_without_fallback(self):
        source = self.source("schnorr-one", [schnorr(1)], kind="fresh-schnorr")
        _, rows = report.collect([("fresh-schnorr", source)])
        mixed = next(r for r in rows if r.params["pattern"] == "mixed")
        self.assertEqual(mixed.params["reportedCryptoWork"]["aggregate_accepted"], {"some": True})
        self.assertEqual(mixed.params["reportedCryptoWork"]["individual_checks"], 0)

    def test_simd_schnorr_layouts_preserve_their_glv_and_bucket_contract(self):
        for backend, name, factor, buckets in [
            (6, "simd-jacobian-glv-w7", 2, 64),
            (7, "simd-jacobian-glv-w8", 2, 128),
            (8, "simd-jacobian-w6", 1, 32),
        ]:
            raw = schnorr()
            raw.update(backend=name, backendId=backend)
            for sample in [*raw["samples"], raw["control"], *raw["diagnostics"]]:
                reply = sample["reply"]
                reply["backend"] = backend
                if not reply["control"]:
                    reply.update(workspace_encodings=201 * factor, workspace_buckets=buckets)
            source = self.source(f"schnorr-simd-{backend}", [raw], kind="fresh-schnorr")
            _, rows = report.collect([("fresh-schnorr", source)])
            self.assertTrue(any(row.params["pattern"] == "valid" for row in rows))
            broken = copy.deepcopy(raw)
            broken["samples"][0]["reply"]["workspace_encodings"] = 201 * (3 - factor)
            with self.assertRaisesRegex(ValueError, "workspace validation"):
                report.collect([("fresh-schnorr", self.source(
                    f"schnorr-simd-{backend}-wrong-layout", [broken], kind="fresh-schnorr"))])

    def test_symmetric_layouts_outputs_and_in_call_key_construction_remain_explicit(self):
        source = self.source("symmetric", [symmetric(), symmetric("packed")], kind="fresh-symmetric")
        sources, rows = report.collect([("fresh-symmetric", source)])
        primary = [r for r in rows if r.role == "primary"]
        self.assertEqual(len(primary), 6)
        self.assertTrue(all(len(r.samples) == 3 for r in primary))
        self.assertEqual({r.params["layout"] for r in primary}, {"records", "packed"})
        self.assertEqual(primary[0].samples[0]["response_sha256"], "3" * 64)
        self.assertEqual(primary[0].samples[0]["response_path"], "output.reply.wire")
        self.assertEqual(report.mean(primary[0].samples, "body"), 700000)
        self.assertEqual(report.mean(primary[0].samples, "pages"), 880000)
        document = report.render(sources, rows, self.root)
        self.assertIn("Full incoming-request AEAD", document)
        self.assertNotIn("| Full incoming-request AEAD | — | pending |", document)
        self.assertIn("Normalized sample/request/response/trace identities SHA256", document)
        self.assertIn("--fresh-symmetric benches/crypto/results/symmetric/results.json", document)
        self.assertEqual(report.category(primary[0].case), report.CATEGORIES[1])
        self.assertEqual(report.boundary(primary[0].case, "prepared context"), "FULL request")

    def test_symmetric_rejects_missing_counts_outputs_pins_or_key_preparation(self):
        changes = [
            (lambda r: r["samples"][0]["reply"]["stats"].update(logical_operations=99), "operation count mismatch"),
            (lambda r: r["samples"][0]["reply"]["outputs"].pop(), "output count"),
            (lambda r: r["samples"][0]["reply"]["stats"].update(key_contexts_built=0), "in-call key/work"),
            (lambda r: r["samples"][0].pop("responseSha256"), "output identity"),
            (lambda r: r["samples"][0]["reply"]["stats"].pop("body_instructions"), "missing required fields"),
            (lambda r: r["samples"][3]["reply"]["outputs"][0].update(body={"encoding": "base64", "bytes": 2, "base64": "YWI="}), "plaintext-wipe"),
        ]
        for index, (change, error) in enumerate(changes):
            raw = symmetric(); change(raw)
            with self.subTest(error=error), self.assertRaisesRegex(ValueError, error):
                report.collect([("fresh-symmetric", self.source(f"symmetric-bad{index}", [raw], kind="fresh-symmetric"))])

    def test_new_formats_require_exact_recorded_host_identities(self):
        source = self.source("hostless", [schnorr()], kind="fresh-schnorr")
        path = source / "host-receipt.json"
        host = json.loads(path.read_text()); host.pop("sources"); path.write_text(json.dumps(host))
        with self.assertRaisesRegex(ValueError, "host source identities"):
            report.collect([("fresh-schnorr", source)])

    def test_new_cli_flags_render_actual_full_request_adapters(self):
        a = self.source("cli-schnorr", [schnorr()], kind="fresh-schnorr")
        b = self.source("cli-symmetric", [symmetric("packed")], kind="fresh-symmetric")
        output = self.root / "new-preview.md"
        report.main(["--fresh-schnorr", str(a), "--fresh-symmetric", str(b), "--repo-root", str(self.root), "--output", str(output)])
        self.assertIn("fresh-schnorr/jacobian-glv-w7", output.read_text())
        self.assertIn("fresh-symmetric/chachapoly/optimized", output.read_text())

    def test_distinct_request_sizes_are_not_averaged_into_one_parameter_set(self):
        raw = fresh()
        raw["samples"][1]["requestBytes"] += 1
        source = self.source("bytes", [raw], kind="fresh-ecdsa")
        _, rows = report.collect([("fresh-ecdsa", source)])
        valid = [row for row in rows if row.params["pattern"] == "valid"]
        self.assertEqual(len(valid), 2)
        self.assertEqual({row.params["request_bytes"] for row in valid}, {16403, 16404})

    def test_missing_metrics_remain_unknown_and_pending_is_not_fabricated(self):
        raw = staged()
        del raw["samples"][0]["endpoint"]["heapPageInstructions"]
        del raw["samples"][0]["reply"]["body_instructions"]
        sources, rows = self.collect(self.source("missing", [raw]))
        document = report.render(sources, rows, self.root)
        self.assertIn("| 12,345.67 | — | — | — |", document)
        self.assertIn("| HSS-rand ECDSA | — | pending |", document)
        self.assertIn("| Schnorr half-size hints | — | pending |", document)

    def test_partial_plan_resolves_only_against_exact_supplemental_work(self):
        original = staged()
        missing = staged(message_len=32)
        first = self.source("partial", [original], planned=[original["row"], missing["row"]])
        _, rows = self.collect(first)
        self.assertEqual(sum(row.status == "pending" for row in rows), 1)
        second = self.source("tail", [missing])
        _, rows = self.collect(first, second)
        self.assertEqual(sum(row.status == "pending" for row in rows), 0)
        wrong = self.source("different-tail", [staged(message_len=32, distinct=False)])
        _, rows = self.collect(first, wrong)
        self.assertEqual(sum(row.status == "pending" for row in rows), 1)

    def test_scope_contracts_do_not_conflate_staged_fresh_with_full_ingress(self):
        cases = [
            ("hmac-sha256-bulk-key-reused", "", "STAGED / in-call"),
            ("hmac-sha256-prepared", "", "PRIOR-CALL context"),
            ("secp256k1.ecdsa.verify-parsed", "verification with staged validated public point", "PRIOR-CALL context"),
            ("poly1305-verify", "constant-time verification", "PRIOR-CALL context"),
            ("aes128gcm-seal-reference-records", "", "PRIOR-CALL context"),
            ("hchacha20", "Established HChaCha20 subkey primitive", "STAGED / raw"),
            ("hpke.base.single.seal", "independent setup plus seal", "PRIOR-CALL context"),
            ("hpke.base.receiver.setup.cold", "all setup", "STAGED / raw"),
            ("sha256-optimized", "fresh context", "STAGED / raw"),
            ("fresh-ecdsa/direct", "", "FULL request"),
        ]
        for case, description, expected in cases:
            self.assertEqual(report.boundary(case, description), expected, case)
        self.assertEqual(report.category("batch.bip340.transcript-pippenger-w5"), report.CATEGORIES[4])
        for case in ("lightsaber-keygen-simd-toom4-fresh",
                     "saber-decapsulate-simd-karatsuba-fresh",
                     "saber-polynomial-simd-schoolbook"):
            self.assertEqual(report.category(case), report.CATEGORIES[5])
        with self.assertRaisesRegex(ValueError, "unclassified"):
            report.category("unknown-algorithm")

    def test_render_is_deterministic_and_pins_input_bytes(self):
        a = self.source("a", [staged()])
        b = self.source("b", [staged(message_len=32)])
        one = report.render(*self.collect(a, b), self.root)
        two = report.render(*self.collect(b, a, a), self.root)
        self.assertEqual(one, two)
        self.assertIn(report.sha256(a / "results.json"), one)
        self.assertIn("--staged benches/crypto/results/a/results.json", one)
        self.assertNotIn(str(self.root), one)

    def test_cli_writes_only_requested_markdown(self):
        source = self.source("cli", [staged()])
        output = self.root / "preview.md"
        report.main(["--staged", str(source), "--repo-root", str(self.root), "--output", str(output)])
        self.assertTrue(output.read_text().startswith("# Crypto instruction benchmarks\n"))

    def test_ignored_local_evidence_paths_are_not_broken_clone_links(self):
        source = self.source("local", [staged()])
        document = report.render(*self.collect(source), self.root)
        self.assertIn("Local evidence `benches/crypto/results/local/results.json`", document)
        self.assertNotIn("](benches/crypto/results/", document)
        self.assertIn("[E1](#e1)", document)
        self.assertIn('<a id="e1"></a>', document)
        self.assertIn("Build-reported HEAD (factory)", document)
        self.assertIn("not a clean-tree claim", document)
        self.assertIn("separately measured IC N=500", document)
        self.assertIn("one sample, where packing was slightly slower", document)

    def test_shared_key_flag_does_not_claim_record_payloads_repeat(self):
        self.assertEqual(report.params_text({"distinct": False}), "distinct=false")
        self.assertEqual(report.params_text({"distinct": True}), "distinct=true")

    def test_hss_keeps_modified_formats_profiles_and_ordinary_control_distinct(self):
        path = self.hss_source("hss", hss_summary())
        sources, rows = report.collect([("hss-research", path), ("hss-research", path.parent)])
        self.assertEqual(len(sources), 1)
        self.assertEqual(len(rows), 5)
        self.assertEqual(sum(len(row.samples) for row in rows), 15)
        self.assertEqual({row.params["signatureFormat"] for row in rows}, {"ast96", "rec65", "ordinary-compact64"})
        self.assertEqual({row.params["profile"] for row in rows}, {"paper", "author", "not-applicable", None})
        document = report.render(sources, rows, self.root)
        self.assertIn("97,804,515 | 978,045.15", document)
        self.assertIn("99,218,651 | 992,186.51", document)
        self.assertIn("151,039,816 | 1,510,398.16", document)
        self.assertIn("FULL / research aggregate", document)
        self.assertIn("FULL / ordinary control", document)
        self.assertIn("general HSS authenticity/soundness remains unestablished", document)
        self.assertIn("not N individual acceptance verdicts", document)
        self.assertIn("Deterministic public transcript policy", document)
        self.assertIn("| HSS general authenticity/soundness | — | unestablished |", document)
        self.assertNotIn("| HSS-rand ECDSA | — | pending |", document)
        self.assertIn("Schnorr half-size hints", document)
        self.assertIn("Full incoming-request AEAD", document)
        self.assertIn("--hss-research benches/crypto/results/hss/measurement-summary.json", document)
        self.assertIn("archived source files: 9121", document)

    def test_hss_rejects_unknown_formats_and_inconsistent_audit_or_sample_counts(self):
        for change, expected in [
            (lambda doc: doc.update(format="unknown"), "unsupported HSS"),
            (lambda doc: doc.update(calls=14), "audited call/population"),
            (lambda doc: doc["rows"][0]["bodyInstructions"]["samples"].pop(), "different lengths"),
            (lambda doc: doc["audit"].update(allKnownPositiveInputsRevalidated=False), "unverified assertion"),
        ]:
            with self.subTest(expected=expected):
                doc = hss_summary()
                change(doc)
                path = self.hss_source(expected.replace(" ", "_"), doc)
                with self.assertRaisesRegex(ValueError, expected):
                    report.collect([("hss-research", path)])

    def test_hss_aggregate_result_cannot_be_relabelled_as_individual_verdicts(self):
        for index, field, value, expected in [
            (0, "individualTrueVerdicts", 100, "not a set of individual"),
            (4, "individualTrueVerdicts", 99, "individual-verdict contract"),
            (0, "signatureFormat", "ordinary-compact64", "explicit ast96 or rec65"),
        ]:
            doc = hss_summary()
            doc["rows"][index][field] = value
            path = self.hss_source(str(index) + field, doc)
            with self.assertRaisesRegex(ValueError, expected):
                report.collect([("hss-research", path)])

    def test_hss_trace_totals_and_complete_crypto_work_are_validated(self):
        for field, value, expected in [
            ("publicKeyParses", 99, "parse every incoming"),
            ("checkedHints", 99, "checked-hint count"),
            ("halfCalls", 99, "half-relation count"),
        ]:
            doc = hss_summary()
            doc["rows"][0]["reportedCryptoWork"][field] = value
            path = self.hss_source(field, doc)
            with self.assertRaisesRegex(ValueError, expected):
                report.collect([("hss-research", path)])
        doc = hss_summary()
        doc["rows"][0]["evidence"][0]["instructions"] = "1"
        with self.assertRaisesRegex(ValueError, "differ from their trace"):
            report.collect([("hss-research", self.hss_source("trace", doc))])


if __name__ == "__main__":
    unittest.main()
