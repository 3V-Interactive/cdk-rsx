"""Coordinator tests use synthetic receipts and mocked builds, never Cargo or IC.

Real lifecycle evidence is a separate required qualification gate. These tests
exercise evidence binding, rejection, and index-last publication.
"""
from contextlib import redirect_stderr, redirect_stdout
import copy
import importlib.util
from io import StringIO
import json
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
from unittest.mock import patch

TOOLS = Path(__file__).resolve().parents[3] / "tools"
sys.path.insert(0, str(TOOLS))
SPEC = importlib.util.spec_from_file_location("qualify_compat", TOOLS / "qualify-compat.py")
CLI = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CLI)


def save(path, document):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(CLI.canonical_bytes(document))
    return path


class QualificationTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.addCleanup(self.temporary.cleanup)
        self.old_source = self.root / "old-source.rs"
        self.new_source = self.root / "new-source.rs"
        self.runner = self.root / "runner.py"
        self.server = self.root / "pocket-ic"
        for path in (self.old_source, self.new_source, self.runner, self.server):
            path.write_text("# frozen test fixture\n")
        self.old = self.manifest("old", "1" * 64, sources=[CLI.record(self.old_source)])
        self.raw = self.manifest("raw", "2" * 64, sources=[CLI.record(self.new_source)])
        self.plan_record = CLI.plan(self.old, self.raw, self.root / "plan")
        self.plan_path = Path(self.plan_record["path"])
        self.planned = CLI.load_plan(self.plan_path)
        aliases = CLI.load_document(self.root / "plan/aliases.json")
        self.companions = {role: self.manifest(role, "2" * 64,
                          aliases=aliases if role != "unqualified" else None,
                          status="candidate" if role != "unqualified" else "approved") for role in CLI.ROLES[2:]}
        self.suite_path = self.root / "suite.json"
        self.suite = {
            "format": "cdk-rsx-compat-suite-v1",
            "server": CLI.record(self.server),
            "inputs": [str(self.runner), str(TOOLS / "build-app.py"), str(TOOLS / "compatibility.py")],
            "candidate_build": [sys.executable, str(TOOLS / "build-app.py"), "--offline", "--locked",
                                "--compatibility-candidate", "{aliases}", "--out-dir", "{output}/artifacts"],
            "candidate_manifest": "{output}/artifacts/app.manifest.json",
            "native": [{"name": "native-pair", "role": "pair", "contract": "test both exact source roots",
                        "argv": [sys.executable, str(self.runner), "native", "{baseline_manifest}", "{candidate_manifest}"]}],
            "ic": [{"name": "populated-keep", "contract": "old-new-old fresh writes and rejection rollback",
                    "argv": [sys.executable, str(self.runner), "ic", "{baseline_wasm}", "{candidate_wasm}", "{result}"]}],
            "artifacts": {key: str(value) for key, value in self.companions.items()},
        }
        save(self.suite_path, self.suite)

    def manifest(self, name, compiler, *, aliases=None, status="approved", sources=None,
                 context="a" * 64, directory=None, mutate=None, target="wasm64-unknown-unknown"):
        directory = directory or self.root / name
        directory.mkdir(parents=True)
        aliases = aliases or copy.deepcopy(CLI.EMPTY_ALIASES)
        rows = [{"scope": f"compiler/{target}", "raw": compiler,
                 "identity": compiler, "context": context},
                {"scope": "recipe/cdk-rsx-source-policy", "raw": "3" * 64,
                 "identity": "3" * 64, "context": context},
                {"scope": "sdk/crates/cdk-rsx-store/src/lib.rs:lib.rs,backend.rs", "raw": "4" * 64,
                 "identity": "4" * 64, "context": context}]
        mapping = {(row["scope"], row["context"], row["raw"]): row["identity"] for row in aliases["entries"]}
        for row in rows:
            row["identity"] = mapping.get((row["scope"], row["context"], row["raw"]), row["raw"])
        inventory = {"format": "cdk-rsx-policy-inputs-v1", "entries": rows}
        memory = dict.fromkeys(CLI.GEOMETRY, 1)
        memory64 = target.startswith("wasm64-")
        memory.update(profile=f"test-{target}-v1", memory64=memory64, pointer_width=64 if memory64 else 32,
                      typed_root={"contract": "test-catalog-v1"})
        outputs = []
        for suffix, data in (("wasm", ("prepared-" + name).encode()), ("raw.wasm", ("raw-" + name).encode())):
            path = directory / f"app.{suffix}"
            path.write_bytes(data)
            outputs.append(CLI.record(path))
        for suffix, value in (("raw.policies.json", inventory), ("policies.json", inventory), ("memory.json", memory)):
            outputs.append(CLI.record(save(directory / f"app.{suffix}", value)))
        value = {"format": "cdk-rsx-typed-root-artifacts-v1", "implementation": "cdk-rsx", "package": "app",
                 "features": [], "sourceUnchangedDuringBuild": True, "wasmSha256": outputs[0]["sha256"],
                 "sources": sources or [CLI.record(self.new_source)], "outputs": outputs,
                 "canonicalBuild": {"package": "app", "library": "app", "features": [],
                                    "target": target, "runtime": "typed-root",
                                    "source_unchanged_during_build": True, "raw_wasm_sha256": outputs[1]["sha256"],
                                    "compatibility": {"status": status, "context": context, "aliases": aliases,
                                                      "aliases_sha256": CLI.hashlib.sha256(CLI.canonical_bytes(aliases)).hexdigest()}}}
        if mutate:
            mutate(value)
        path = save(directory / "app.manifest.json", value)
        self.recomplete(path)
        return path

    def recomplete(self, path):
        value = CLI.load_document(path)
        rows = value["outputs"] + [CLI.record(path)]
        path.with_name("app.SHA256SUMS").write_text("".join(
            f"{row['sha256']}  {Path(row['path']).name}\n" for row in rows))

    def fake_execute(self, argv, cwd, log):
        Path(log).write_text(json.dumps(argv) + "\n")
        if Path(argv[1]).name == "build-app.py":
            aliases = CLI.load_document(argv[argv.index("--compatibility-candidate") + 1])
            output = Path(argv[argv.index("--out-dir") + 1])
            self.built = self.manifest("qualified", "2" * 64, aliases=aliases, status="candidate",
                                       sources=[CLI.record(self.new_source), self.planned["aliases"]], directory=output)
        elif "ic" in argv:
            artifacts = {"baseline": CLI.artifact_manifest(self.old)["wasm"],
                         "candidate": CLI.artifact_manifest(self.built, candidate=True)["wasm"],
                         **{role: CLI.artifact_manifest(path, candidate=True)["wasm"]
                            for role, path in self.companions.items()}}
            result = {"format": "cdk-rsx-compat-lifecycle-v1", "target": "wasm64-unknown-unknown",
                      "baseline_sha256": artifacts["baseline"]["sha256"],
                      "candidate_sha256": artifacts["candidate"]["sha256"], "artifacts": artifacts,
                      "server": CLI.record(self.server),
                      "checks": dict.fromkeys(CLI.CHECKS, True),
                      "stages": [{"stage": stage, "oracle": "fixture state observed",
                                  "sha256": artifacts["baseline" if stage in ("old_state_populated", "reverse_keep")
                                                      else "candidate"]["sha256"]} for stage in CLI.CHECKS]}
            save(Path(argv[-1]), result)

    def qualify(self):
        with patch.object(CLI, "execute", side_effect=self.fake_execute):
            result = CLI.run_qualification(self.plan_path, self.suite_path, self.root / "run")
        return Path(result["path"])

    def review(self):
        value = CLI.load_document(self.root / "plan/review-template.json")
        value.update(reviewer="test reviewer", common_class_invariant=True)
        for row in value["scopes"]:
            row.update(unchanged_read_interpretation="same persisted read meaning",
                       unchanged_write_interpretation="same persisted write meaning")
        return save(self.root / "review.json", value)

    def test_complete_flow_publishes_portable_envelope(self):
        report = self.qualify()
        CLI.verify_qualification(report)
        registry = self.root / "registry/approved.json"
        CLI.approve(report, self.review(), registry)
        payload = CLI.verify_registry(registry)
        self.assertEqual(payload, CLI.load_document(self.root / "plan/aliases.json"))
        # Ordinary builds use committed attestations, without original /dev/shm.
        for name in ("old", "raw", "run", "plan", *CLI.ROLES[2:]):
            shutil.rmtree(self.root / name)
        self.runner.unlink()
        self.new_source.unlink()
        self.old_source.unlink()
        moved = self.root / "relocated-registry"
        shutil.copytree(registry.parent, moved)
        self.assertEqual(CLI.verify_registry(moved / registry.name), payload)

    def test_incomplete_publication_and_tampered_inventory_reject(self):
        self.old.with_name("app.SHA256SUMS").unlink()
        with self.assertRaises(FileNotFoundError):
            CLI.artifact_manifest(self.old)
        self.recomplete(self.old)
        inventory = self.raw.with_name("app.policies.json")
        inventory.write_text("{}")
        with self.assertRaisesRegex(ValueError, "changed"):
            CLI.artifact_manifest(self.raw)

    def test_preflight_compares_effective_compiler_identity(self):
        context = "b" * 64
        aliases = {"format": CLI.EMPTY_ALIASES["format"],
                   "entries": [dict(self.planned["changes"][0], context=context)]}

        def change_features(receipt):
            receipt["features"] = receipt["canonicalBuild"]["features"] = ["v2"]

        updated = self.manifest("approved-v2", "2" * 64, aliases=aliases, context=context,
                                mutate=change_features)
        self.old_source.unlink()
        report = CLI.preflight(self.old, updated)
        self.assertEqual(report["status"], "compiler-policy-match")
        self.assertEqual(report["baseline"]["compiler"]["identity"], report["candidate"]["compiler"]["identity"])
        self.assertNotEqual(report["baseline"]["compiler"]["raw"], report["candidate"]["compiler"]["raw"])
        self.assertIn("predecessor", report["next_check"])

    def test_preflight_exit_status_and_path_remaps(self):
        remap = "--remap-path-prefix=/elsewhere/app=/workspace"

        def change_remap(receipt):
            receipt["canonicalBuild"]["rustflags"] = [remap]

        relocated = self.manifest("relocated", "2" * 64, mutate=change_remap)
        other_target = self.manifest("other-target", "1" * 64, target="wasm32-unknown-unknown")
        for candidate, exit_code, status in ((self.old, 0, "compiler-policy-match"),
                                             (relocated, 1, "compiler-policy-mismatch"),
                                             (other_target, 1, "target-mismatch")):
            with self.subTest(status=status), redirect_stdout(StringIO()) as out:
                actual = CLI.main(["preflight", "--baseline", str(self.old), "--candidate", str(candidate)])
                self.assertEqual(actual, exit_code)
                report = json.loads(out.getvalue())
                self.assertEqual(report["status"], status)
                if candidate == relocated:
                    self.assertEqual(report["path_remaps"], {"baseline": [], "candidate": [remap]})
                    self.assertIn("original build paths", report["next_check"])
        relocated.with_name("app.policies.json").write_text("{}")
        with redirect_stdout(StringIO()) as out, redirect_stderr(StringIO()) as err:
            actual = CLI.main(["preflight", "--baseline", str(self.old), "--candidate", str(relocated)])
        self.assertEqual(actual, 2)
        self.assertEqual(out.getvalue(), "")
        self.assertIn("pinned input changed", err.getvalue())

    def test_unknown_scope_and_geometry_cannot_be_aliased(self):
        value = CLI.load_document(self.raw)
        inv = self.raw.with_name("app.raw.policies.json")
        payload = CLI.load_document(inv)
        payload["entries"].append({"scope": "sdk/crates/cdk-rsx-store/src/scope.rs:scope.rs",
                                   "raw": "8" * 64, "identity": "8" * 64, "context": "a" * 64})
        for suffix in ("raw.policies.json", "policies.json"):
            save(self.raw.with_name("app." + suffix), payload)
        value["outputs"] = [CLI.record(row["path"]) for row in value["outputs"]]
        save(self.raw, value)
        self.recomplete(self.raw)
        with self.assertRaisesRegex(ValueError, "scopes changed"):
            CLI.plan(self.old, self.raw, self.root / "unknown-plan")
        memory_path = self.raw.with_name("app.memory.json")
        memory = CLI.load_document(memory_path)
        memory["platform_format"] += 1
        save(memory_path, memory)
        value["outputs"] = [CLI.record(row["path"]) for row in value["outputs"]]
        save(self.raw, value)
        self.recomplete(self.raw)
        with self.assertRaisesRegex(ValueError, "geometry changed"):
            CLI.plan(self.old, self.raw, self.root / "layout-plan")

    def test_no_gates_or_unbound_native_pair_reject_before_build(self):
        self.suite["ic"] = []
        save(self.suite_path, self.suite)
        with patch.object(CLI, "execute") as execute:
            with self.assertRaisesRegex(ValueError, "nonempty"):
                CLI.run_qualification(self.plan_path, self.suite_path, self.root / "run")
            execute.assert_not_called()
        self.suite["ic"] = [{"name": "ic", "contract": "typed lifecycle", "argv": [
            sys.executable, str(self.runner), "{baseline_wasm}", "{candidate_wasm}", "{result}"]}]
        self.suite["native"][0]["argv"] = [sys.executable, str(self.runner), "{candidate_manifest}"]
        save(self.suite_path, self.suite)
        with self.assertRaisesRegex(ValueError, "native baseline gate"):
            CLI.run_qualification(self.plan_path, self.suite_path, self.root / "run")

    def test_changed_context_mapping_remains_exact_and_scoped(self):
        other = self.manifest("new-context", "2" * 64, context="b" * 64)
        result = CLI.plan(self.old, other, self.root / "context-plan")
        planned = CLI.load_plan(result["path"])
        self.assertEqual(planned["changes"], [{"scope": "compiler/wasm64-unknown-unknown",
                         "raw": "2" * 64, "identity": "1" * 64, "context": "b" * 64}])

    def test_approval_rederives_complete_gates_and_input_obligations(self):
        report_path = self.qualify()
        original = CLI.load_document(report_path)
        changed = copy.deepcopy(original)
        changed["gates"].pop(0)
        save(report_path, changed)
        with self.assertRaisesRegex(ValueError, "gates were dropped"):
            CLI.verify_qualification(report_path)
        changed = copy.deepcopy(original)
        changed["inputs"] = [row for row in changed["inputs"] if row["path"] != str(self.runner)]
        save(report_path, changed)
        with self.assertRaisesRegex(ValueError, "input obligations"):
            CLI.verify_qualification(report_path)
        save(report_path, original)
        self.runner.write_text("changed runner\n")
        with self.assertRaises(ValueError):
            CLI.approve(report_path, self.review(), self.root / "registry/approved.json")
        self.assertFalse((self.root / "registry/approved.json").exists())

    def test_lifecycle_requires_reverse_keep_exact_roles_and_boolean_checks(self):
        report_path = self.qualify()
        report = CLI.load_document(report_path)
        result_path = Path(report["gates"][-1]["result"]["path"])
        result = CLI.load_document(result_path)
        result["checks"]["reverse_keep"] = 1
        save(result_path, result)
        with self.assertRaisesRegex(ValueError, "lifecycle checks"):
            CLI.lifecycle(result_path, report["artifacts"]["baseline"], report["artifacts"]["candidate"],
                          "wasm64-unknown-unknown", report["artifacts"], report["server"])
        result["checks"]["reverse_keep"] = True
        result["artifacts"]["baseline"] = result["artifacts"]["candidate"]
        save(result_path, result)
        with self.assertRaisesRegex(ValueError, "baseline artifact mismatch"):
            CLI.lifecycle(result_path, report["artifacts"]["baseline"], report["artifacts"]["candidate"],
                          "wasm64-unknown-unknown", report["artifacts"], report["server"])

    def test_wrong_server_or_new_new_stage_evidence_rejects(self):
        report_path = self.qualify()
        report = CLI.load_document(report_path)
        result_path = Path(report["gates"][-1]["result"]["path"])
        result = CLI.load_document(result_path)
        result["stages"][0]["sha256"] = report["artifacts"]["candidate"]["sha256"]
        save(result_path, result)
        with self.assertRaisesRegex(ValueError, "old_state_populated used the wrong executable"):
            CLI.lifecycle(result_path, report["artifacts"]["baseline"], report["artifacts"]["candidate"],
                          "wasm64-unknown-unknown", report["artifacts"], report["server"])
        result["stages"][0]["sha256"] = report["artifacts"]["baseline"]["sha256"]
        result["server"] = CLI.record(self.runner)
        save(result_path, result)
        with self.assertRaisesRegex(ValueError, "server differs"):
            CLI.lifecycle(result_path, report["artifacts"]["baseline"], report["artifacts"]["candidate"],
                          "wasm64-unknown-unknown", report["artifacts"], report["server"])

    def test_changed_runner_during_gates_and_wrong_negative_inventory_reject(self):
        def drift(argv, cwd, log):
            self.fake_execute(argv, cwd, log)
            if "ic" in argv:
                self.runner.write_text("runner changed after lifecycle\n")
        with patch.object(CLI, "execute", side_effect=drift):
            with self.assertRaisesRegex(ValueError, "pinned input changed"):
                CLI.run_qualification(self.plan_path, self.suite_path, self.root / "drift-run")
        self.assertEqual(CLI.load_document(self.root / "drift-run/qualification.json")["status"], "failed")
        candidate = CLI.artifact_manifest(self.built, candidate=True)
        wrong = CLI.artifact_manifest(self.companions["unqualified"])
        with self.assertRaisesRegex(ValueError, "preserve its declared SDK policy inventory"):
            CLI.companion_matches("layout", wrong, candidate, self.planned)

    def test_failed_gate_keeps_logs_and_never_publishes_registry(self):
        def failed(argv, cwd, log):
            self.fake_execute(argv, cwd, log)
            if "native" in argv:
                raise ValueError("test native gate failed")
        with patch.object(CLI, "execute", side_effect=failed):
            with self.assertRaisesRegex(ValueError, "native gate failed"):
                CLI.run_qualification(self.plan_path, self.suite_path, self.root / "run")
        report = CLI.load_document(self.root / "run/qualification.json")
        self.assertEqual(report["status"], "failed")
        self.assertTrue((self.root / "run/native-0.log").exists())
        with self.assertRaisesRegex(ValueError, "did not pass"):
            CLI.approve(self.root / "run/qualification.json", self.review(), self.root / "registry/approved.json")
        self.assertFalse((self.root / "registry/approved.json").exists())

    def test_missing_scope_review_and_failed_index_write_leave_no_active_alias(self):
        report = self.qualify()
        review_path = self.review()
        review = CLI.load_document(review_path)
        review["scopes"][0]["unchanged_write_interpretation"] = ""
        save(review_path, review)
        registry = self.root / "registry/approved.json"
        with self.assertRaisesRegex(ValueError, "read/write interpretation"):
            CLI.approve(report, review_path, registry)
        self.review()
        with patch.object(Path, "replace", side_effect=OSError("simulated publication failure")):
            with self.assertRaisesRegex(OSError, "publication failure"):
                CLI.approve(report, review_path, registry)
        self.assertFalse(registry.exists())
        self.assertTrue(list((registry.parent / "records").glob("*.approval.json")))

    def test_failed_republication_preserves_existing_active_registry(self):
        report, review = self.qualify(), self.review()
        registry = self.root / "registry/approved.json"
        CLI.approve(report, review, registry)
        previous = registry.read_bytes()
        revised = CLI.load_document(review)
        revised["reviewer"] = "second explicit reviewer"
        save(review, revised)
        with patch.object(Path, "replace", side_effect=OSError("simulated publication failure")):
            with self.assertRaises(OSError):
                CLI.approve(report, review, registry)
        self.assertEqual(registry.read_bytes(), previous)
        CLI.verify_registry(registry)

    def test_subprocess_uses_argv_and_preserves_failure_log(self):
        literal = "$(touch never-created); quote' and spaces"
        log = self.root / "argv.log"
        CLI.execute([sys.executable, "-B", "-c", "import sys; print(sys.argv[1])", literal], self.root, log)
        self.assertIn(literal, log.read_text())
        self.assertFalse((self.root / "never-created").exists())
        failed = self.root / "failed.log"
        with self.assertRaisesRegex(ValueError, "exited 7"):
            CLI.execute([sys.executable, "-B", "-c", "print('gate evidence'); raise SystemExit(7)"], self.root, failed)
        self.assertIn("gate evidence", failed.read_text())


if __name__ == "__main__":
    unittest.main()
