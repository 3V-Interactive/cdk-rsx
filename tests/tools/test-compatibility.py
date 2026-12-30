#!/usr/bin/env python3
"""Host-only integrity/context tests; no compiler, Cargo or server invocation."""
import hashlib
import importlib.util
import io
import os
import sys
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

SDK_TOOLS = Path(__file__).resolve().parents[2] / "cdk-rsx/tools"
sys.path.insert(0, str(SDK_TOOLS))

from compatibility import (ALIASES_FORMAT, INVENTORY_FORMAT, build_context, canonical_bytes,
                           eligible_scope, load_document, load_registry, merge_aliases,
                           sha256_file, tooling_fingerprint, validate_aliases, validate_inventory,
                           verified_sdk_packages)


CONTEXT = "c" * 64
SCOPE = "recipe/cdk-rsx-source-policy"
SPEC = importlib.util.spec_from_file_location("canonical_builder", SDK_TOOLS / "build-app.py")
builder = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(builder)
QUALIFIER = importlib.util.spec_from_file_location("qualifier", SDK_TOOLS / "qualify-compat.py")
qualifier = importlib.util.module_from_spec(QUALIFIER)
QUALIFIER.loader.exec_module(qualifier)


def aliases(*pairs):
    return {"format": ALIASES_FORMAT, "entries": [
        {"context": CONTEXT, "scope": SCOPE, "raw": raw * 64, "identity": identity * 64}
        for raw, identity in pairs]}


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(canonical_bytes(value))
    return {"path": path.name, "sha256": sha256_file(path), "bytes": path.stat().st_size}


class Integrity(unittest.TestCase):
    def test_qualification_leaves_new_inventory_scopes_raw(self):
        baseline = {SCOPE: aliases(("a", "a"))["entries"][0]}
        new = {SCOPE: aliases(("b", "b"))["entries"][0]}
        extra = "recipe/package/cdk-rsx-wire"
        new[extra] = dict(aliases(("d", "d"))["entries"][0], scope=extra)
        expected = [dict(new[SCOPE], identity="a" * 64)]
        self.assertEqual(qualifier.policy_changes(baseline, new), expected)
        with self.assertRaisesRegex(ValueError, "missing a predecessor policy scope"):
            qualifier.policy_changes(baseline, {extra: new[extra]})
        new[extra]["identity"] = "e" * 64
        with self.assertRaisesRegex(ValueError, "candidate-only policy scopes cannot be aliased"):
            qualifier.policy_changes(baseline, new)

    def test_exact_aliases_deduplicate_anchors_and_reject_chains(self):
        self.assertEqual(merge_aliases(aliases(("a", "a")), aliases(("b", "a"), ("a", "a"))),
                         aliases(("a", "a"), ("b", "a")))
        for document in (aliases(("a", "b"), ("a", "c")),
                         aliases(("a", "b"), ("b", "c")),
                         aliases(("a", "b"), ("b", "a"))):
            with self.assertRaises(ValueError):
                validate_aliases(document)
        self.assertFalse(eligible_scope("owner/memory/v1"))
        self.assertFalse(eligible_scope("sdk/ver1/crates/cdk-rsx-store/src/lib.rs:source"))
        self.assertFalse(eligible_scope("sdk/crates/../owner/src/lib.rs:source"))
        self.assertTrue(eligible_scope("sdk/crates/cdk-rsx-engine-hylix/src/lib.rs:arena.rs,../helper.rs"))

    def test_actual_inventory_must_match_exact_context_and_payload(self):
        document = {"format": INVENTORY_FORMAT, "entries": aliases(("a", "b"))["entries"]}
        self.assertEqual(validate_inventory(document, aliases(("a", "b")), context=CONTEXT), document)
        with self.assertRaises(ValueError):
            validate_inventory(document, aliases(), context=CONTEXT)
        with self.assertRaises(ValueError):
            validate_inventory(document, aliases(("a", "b")), context="d" * 64)
        with self.assertRaises(ValueError):
            validate_inventory(document, aliases(("a", "b")), context=CONTEXT, target="wasm64-unknown-unknown")

    def test_portable_registry_binds_compact_approval_not_external_binaries(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            payload = aliases(("a", "b"))
            alias_record = write(root / "aliases.json", payload)
            report = write(root / "report.json", {"format": "cdk-rsx-compat-qualification-v1",
                "status": "passed", "aliases": alias_record, "changes": payload["entries"],
                "candidate": {"configuration": {"target": "wasm64-unknown-unknown"}},
                "artifacts": {"baseline": {"sha256": "a" * 64}, "candidate": {"sha256": "b" * 64}}})
            review = write(root / "review.json", {"format": "cdk-rsx-compat-review-v1",
                "reviewer": "reviewed at approval", "common_class_invariant": True,
                "scopes": [dict(payload["entries"][0], unchanged_read_interpretation="unchanged reads",
                                unchanged_write_interpretation="unchanged writes")]})
            approval = write(root / "approval.json", {"format": "cdk-rsx-compat-approval-v1",
                "status": "approved", "aliases_sha256": alias_record["sha256"],
                "qualification": report, "review": review,
                "artifacts": {"baseline_sha256": "a" * 64, "candidate_sha256": "b" * 64,
                              "target": "wasm64-unknown-unknown"},
                "evidence": [{"path": "/removed/original/large-binary", "sha256": "e" * 64}]})
            path = root / "approved.json"
            write(path, {"format": "cdk-rsx-compat-registry-v1", "qualifications": [{
                "aliases": "aliases.json", "sha256": alias_record["sha256"],
                "approval": "approval.json", "approval_sha256": approval["sha256"]}]})
            actual, inputs = load_registry(path)
            self.assertEqual(actual, payload)
            self.assertEqual(len(inputs), 5)
            (root / "report.json").write_text('{}')
            with self.assertRaises(ValueError):
                load_registry(path)

    def test_duplicate_json_fields_cannot_choose_an_identity(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "bad.json"
            path.write_text('{"format":"first","format":"last"}')
            with self.assertRaises(ValueError):
                load_document(path)

    def test_context_uses_resolved_features_without_checkout_paths(self):
        def metadata(at):
            return {"packages": [{"id": at, "name": "owner", "version": "1.0.0"}],
                    "resolve": {"nodes": [{"id": at, "features": ["selected"]}]}}
        first = build_context(metadata("/one"), "wasm64-unknown-unknown",
                              ["--remap-path-prefix=/one=/logical"], "compiler facts", "a" * 64)
        second = build_context(metadata("/two"), "wasm64-unknown-unknown",
                               ["--remap-path-prefix=/two=/logical"], "compiler facts", "a" * 64)
        self.assertEqual(first, second)
        self.assertNotEqual(first[0], build_context(metadata("/one"), "wasm32-unknown-unknown",
                                                   [], "compiler facts", "a" * 64)[0])

    def test_tooling_changes_for_producers_not_alias_data_or_app_business(self):
        with tempfile.TemporaryDirectory() as temporary:
            sdk = Path(temporary)
            for relative in ("tools/build-app.py", "tools/compatibility.py", "tools/env.sh",
                             "crates/macro/Cargo.toml", "crates/macro/src/lib.rs",
                             "crates/resolver/Cargo.toml", "crates/resolver/src/lib.rs"):
                path = sdk / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("production input")
            (sdk / "compatibility").mkdir()
            (sdk / "Cargo.lock").write_text("version = 4\n")
            document = {"workspace_root": str(sdk), "packages": [{
                "id": "macro", "name": "local-macro", "version": "1.0.0", "source": None,
                "manifest_path": str(sdk / "crates/macro/Cargo.toml"), "targets": [{"kind": ["proc-macro"]}]},
                {"id": "resolver", "name": "local-resolver", "version": "1.0.0", "source": None,
                 "manifest_path": str(sdk / "crates/resolver/Cargo.toml"), "targets": [{"kind": ["lib"]}]}],
                "resolve": {"nodes": [{"id": "macro", "features": [], "dependencies": ["resolver"]},
                                      {"id": "resolver", "features": [], "dependencies": []}]}}
            before = tooling_fingerprint([document], sdk)[0]
            (sdk / "compatibility/approved.json").write_text("changed approval data")
            (sdk / "app.rs").write_text("changed application business code")
            self.assertEqual(before, tooling_fingerprint([document], sdk)[0])
            document["resolve"]["nodes"][0]["features"] = ["changed-producer-feature"]
            self.assertNotEqual(before, tooling_fingerprint([document], sdk)[0])
            document["resolve"]["nodes"][0]["features"] = []
            (sdk / "crates/macro/src/lib.rs").write_text("changed production input")
            self.assertNotEqual(before, tooling_fingerprint([document], sdk)[0])
            (sdk / "crates/macro/src/lib.rs").write_text("production input")
            (sdk / "crates/resolver/src/lib.rs").write_text("changed resolver input")
            self.assertNotEqual(before, tooling_fingerprint([document], sdk)[0])


class PackageOwnership(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.name = "cdk-rsx-owned"
        self.version = "0.1.0"
        self.source = "registry+https://github.com/rust-lang/crates.io-index"
        self.repository = "https://example.test/sdk"
        self.release = self.root / "vendor" / f"{self.name}-{self.version}"
        self.archives = self.root / "archives"
        self.archive = self.archives / f"{self.name}-{self.version}.crate"
        self.sdk = self.root / "sdk"
        self.app = self.root / "app"
        sdk_manifest = self.sdk / "crates" / self.name / "Cargo.toml"
        for directory in (self.archives, self.release, self.app, sdk_manifest.parent):
            directory.mkdir(parents=True)
        contents = b'[package]\nname = "cdk-rsx-owned"\nversion = "0.1.0"\n'
        self.manifest = self.release / "Cargo.toml"
        self.manifest.write_bytes(contents)
        sdk_manifest.write_bytes(contents)
        with tarfile.open(self.archive, "w:gz") as bundle:
            member = tarfile.TarInfo(f"{self.archive.stem}/Cargo.toml")
            member.size = len(contents)
            bundle.addfile(member, io.BytesIO(contents))
        self.checksum = sha256_file(self.archive)
        self.lock = self.app / "Cargo.lock"
        self.lock.write_text(f'''
[[package]]
name = "{self.name}"
version = "{self.version}"
source = "{self.source}"
checksum = "{self.checksum}"
''')
        self.package = {"id": "release", "name": self.name, "version": self.version,
                        "manifest_path": str(self.manifest), "source": self.source,
                        "repository": self.repository}
        self.metadata = {"workspace_root": str(self.app), "packages": [self.package],
                         "resolve": {"nodes": [{"id": "release"}]}}
        self.tools = {"workspace_members": ["sdk"], "packages": [
            dict(self.package, id="sdk", source=None, manifest_path=str(sdk_manifest))]}

    def verify(self, *, explicit=True):
        return verified_sdk_packages(self.metadata, self.tools, self.sdk, self.root / "cargo",
                                     self.archives if explicit else None)

    def test_exact_registry_owner_and_archive_are_recorded(self):
        roots, records, inputs = self.verify()
        self.assertEqual(roots, {str(self.release): f"crates/{self.name}"})
        self.assertEqual(records[0]["archive"], {
            "path": str(self.archive), "bytes": self.archive.stat().st_size, "sha256": self.checksum})
        self.assertEqual(set(inputs), {self.archive, self.manifest})
        self.assertEqual(self.verify(explicit=False), ({}, [], []))
        cache = self.root / "cargo/registry/cache/crates.io"
        cache.mkdir(parents=True)
        (cache / self.archive.name).write_bytes(self.archive.read_bytes())
        self.assertEqual(self.verify(explicit=False)[0], roots)

    def test_path_patch_and_foreign_registry_are_ineligible(self):
        for source in (None, "registry+https://example.test/index"):
            with self.subTest(source=source):
                self.package["source"] = source
                self.assertEqual(self.verify(), ({}, [], []))
        self.package["source"] = self.source
        self.package["repository"] = "https://example.test/impostor"
        self.assertEqual(self.verify(), ({}, [], []))

    def test_archive_and_unpacked_sources_are_verified_separately(self):
        self.manifest.write_bytes(b"changed source")
        with self.assertRaisesRegex(ValueError, "source differs from its locked archive"):
            self.verify()
        self.archive.write_bytes(b"changed archive")
        with self.assertRaisesRegex(ValueError, "archive checksum differs"):
            self.verify()
        self.archive.unlink()
        with self.assertRaisesRegex(ValueError, "locked SDK package archive is missing"):
            self.verify()

    def test_unarchived_sources_and_symlinks_are_rejected(self):
        extra = self.release / "extra.rs"
        extra.write_bytes(b"unarchived")
        with self.assertRaisesRegex(ValueError, "files differ from its locked archive"):
            self.verify()
        extra.unlink()
        extra.symlink_to(self.manifest)
        with self.assertRaisesRegex(ValueError, "source contains a symlink"):
            self.verify()

    def test_symlinked_package_directory_explains_how_to_recover(self):
        linked = self.root / "linked-package"
        linked.symlink_to(self.release, target_is_directory=True)
        self.package["manifest_path"] = str(linked / "Cargo.toml")
        with self.assertRaisesRegex(ValueError, "Use a physical copy of the verified archive sources"):
            self.verify()


class SourcePaths(unittest.TestCase):
    def remappings(self, root, metadata):
        with patch.object(builder, "SDK", root / "sdk"):
            return builder.source_remappings(metadata, root / "cargo", root / "target", root / "rust")

    @staticmethod
    def package(directory, name, version="0.1.0", source=None):
        return {"manifest_path": str(directory / "Cargo.toml"), "name": name,
                "version": version, "source": source}

    def test_existing_sdk_cargo_target_and_rust_roots_keep_their_order(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            metadata = {"workspace_root": str(root / "sdk"), "packages": [
                self.package(root / "sdk/crates/owner", "owner"),
                self.package(root / "cargo/registry/dependency", "dependency", source="registry+registry")]}
            expected = sorted({(str(root / "sdk"), "/icrustmem"), (str(root / "cargo"), "/cargo"),
                               (str(root / "target"), "/build"), (str(root / "rust"), "/rust-src")},
                              key=lambda pair: len(pair[0]))
            self.assertEqual(self.remappings(root, metadata), expected)

    def test_external_workspace_and_local_packages_use_distinct_stable_prefixes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            metadata = {"workspace_root": str(root / "app"), "packages": [
                self.package(root / "app/member", "app"),
                self.package(root / "sdk/crates/sdk", "sdk"),
                self.package(root / "sdk-other", "helper"),
                self.package(root / "outside", "parent"),
                self.package(root / "outside/child", "child")]}
            actual = dict(self.remappings(root, metadata))
            self.assertEqual(actual[str(root / "sdk")], "/icrustmem")
            self.assertEqual(actual[str(root / "app")], "/workspace")
            self.assertNotIn(str(root / "app/member"), actual)
            self.assertEqual(actual[str(root / "sdk-other")], "/packages/helper-0.1.0")
            self.assertEqual(actual[str(root / "outside")], "/packages/parent-0.1.0")
            self.assertEqual(actual[str(root / "outside/child")], "/packages/child-0.1.0")

    def test_distinct_local_directories_cannot_claim_the_same_logical_package(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            metadata = {"workspace_root": str(root / "app"), "packages": [
                self.package(root / "one", "same"), self.package(root / "two", "same")]}
            with self.assertRaisesRegex(ValueError, "local package path mapping /packages/same-0.1.0 is ambiguous"):
                self.remappings(root, metadata)

    def test_debug_archive_uses_the_same_workspace_dependency_and_generated_mappings(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            metadata = {"workspace_root": str(root / "app"), "packages": [
                self.package(root / "app", "app"), self.package(root / "outside", "helper")]}
            paths = [root / "app/src/lib.rs", root / "outside/src/lib.rs",
                     root / "sdk/crates/sdk/src/lib.rs", root / "target/build/generated.rs"]
            for path in paths:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("source")
            mappings = self.remappings(root, metadata)
            archive = builder.debug_source_archive([builder.record(path) for path in paths], [], mappings, "a" * 64)
            self.assertEqual({row["path"] for row in archive["files"]}, {
                "/workspace/src/lib.rs", "/packages/helper-0.1.0/src/lib.rs",
                "/icrustmem/crates/sdk/src/lib.rs", "/build/build/generated.rs"})
            self.assertEqual(archive["path_remappings"],
                             [{"physical": physical, "logical": logical} for physical, logical in mappings])


class AliasCache(unittest.TestCase):
    def test_identical_payload_keeps_path_and_mtime_without_republication(self):
        with tempfile.TemporaryDirectory() as temporary:
            target = Path(temporary)
            payload = canonical_bytes(aliases())
            first = builder.materialize_compatibility_aliases(target, payload)
            self.assertEqual(first.name, hashlib.sha256(payload).hexdigest() + ".json")
            os.utime(first, (1_600_000_000, 1_600_000_000))
            before = first.stat().st_mtime_ns
            with patch.object(builder.os, "link", side_effect=AssertionError("cache hit republished")):
                second = builder.materialize_compatibility_aliases(target, payload)
            self.assertEqual(first, second)
            self.assertEqual(second.stat().st_mtime_ns, before)
            self.assertEqual(second.read_bytes(), payload)

    def test_payload_bytes_choose_identity_independent_of_original_filename(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            one = root / "first-proposal.json"
            two = root / "renamed-proposal.json"
            one.write_bytes(canonical_bytes(aliases(("a", "b"))))
            two.write_bytes(one.read_bytes())
            first = builder.materialize_compatibility_aliases(root / "target", one.read_bytes())
            self.assertEqual(first, builder.materialize_compatibility_aliases(root / "target", two.read_bytes()))
            changed = builder.materialize_compatibility_aliases(root / "target", canonical_bytes(aliases()))
            self.assertNotEqual(first, changed)
            self.assertEqual(first.read_bytes(), one.read_bytes())

    def test_corrupted_or_symlink_entry_fails_without_replacement(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            payload = canonical_bytes(aliases())
            path = builder.materialize_compatibility_aliases(root, payload)
            path.write_bytes(b"wrong bytes")
            with self.assertRaises(ValueError):
                builder.materialize_compatibility_aliases(root, payload)
            self.assertEqual(path.read_bytes(), b"wrong bytes")
            path.unlink()
            elsewhere = root / "elsewhere"
            elsewhere.write_bytes(payload)
            path.symlink_to(elsewhere)
            with self.assertRaises(ValueError):
                builder.materialize_compatibility_aliases(root, payload)
            self.assertTrue(path.is_symlink())

    def test_failure_before_link_publishes_nothing_and_cleans_only_own_staging(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            with patch.object(builder.os, "link", side_effect=OSError("injected link failure")):
                with self.assertRaises(OSError):
                    builder.materialize_compatibility_aliases(root, canonical_bytes(aliases()))
            self.assertEqual(list((root / ".cdk-rsx-compat-aliases").iterdir()), [])

    def test_atomic_link_collision_requires_the_same_bytes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            payload = canonical_bytes(aliases())
            def same_publication(source, destination):
                Path(destination).write_bytes(payload)
                raise FileExistsError(destination)
            with patch.object(builder.os, "link", side_effect=same_publication):
                actual = builder.materialize_compatibility_aliases(root, payload)
            self.assertEqual(actual.read_bytes(), payload)

    def test_materialized_output_is_excluded_but_original_payload_stays_tracked(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            package = root / "package"
            package.mkdir()
            (package / "Cargo.toml").write_text('[package]\nname = "app"\nversion = "0.1.0"\n')
            original = root / "proposal.json"
            original.write_bytes(canonical_bytes(aliases()))
            materialized = builder.materialize_compatibility_aliases(package / "target", original.read_bytes())
            metadata = {"packages": [{"manifest_path": str(package / "Cargo.toml"), "source": None, "targets": []}],
                        "workspace_root": str(root)}
            with patch.object(builder, "SDK", root / "sdk"):
                records = builder.source_snapshot([metadata], output=root / "out", target=package / "target",
                    cargo_home=root / "cargo", extra_files=[original])
            paths = {record["path"] for record in records}
            self.assertIn(str(original), paths)
            self.assertNotIn(str(materialized), paths)


if __name__ == "__main__":
    unittest.main()
