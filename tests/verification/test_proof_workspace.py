"""Admission controls for trusted application plans. No compiler or prover needed."""
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import tomllib
import unittest
from unittest.mock import patch

import proof_workspace as workspace


ROOT = Path(__file__).resolve().parents[2]
STARTER = ROOT / "verification/contracts/workspace/verification.toml"
SETTLEMENT = ROOT / "cdk-rsx/crates/cdk-rsx-cli/templates/settlement/proof/verification.toml"
NOTICES = ROOT / "verification/proofs/reducer-graph/notices/verification.toml"


class WorkspaceTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.run_dir = Path(directory.name)
        self.plan = tomllib.loads(STARTER.read_text())
        self.model, self.control = self.plan["check"]
        self.models = {}
        self.args = SimpleNamespace(cli=__file__, tlc_jar="some.jar", pocket_ic="pic", design_only=False, qualify=False,
                                    compatibility_package_archives="/seed", offline=True)
        self.positive = dict(status="bounded", invariants=["Conserved"], properties=[], target="portable",
                             standards=[], module="Vault", sourceSha256={"Vault.tla": "abc"},
                             scope="finite TLA+ design only", configSha256="cfg", loadedModules=["Vault", "Integers"],
                             results=[dict(case="Safety", outcome="bounded", distinctStates=3),
                                      dict(case="NeverPaid", actions=["Pay"], outcome="witness")])
        self.negative = dict(self.positive, status="refuted", counterexample=dict(
            invariant="Conserved", actions=["Pay"], initial=False))
        self.manifest = dict(path=str(self.run_dir / "build.manifest.json"), sha256="abc")
        self.image = dict(manifest=self.manifest, wasmSha256="wasm")
        self.build = dict(name="build", kind="build", claims=["Conserved"], report=self.manifest["path"],
                          sha256="abc", wasmSha256="wasm")
        self.workflow = dict(self.model, name="workflow", kind="workflow", command=["{cli}", "prove"],
                             invariant="NoRetry")
        self.trace = dict(status="matched", scope="One path",
                          observations=dict(checkpoints=[dict(step="A"), dict(step="B")]),
                          matches=[dict(step="A", modelStep=2), dict(step="B", modelStep=4)])
        self.proof = dict(status="conditional", assumptions=["open"], workflowTrace=None,
                          inputs=dict(proofTarget="ic", build=self.image, composition=None, traceScenario=None),
                          claims=[dict(status="conditional", name="NoRetry", modelStatus="bounded",
                                       witnessReached=True, observationStatus="bounded")])
        self.comparison = dict(self.model, name="compare", kind="installed",
                               command=["{cli}", "model", "compare", "--model", "Vault.tla"])
        self.graph = dict(phase="installed", final=True, command=["driver"], status="bounded",
                          native=dict(status="matched"), installed=dict(status="matched", steps=2),
                          scope="Projected graphs", installation=self.image, states=3, transitions=6,
                          target="ic", loadedModules=["Vault", "ReducerGraph"])
        self.steps = dict(self.model, name="steps", kind="steps", command=["{cli}", "model", "steps"])
        self.induction = dict(self.model, name="induct", kind="induction", command=["{cli}", "model", "induct"])
        self.inductive = dict(status="inductive", target="portable", scope="SMT transition system",
                              composition=dict(guarantees=["Conserved"]), covers=[])
        self.phase = dict(rows=6, actions=3, selectedCommits=1, exclusions={})
        self.compatible = dict(status="bounded", final=True, scope="Selected steps", boundary="Balances",
                               abstractions=["Amount"], entry="initial", inductionTarget="portable",
                               target="ic", installation=self.image,
                               phases=dict(native=self.phase, installed=dict(self.phase, rows=2)))

    def admit(self, check, report, *, earlier=(), code=0):
        row = dict(kind=check["kind"], name=check["name"], claims=check["claims"],
                   command=workspace.expand(check, self.args, self.run_dir), exitCode=code)
        out = self.run_dir / check["name"]
        if check["kind"] == "installed" and row["command"][1] in ("test", "upgrade"):
            path = out.with_suffix(".json")
        else:
            out.mkdir(exist_ok=True)
            name = {"control": "summary", "model": "summary", "steps": "result",
                    "induction": "result"}.get(check["kind"], "report")
            path = out / (name + ".json")
        path.write_text(json.dumps(report))
        with (self.run_dir / "test.log").open("wb") as log:
            workspace.accept(check, row, out, self.models, log, earlier)
        return row

    def test_examples_are_valid_and_claims_are_local(self):
        self.assertIn("ExactSettlement", workspace.validate(tomllib.loads(SETTLEMENT.read_text())))
        self.assertIn("Monotone", workspace.validate(tomllib.loads(NOTICES.read_text())))
        self.assertIn("Conserved", workspace.validate(self.plan))
        for bad in (dict(self.model, name="report"), dict(self.model, claims=["Unrelated"]),
                    dict(self.model, kind="mystery"), dict(self.model, name="../name"),
                    dict(self.model, invariant="Wrong", claims=["Conserved", "Conserved"]),
                    dict(self.model, mapping="A model cannot declare an implementation mapping"),
                    dict(self.steps, mapping=" "),
                    dict(self.workflow, mapping="  ")):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                workspace.validate(dict(self.plan, check=[bad]))
        with self.assertRaises(ValueError):
            workspace.validate(dict(self.plan, check=[self.model, self.model]))

    def test_control_requires_transition_in_same_model_and_exact_violation(self):
        self.admit(self.model, self.positive)
        self.assertEqual(self.admit(self.control, self.negative, code=1)["status"], "fault-detected")
        for change in (dict(target="ic"), dict(sourceSha256={"Vault.tla": "changed"}),
                       dict(standards=["icrc"]), dict(status="unresolved"),
                       dict(counterexample=dict(invariant="Wrong", actions=["Pay"], initial=False)),
                       dict(counterexample=dict(invariant="Conserved", actions=[], initial=True))):
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.admit(self.control, dict(self.negative, **change), code=1)
        for code in (0, 2, -9):
            with self.subTest(code=code), self.assertRaises(ValueError):
                self.admit(self.control, self.negative, code=code)

    def test_witness_must_reach_a_transition(self):
        for change in (dict(invariants=["Other"]), dict(results=[]), dict(loadedModules=["Integers"]),
                       dict(results=[dict(self.positive["results"][0], distinctStates=1), self.positive["results"][1]]),
                       dict(results=[dict(case="Initial", actions=[], outcome="witness")])):
            with self.assertRaises(ValueError):
                self.admit(self.model, dict(self.positive, **change))

    def test_temporal_control_must_identify_a_single_checked_property(self):
        temporal = dict(self.positive, invariants=["Nonnegative"], properties=["EventuallyPaid"])
        self.admit(dict(self.model, invariant="EventuallyPaid"), temporal)
        check = dict(self.control, violation="EventuallyPaid")
        trace = dict(properties=["EventuallyPaid"], cycleStart=1, actions=[], stutter=True)
        bad = dict(temporal, status="refuted", counterexample=trace)
        self.admit(check, bad, code=1)
        for props in (["EventuallyPaid", "Other"], ["Other"], []):
            with self.assertRaises(ValueError):
                self.admit(check, dict(bad, properties=props, counterexample=dict(trace, properties=props)), code=1)

    def test_demo_cannot_stand_in_for_app_native_code(self):
        check = dict(self.model, kind="native", command=["{cli}", "model", "compare", "--example",
                                                               "--", "app", "--model", "example"])
        with self.assertRaisesRegex(ValueError, "explicit app"):
            workspace.validate(dict(self.plan, check=[check]))

    def test_installed_must_use_the_verified_build(self):
        fresh = dict(assertionsPassed=True, artifact=self.manifest, installedWasmSha256="wasm")
        keep = dict(stages=[dict(verified=True, candidate=self.manifest)])
        for command, evidence in [(["test"], fresh), (["upgrade", "rehearse"], keep)]:
            item = dict(self.model, kind="installed", command=["{cli}", *command])
            for bad in ([], [dict(self.build, sha256="old")], [dict(self.build, report="other")],
                        [dict(self.build, claims=[])]):
                with self.assertRaisesRegex(ValueError, "build"):
                    self.admit(item, dict(status="PASS", **evidence), earlier=bad)
            self.admit(item, dict(status="PASS", **evidence), earlier=[self.build])
        item = dict(self.model, kind="installed", command=["{cli}", "test"])
        with self.assertRaisesRegex(ValueError, "build"):
            self.admit(item, dict(fresh, status="PASS", installedWasmSha256="other"), earlier=[self.build])

    def test_typed_checks_require_same_run_build_manifest_wasm_and_claim(self):
        sdk = dict(self.model, kind="contracts", command=["{cli}", "proof", "contracts"])
        contracts = dict(status="scenarios-checked", checked=["store"], evidence="native-scenarios",
                         families=dict(store=dict(status="scenarios-checked")), manifestSha256="abc",
                         wasmSha256="wasm", remaining=["caller"])
        installed = dict(self.proof, inputs=dict(proofTarget="ic", build=self.image))
        del installed["workflowTrace"]
        for item, report in ((self.workflow, self.proof), (dict(self.workflow, kind="installed"), installed),
                             (self.comparison, self.graph), (sdk, contracts)):
            for earlier in ([], [dict(self.build, claims=["Other"])], [dict(self.build, sha256="stale")],
                            [dict(self.build, wasmSha256="stale")]):
                with self.subTest(kind=item["kind"], earlier=earlier), self.assertRaisesRegex(ValueError, "build"):
                    self.admit(item, report, earlier=earlier)
            if item != sdk:
                with self.assertRaisesRegex(ValueError, "build"):
                    self.admit(item, report, earlier=[dict(self.build, report="other")])
            row = self.admit(item, report, earlier=[self.build])
            self.assertEqual((row["build"], row["manifestSha256"], row["wasmSha256"]), ("build", "abc", "wasm"))
        with self.assertRaisesRegex(ValueError, "SDK"):
            self.admit(sdk, dict(contracts, checked=[]), earlier=[self.build])
        with self.assertRaisesRegex(ValueError, "native"):
            self.admit(dict(self.comparison, kind="native"), self.graph)

    def test_steps_bind_to_current_comparison_and_induction_for_claim(self):
        graph = self.admit(self.comparison, self.graph, earlier=[self.build])
        proof = self.admit(self.induction, self.inductive)
        data = dict(self.compatible, comparisonSha256=graph["sha256"], inductionSha256=proof["sha256"])
        earlier = [self.build, graph, proof]
        row = self.admit(self.steps, data, earlier=earlier)
        self.assertEqual((row["comparison"], row["induction"], row["build"]), ("compare", "induct", "build"))
        for bad in ([proof], [graph], [graph, dict(proof, sha256="old")], [dict(graph, claims=["Other"]), proof],
                    [graph, dict(proof, claims=["Other"])], [dict(graph, command=["cli", "test"]), proof]):
            with self.assertRaisesRegex(ValueError, "fresh"):
                self.admit(self.steps, data, earlier=bad)
        for phases in (dict(native=self.phase), dict(installed=self.phase),
                       dict(installed=self.phase, native=dict(self.phase, actions=0)),
                       dict(native=self.phase, installed=dict(self.phase, selectedCommits=0))):
            with self.assertRaisesRegex(ValueError, "selected"):
                self.admit(self.steps, dict(data, phases=phases), earlier=earlier)
        with self.assertRaisesRegex(ValueError, "build"):
            self.admit(self.steps, dict(data, installation=dict(self.image, wasmSha256="other")), earlier=earlier)
        for change in (dict(final=False), dict(target="portable"), dict(inductionTarget="ic"), dict(boundary=" "),
                       dict(entry="skipped"), dict(phases=dict(native=self.phase, installed=self.phase))):
            with self.assertRaises(ValueError):
                self.admit(self.steps, dict(data, **change), earlier=earlier)
        for count in (True, -1, 6):
            altered = dict(data["phases"], native=dict(self.phase, exclusions={"unrelated": count}))
            with self.assertRaisesRegex(ValueError, "exclusions"):
                self.admit(self.steps, dict(data, phases=altered), earlier=earlier)
        exclusions = dict(data["phases"], native=dict(self.phase, exclusions={"unrelated": 2}))
        row = self.admit(self.steps, dict(data, phases=exclusions, entry="invariant"), earlier=earlier)
        self.assertIn("from invariant", workspace.describe(row, "Conserved"))
        self.assertIn("2 excluded", workspace.describe(row, "Conserved"))

    def test_installed_steps_distinguish_mapped_safety_from_temporal_progress(self):
        graph = self.admit(self.comparison, self.graph, earlier=[self.build])
        with self.assertRaisesRegex(ValueError, "guarantees"):
            self.admit(self.induction, dict(self.inductive, composition={"guarantees": "NotConserved"}))
        proof = self.admit(self.induction, self.inductive)
        self.assertIn("Conserved", workspace.describe(proof, "Conserved"))
        data = dict(self.compatible, comparisonSha256=graph["sha256"], inductionSha256=proof["sha256"])
        earlier = [self.build, graph, proof]
        row = self.admit(self.steps, data, earlier=earlier)
        claim = dict(id="Conserved", model=dict(operator="BalancesMatch", propertyKind="invariant"))
        with self.assertRaisesRegex(ValueError, "mapping"):
            workspace.qualify(claim, [row])
        mapping = "Conserved preserves the sum tested by BalancesMatch."
        mapped = self.admit(dict(self.steps, mapping=mapping), data, earlier=earlier)
        self.assertEqual(workspace.qualify(claim, [mapped]), ["installed-steps"])
        self.assertIn(mapping, workspace.describe(mapped, "Conserved"))

        model = self.admit(dict(self.model, invariant="EventuallyPaid"),
                           dict(self.positive, invariants=["Nonnegative"], properties=["EventuallyPaid"]))
        claim["checks"] = [model["name"], mapped["name"]]
        workspace.summarize(claim, [model, mapped])
        self.assertEqual(claim["progress"], "design-only")
        for steps in (row, mapped, dict(row, guarantees=["EventuallyPaid"])):
            with self.assertRaisesRegex(ValueError, "temporal"):
                workspace.qualify(claim, [steps])

    def test_workflow_requires_its_own_witness_and_a_supported_claim(self):
        claim = self.proof["claims"][0]
        self.assertEqual(self.admit(self.workflow, self.proof, earlier=[self.build])["assumptions"], ["open"])
        for change in (dict(witnessReached=False), dict(name="Other"), dict(status="unresolved")):
            with self.assertRaises(ValueError):
                self.admit(self.workflow, dict(self.proof, claims=[dict(claim, **change)]), earlier=[self.build])

    def test_qualification_requires_named_installed_workflow_path(self):
        claim = dict(id="Conserved", model=dict(operator="Conserved"))
        row = self.admit(dict(self.workflow, mapping="Retries affect payment"), self.proof, earlier=[self.build])
        with self.assertRaisesRegex(ValueError, "installed"):
            workspace.qualify(claim, [row])
        inputs = dict(self.proof["inputs"], traceScenario={"id": 1},
                      composition=dict(executions=2, window=3, faultLimit=0))
        proof = dict(self.proof, workflowTrace=self.trace, inputs=inputs)
        row = self.admit(self.workflow, proof, earlier=[self.build])
        with self.assertRaisesRegex(ValueError, "mapping"):
            workspace.qualify(claim, [row])
        row = self.admit(dict(self.workflow, mapping="Retries affect payment"), proof, earlier=[self.build])
        self.assertEqual(workspace.qualify(claim, [row]), ["workflow-trace"])
        self.assertIn("one finite path", workspace.describe(row, "Conserved"))
        self.assertIn("Fault limit 0", workspace.describe(row, "Conserved"))
        same = dict(self.workflow, invariant="Conserved")
        proof = dict(proof, claims=[dict(proof["claims"][0], name="Conserved")])
        row = self.admit(same, proof, earlier=[self.build])
        self.assertEqual(workspace.qualify(claim, [row]), ["workflow-trace"])
        with self.assertRaisesRegex(ValueError, "temporal"):
            workspace.qualify(dict(claim, model=dict(operator="Conserved", propertyKind="temporal")), [row])
        hits = self.trace["matches"]
        for bad in (None, dict(self.trace, status="refuted"), dict(self.trace, matches=hits[:1]),
                    dict(self.trace, matches=list(reversed(hits))),
                    dict(self.trace, matches=[hits[0], dict(hits[1], modelStep=2)])):
            with self.subTest(trace=bad), self.assertRaisesRegex(ValueError, "installed"):
                self.admit(same, dict(proof, workflowTrace=bad), earlier=[self.build])

    def test_native_steps_stay_scoped_to_native_code(self):
        data = dict(self.graph, phase="native")
        del data["installed"], data["installation"]
        graph = self.admit(dict(self.comparison, kind="native"), data)
        proof = self.admit(self.induction, self.inductive)
        steps = dict(self.compatible, phases=dict(native=self.phase), comparisonSha256=graph["sha256"],
                     inductionSha256=proof["sha256"])
        del steps["installation"]
        row = self.admit(self.steps, steps, earlier=[graph, proof])
        self.assertNotIn("build", row)
        with self.assertRaisesRegex(ValueError, "installed"):
            workspace.qualify(dict(id="Conserved"), [graph, proof, row])

    def test_offline_options_stay_before_native_argv(self):
        cmd = ["{cli}", "model", "compare", "--build-manifest", "{run}/build", "--", "driver", "--offline"]
        row = dict(self.model, kind="installed", command=cmd)
        self.assertEqual(workspace.expand(row, self.args, self.run_dir)[-4:], ["--offline", "--", "driver", "--offline"])
        row = dict(self.model, kind="build", command=["{cli}", "build", "--out-dir", "{out}"])
        cmd = workspace.expand(row, self.args, Path.cwd() / "target/rsx-proof/new")
        self.assertIn("--generated-dir", cmd)
        self.assertIn("/seed", cmd)

    def test_full_run_rejects_missing_implementation_and_mutated_inputs(self):
        fake = dict(self.model, name="app", kind="custom", command=["app"])
        def child(cmd, **kwargs):
            if "--out-dir" in cmd:
                out = Path(cmd[cmd.index("--out-dir") + 1])
                out.mkdir()
                failure = "--config" in cmd
                (out / "summary.json").write_text(json.dumps(self.negative if failure else self.positive))
                return SimpleNamespace(returncode=int(failure))
            return SimpleNamespace(returncode=0)
        def run(name, snapshots):
            report = dict(checks=[], skipped=[])
            with patch.object(workspace, "PLAN", STARTER), patch.object(workspace.tomllib, "loads", return_value=self.plan), \
                    patch.object(workspace, "snapshot", side_effect=snapshots), patch.object(workspace.subprocess, "run", child):
                output = self.run_dir / name
                output.mkdir()
                workspace.execute(self.args, output, report)
            return report
        with self.assertRaisesRegex(ValueError, "implementation evidence"):
            run("missing", [{}])
        self.plan["check"].append(fake)
        with self.assertRaisesRegex(ValueError, "changed"):
            run("changed", [{"proof": "a"}, {"proof": "b"}])
        result = run("custom", [{}, {}])
        self.assertEqual(result["checks"][-1]["status"], "app-command-passed")
        self.assertEqual(result["claims"][0]["implementation"], "unresolved")
        self.assertFalse(result["qualified"])
        self.args.qualify = True
        with self.assertRaisesRegex(ValueError, "--qualify"):
            run("weak", [{}])
        self.args.qualify = False
        self.args.design_only = True
        self.assertEqual(run("design", [{}, {}])["skipped"], ["app"])

    def test_qualify_full_run_requires_fresh_steps_and_reviewable_summary(self):
        self.args.qualify = True
        build = dict(self.model, name="build", kind="build", command=["{cli}", "build"])
        for item in (build, self.comparison, self.induction, self.steps):
            self.plan["check"].append(dict(item, command=item["command"] + ["--out-dir", "{out}"]))
        self.plan["check"].append(dict(self.model, name="app", kind="custom", command=["app"]))

        def child(cmd, **kwargs):
            if cmd[0] == "app":
                if corrupt:
                    (output / corrupt).write_bytes(b"edited")
                return SimpleNamespace(returncode=0)
            if cmd[1] == "verify":
                return SimpleNamespace(returncode=0)
            out = Path(cmd[cmd.index("--out-dir") + 1])
            out.mkdir()
            manifest = output / "build/vault.manifest.json"
            if out.name == "build":
                wasm = out / "vault.wasm"
                wasm.write_bytes(b"test wasm")
                manifest.write_text(json.dumps(dict(wasmSha256=workspace.digest(wasm))))
                self.image.update(manifest=dict(path=str(manifest), sha256=workspace.digest(manifest)),
                                  wasmSha256=workspace.digest(wasm))
            elif out.name == "compare":
                (out / "report.json").write_text(json.dumps(self.graph))
            elif out.name == "induct":
                (out / "result.json").write_text(json.dumps(self.inductive))
            elif out.name == "steps":
                data = dict(self.compatible, comparisonSha256=workspace.digest(output / "compare/report.json"),
                            inductionSha256=workspace.digest(output / "induct/result.json"))
                (out / "result.json").write_text(json.dumps(data))
            else:
                data = self.negative if out.name == "overpay" else self.positive
                (out / "summary.json").write_text(json.dumps(data))
            return SimpleNamespace(returncode=int(out.name == "overpay"))

        for corrupt in ("build/vault.wasm", "compare/report.json", None):
            output = self.run_dir / (Path(corrupt).stem if corrupt else "clean")
            output.mkdir()
            report = dict(checks=[], skipped=[], scope="App authors own the mappings.")
            with patch.object(workspace, "PLAN", STARTER), patch.object(workspace.tomllib, "loads", return_value=self.plan), \
                    patch.object(workspace, "snapshot", return_value={}), patch.object(workspace.subprocess, "run", child):
                if corrupt:
                    with self.assertRaisesRegex(ValueError, "changed"):
                        workspace.execute(self.args, output, report)
                    self.assertFalse(report["qualified"])
                    self.assertFalse(report["claims"][0]["qualified"])
                else:
                    workspace.execute(self.args, output, report)
        self.assertEqual(report["status"], "checks-passed")
        self.assertTrue(report["qualificationRequested"] and report["qualified"])
        claim = report["claims"][0]
        self.assertTrue(claim["qualified"])
        self.assertEqual(claim["qualifiedEvidence"], ["installed-steps"])
        self.assertEqual(claim["implementation"], "unresolved")
        self.assertEqual(claim["model"]["distinctStates"], 3)
        self.assertEqual(claim["model"]["loadedModules"], ["Vault", "Integers"])
        with patch("sys.stdout", new_callable=io.StringIO) as stdout:
            workspace.print_summary(report)
        for phrase in ("Two initial units", "Vault!Conserved", "Native projected graph", "Installed trace",
                       "Inductive", "installed-steps", "App command passed", "implementation correspondence remains unresolved"):
            self.assertIn(phrase, stdout.getvalue())
