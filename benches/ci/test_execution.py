"""Benchmark context, immutable baseline execution and history-selection tests."""
import argparse
import copy
from contextlib import contextmanager
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("benchmark_execution", Path(__file__).with_name("run.py"))
runner = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(runner)
BASE, HEAD, HASH = "a" * 40, "b" * 40, "c" * 64


def payload(commit=HEAD):
    return {"schema": "newstack-pr-bench-v1", "suite": "heavy16", "status": "passed",
            "sourceCommit": commit, "sourceClean": True, "sourceUnchanged": True,
            "sourceCommitKind": "clean-head", "sdkTree": BASE, "serverSha256": HASH,
            "workloadSha256": HASH, "wasmSha256": HASH, "sourceClosureSha256": HASH,
            "wasmBytes": 1000, "work": {"steps": 594000},
            "context": {"compiler": {"sha256": HASH}, "target": "wasm64-unknown-unknown",
                        "features": [], "profile": "release", "flags": [], "runtime": HASH,
                        "workload": {"steps": 594000}},
            "rows": [{"id": "heavy16", "workSha256": HASH, "metrics": {"instructions": "100"}}]}


def dirty_payload(commit=HEAD):
    value = payload(commit)
    value.update(sourceClean=False, sourceCommitKind="head-with-local-changes")
    value["sourceBefore"] = {"commit": commit, "trackedDiffSha256": "d" * 64, "untracked": {}}
    value["sourceAfter"] = copy.deepcopy(value["sourceBefore"])
    return value


class MeasurementContext(unittest.TestCase):
    def test_disjoint_remap_order_depends_on_checkout_layout_not_build_semantics(self):
        ordinary = ["-Copt-level=2", "-Copt-level=3"]
        current = ["--remap-path-prefix=/repo=/workspace", "--remap-path-prefix=/repo/sdk=/icrustmem",
                   "--remap-path-prefix=/repo/tmp/target=/build"]
        frozen = ["--remap-path-prefix=/repo/tmp/target=/build", "--remap-path-prefix=/frozen=/workspace",
                  "--remap-path-prefix=/frozen/sdk=/icrustmem"]
        self.assertEqual(runner.normalized_flags(ordinary + current), runner.normalized_flags(ordinary + frozen))
        self.assertNotEqual(runner.normalized_flags(ordinary + current), runner.normalized_flags(ordinary[::-1] + current))

    def test_shadowed_remaps_cannot_hide_a_different_effective_destination(self):
        for remaps in (["--remap-path-prefix=/repo/sdk=/icrustmem", "--remap-path-prefix=/repo=/workspace"],
                       ["--remap-path-prefix=/repo=/first", "--remap-path-prefix=/repo=/second"]):
            with self.subTest(remaps=remaps), self.assertRaisesRegex(ValueError, "shadows"):
                runner.normalized_flags(remaps)

    def test_definition_admission_ignores_unrelated_unit_fixes_but_never_product_changes(self):
        relative = "benches/rrt/host/benchmark.mjs"
        with patch.object(runner, "workload_files", return_value={self.root / relative}), \
             patch.object(runner, "changed_files", return_value=[relative, "tests/verification/run.py"]):
            self.assertTrue(runner.definition_only_change(self.root, BASE, "heavy16", self.root))
        for path in ("cdk-rsx/crates/cdk-rsx-reactor/src/lib.rs", "tools/env.sh", "unknown.rs"):
            with patch.object(runner, "workload_files", return_value={self.root / relative}), \
                 patch.object(runner, "changed_files", return_value=[relative, path]):
                self.assertFalse(runner.definition_only_change(self.root, BASE, "heavy16", self.root))

    def test_shared_runtime_definition_can_change_alongside_another_benchmark(self):
        relative = "tests/pocketic/session.mjs"
        for suite in ("heavy16", "crypto", "compression", "collections"):
            with self.subTest(suite=suite), \
                 patch.object(runner, "workload_files", return_value={self.root / relative}), \
                 patch.object(runner, "changed_files", return_value=[relative, "benches/rrt/host/benchmark.mjs"]):
                self.assertTrue(runner.definition_only_change(self.root, BASE, suite, self.root))

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.compiler = self.root / "rustc"
        self.compiler.write_bytes(b"qualified compiler")
        self.canonical = {"compiler": "rustc pinned", "canonicalBuild": {
            "compiler_path": str(self.compiler), "toolchain": "pinned", "target": "wasm64-unknown-unknown",
            "features": [], "profile": {"opt_level": 3},
            "rustflags": ["-Cpanic=abort", "--remap-path-prefix=/old/checkout=/icrustmem",
                          "--remap-path-prefix=/old/cache=/build"]}}

    def context(self, canonical=None, suite="compression"):
        return runner.measurement_context(canonical or self.canonical, suite, self.root, HASH, HASH)

    def test_checkout_paths_are_removed_but_logical_destinations_and_flags_remain(self):
        before = self.context()
        changed = copy.deepcopy(self.canonical)
        changed["canonicalBuild"]["rustflags"][1:] = ["--remap-path-prefix=/new/checkout=/icrustmem",
                                                        "--remap-path-prefix=/new/target=/build"]
        self.assertEqual(before, self.context(changed))
        changed["canonicalBuild"]["rustflags"][1] = "--remap-path-prefix=/new/checkout=/different"
        self.assertNotEqual(before, self.context(changed))
        changed["canonicalBuild"]["rustflags"][0] = "-Cpanic=unwind"
        self.assertNotEqual(before, self.context(changed))

    def test_compiler_features_profile_and_target_are_actual_comparison_inputs(self):
        baseline = self.context()
        for name, value in (("target", "wasm32-unknown-unknown"), ("features", ["tripwire"]),
                            ("profile", {"opt_level": 2})):
            candidate = copy.deepcopy(self.canonical)
            candidate["canonicalBuild"][name] = value
            with self.subTest(name=name):
                self.assertNotEqual(baseline, self.context(candidate))
        self.compiler.write_bytes(b"different compiler")
        self.assertNotEqual(baseline, self.context())

    def test_unrelated_suite_options_do_not_invalidate_comparison(self):
        before = self.context()
        configuration = copy.deepcopy(runner.CONFIG)
        configuration["crypto"]["sizes"] = [900]
        with patch.object(runner, "CONFIG", configuration):
            self.assertEqual(before, self.context())

    def test_c_compiler_and_headers_are_matched_without_product_build_script_hash(self):
        evidence = {"c_compilers": {"rsa": {"executable": {"sha256": HASH}, "version": "clang pinned",
            "resource_headers": [{"path": "/tool/include/stdint.h", "sha256": HASH}],
            "probe_target_flags": ["--target=wasm64-unknown-unknown"], "effective_cflags": ["-O3"],
            "package_build_script": {"path": "/product/build.rs", "sha256": HASH}}}}
        file = self.root / "crypto-bench.c-toolchains.json"
        file.write_text(json.dumps(evidence))
        before = self.context(suite="crypto")
        evidence["c_compilers"]["rsa"]["package_build_script"]["sha256"] = "d" * 64
        file.write_text(json.dumps(evidence))
        self.assertEqual(before, self.context(suite="crypto"))
        evidence["c_compilers"]["rsa"]["resource_headers"][0]["sha256"] = "e" * 64
        file.write_text(json.dumps(evidence))
        self.assertNotEqual(before, self.context(suite="crypto"))

    def test_workload_hash_excludes_product_and_unrelated_suite(self):
        host = self.root / "benches/rrt/host/load.mjs"
        host.parent.mkdir(parents=True)
        host.write_text("const roots = 18000;\n")
        product = self.root / "cdk-rsx/crates/cdk-rsx-reactor/src/lib.rs"
        product.parent.mkdir(parents=True)
        product.write_text("fn implementation() {}\n")
        before = runner.workload_hash(self.root, "heavy16")
        product.write_text("fn implementation() { improved(); }\n")
        unrelated = self.root / "benches/minima/run.mjs"
        unrelated.parent.mkdir(parents=True)
        unrelated.write_text("unrelated code\n")
        self.assertEqual(before, runner.workload_hash(self.root, "heavy16"))
        host.write_text("const roots = 17000;\n")
        self.assertNotEqual(before, runner.workload_hash(self.root, "heavy16"))

    def test_lifecycle_entrypoints_do_not_change_benchmark_workloads(self):
        pocketic = self.root / "tests/pocketic"
        pocketic.mkdir(parents=True)
        before = {suite: runner.workload_hash(self.root, suite) for suite in runner.CONFIG["suites"]}
        for name in ("sdk-lifecycle.mjs", "candid-lifecycle.mjs"):
            (pocketic / name).write_text("// standalone lifecycle check\n")
        for suite, expected in before.items():
            with self.subTest(suite=suite):
                self.assertEqual(expected, runner.workload_hash(self.root, suite))

        (pocketic / "session.mjs").write_text("// shared benchmark session helper\n")
        for suite, expected in before.items():
            with self.subTest(suite=suite):
                self.assertNotEqual(expected, runner.workload_hash(self.root, suite))

    def test_exact_base_uses_shared_host_but_keeps_its_compiled_fixture_inputs(self):
        baseline = self.root / "frozen"
        host_path = "tests/pocketic/session.mjs"
        fixture_path = "benches/rrt/canister/src/lib.rs"
        for root, host in ((self.root, "new host"), (baseline, "old host")):
            (root / host_path).parent.mkdir(parents=True)
            (root / host_path).write_text(host)
            (root / fixture_path).parent.mkdir(parents=True)
            (root / fixture_path).write_text("same canister fixture")
        candidate = runner.workload_hash(self.root, "heavy16")
        self.assertEqual(runner.workload_files(self.root, "heavy16"),
                         {self.root / fixture_path, self.root / host_path})
        self.assertNotEqual(candidate, runner.workload_hash(baseline, "heavy16"))
        self.assertEqual(candidate, runner.workload_hash(baseline, "heavy16", self.root))
        (baseline / fixture_path).write_text("different canister fixture")
        self.assertNotEqual(candidate, runner.workload_hash(baseline, "heavy16", self.root))

    def test_actual_measurement_adapter_is_in_context_not_product_sources(self):
        value = self.context()
        self.assertEqual(value["workload"]["adapterSha256"], runner.sha(runner.__file__))

    def test_locked_host_dependencies_are_part_of_workload(self):
        for suite, directory in (("heavy16", "benches/rrt"), ("heavy16", "tests/pocketic"),
                                 ("crypto", "tests/pocketic"), ("compression", "tests/pocketic"),
                                 ("collections", "tests/pocketic")):
            for name in ("package.json", "package-lock.json"):
                with self.subTest(suite=suite, directory=directory, name=name):
                    path = self.root / directory / name
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text('{"version": "first"}')
                    before = runner.workload_hash(self.root, suite)
                    path.write_text('{"version": "second"}')
                    self.assertNotEqual(before, runner.workload_hash(self.root, suite))


class CryptoCoverage(unittest.TestCase):
    def test_existing_four_cases_keep_their_full_population(self):
        cases = ("sha256-optimized", "blake3-selected", "chachapoly-seal-fresh", "ed25519.verify")
        self.assertEqual(runner.CONFIG["crypto"], {
            "cases": list(cases), "sizes": [256], "batches": [100], "patterns": ["valid"],
            "inputs": ["distinct"], "contexts": ["fresh-message"], "samples": 2})

    def test_partial_or_missing_current_registry_cannot_skip_pq(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            host = root / "host"
            self.assertEqual(runner.crypto_groups(root, host), [])
            with self.assertRaisesRegex(ValueError, "Incomplete PQ"):
                runner.crypto_groups(root, root)
            manifest = root / runner.CRYPTO_ROOT / "mldsa/Cargo.toml"
            manifest.parent.mkdir(parents=True)
            manifest.touch()
            with self.assertRaisesRegex(ValueError, "Incomplete PQ"):
                runner.crypto_groups(root, host)
        with patch.dict(runner.CONFIG, cryptoPq=runner.CONFIG["cryptoPq"][1:]):
            with self.assertRaisesRegex(ValueError, "Missing required"):
                runner.crypto_groups(runner.REPOSITORY_ROOT, runner.REPOSITORY_ROOT)

    def test_pq_algorithms_require_their_own_measurements(self):
        cases = {case for group in runner.CONFIG["cryptoPq"] for case in group["cases"]}
        for crate, required in {**runner.PQ_CASES, "hash": runner.KECCAK_CASES}.items():
            path = runner.CRYPTO_ROOT + crate + ("/src/keccak.rs" if crate == "hash" else "/src/lib.rs")
            self.assertEqual(runner.crypto_uncovered([path], {"cases": cases}, new_crates={crate}), [])
            for case in required:
                self.assertEqual(runner.crypto_uncovered([path], {"cases": cases - {case}}, new_crates={crate}), [path])
        for path in ("mldsa/src/new_method.rs", "slhdsa/src/sign.rs", "mldsa/src/verify/pair.rs",
                     "lean-sphincs/src/sign.rs", "xwing/Cargo.toml"):
            full = runner.CRYPTO_ROOT + path
            self.assertEqual(runner.crypto_uncovered([full], {"cases": cases}), [full])
        verifier = runner.CRYPTO_ROOT + "slhdsa/src/lib.rs"
        self.assertEqual(runner.crypto_uncovered([verifier], {"cases": cases}), [])
        self.assertEqual(runner.crypto_uncovered([verifier], {"cases": cases - runner.PQ_CASES["slhdsa"]}),
                         [verifier])

    def test_existing_pq_consumers_can_follow_an_exact_hash_version_bump(self):
        before = '[package]\nversion="0.1.0"\n[dependencies.cdk-rsx-crypto-hash]\nversion="=0.1.0"\npath="../hash"'
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            crates = ("lean-sphincs", "lean-xmss", "mldsa", "slhdsa")
            paths = [runner.CRYPTO_ROOT + crate + "/Cargo.toml" for crate in crates]
            for path in paths:
                (root / path).parent.mkdir(parents=True)
                (root / path).write_text(before.replace("0.1.0", "0.1.1"))
            existing = "\n".join(runner.CRYPTO_ROOT + crate for crate in crates)
            with patch.object(runner, "changed_files", return_value=paths), \
                    patch.object(subprocess, "check_output", side_effect=[existing] + [before] * len(paths)):
                runner.require_crypto_coverage(root, "base")
            (root / paths[0]).write_text(before + '\nfeatures=["extra"]')
            with patch.object(runner, "changed_files", return_value=paths[:1]), \
                    patch.object(subprocess, "check_output", side_effect=[existing, before]):
                with self.assertRaisesRegex(ValueError, "lean-sphincs/Cargo.toml"):
                    runner.require_crypto_coverage(root, "base")

    def test_version_bumps_do_not_hide_dependency_or_feature_changes(self):
        before = '[package]\nversion="0.1.0"\n[dependencies.cdk-rsx-crypto-hash]\nversion="=0.1.0"\npath="../hash"'
        after = before.replace("0.1.0", "0.1.1")
        self.assertEqual(runner.hash_manifest(before), runner.hash_manifest(after))
        for changed in (after + '\nfeatures=["extra"]', after.replace('=0.1.1', '0.1.1'),
                        after.replace('../hash', '../another')):
            self.assertNotEqual(runner.hash_manifest(before), runner.hash_manifest(changed))

    def test_keccak_exports_do_not_hide_unrelated_hash_changes(self):
        before = "mod keccak;\npub use keccak::{Keccak256};\nmod sha256;\n"
        after = "pub mod keccak;\npub use keccak::{Keccak256, Shake256};\nmod sha256;\n"
        self.assertEqual(runner.outside_keccak(before), runner.outside_keccak(after))
        self.assertNotEqual(runner.outside_keccak(before), runner.outside_keccak(after.replace("sha256", "sha512")))

    def test_additive_cases_preserve_only_the_original_fixture(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            cases = root / "benches/crypto/cases/src"
            cases.mkdir(parents=True)
            lib = cases / "lib.rs"
            lib.write_text("mod hash;\n    out.extend(hash::cases());\n")
            prior = runner.workload_hash(root, "crypto")
            original = runner.original_crypto_hash(root, root)
            lib.write_text("mod pq_verify;\n" + lib.read_text() + "    out.extend(pq_verify::cases());\n")
            (cases / "pq_verify.rs").write_text("new fixture")
            self.assertEqual(original, runner.original_crypto_hash(root, root))
            self.assertNotEqual(prior, runner.workload_hash(root, "crypto"))
            full = runner.workload_hash(root, "crypto")
            (cases / "slhdsa-sigver-337.kat").write_bytes(b"vector")
            self.assertNotEqual(full, runner.workload_hash(root, "crypto"))
            self.assertEqual(original, runner.original_crypto_hash(root, root))
            lib.write_text(lib.read_text().replace("hash::cases", "hash::other_cases"))
            self.assertNotEqual(original, runner.original_crypto_hash(root, root))

    def test_unrelated_algorithm_and_same_crate_primitive_are_explicitly_uncovered(self):
        paths = ["cdk-rsx/crates/crypto/rsa/src/lib.rs", "cdk-rsx/crates/crypto/hash/src/keccak.rs",
                 "cdk-rsx/crates/crypto/symmetric/src/ascon.rs",
                 "cdk-rsx/crates/crypto/curves/src/x25519.rs"]
        self.assertEqual(runner.crypto_uncovered(paths), sorted(paths))

    def test_mixed_algorithm_sources_require_coverage_instead_of_unrelated_timings(self):
        for path in ("hash/src/lib.rs", "symmetric/src/aead.rs", "curves/Cargo.toml"):
            full = "cdk-rsx/crates/crypto/" + path
            self.assertEqual(runner.crypto_uncovered([full]), [full])

    def test_explicit_single_algorithm_screen_inputs_are_admitted(self):
        self.assertEqual(runner.crypto_uncovered([
            "cdk-rsx/crates/crypto/hash/src/sha256.rs",
            "cdk-rsx/crates/crypto/curves/src/ed25519.rs",
            "cdk-rsx/crates/crypto/vendor/blake3/src/lib.rs"]), [])
        self.assertEqual(runner.crypto_uncovered(["cdk-rsx/crates/crypto/hash/src/sha256.rs"],
                         {"cases": ["blake3-selected"]}), ["cdk-rsx/crates/crypto/hash/src/sha256.rs"])

    def test_docs_and_test_only_changes_do_not_claim_missing_product_measurements(self):
        self.assertEqual(runner.crypto_uncovered([
            "cdk-rsx/crates/crypto/README.md", "cdk-rsx/crates/crypto/hash/tests/vectors/sha256.txt",
            "cdk-rsx/crates/crypto/hash/docs/sha256.md", "cdk-rsx/crates/cdk-rsx-wire/src/lib.rs"]), [])

    def test_old_layout_and_deleted_sources_are_still_admitted_conservatively(self):
        self.assertEqual(runner.crypto_uncovered(["cdk-rsx/ver1/crates/crypto/rsa/src/lib.rs"]),
                         ["cdk-rsx/crates/crypto/rsa/src/lib.rs"])

    def test_changed_files_include_dirty_and_untracked_work_not_only_commit_diff(self):
        calls = []
        def git(command, **kwargs):
            calls.append(command)
            if command[1] == "ls-tree":
                return ""
            return (b"cdk-rsx/crates/crypto/rsa/src/deleted.rs\0" if command[1] == "diff" else
                    b"cdk-rsx/crates/crypto/hash/src/new.rs\0")
        with patch.object(runner.subprocess, "check_output", side_effect=git):
            with self.assertRaisesRegex(ValueError, "coverage is blocked"):
                runner.require_crypto_coverage(Path("/source"), BASE)
        self.assertIn(BASE, calls[0])
        self.assertIn("--no-renames", calls[0])
        self.assertEqual(calls[1][1], "ls-files")


class BaselineExecution(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.output = self.root / "output"
        self.output.mkdir()
        self.args = argparse.Namespace(compare_base=BASE, history="github", repository=runner.CONFIG["repository"],
            suite="heavy16", build_jobs=2, cargo_home=self.root / "cargo", target_dir=self.root / "target",
            clang=None, clang_resource_dir=None)
        self.report = payload()

    def execute(self, lookup=None, execute=None):
        runner.complete_comparison(self.report, self.args, self.root, self.output, self.root / "pocket-ic", {},
                                   lookup=lookup, execute=execute)

    def heavy16_payload(self, tree, commit):
        report = payload(commit)
        digest = runner.workload_hash(tree, "heavy16", self.root)
        report.update(workloadSha256=digest, ledgerSha256=runner.sha(tree / runner.HEAVY16_LEDGER))
        report["context"]["workload"]["definitionSha256"] = digest
        return report

    def heavy16_pair(self):
        # Reconstruct the reviewed predecessor without requiring Git history in CI.
        head = self.root / runner.HEAVY16_LEDGER
        head.parent.mkdir(parents=True)
        head.write_bytes((runner.REPOSITORY_ROOT / runner.HEAVY16_LEDGER).read_bytes())
        self.assertEqual(runner.sha(head), runner.STORE_LEDGER)
        old = head.read_bytes()
        for current, prior in (
                (b"Prepare<Envelope<'_>, CommitToken>", b"Prepare<Envelope<'_>>"),
                (b"Commit<Envelope<'_>, CommitToken>", b"Commit<Envelope<'_>>"),
                (b"plan: Self::Plan, _: &CommitToken", b"plan: Plan, _: u64, _: &CommitToken"),
                (b"Prepare<MaintenanceAction, CommitToken>", b"Prepare<MaintenanceAction>"),
                (b"Commit<MaintenanceAction, CommitToken>", b"Commit<MaintenanceAction>"),
                (b"_: Self::Plan, _: &CommitToken", b"_: (), _: u64, _: &CommitToken")):
            self.assertEqual(old.count(current), 1)
            old = old.replace(current, prior)
        base = self.root / "base" / runner.HEAVY16_LEDGER
        base.parent.mkdir(parents=True)
        base.write_bytes(old)
        self.assertEqual(runner.sha(base), runner.PREVIOUS_LEDGER)
        self.report = self.heavy16_payload(self.root, HEAD)
        return self.heavy16_payload(self.root / "base", BASE)

    def test_rechain_signature_migration_measures_both_workloads_and_keeps_raw_identities(self):
        before = self.heavy16_pair()
        self.report["rows"][0]["metrics"]["instructions"] = "102"
        @contextmanager
        def snapshot(*args):
            yield self.root / "base"
        def launch(command, **kwargs):
            destination = Path(command[command.index("--output") + 1])
            destination.mkdir()
            (destination / "report.json").write_text(json.dumps(before))
        with patch.object(runner.impact_tools, "snapshot", snapshot), \
             patch.object(runner, "link_environment"), \
             patch.object(runner, "definition_only_change", return_value=True):
            self.execute(lookup=lambda *args: None, execute=launch)
        self.assertEqual(self.report["baseline"]["origin"], "measured")
        comparison = self.report["comparison"]
        self.assertEqual(comparison["rows"][0]["deltaPercent"]["instructions"], "2")
        self.assertNotEqual(before["workloadSha256"], self.report["workloadSha256"])
        for label, report in (("base", before), ("head", self.report)):
            self.assertEqual(comparison["rechainSignatures"][label],
                             {key: report[key] for key in ("workloadSha256", "ledgerSha256")})
            self.assertEqual(report["context"]["workload"]["definitionSha256"], report["workloadSha256"])

    def test_rechain_signature_migration_refuses_changed_work_context_and_provenance(self):
        before = self.heavy16_pair()
        for path, replacement in (
                (("work", "steps"), 593999), (("rows", 0, "workSha256"), "d" * 64),
                (("context", "target"), "wasm32"), (("context", "workload", "definitionSha256"), HASH),
                (("ledgerSha256",), HASH), (("sourceCommit",), HEAD)):
            altered = copy.deepcopy(before)
            obj = altered
            for name in path[:-1]:
                obj = obj[name]
            obj[path[-1]] = replacement
            with self.subTest(path=path), self.assertRaises(ValueError):
                self.execute(lookup=lambda *args: {"task": {"benchmark": altered}, "path": "fixture"})

    def test_rechain_signature_migration_refuses_other_ledger_or_fixture_edits_on_either_side(self):
        before = self.heavy16_pair()
        for tree, report in ((self.root / "base", before), (self.root, self.report)):
            for name in (runner.HEAVY16_LEDGER, "benches/rrt/canister/src/other.rs"):
                fixture = tree / name
                original = fixture.read_bytes() if fixture.exists() else None
                fixture.write_bytes((original or b"") + b"// changed\n")
                altered = self.heavy16_payload(tree, report["sourceCommit"])
                with self.subTest(tree=tree, name=name), patch.dict(report, altered), \
                     self.assertRaisesRegex(ValueError, "Unmatched workload"):
                    self.execute(lookup=lambda *args: {"task": {"benchmark": before}, "path": "fixture"})
                if original is None:
                    fixture.unlink()
                else:
                    fixture.write_bytes(original)

    def test_same_heavy16_ledger_compares_directly_without_signature_projection(self):
        self.heavy16_pair()
        before = self.heavy16_payload(self.root, BASE)
        self.execute(lookup=lambda *args: {"task": {"benchmark": before}, "path": "fixture"})
        self.assertNotIn("rechainSignatures", self.report["comparison"])
        self.assertEqual(self.report["comparison"]["status"], "passed")

    def test_rechain_signature_migration_rechecks_candidate_before_projection(self):
        before = self.heavy16_pair()
        (self.root / runner.HEAVY16_LEDGER).write_text("stale checkout")
        with self.assertRaisesRegex(ValueError, "candidate workload"):
            self.execute(lookup=lambda *args: {"task": {"benchmark": before}, "path": "fixture"})

    def test_crypto_introduction_compares_all_original_samples_and_keeps_new_rows(self):
        self.args.suite = "crypto"
        self.report.update(suite="crypto", originalCryptoSha256=HASH)
        originals = runner.crypto_ids([runner.CONFIG["crypto"]])
        added = runner.crypto_ids(runner.CONFIG["cryptoPq"])
        row = self.report["rows"][0]
        self.report["rows"] = [dict(row, id=name) for name in sorted(originals)]
        before = copy.deepcopy(self.report)
        before["sourceCommit"] = BASE
        self.report["workloadSha256"] = "e" * 64
        self.report["context"]["workload"]["pq"] = runner.CONFIG["cryptoPq"]
        self.report["work"]["pq"] = [{"plannedRows": len(g["cases"]), "measuredRows": len(g["cases"])}
                                     for g in runner.CONFIG["cryptoPq"]]
        self.report["rows"].extend(dict(row, id=name) for name in sorted(added))

        def lookup(*args):
            return {"task": {"benchmark": before}, "path": "fixture"}

        self.execute(lookup=lookup)
        result = self.report["comparison"]
        self.assertEqual({r["id"] for r in result["rows"]}, originals)
        self.assertEqual(set(result["newBaselineRows"]), added)
        self.assertEqual(len(self.report["rows"]), len(originals) + len(added))
        self.report["rows"][0]["workSha256"] = "f" * 64
        with self.assertRaisesRegex(ValueError, "Logical results"):
            self.execute(lookup=lookup)
        self.report["rows"][0]["workSha256"] = HASH
        omitted = self.report["rows"].pop()
        with self.assertRaisesRegex(ValueError, "population"):
            self.execute(lookup=lookup)
        self.report["rows"].append(omitted)
        count = self.report["work"]["pq"].pop()
        with self.assertRaisesRegex(ValueError, "counts"):
            self.execute(lookup=lookup)
        self.report["work"]["pq"].append(count)
        before["originalCryptoSha256"] = "f" * 64
        with self.assertRaisesRegex(ValueError, "Unmatched workload"):
            self.execute(lookup=lookup)

        # A successor must compare all PQ rows, even when only one result changed.
        before = copy.deepcopy(self.report)
        before["sourceCommit"] = BASE
        before["rows"][-1]["workSha256"] = "f" * 64
        with self.assertRaisesRegex(ValueError, "Logical results"):
            self.execute(lookup=lookup)

    def test_same_commit_control_reuses_exact_candidate_and_performs_no_lookup_or_build(self):
        self.args.compare_base = HEAD
        with patch.object(runner.result_tools, "lookup_baseline", side_effect=AssertionError("lookup")), \
             patch.object(runner.impact_tools, "snapshot", side_effect=AssertionError("snapshot")):
            self.execute()
        self.assertEqual(self.report["baseline"]["origin"], "same-commit-candidate")
        self.assertEqual(self.report["comparison"]["status"], "passed")

    def test_exact_history_result_avoids_base_execution(self):
        calls = []
        def lookup(repository, commit, task_id, context, destination):
            calls.append((repository, commit, task_id, context))
            return {"runId": 12, "task": {"benchmark": payload(BASE)}, "path": "/owned/history/results.json"}
        with patch.object(runner.impact_tools, "snapshot", side_effect=AssertionError("snapshot")):
            self.execute(lookup=lookup)
        self.assertEqual(calls[0][1:3], (BASE, "benchmark:heavy16"))
        self.assertEqual(self.report["baseline"]["runId"], 12)

    def test_registry_named_benchmark_task_is_found_in_common_local_history(self):
        folder = self.root / "tmp/tests/clean-base"
        folder.mkdir(parents=True)
        value = runner.result_tools.document({"source": {"commit": BASE, "clean": True},
            "sourceUnchanged": True, "tasks": [{"id": "benchmark:heavy16", "suite": "benchmark",
            "status": "passed", "benchmark": payload(BASE)}]}, base=BASE, tested=BASE)
        (folder / "results.json").write_text(json.dumps(value))
        self.args.history = "local"
        with patch.object(runner.impact_tools, "snapshot", side_effect=AssertionError("snapshot")):
            self.execute()
        self.assertEqual(self.report["baseline"]["origin"], "local")
        self.assertEqual(self.report["comparison"]["status"], "passed")

    def test_ci_never_opts_into_dirty_comparison(self):
        self.report = dirty_payload()
        with patch.dict(os.environ, {"GITHUB_ACTIONS": "true"}), self.assertRaisesRegex(ValueError, "Dirty"):
            self.execute(lookup=lambda *args: self.fail("must not fetch history"))

    def test_local_dirty_candidate_compares_with_clean_history_without_qualifying_commit(self):
        self.report = dirty_payload()
        self.report["rows"][0]["metrics"]["instructions"] = "110"
        def lookup(*args):
            return {"task": {"benchmark": payload(BASE)}, "path": "/owned/history/results.json"}
        with patch.dict(os.environ, {"GITHUB_ACTIONS": "false"}):
            self.execute(lookup=lookup)
        self.assertEqual(self.report["comparison"]["status"], "warning")
        self.assertEqual(self.report["comparison"]["sourceScope"], "local-working-tree")
        self.assertIs(self.report["comparison"]["qualifiesSource"], False)
        self.assertIs(self.report["sourceClean"], False)
        self.assertEqual(self.report["sourceCommitKind"], "head-with-local-changes")

    def test_changed_local_source_still_refuses_comparison(self):
        self.report = dirty_payload()
        self.report["sourceUnchanged"] = False
        self.report["sourceAfter"]["trackedDiffSha256"] = "e" * 64
        with patch.dict(os.environ, {"GITHUB_ACTIONS": "false"}), self.assertRaisesRegex(ValueError, "source changed"):
            self.execute(lookup=lambda *args: self.fail("must not fetch history"))

    def test_dirty_head_base_measures_clean_snapshot_instead_of_reusing_candidate(self):
        self.report = dirty_payload()
        self.args.compare_base, self.args.history = HEAD, "none"
        frozen = self.root / "frozen"
        frozen.mkdir()
        @contextmanager
        def snapshot(source, revision):
            self.assertEqual(revision, HEAD)
            yield frozen
        def launch(command, **kwargs):
            destination = Path(command[command.index("--output") + 1])
            destination.mkdir()
            (destination / "report.json").write_text(json.dumps(payload(HEAD)))
        with patch.dict(os.environ, {"GITHUB_ACTIONS": "false"}), \
             patch.object(runner.impact_tools, "snapshot", snapshot), \
             patch.object(runner, "workload_hash", return_value=HASH), \
             patch.object(runner, "link_environment"):
            self.execute(execute=launch)
        self.assertEqual(self.report["baseline"]["origin"], "measured")
        self.assertEqual(self.report["comparison"]["sourceScope"], "local-working-tree")

    def test_history_miss_measures_exact_snapshot_with_no_recursive_compare(self):
        frozen = self.root / "frozen"
        frozen.mkdir()
        @contextmanager
        def snapshot(source, revision):
            self.assertEqual(revision, BASE)
            yield frozen
        def launch(command, **kwargs):
            self.assertNotIn("--compare-base", command)
            self.assertEqual(command[command.index("--source-root") + 1], str(frozen))
            self.assertEqual(command[command.index("--measurement-root") + 1], str(self.root))
            self.assertEqual(command[command.index("--target-dir") + 1], str(self.args.target_dir))
            destination = Path(command[command.index("--output") + 1])
            destination.mkdir()
            (destination / "report.json").write_text(json.dumps(payload(BASE)))
        with patch.object(runner.impact_tools, "snapshot", snapshot), \
             patch.object(runner, "workload_hash", return_value=HASH), \
             patch.object(runner, "link_environment") as links:
            self.execute(lookup=lambda *args: None, execute=launch)
        links.assert_called_once()
        self.assertEqual(self.report["baseline"]["origin"], "measured")
        self.assertEqual(self.report["comparison"]["status"], "passed")

    def test_measured_base_is_kept_locally_and_reused_only_for_the_same_context(self):
        frozen = self.root / "frozen"
        frozen.mkdir()
        @contextmanager
        def snapshot(source, revision):
            yield frozen
        runs = []
        def launch(command, **kwargs):
            runs.append(command)
            destination = Path(command[command.index("--output") + 1])
            destination.mkdir()
            (destination / "report.json").write_text(json.dumps(payload(BASE)))
        def measure():
            self.report = dirty_payload()
            self.output = self.root / f"output-{len(runs)}-{self.report['context']['target']}"
            self.output.mkdir()
            with patch.dict(os.environ, {"GITHUB_ACTIONS": "false"}), \
                 patch.object(runner.impact_tools, "snapshot", snapshot), \
                 patch.object(runner, "workload_hash", return_value=HASH), \
                 patch.object(runner, "link_environment"):
                self.execute(lookup=lambda *args: None, execute=launch)
        measure()
        self.assertEqual((len(runs), self.report["baseline"]["origin"]), (1, "measured"))
        measure()
        self.assertEqual((len(runs), self.report["baseline"]["origin"]), (1, "local-cache"))
        self.assertEqual(self.report["comparison"]["status"], "passed")
        saved = Path(self.report["baseline"]["path"])
        self.assertEqual(saved.parent, self.root / "tmp/benchmark-baselines/heavy16")
        self.assertTrue(saved.name.startswith(BASE + "-"))
        # A different compiler, runtime or workload never matches a kept base.
        original = dirty_payload
        def other():
            value = original()
            value["context"]["target"] = "wasm32-unknown-unknown"
            return value
        with patch.object(sys.modules[__name__], "dirty_payload", other), \
             self.assertRaisesRegex(ValueError, "Unmatched workload, context"):
            measure()
        self.assertEqual(len(runs), 2)

    def test_hosted_runs_ignore_a_kept_local_base(self):
        report = payload()
        path = runner.cached_baseline_path(self.root, BASE, report)
        runner.save_cached_baseline(path, payload(BASE))
        self.assertEqual(runner.cached_baseline(path, BASE)["sourceCommit"], BASE)
        self.assertIsNone(runner.cached_baseline(path, HEAD))
        @contextmanager
        def snapshot(*args):
            raise RuntimeError("measured")
            yield
        with patch.dict(os.environ, {"GITHUB_ACTIONS": "true"}), \
             patch.object(runner.impact_tools, "snapshot", snapshot), \
             self.assertRaisesRegex(RuntimeError, "measured"):
            self.execute(lookup=lambda *args: None)

    def test_history_none_still_measures_base_instead_of_calling_missing_success(self):
        self.args.history = "none"
        @contextmanager
        def snapshot(*args):
            yield self.root
        def launch(*args, **kwargs):
            kwargs["stdout"].write("baseline sandbox diagnostic\n")
            raise subprocess.CalledProcessError(1, args[0])
        with patch.object(runner.impact_tools, "snapshot", snapshot), \
             patch.object(runner, "workload_hash", return_value=HASH), \
             patch.object(runner, "link_environment"), \
             patch.object(runner.sys, "stderr", new_callable=io.StringIO) as diagnostics, \
             self.assertRaises(subprocess.CalledProcessError):
            self.execute(execute=launch)
        self.assertIn("baseline sandbox diagnostic", diagnostics.getvalue())
        self.assertNotIn("comparison", self.report)

    def test_definition_only_new_baseline_has_no_fabricated_delta(self):
        @contextmanager
        def snapshot(*args):
            yield self.root
        with patch.object(runner.impact_tools, "snapshot", snapshot), \
             patch.object(runner, "workload_hash", return_value="e" * 64), \
             patch.object(runner, "definition_only_change", return_value=True), \
             patch.object(runner, "link_environment", side_effect=AssertionError("build")):
            self.execute(lookup=lambda *args: None)
        self.assertEqual(self.report["comparison"]["status"], "new-baseline")
        self.assertEqual(self.report["comparison"]["rows"], [])


class SnapshotEnvironment(unittest.TestCase):
    def test_explicit_measurement_binary_owns_its_environment_without_touching_a_viewer(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "cdk-rsx").mkdir()
            (root / "cdk-rsx/Cargo.toml").write_text("[workspace]\n")
            binary = root / "pocket-ic"
            binary.write_bytes(b"synthetic pinned executable")
            identity = {"commit": HEAD, "trackedDiffSha256": runner.hashlib.sha256(b"").hexdigest(), "untracked": {}}
            launched = []
            def stop_at_launch(command, **kwargs):
                launched.append(kwargs["env"])
                raise RuntimeError("synthetic launch boundary")
            arguments = ["benchmark", "--source-root", str(root), "--output", str(root / "result"),
                         "--suite", "heavy16", "--pocket-ic", str(binary)]
            with patch.object(sys, "argv", arguments), \
                 patch.dict(os.environ, {"RRT_PIC_SERVER_URL": "http://owned-viewer.invalid",
                                         "LD_LIBRARY_PATH": "/ambient/libraries",
                                         "POCKET_IC_LIBRARY_PATH": "/explicit/local/libraries",
                                         "GH_TOKEN": "fixture-token", "GITHUB_TOKEN": "fixture-token"}), \
                 patch.object(runner, "source_identity", return_value=identity), \
                 patch.object(runner, "sha", return_value=runner.CONFIG["pocketIcSha256"]), \
                 patch.object(runner, "workload_hash", return_value=HASH), \
                 patch.object(runner.subprocess, "check_output", return_value=HEAD), \
                 patch.object(runner.subprocess, "run", side_effect=stop_at_launch):
                with self.assertRaisesRegex(RuntimeError, "synthetic launch boundary"):
                    runner.main()
                self.assertEqual(os.environ["RRT_PIC_SERVER_URL"], "http://owned-viewer.invalid")
                self.assertEqual(os.environ["GH_TOKEN"], "fixture-token")
            self.assertEqual(len(launched), 1)
            self.assertNotIn("RRT_PIC_SERVER_URL", launched[0])
            self.assertNotIn("LD_LIBRARY_PATH", launched[0])
            self.assertNotIn("POCKET_IC_LIBRARY_PATH", launched[0])
            self.assertNotIn("GH_TOKEN", launched[0])
            self.assertNotIn("GITHUB_TOKEN", launched[0])

    def test_crypto_reuses_owned_wire_output_and_falls_back_to_the_selected_checkout(self):
        for produced, historical in ((True, False), (False, True), (False, False)):
            with self.subTest(produced=produced, historical=historical), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                sdk = root / "cdk-rsx"
                (sdk / "tools").mkdir(parents=True)
                (sdk / "Cargo.toml").write_text("[workspace]\n")
                archived_exporter = sdk / "tools/wire_runtime.py"
                if historical:
                    archived_exporter.touch()
                binary = root / "pocket-ic"
                binary.touch()
                result = root / "result"
                crypto_builder = str(root / "benches/crypto/build.py")
                tool = str(result / "artifact/crypto-bench.wasm-tool")
                launches = []

                def launch(command, *, cwd, env, check):
                    actual = command[5:]
                    runtime = Path(env["CDK_RSX_WIRE_RUNTIME"])
                    if actual[1:2] == [crypto_builder] and produced:
                        runtime.parent.mkdir()
                        runtime.touch()
                        runtime.with_name("wire-codec.mjs").touch()
                    launches.append(actual)
                    if actual[0] == "node":
                        raise RuntimeError("synthetic measurement boundary")

                identity = {"commit": HEAD, "trackedDiffSha256": runner.hashlib.sha256(b"").hexdigest(),
                            "untracked": {}}
                with patch.object(runner, "source_identity", return_value=identity), \
                     patch.object(runner, "sha", return_value=runner.CONFIG["pocketIcSha256"]), \
                     patch.object(runner, "workload_hash", return_value=HASH), \
                     patch.object(runner.subprocess, "check_output", return_value=HEAD), \
                     patch.object(runner.subprocess, "run", side_effect=launch):
                    with self.assertRaisesRegex(RuntimeError, "synthetic measurement boundary"):
                        runner.main(["--source-root", str(root), "--suite", "crypto",
                                     "--output", str(result), "--pocket-ic", str(binary)])
                exporter = [call for call in launches if tool in call]
                if produced:
                    self.assertEqual(exporter, [])
                elif historical:
                    self.assertEqual(exporter, [[sys.executable, str(archived_exporter), "--wasm-tool", tool,
                                                 "--out-dir", str(result / "wire-runtime")]])
                else:
                    self.assertEqual(exporter, [[tool, "wire-runtime-js", str(result / "wire-runtime")]])

    def test_server_installer_scopes_github_authentication_to_the_download(self):
        installer_spec = importlib.util.spec_from_file_location("benchmark_setup", Path(__file__).with_name("setup.py"))
        installer = importlib.util.module_from_spec(installer_spec)
        installer_spec.loader.exec_module(installer)
        output = self.root / "download" / "pocket-ic"
        fixture = b"synthetic pinned executable"
        digest = runner.hashlib.sha256(fixture).hexdigest()
        launched = []

        def launch(command, *, check, env=None):
            launched.append((command[0], os.environ if env is None else env))
            if command[0] == "gh":
                self.assertEqual(command[1:8], ["release", "download", "benchmark-runtime-6a9a75ad", "--repo",
                                                "3V-Interactive/cdk-rsx", "--pattern", "pocket-ic"])
                Path(command[command.index("--output") + 1]).write_bytes(fixture)

        with patch.object(sys, "argv", ["setup", "--output", str(output)]), \
             patch.dict(os.environ, {"GH_TOKEN": "fixture-token", "GITHUB_TOKEN": "fixture-token"}), \
             patch.dict(installer.CONFIG, {"pocketIcSha256": digest}), \
             patch.object(installer.subprocess, "run", side_effect=launch):
            installer.main()
            self.assertEqual(os.environ["GH_TOKEN"], "fixture-token")
            self.assertEqual([name for name, _ in launched], ["nix-store", "gh", str(output)])
            for name in ("GH_TOKEN", "GITHUB_TOKEN"):
                self.assertNotIn(name, launched[0][1])
                self.assertIn(name, launched[1][1])
                self.assertNotIn(name, launched[2][1])
        self.assertEqual(output.read_bytes(), fixture)

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.current, self.frozen = self.root / "current", self.root / "frozen"
        for source in (self.current, self.frozen):
            (source / "cdk-rsx").mkdir(parents=True)
            (source / "cdk-rsx/Cargo.toml").write_text("[workspace]\n")
            (source / "tests/pocketic").mkdir(parents=True)
            (source / "tests/pocketic/package.json").write_text('{"dependencies":{}}')
            (source / "tests/pocketic/package-lock.json").write_text('{}')
        (self.current / "cdk-rsx/.rustup").mkdir()
        (self.current / "tests/pocketic/node_modules").mkdir()
        (self.frozen / ".git/info").mkdir(parents=True)

    def test_only_needed_identical_installations_are_linked(self):
        with patch.object(runner.subprocess, "run", side_effect=AssertionError("no npm")):
            runner.link_environment(self.frozen, self.current, "compression")
        self.assertTrue((self.frozen / "tests/pocketic/node_modules").is_symlink())
        exclusions = (self.frozen / ".git/info/exclude").read_text()
        self.assertIn("/tests/pocketic/node_modules", exclusions)
        self.assertIn("/cdk-rsx/.rustup", exclusions)
        self.assertFalse((self.frozen / "benches/rrt").exists())

    def test_different_lock_is_installed_only_in_private_snapshot(self):
        (self.frozen / "tests/pocketic/package-lock.json").write_text('{"changed":true}')
        with patch.object(runner.subprocess, "run") as launch:
            runner.link_environment(self.frozen, self.current, "compression", {"npm_config_cache": "/owned/cache"})
        self.assertEqual(launch.call_args.args[0], ["npm", "ci", "--ignore-scripts", "--prefix", str(self.frozen / "tests/pocketic")])
        self.assertEqual(launch.call_args.kwargs["env"]["npm_config_cache"], "/owned/cache")
        self.assertFalse((self.current / "tests/pocketic/node_modules").is_symlink())

    def test_private_environment_links_keep_the_frozen_git_source_clean(self):
        (self.current / ".gitignore").write_text(".rustup/\nnode_modules/\n")
        subprocess.run(["git", "init", "--quiet", str(self.current)], check=True)
        subprocess.run(["git", "add", "."], cwd=self.current, check=True)
        subprocess.run(["git", "-c", "user.name=Tests", "-c", "user.email=tests@example.invalid",
                        "commit", "--quiet", "-m", "baseline"], cwd=self.current, check=True)
        commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=self.current, text=True).strip()
        with runner.impact_tools.snapshot(self.current, commit) as frozen:
            runner.link_environment(frozen, self.current, "compression")
            identity = runner.source_identity(frozen)
            self.assertEqual(identity["commit"], commit)
            self.assertEqual(identity["untracked"], {})
            self.assertEqual(identity["trackedDiffSha256"], runner.hashlib.sha256(b"").hexdigest())

    def test_escaping_local_dependency_is_refused(self):
        (self.frozen / "tests/pocketic/package.json").write_text('{"dependencies":{"bad":"file:../../../../outside"}}')
        with self.assertRaisesRegex(ValueError, "escapes"):
            runner.link_environment(self.frozen, self.current, "compression")


if __name__ == "__main__":
    unittest.main()
