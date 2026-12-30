"""Check the SDK release layout, package inputs, and pinned documentation."""

from contextlib import redirect_stderr
from pathlib import Path
import io
import json
import runpy
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import unittest
from unittest import mock

import release_docs


STAGER = runpy.run_path(str(Path(__file__).with_name("rehearse-packaged-sdk.py")))


class ReleaseCrates(unittest.TestCase):
    def test_tools_bundle_modes_ignore_builders_umask(self):
        for kind, expected in ((tarfile.DIRTYPE, 0o755), (tarfile.REGTYPE, 0o644),
                               (tarfile.REGTYPE, 0o755)):
            for mask in (0o022, 0o077):
                entry = tarfile.TarInfo("example")
                entry.type = kind
                entry.mode = expected & ~mask
                self.assertEqual(STAGER["archive_entry"](entry).mode, expected)

    def test_pq_archive_inventory_and_keccak_dependency(self):
        sdk = STAGER["ROOT"] / "cdk-rsx"
        workspace = tomllib.loads((sdk / "Cargo.toml").read_text())["workspace"]
        roster = tomllib.loads((sdk / "crates/cdk-rsx-cli/compat/packages.toml").read_text())
        versions = STAGER["release_versions"](sdk, workspace)
        self.assertEqual(versions.keys(), roster.keys())
        hash_name = "cdk-rsx-crypto-hash"
        # The immutable 0.1.0 release lacks the public Keccak entry points.
        self.assertNotEqual(versions[hash_name], "0.1.0")
        for family in ("lean-sphincs", "lean-xmss", "mldsa", "slhdsa"):
            manifest = sdk / roster["cdk-rsx-crypto-" + family] / "Cargo.toml"
            dep = tomllib.loads(manifest.read_text())["dependencies"][hash_name]
            self.assertEqual(dep["version"], "=" + versions[hash_name])

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def write(self, path, content):
        output = self.root / path
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(content)
        return output

    def test_mixed_images_keep_minima_policies_across_feature_contexts(self):
        prefix = "sdk/crates/cdk-rsx-collections-minima/src/"
        slot = prefix + "slot_arena.rs:slot_arena.rs,indexed.rs"
        indexed = prefix + "indexed.rs:indexed.rs"

        def image(name, scopes):
            entries = [{"scope": scope, "raw": "a" * 64, "context": name} for scope in scopes]
            self.write(f"{name}/{name}.policies.json", json.dumps({"entries": entries}))

        check = STAGER["check_mixed_minima_policies"]
        image("v1", [slot, indexed])
        image("v2", [indexed, slot])
        check(self.root, ["v1", "v2"])
        image("v2", [slot])
        with self.assertRaisesRegex(ValueError, "disagree"):
            check(self.root, ["v1", "v2"])
        image("v1", [])
        with self.assertRaisesRegex(ValueError, "missing Minima SlotArena"):
            check(self.root, ["v1"])

    def test_optional_token_sources_ship_without_entering_the_core_inventory(self):
        source = STAGER["ROOT"]
        base = source / "verification"
        target = self.root / "proofs"
        STAGER["stage_proof_inputs"](source, target)
        core = set((target / "contracts/inputs.txt").read_text().splitlines())
        catalog = tomllib.loads((target / "contracts/standards.toml").read_text())
        self.assertIn("icrc", catalog)
        for group in catalog.values():
            for name in [*group["modules"], *group["examples"]]:
                self.assertNotIn(name, core)
                self.assertEqual((target / name).read_bytes(), (base / name).read_bytes())
            for name in group["modules"].values():
                self.assertEqual((target / name).read_bytes(), (base / name).read_bytes())

    def test_proof_rehearsal_keeps_host_and_pocketic_library_paths_separate(self):
        rehearse = STAGER["rehearse_proofs"]
        (self.root / "consumer/proof").mkdir(parents=True)
        for override in (None, "/server/lib"):
            env = {"LD_LIBRARY_PATH": "/compiler/lib"}
            if override is not None:
                env["POCKET_IC_LIBRARY_PATH"] = override
            with self.subTest(override=override), mock.patch.dict(
                rehearse.__globals__, run=mock.Mock(), stage_retry_variant=mock.Mock(), rehearse_workspace=mock.Mock()
            ), mock.patch.object(subprocess, "run", side_effect=InterruptedError) as invoke:
                # Stop at the first public prove invocation, before starting TLC.
                with self.assertRaises(InterruptedError):
                    rehearse(self.root, "0.1.5", self.root / "tools.jar", "cargo", env, self.root / "pocket-ic")
                actual = invoke.call_args.kwargs["env"]
                self.assertEqual(actual["POCKET_IC_BIN"], str(self.root / "pocket-ic"))
                self.assertEqual(actual["LD_LIBRARY_PATH"], "/compiler/lib")
                self.assertEqual(actual.get("POCKET_IC_LIBRARY_PATH"), override)

    def test_target_dependencies_also_seed_the_offline_vendor_set(self):
        manifest = tomllib.loads("""
            [target.'cfg(not(target_family = "wasm"))'.dependencies]
            tracing = "=0.1.44"
            sys = { package = "cdk-rsx-sys", version = "=0.1.4" }
            [target.wasm32-unknown-unknown.build-dependencies]
            util = { package = "cc", version = "1", default-features = false }
        """)
        requirements = STAGER["external_requirements"](manifest, {"cdk-rsx-sys": "0.1.4"})
        inputs = STAGER["registry_inputs"]
        with mock.patch.dict(inputs.__globals__, run=mock.Mock()):
            staged = inputs("cargo", self.root / "registry", requirements, {})
        expected = manifest["target"]
        del expected['cfg(not(target_family = "wasm"))']["dependencies"]["sys"]
        self.assertEqual(tomllib.loads(staged.read_text())["target"], expected)

    def test_consumer_uses_workspace_versions_and_keeps_dependency_aliases(self):
        release = {"version": "0.1.0", "edition": "2024", "rust-version": "1.100"}
        members = ["facade", "vendor/hash"]
        self.write("sdk/facade/Cargo.toml", '[package]\nname = "cdk-rsx"\nversion.workspace = true\n')
        self.write("sdk/vendor/hash/Cargo.toml", '[package]\nname = "cdk-rsx-hash"\nversion = "1.8.7"\n')
        versions = STAGER["release_versions"](self.root / "sdk", {"members": members, "package": release})
        self.write("fixture/src/lib.rs", "")
        self.write("fixture/src/bin/wire.rs", "fn main() {}\n")
        self.write("fixture/licenses/example.txt", "Example license\n")
        self.write("fixture/NOTICE", "Example attribution\n")
        self.write("fixture/Cargo.toml", """\
[package]
name = "fixture"
license-file.workspace = true

[workspace.package]
license-file = "licenses/example.txt"

[[bin]]
name = "wire-interface"
path = "src/bin/wire.rs"

[dependencies]
cdk-rsx = { path = "../sdk/facade" }
hash = { workspace = true, features = ["extra"] }

[target.'cfg(target_family = "wasm")'.dependencies]
hash = { workspace = true }

[workspace.dependencies]
hash = { package = "cdk-rsx-hash", path = "../sdk/vendor/hash", version = "=1.8.7", features = ["base"] }
""")
        output = self.root / "consumer"
        packages = STAGER["create_app"](output, release, versions, self.root / "fixture", "fixture")
        self.assertEqual(packages, ["cdk-rsx", "cdk-rsx-hash"])
        manifest = tomllib.loads((output / "Cargo.toml").read_text())
        self.assertEqual(manifest["dependencies"], {
            "cdk-rsx": {"version": "=0.1.0"},
            "hash": {"package": "cdk-rsx-hash", "version": "=1.8.7", "features": ["base", "extra"]},
        })
        self.assertEqual(manifest["target"]['cfg(target_family = "wasm")']["dependencies"], {
            "hash": {"package": "cdk-rsx-hash", "version": "=1.8.7", "features": ["base"]},
        })
        self.assertEqual(manifest["bin"], [{"name": "wire-interface", "path": "src/bin/wire.rs"}])
        self.assertEqual(manifest["package"]["license-file"], "example.txt")
        self.assertEqual((output / "example.txt").read_text(), "Example license\n")
        self.assertEqual((output / "NOTICE").read_text(), "Example attribution\n")

    def test_published_license_file_matches_inherited_source(self):
        license_file = self.write("sdk/LICENSE-ICP3V.md", "License text\n")
        manifest = self.write("sdk/crates/covered/Cargo.toml", '[package]\nlicense-file.workspace = true\n')
        sdk, directory = self.root / "sdk", manifest.parent
        links = STAGER["materialize_licenses"](sdk, directory, {"license-file": license_file.name})
        local = directory / license_file.name
        self.assertEqual(links, {license_file: local})
        self.assertEqual(local.read_bytes(), license_file.read_bytes())
        package = {"name": "covered", "version": "0.1.0", "manifest_path": str(manifest),
                   "license": None, "license_file": "../../LICENSE-ICP3V.md"}
        basename = "covered-0.1.0"
        archive = self.root / f"{basename}.crate"
        manifest_contents = '[package]\nlicense-file = "LICENSE-ICP3V.md"\n'
        for folder, contents in (("matching", license_file.read_text()), ("altered", "Changed text\n")):
            with tarfile.open(archive, "w:gz") as bundle:
                for name, payload in (("Cargo.toml", manifest_contents), (license_file.name, contents)):
                    data = payload.encode()
                    info = tarfile.TarInfo(f"{basename}/{name}")
                    info.size = len(data)
                    bundle.addfile(info, io.BytesIO(data))
            args = ([package], self.root, self.root / folder, sdk)
            if folder == "matching":
                self.assertIn(("covered", "0.1.0"), STAGER["stage_archives"](*args))
            else:
                with self.assertRaisesRegex(ValueError, "published license file differs"):
                    STAGER["stage_archives"](*args)

    def test_spdx_text_projection_keeps_existing_notices(self):
        apache = self.write("sdk/LICENSE-APACHE", "Apache-2.0 text\n")
        self.write("sdk/LICENSE-MIT", "Workspace MIT text\n")
        manifest = self.write("sdk/package/Cargo.toml", '[package]\nlicense = "MIT OR Apache-2.0"\n')
        local_mit = self.write("sdk/package/LICENSE-MIT", "Upstream MIT copyright and terms\n")
        STAGER["materialize_licenses"](self.root / "sdk", manifest.parent, {})
        self.assertEqual(local_mit.read_text(), "Upstream MIT copyright and terms\n")
        self.assertEqual((manifest.parent / apache.name).read_bytes(), apache.read_bytes())

    def test_vendored_archive_keeps_implementation_license_and_provenance(self):
        for name in ("src/lib.rs", "c/backend.c", "build.rs", "LICENSE-MIT", "upstream-source.json"):
            self.write(name, name)
        files = {path.relative_to(self.root).as_posix(): STAGER["digest"](path)
                 for path in self.root.rglob("*") if path.is_file()}
        self.write("c/.gitignore", "target/\n")
        files["Cargo.toml"] = "normalized metadata"
        STAGER["verify_vendor_sources"](self.root, files)
        for name in ("src/lib.rs", "c/backend.c", "build.rs", "LICENSE-MIT", "upstream-source.json"):
            without_input = {key: value for key, value in files.items() if key != name}
            with self.assertRaisesRegex(ValueError, "published vendor input differs"):
                STAGER["verify_vendor_sources"](self.root, without_input)
        files["src/lib.rs"] = "stock source checksum"
        with self.assertRaisesRegex(ValueError, "published vendor input differs: src/lib.rs"):
            STAGER["verify_vendor_sources"](self.root, files)

    def test_facade_only_consumer_can_find_its_skill_and_guide(self):
        skill = STAGER["CREATION_SKILL"] / "SKILL.md"
        self.write(Path("sdk/crates/cdk-rsx") / skill, "# SDK skill\n")
        self.write(Path("vendor/cdk-rsx") / skill, "# SDK skill\n")
        guide = self.write("vendor/cdk-rsx/docs/consumer.md", "# Consumer guide\n")
        metadata = {"packages": [{"name": "cdk-rsx", "version": "0.1.0",
                                 "manifest_path": str(self.root / "vendor/cdk-rsx/Cargo.toml")}]}
        app = self.root / "app"
        evidence = STAGER["smoke_authoring"](app, self.root / "sdk", metadata, "0.1.0")
        self.assertEqual((app / evidence["installed_skill"]).read_text(), "# SDK skill\n")
        self.assertEqual(evidence["resolved_consumer_guide"], str(guide))
        self.assertNotIn("resolved_store_authoring", evidence)

    def test_retained_crate_requires_agreement_with_previous_sha_and_registry_lock(self):
        crate = self.write("cargo/registry/cache/crates-io/rsx-retained-1.0.0.crate", "published archive\n")
        checksum = STAGER["digest"](crate)
        row = {"name": "rsx-retained", "version": "1.0.0", "sha256": checksum}
        roster = self.write("previous.json", json.dumps({"sdk_packages": [row]}))
        pins = STAGER["previous_package_pins"](roster)
        self.assertEqual(pins, {("rsx-retained", "1.0.0"): checksum})
        manifest = self.write("proof/Cargo.toml", "")
        self.write("proof/Cargo.lock", f"""\
[[package]]
name = "rsx-retained"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "{checksum}"
""")
        self.assertEqual(STAGER["retained_archive_inputs"](pins, manifest, self.root / "cargo"),
                         {("rsx-retained", "1.0.0"): crate})
        with self.assertRaisesRegex(ValueError, "crates.io lock checksum differs"):
            STAGER["retained_archive_inputs"]({("rsx-retained", "1.0.0"): "a" * 64}, manifest,
                                              self.root / "cargo")
        crate.write_text("repacked archive\n")
        with self.assertRaisesRegex(ValueError, "no checksum-verified crates.io archive"):
            STAGER["retained_archive_inputs"](pins, manifest, self.root / "cargo")
        roster.write_text(json.dumps([row, row]))
        with self.assertRaisesRegex(ValueError, "duplicate previous public package pin"):
            STAGER["previous_package_pins"](roster)

    def test_retained_implementation_must_not_change_without_new_version(self):
        manifest = self.write("retained/Cargo.toml", '[package]\nversion = "1.0.0"\n')
        source = self.write("retained/src/lib.rs", "fn original() {}\n")
        self.write("retained/README.md", "Current commit link\n")
        files = {"Cargo.toml.orig": STAGER["digest"](manifest),
                 "src/lib.rs": STAGER["digest"](source), "README.md": "a" * 64}
        STAGER["verify_retained_source"](manifest.parent, files)
        source.write_text("fn changed() {}\n")
        with self.assertRaisesRegex(ValueError, "retained package input changed without a version bump"):
            STAGER["verify_retained_source"](manifest.parent, files)

    def test_new_archive_lock_uses_exact_retained_archive_checksum(self):
        checksums = {("cdk-rsx", "0.1.3"): "a" * 64, ("cdk-rsx-retained", "1.0.0"): "b" * 64}
        package = {"name": "cdk-rsx", "version": "0.1.3"}
        lock = self.write("vendor/cdk-rsx-0.1.3/Cargo.lock", f"""\
[[package]]
name = "cdk-rsx"
version = "0.1.3"

[[package]]
name = "cdk-rsx-retained"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "{'b' * 64}"
""")
        STAGER["verify_embedded_sdk_locks"]([package], checksums, self.root / "vendor")
        lock.write_text(lock.read_text().replace("b" * 64, "c" * 64))
        with self.assertRaisesRegex(ValueError, "embedded lock does not pin the staged archive"):
            STAGER["verify_embedded_sdk_locks"]([package], checksums, self.root / "vendor")


class ReleaseLinks(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.checkout = Path(temporary.name) / "checkout"
        self.checkout.mkdir()
        self.bundle = Path(temporary.name) / "bundle"
        self.repository = "https://example.com/owner/sdk"
        subprocess.run(["git", "init", "--quiet"], cwd=self.checkout, check=True)
        for guide in release_docs.SHARED_GUIDES:
            self.write(f"docs/{guide}", "# Guide\n")
        self.write("docs/profiling.md", "[Profiler setup](../cdk-rsx/crates/facade/docs/profiling.md)\n")
        self.write("cdk-rsx/crates/facade/docs/profiling.md", "# Profiler setup\n")
        self.write("cdk-rsx/crates/facade/skills/cdk-rsx-profile/SKILL.md", "# Profiling skill\n")
        self.write("LICENSE.md", "[Source-available license](cdk-rsx/LICENSE-ICP3V.md)\n"
                   "[Apache license](cdk-rsx/LICENSE-APACHE)\n")
        self.write("cdk-rsx/LICENSE-ICP3V.md", "# Source-available license\n")
        self.write("cdk-rsx/LICENSE-APACHE", "Apache license\n")
        self.write("cdk-rsx/README.md", "[Guide](../docs/evolution.md)\n"
                   "[Licensing](../LICENSE.md)\n"
                   "[Owner](../tests/canisters/quickstart/src/root.rs#L1)\n"
                   "[Chat](../tests/canisters/rrt-chat/README.md)\n")
        for name in release_docs.EXAMPLES:
            self.write(name / "README.md", "[Local source](src/root.rs)\n")
            self.write(name / "src/root.rs", "// Root\n")
        self.write("tests/canisters/hylix-quickstart/README.md", "[Local source](src/root.rs)\n"
                   "[Installed runner](../../pocketic/hylix-quickstart/run.mjs)\n")
        runner = self.write("tests/pocketic/hylix-quickstart/run.mjs", "// Runner\n")
        self.write("tests/fixture with space/source.rs", "// Fixture\n")
        self.write("cdk-rsx/crates/facade/docs/authoring.md", "# Authoring\n")
        self.package_doc = self.write("cdk-rsx/crates/facade/README.md", """\
[Guide](docs/authoring.md#authoring)
[Workflow][flow], or see [flow].
[Fixture directory](<../../../tests/fixture with space>)
[License](../../LICENSE-ICP3V.md)

[flow]: <../../../tests/fixture with space/source.rs:12> "Workflow source"

```
[This stays literal](../../../missing.md)
```
""")
        self.commit = self.commit_fixture()
        shutil.copytree(self.checkout / "cdk-rsx", self.bundle)
        shutil.copy2(self.bundle / "LICENSE-ICP3V.md", self.bundle / "crates/facade")
        for source, destination in release_docs.EXAMPLES.items():
            shutil.copytree(self.checkout / source / "src", self.bundle / destination / "src")
        runner_target = self.bundle / release_docs.POCKETIC_RELEASE / "hylix-quickstart/run.mjs"
        runner_target.parent.mkdir(parents=True)
        shutil.copy2(runner, runner_target)

    def write(self, path, text):
        path = self.checkout / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def commit_fixture(self):
        subprocess.run(["git", "add", "."], cwd=self.checkout, check=True)
        subprocess.run(["git", "-c", "user.name=Release Test", "-c", "user.email=test@example.com",
                        "commit", "--quiet", "-m", "fixtures"], cwd=self.checkout, check=True)
        return subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=self.checkout, text=True).strip()

    def project(self):
        package = self.checkout / "cdk-rsx/crates/facade"
        license_links = {package: {self.checkout / "cdk-rsx/LICENSE-ICP3V.md":
                                   self.bundle / "crates/facade/LICENSE-ICP3V.md"}}
        release_docs.project(self.checkout, self.bundle, self.repository, self.commit, ["crates/facade"],
                             license_links=license_links)

    def test_shared_and_standalone_package_links(self):
        original = self.package_doc.read_bytes()
        self.project()
        package = self.bundle / "crates/facade"
        readme = (package / "README.md").read_text()
        hosted = f"{self.repository}/blob/{self.commit}/tests/fixture%20with%20space/source.rs#L12"
        directory = f"{self.repository}/tree/{self.commit}/tests/fixture%20with%20space"
        self.assertIn("[Guide](docs/authoring.md#authoring)", readme)
        self.assertIn(f'[flow]: <{hosted}> "Workflow source"', readme)
        self.assertIn(f"[Fixture directory](<{directory}>)", readme)
        self.assertIn("[This stays literal](../../../missing.md)", readme)
        self.assertIn("[License](LICENSE-ICP3V.md)", readme)
        self.assertEqual(self.package_doc.read_bytes(), original)
        self.assertIn("(docs/evolution.md)", (self.bundle / "README.md").read_text())
        self.assertIn("(examples/quickstart/src/root.rs#L1)", (self.bundle / "README.md").read_text())
        self.assertIn("(examples/rrt-chat/README.md)", (self.bundle / "README.md").read_text())
        self.assertIn("(LICENSE.md)", (self.bundle / "README.md").read_text())
        self.assertIn("(LICENSE-ICP3V.md)", (self.bundle / "LICENSE.md").read_text())
        hylix = (self.bundle / "examples/hylix-quickstart/README.md").read_text()
        self.assertIn("(../../tools/pocketic-quickstart/hylix-quickstart/run.mjs)", hylix)
        with redirect_stderr(io.StringIO()):
            release_docs.check(self.bundle)
            release_docs.check(package)
            (package / "docs/authoring.md").unlink()
            with self.assertRaisesRegex(ValueError, "unresolved documentation links"):
                release_docs.check(package)

    def test_omitted_target_must_exist_at_release_commit(self):
        self.write("tests/untracked.md", "# Untracked\n")
        (self.bundle / "crates/facade/README.md").write_text("[Untracked](../../../tests/untracked.md)\n")
        with self.assertRaisesRegex(ValueError, "link target absent at"):
            self.project()

    def test_export_reads_sdk_guides_fixtures_and_host_from_one_commit(self):
        self.write("cdk-rsx/Cargo.toml", f"""\
[workspace]
members = ["crates/facade"]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.100"
repository = "{self.repository}"
license-file = "LICENSE-ICP3V.md"
""")
        self.write("cdk-rsx/crates/facade/Cargo.toml", '[package]\nname = "cdk-rsx"\n'
                   'version.workspace = true\nlicense-file.workspace = true\n')
        self.write("cdk-rsx/rust-toolchain.toml", '[toolchain]\nchannel = "stable"\n')
        self.write(STAGER["FIXTURE_WORKSPACE"], '[workspace]\n\n[workspace.package]\nlicense = "Apache-2.0"\n'
                   '\n[profile.release]\nlto = "thin"\ncodegen-units = 1\n')
        for path in release_docs.EXAMPLES:
            self.write(path / "Cargo.toml", f'[package]\nname = "{path.name}"\nlicense.workspace = true\n')
        for name in STAGER["HOST_FILES"]:
            self.write(release_docs.POCKETIC_HOST / name, "// Committed host\n")
        self.write(STAGER["POCKETIC_PIN"], '{"pocketIcSha256":"hash","pocketIcUrl":"url"}')
        vendor = STAGER["CRYPTO_VENDOR"]
        workflow = vendor / "test-vendor/.github/workflows/test.yml"
        for path in (workflow, *(vendor / name for name in STAGER["COMPARATOR_OUTPUTS"])):
            self.write(Path("cdk-rsx") / path, "omitted evidence\n")
        kept_fixture = vendor / "k256/audit/comparator/bip340.csv"
        self.write(Path("cdk-rsx") / kept_fixture, "input vector\n")
        frozen = self.commit_fixture()

        self.write("cdk-rsx/untracked.txt", "Untracked\n")
        self.write("docs/evolution.md", "# Dirty guide\n")
        self.write(release_docs.QUICKSTART / "src/root.rs", "// Dirty fixture\n")
        self.write(release_docs.POCKETIC_HOST / "packaged-quickstart.mjs", "// Dirty host\n")
        (self.checkout / "cdk-rsx/crates/facade/docs/authoring.md").unlink()

        export_tools = STAGER["export_tools"]
        with redirect_stderr(io.StringIO()):
            with export_tools(self.bundle.parent / "release", git_root=self.checkout) as (_, commit, archive, _, _):
                with tarfile.open(archive) as bundle:
                    prefix = "cdk-rsx-0.1.0"
                    paths = set(bundle.getnames())
                    self.assertNotIn(f"{prefix}/untracked.txt", paths)
                    self.assertNotIn(f"{prefix}/{workflow}", paths)
                    self.assertTrue(all(f"{prefix}/{vendor / name}" not in paths
                                        for name in STAGER["COMPARATOR_OUTPUTS"]))
                    expected = {
                        "LICENSE.md": b"[Source-available license](LICENSE-ICP3V.md)\n"
                                      b"[Apache license](LICENSE-APACHE)\n",
                        "docs/evolution.md": b"# Guide\n",
                        "docs/profiling.md": b"[Profiler setup](../crates/facade/docs/profiling.md)\n",
                        "crates/facade/docs/authoring.md": b"# Authoring\n",
                        "crates/facade/docs/profiling.md": b"# Profiler setup\n",
                        "crates/facade/skills/cdk-rsx-profile/SKILL.md": b"# Profiling skill\n",
                        "crates/facade/LICENSE-ICP3V.md": b"# Source-available license\n",
                        str(kept_fixture): b"input vector\n",
                    }
                    expected.update({f"{destination}/src/root.rs": b"// Root\n"
                                     for destination in release_docs.EXAMPLES.values()})
                    expected.update({f"{destination}/LICENSE-APACHE": b"Apache license\n"
                                     for destination in release_docs.EXAMPLES.values()})
                    expected.update({f"tools/pocketic-quickstart/{name}": b"// Committed host\n"
                                     for name in STAGER["HOST_FILES"]})
                    receipt = json.load(bundle.extractfile(f"{prefix}/SDK-SOURCE.json"))
                    self.assertEqual(commit, frozen)
                    self.assertEqual(receipt["commit"], frozen)
                    self.assertEqual(set(receipt["files"]), {
                        name.removeprefix(f"{prefix}/") for name in paths
                        if bundle.getmember(name).isfile() and name != f"{prefix}/SDK-SOURCE.json"
                    })
                    for path, content in expected.items():
                        self.assertEqual(bundle.extractfile(f"{prefix}/{path}").read(), content)
                    example = bundle.extractfile(f"{prefix}/examples/quickstart/Cargo.toml").read().decode()
                    self.assertEqual(tomllib.loads(example)["profile"]["release"],
                                     {"lto": "thin", "codegen-units": 1})
                    self.assertEqual(tomllib.loads(example)["package"]["license"], "Apache-2.0")

    def test_release_tag_must_be_advertised_at_the_exported_commit(self):
        remote = self.bundle.parent / "remote.git"
        subprocess.run(["git", "init", "--quiet", "--bare", remote], check=True)
        subprocess.run(["git", "config", f"url.{remote.as_uri()}.insteadOf", self.repository],
                       cwd=self.checkout, check=True)
        subprocess.run(["git", "-c", "user.name=Release Test", "-c", "user.email=test@example.com",
                        "tag", "--annotate", "v0.1.0", "-m", "Release test"], cwd=self.checkout, check=True)
        verify = STAGER["verify_release_tag"]
        with redirect_stderr(io.StringIO()):
            with self.assertRaisesRegex(ValueError, "must point to checked-out commit"):
                verify(self.repository, self.commit, "v0.1.0", self.checkout)
            subprocess.run(["git", "push", "--quiet", remote, "refs/tags/v0.1.0"],
                           cwd=self.checkout, check=True)
            verify(self.repository, self.commit, "v0.1.0", self.checkout)
            self.write("cdk-rsx/README.md", "# New source\n")
            next_commit = self.commit_fixture()
            with self.assertRaisesRegex(ValueError, "must point to checked-out commit"):
                verify(self.repository, next_commit, "v0.1.0", self.checkout)


if __name__ == "__main__":
    unittest.main()
