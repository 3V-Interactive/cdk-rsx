#!/usr/bin/env python3
"""Verify release chain input and result binding without a running canister."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


MODULE = Path(__file__).with_name("rehearse-sdk-upgrade-chain.py")
SPEC = importlib.util.spec_from_file_location("release_upgrade_chain", MODULE)
CHAIN = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHAIN)


class UpgradeChainTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = Path(self.tmp.name).resolve()

    def save(self, filename, data):
        path = self.path / filename
        path.write_text(json.dumps(data))
        return CHAIN.record(path)

    def release(self, version):
        return {
            "version": version,
            "builders": [{"sha256": "a" * 64}],
            "packages": {name: {"version": version, "archive": {"sha256": digest * 64}}
                         for name, digest in (("cdk-rsx", "b"), ("cdk-rsx-store", "c"))},
        }

    def manifest(self, release, predecessor=None, *, status="approved", code="d",
                 archive_version=None, suffix="", local_registry=None):
        number = release["version"]
        rows = [{"name": k, "version": v["version"], "archive": v["archive"]}
                for k, v in release["packages"].items()]
        if archive_version is not None:
            rows[0]["version"] = archive_version
        compatibility = {
            "status": status,
            "sdk_packages": rows,
            "context_inputs": {"packages": rows},
            "tooling": {"inputs": {"cli_version": number}},
        }
        if predecessor is not None:
            compatibility["upgrade_from"] = predecessor
        if local_registry is not None:
            compatibility["local_registry"] = local_registry
        app = self.path / f"app-{number}{suffix}"
        return self.save(f"app-{number}{suffix}.manifest.json", {
            "canonicalBuild": {"compatibility": compatibility, "wasm_tool_sha256": "a" * 64,
                               "manifest_path": str(app / "Cargo.toml"), "package": "fixture",
                               "target": "wasm64-unknown-unknown", "features": []},
            "outputs": [{"path": str(app / "app.wasm-tool"), "sha256": "a" * 64}],
            "sources": [{"path": str(app / "src/lib.rs"), "sha256": code * 64}],
            "wasmSha256": "e" * 64,
        })

    def test_published_releases_cannot_be_omitted_from_current_chain(self):
        tags = ["v0.1.0", "v0.1.2", "v0.1.10", "v0.1.3", "v0.2.0", "research/1"]
        self.assertEqual(CHAIN.release_history("0.1.11", tags),
                         ["0.1.2", "0.1.3", "0.1.10", "0.1.11"])
        with self.assertRaisesRegex(ValueError, "original v0.1.2"):
            CHAIN.release_history("0.1.3", ["v0.1.1"])

    def test_reads_the_package_roster_from_the_committed_sdk_workspace(self):
        manifest = {
            "cdk-rsx/Cargo.toml": '[workspace]\nmembers = ["store", "wire"]\n[workspace.package]\nversion = "0.1.3"',
            "cdk-rsx/store/Cargo.toml": '[package]\nname = "cdk-rsx-store"\nversion.workspace = true',
            "cdk-rsx/wire/Cargo.toml": '[package]\nname = "cdk-rsx-wire"\nversion = "1.2.3"',
        }

        def fake_git(command, object_path):
            self.assertEqual(command, "show")
            commit, path = object_path.split(":")
            self.assertEqual(commit, "frozen-release")
            return manifest[path]

        with patch.object(CHAIN, "git", side_effect=fake_git):
            self.assertEqual(CHAIN.sdk_versions("frozen-release"),
                             ("0.1.3", {"cdk-rsx-store": "0.1.3", "cdk-rsx-wire": "1.2.3"}))

    def test_repeated_crate_version_requires_original_bytes_across_the_whole_chain(self):
        releases = [self.release(f"0.1.{number}") for number in (2, 3, 4)]
        for release in (releases[0], releases[2]):
            release["packages"]["helper"] = {"version": "1.0.0", "archive": {"sha256": "a" * 64}}
        CHAIN.verify_archive_history(releases)
        helper = releases[2]["packages"]["helper"]
        helper["archive"]["sha256"] = "b" * 64
        with self.assertRaisesRegex(ValueError, "0.1.4: helper 1.0.0 archive SHA-256 differs from 0.1.2"):
            CHAIN.verify_archive_history(releases)
        helper["version"] = "1.0.1"
        CHAIN.verify_archive_history(releases)

    def test_ashroot_memory_declarations_match_published_0_1_4(self):
        # Store includes these entire files in the installed catalog, separately
        # from the SDK implementation policies reviewed during qualification.
        root = CHAIN.ROOT / "cdk-rsx/crates/cdk-rsx-ashroot/src"
        for name, digest in (
            ("database.rs", "2058280151b213dd803b08fccd5da524e1fe32d0b7b027efc9185db16d5c5ae4"),
            ("backend/minima.rs", "a3853b03fc8ce1ce0550e287e40e42e69eab47fb863005a0c35be7b7dbfc6480"),
        ):
            with self.subTest(name=name):
                self.assertEqual(CHAIN.record(root / name)["sha256"], digest)

    def test_rejects_provisional_image_and_changed_app_code(self):
        released, next_release = self.release("0.1.2"), self.release("0.1.3")
        previous = CHAIN.read_image(self.path, released, self.manifest(released))
        pin = previous["manifest"]
        raw = self.manifest(next_release, pin, status="candidate")
        with self.assertRaisesRegex(ValueError, "provisional aliases"):
            CHAIN.read_image(self.path, next_release, raw, previous)
        changed = self.manifest(next_release, pin, code="f")
        with self.assertRaisesRegex(ValueError, "app code"):
            CHAIN.read_image(self.path, next_release, changed, previous)

    def test_requires_exact_previous_receipt_and_expected_crate_archive(self):
        released, next_release = self.release("0.1.2"), self.release("0.1.3")
        previous = CHAIN.read_image(self.path, released, self.manifest(released))
        pin = previous["manifest"]
        valid = self.manifest(next_release, pin)
        self.assertEqual(CHAIN.read_image(self.path, next_release, valid, previous)["manifest"], valid)
        wrong = self.manifest(next_release, {**pin, "sha256": "0" * 64})
        with self.assertRaisesRegex(ValueError, "exact previous image"):
            CHAIN.read_image(self.path, next_release, wrong, previous)
        wrong = self.manifest(next_release, pin, archive_version="0.1.2")
        with self.assertRaisesRegex(ValueError, "released archive"):
            CHAIN.read_image(self.path, next_release, wrong, previous)

    def test_only_the_reviewed_rechain_source_port_can_cross_the_release_boundary(self):
        def image(version, digest, predecessor=None, *, lane="rechain", **changes):
            release = self.release(version)
            spec = self.manifest(release, predecessor and predecessor["manifest"], **changes)
            path = Path(spec["path"])
            data = CHAIN.read_json(path)
            app = Path(data["canonicalBuild"]["manifest_path"]).parent
            data["sources"].append({"path": str(app / CHAIN.NOTICE_MODULE), "sha256": digest})
            spec = self.save(path.name, data)
            return CHAIN.read_image(self.path, release, spec, predecessor, lane=lane)

        old = image("0.1.4", CHAIN.NOTICE_BEFORE)
        new = image("0.1.5", CHAIN.NOTICE_AFTER, old)
        self.assertEqual(old["app_source"][1][CHAIN.NOTICE_MODULE], CHAIN.NOTICE_BEFORE)
        self.assertEqual(new["app_source"][1][CHAIN.NOTICE_MODULE], CHAIN.NOTICE_AFTER)
        image("0.1.6", CHAIN.NOTICE_AFTER, new)
        for version, digest, kwargs in [
            ("0.1.5", CHAIN.NOTICE_BEFORE, {}),
            ("0.1.5", "f" * 64, {}),
            ("0.1.5", CHAIN.NOTICE_AFTER, {"code": "f"}),
            ("0.1.5", CHAIN.NOTICE_AFTER, {"lane": "takt"}),
            ("0.1.6", CHAIN.NOTICE_AFTER, {}),
        ]:
            with self.subTest(version=version, digest=digest, kwargs=kwargs):
                with self.assertRaisesRegex(ValueError, "app code"):
                    image(version, digest, old, **kwargs)
        wrong = image("0.1.4", "e" * 64)
        with self.assertRaisesRegex(ValueError, "frozen Rechain"):
            image("0.1.5", CHAIN.NOTICE_AFTER, wrong)

    def test_later_hops_require_an_independent_fresh_predecessor_and_bound_successor(self):
        versions = [self.release(f"0.1.{patch}") for patch in (2, 3, 4)]
        chain = []
        for release in versions:
            previous = chain[-1] if chain else None
            pin = self.manifest(release, previous["manifest"] if previous else None)
            chain.append(CHAIN.read_image(self.path, release, pin, previous))
        self.assertEqual(CHAIN.fresh_predecessors(self.path, "fixture", versions[:2], chain[:2], {}), {})
        with self.assertRaisesRegex(ValueError, "a fresh predecessor pair"):
            CHAIN.fresh_predecessors(self.path, "fixture", versions, chain, {})
        with self.assertRaisesRegex(ValueError, "fresh predecessor must be a normal build"):
            CHAIN.fresh_predecessors(self.path, "fixture", versions, chain, {
                "0.1.4": {"baseline": chain[1]["manifest"], "candidate": chain[2]["manifest"]},
            })
        fresh = self.manifest(versions[1], suffix="-fresh")
        with self.assertRaisesRegex(ValueError, "exact previous image"):
            CHAIN.fresh_predecessors(self.path, "fixture", versions, chain, {
                "0.1.4": {"baseline": fresh, "candidate": chain[2]["manifest"]},
            })
        target = self.manifest(versions[2], fresh, suffix="-fresh-hop")
        result = CHAIN.fresh_predecessors(self.path, "fixture", versions, chain, {
            "0.1.4": {"baseline": fresh, "candidate": target},
        })
        self.assertEqual([image["manifest"] for image in result["0.1.4"]], [fresh, target])

    def test_fresh_baseline_cannot_use_an_explicit_application_approval(self):
        release = self.release("0.1.3")
        approved = self.manifest(release, local_registry={"path": "app-registry.json"})
        with self.assertRaisesRegex(ValueError, "normal build"):
            CHAIN.read_image(self.path, release, approved, fresh=True)

    def test_report_requires_new_writes_and_both_clients(self):
        def metric(retained, added, total, clients=2):
            return json.dumps(dict(retained=retained, added=added, total=total, clients=clients))

        one = CHAIN.stage_counts(metric(10, 3, 13), None)
        two = CHAIN.stage_counts(metric(13, 1, 14), one["total"])
        self.assertEqual(two["total"], 14)
        with self.assertRaisesRegex(ValueError, "previous step"):
            CHAIN.stage_counts(metric(10, 1, 11), 13)
        with self.assertRaisesRegex(ValueError, "new writes"):
            CHAIN.stage_counts(metric(13, 0, 13), 13)
        with self.assertRaisesRegex(ValueError, "both clients"):
            CHAIN.stage_counts(metric(13, 1, 14, 1), 13)

    def test_runs_every_upgrade_on_one_cli_invocation(self):
        cli = self.save("cli", {})
        binary = self.save("pocket-ic", {})
        scenario = self.save("scenario.mjs", {})
        images = [{"manifest": self.save(f"v{i}.manifest.json", {}), "wasm_sha256": str(i) * 64}
                  for i in range(3)]

        def fake_rehearse(command, log):
            self.assertEqual(command.count("--baseline"), 1)
            self.assertEqual(command.count("--candidate"), 2)
            self.assertEqual(log.name, "lane.log")
            stages = []
            for i, image in enumerate(images[1:], 1):
                stages.append({"step": i, "candidate": image["manifest"], "verified": True,
                               "preflight": {"status": "compiler-policy-match",
                                             "baseline": {"wasm_sha256": images[i - 1]["wasm_sha256"]},
                                             "candidate": {"wasm_sha256": image["wasm_sha256"]}},
                               "check": json.dumps({"retained": 9 + i, "added": 1,
                                                    "total": 10 + i, "clients": 2})})
            self.save("lane.json", {"status": "PASS", "baseline": images[0]["manifest"],
                                   "scenario": scenario, "pocketIc": binary, "stages": stages})

        with patch.object(CHAIN, "checked_run", side_effect=fake_rehearse) as run:
            result = CHAIN.run_lane(cli, binary, self.path, "lane", scenario, images)
            run.assert_called_once()
        self.assertEqual([row["total"] for row in result["counts"]], [11, 12])


if __name__ == "__main__":
    unittest.main()
