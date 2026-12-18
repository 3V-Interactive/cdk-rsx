"""Admission controls for trusted application plans. No compiler or prover needed."""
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
        self.args = SimpleNamespace(cli=__file__, tlc_jar="some.jar", pocket_ic="pic", design_only=False,
                                    compatibility_package_archives="/seed", offline=True)
        self.positive = dict(status="bounded", invariants=["Conserved"], properties=[], target="portable",
                             standards=[], module="Vault", sourceSha256={"Vault.tla": "abc"},
                             results=[dict(case="NeverPaid", actions=["Pay"], outcome="witness")])
        self.negative = dict(self.positive, status="refuted", counterexample=dict(
            invariant="Conserved", actions=["Pay"], initial=False))

    def admit(self, check, report, *, earlier=(), code=0):
        row = dict(claims=check["claims"], command=workspace.expand(check, self.args, self.run_dir), exitCode=code)
        out = self.run_dir / check["name"]
        if check["kind"] == "installed" and row["command"][1] in ("test", "upgrade"):
            path = out.with_suffix(".json")
        else:
            out.mkdir(exist_ok=True)
            name = {"control": "summary", "model": "summary", "steps": "result"}.get(check["kind"], "report")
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
                    dict(self.model, invariant="Wrong", claims=["Conserved", "Conserved"])):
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
        for change in (dict(invariants=["Other"]), dict(results=[]),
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
        image = {"path": str(self.run_dir / "build.manifest.json"), "sha256": "abc"}
        build = dict(kind="build", report=image["path"], sha256="abc")
        for command, evidence in [(["test"], dict(assertionsPassed=True, artifact=image)),
                                  (["upgrade", "rehearse"], dict(stages=[dict(verified=True, candidate=image)]))]:
            item = dict(self.model, kind="installed", command=["{cli}", *command])
            for bad in ([], [dict(build, sha256="old")], [dict(build, report="other")]):
                with self.assertRaisesRegex(ValueError, "build"):
                    self.admit(item, dict(status="PASS", **evidence), earlier=bad)
            self.admit(item, dict(status="PASS", **evidence), earlier=[build])

    def test_steps_bind_to_current_comparison_and_induction_for_claim(self):
        item = dict(self.model, kind="steps", command=["{cli}", "model", "steps"])
        data = dict(status="bounded", comparisonSha256="a", inductionSha256="b")
        graph = dict(kind="native", sha256="a", claims=["Conserved"])
        proof = dict(kind="induction", sha256="b", claims=["Conserved"])
        self.admit(item, data, earlier=[graph, proof])
        for bad in ([proof], [graph], [graph, dict(proof, sha256="old")], [dict(graph, claims=["Other"]), proof]):
            with self.assertRaisesRegex(ValueError, "fresh"):
                self.admit(item, data, earlier=bad)

    def test_workflow_requires_its_own_witness_and_a_supported_claim(self):
        item = dict(self.model, kind="workflow", command=["{cli}", "prove"], invariant="NoRetry")
        claim = dict(status="conditional", name="NoRetry", modelStatus="bounded", witnessReached=True)
        data = dict(status="conditional", claims=[claim], assumptions=["open"])
        self.assertEqual(self.admit(item, data)["assumptions"], ["open"])
        for change in (dict(witnessReached=False), dict(name="Other"), dict(status="unresolved")):
            with self.assertRaises(ValueError):
                self.admit(item, dict(data, claims=[dict(claim, **change)]))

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
        self.args.design_only = True
        self.assertEqual(run("design", [{}, {}])["skipped"], ["app"])
