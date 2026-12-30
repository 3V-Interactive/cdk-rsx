#!/usr/bin/env python3
"""Fast build-app contract tests; no Rust compilation or network access required."""

import argparse
import base64
from contextlib import chdir, redirect_stderr, redirect_stdout
import hashlib
import gzip
import importlib.util
import io
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import tomllib
import unittest
from unittest.mock import patch


SPEC = importlib.util.spec_from_file_location("build_app", Path(__file__).resolve().parents[2] / "cdk-rsx/tools/build-app.py")
builder = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(builder)
REAL_RUN = builder.run
TEST_TMP = Path(os.environ.get("TMPDIR", Path(__file__).resolve().parents[2] / "tests/tmp")).resolve()
TEST_TMP.mkdir(parents=True, exist_ok=True)


def package(name, manifest, *, library="public_api", crate_types=None):
    return {
        "id": f"path+file://{manifest.parent}#{name}@0.1.0",
        "name": name,
        "version": "0.1.0",
        "source": None,
        "manifest_path": str(manifest),
        "targets": [{"name": library, "kind": crate_types or ["cdylib", "rlib"],
                     "crate_types": crate_types or ["cdylib", "rlib"],
                     "src_path": str(manifest.parent / "src/lib.rs")}],
    }


def metadata(*packages, defaults=None):
    return {
        "packages": list(packages),
        "workspace_members": [p["id"] for p in packages],
        "workspace_default_members": [p["id"] for p in packages] if defaults is None else defaults,
        "workspace_root": str(Path(packages[0]["manifest_path"]).parent),
        "resolve": {"nodes": [{"id": p["id"], "features": [], "dependencies": []} for p in packages]},
    }


def artifact_message(app, *filenames, features=()):
    return {
        "reason": "compiler-artifact",
        "package_id": app["id"],
        "target": app["targets"][0],
        "filenames": list(map(str, filenames)),
        "features": list(features),
        "profile": {"opt_level": "3", "debuginfo": 0, "debug_assertions": False},
    }


class MetadataTests(unittest.TestCase):
    def setUp(self):
        self.workspace = Path("/workspace with spaces/Cargo.toml")
        self.first = package("hyphenated-app", self.workspace.parent / "first/Cargo.toml", library="unrelated_library")
        self.second = package("another-app", self.workspace.parent / "second/Cargo.toml")
        self.data = metadata(self.first, self.second)

    def test_workspace_package_selects_independently_named_library(self):
        app, library = builder.select_package(self.data, self.workspace, "hyphenated-app")
        self.assertEqual(app["id"], self.first["id"])
        self.assertEqual(library["name"], "unrelated_library")

    def test_direct_manifest_selects_member_even_with_multiple_defaults(self):
        app, _ = builder.select_package(self.data, Path(self.second["manifest_path"]), None)
        self.assertEqual(app["id"], self.second["id"])

    def test_workspace_accepts_one_default_member(self):
        self.data["workspace_default_members"] = [self.second["id"]]
        app, _ = builder.select_package(self.data, self.workspace, None)
        self.assertEqual(app["id"], self.second["id"])

    def test_workspace_without_defaults_requires_package(self):
        self.data["workspace_default_members"] = []
        with self.assertRaisesRegex(ValueError, "--package"):
            builder.select_package(self.data, self.workspace, None)

    def test_ambiguous_workspace_lists_choices(self):
        with self.assertRaises(ValueError) as error:
            builder.select_package(self.data, self.workspace, None)
        self.assertIn("--package", str(error.exception))
        self.assertIn("hyphenated-app", str(error.exception))
        self.assertIn("another-app", str(error.exception))

    def test_unknown_package_does_not_fall_back_to_default_or_dependency(self):
        dependency = package("dependency", Path("/registry/dependency/Cargo.toml"))
        self.data["packages"].append(dependency)
        self.data["workspace_default_members"] = [self.first["id"]]
        for requested in ("missing-app", "dependency"):
            with self.subTest(requested=requested), self.assertRaisesRegex(ValueError, "--package"):
                builder.select_package(self.data, self.workspace, requested)

    def test_library_requires_both_native_and_canister_outputs(self):
        for types in (["rlib"], ["cdylib"], ["bin"], ["lib"]):
            with self.subTest(crate_types=types):
                self.first["targets"][0]["crate_types"] = types
                with self.assertRaisesRegex(ValueError, "cdylib.*rlib"):
                    builder.select_package(self.data, self.workspace, "hyphenated-app")

    def test_multiple_cdylib_targets_are_ambiguous(self):
        self.first["targets"].append({"name": "other", "crate_types": ["cdylib", "rlib"]})
        with self.assertRaisesRegex(ValueError, "cdylib.*rlib"):
            builder.select_package(self.data, self.workspace, "hyphenated-app")


class CargoTests(unittest.TestCase):
    def test_artifact_uses_cargo_package_library_and_exact_address(self):
        app = package("hyphenated-app", Path("/app/Cargo.toml"), library="different_library")
        address = Path("/custom cache/host/release/deps/libdifferent_library-987.rlib")
        expected = artifact_message(app, address, address.with_suffix(".rmeta"), features=["selected"])
        dependency = package("dependency", Path("/dependency/Cargo.toml"), library="different_library")
        wrong_target = dict(expected, target={"name": "a_binary"})
        messages = [
            {"reason": "build-finished", "success": True},
            artifact_message(dependency, "/wrong/dependency.rlib"),
            wrong_target,
            expected,
        ]
        path, message = builder.artifact(messages, app["id"], "different_library", ".rlib")
        self.assertEqual(path, address)
        self.assertEqual(message["features"], ["selected"])

    def test_missing_or_ambiguous_artifacts_fail(self):
        app = package("app", Path("/app/Cargo.toml"))
        message = artifact_message(app, "/one/app.wasm")
        for messages in ([], [message, artifact_message(app, "/two/app.wasm")]):
            with self.subTest(messages=messages), self.assertRaisesRegex(ValueError, "one .wasm artifact"):
                builder.artifact(messages, app["id"], "public_api", ".wasm")

    def test_cargo_diagnostics_survive_a_failed_build(self):
        diagnostic = "error[E0425]: cannot find value `missing` in this scope\n  --> src/lib.rs:8:5\n"
        output = "non-JSON progress\n" + json.dumps({
            "reason": "compiler-message", "message": {"rendered": diagnostic},
        }) + "\n" + json.dumps({"reason": "build-finished", "success": False}) + "\n"
        result = subprocess.CompletedProcess(["cargo", "build"], 101, stdout=output)
        stderr = io.StringIO()
        with patch.object(builder, "execute", return_value=result) as run, redirect_stderr(stderr):
            with self.assertRaises(subprocess.CalledProcessError) as error:
                builder.cargo_build(Path("/compiler space/cargo"), ["--features", "alpha,beta gamma"], cwd="/app space", env={"KEEP": "value"})
        self.assertEqual(error.exception.returncode, 101)
        self.assertIn(diagnostic, stderr.getvalue())
        command = run.call_args.args[0]
        self.assertEqual(command[0], "/compiler space/cargo")
        self.assertEqual(command[command.index("--features") + 1], "alpha,beta gamma")
        self.assertIn("--message-format=json-render-diagnostics", command)
        self.assertFalse(run.call_args.kwargs.get("shell", False))

    def test_run_preserves_literal_arguments_environment_and_cwd(self):
        with tempfile.TemporaryDirectory(prefix="build app argv ", dir=TEST_TMP) as folder:
            root = Path(folder)
            dangerous = ["with spaces", "$(touch injected)", "`touch injected`", "; touch injected", "quote'\"value"]
            script = "import json,os,sys; print(json.dumps([sys.argv[1:], os.getcwd(), os.environ['BUILD_APP_SENTINEL']]))"
            with redirect_stderr(io.StringIO()):
                output = builder.run([sys.executable, "-c", script, *dangerous], cwd=root,
                                     env=dict(os.environ, BUILD_APP_SENTINEL="preserved value"), capture=True)
            self.assertEqual(json.loads(output), [dangerous, str(root), "preserved value"])
            self.assertFalse((root / "injected").exists())


class BuildTests(unittest.TestCase):
    """Observe orchestration at its process boundary, without simulating Cargo."""

    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="build app tests ", dir=TEST_TMP)
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.sdk = self.root / "sdk checkout"
        (self.sdk / ".cargo").mkdir(parents=True)
        for relative in ("rust-toolchain.toml", ".cargo/config.toml"):
            (self.sdk / relative).write_text((builder.SDK / relative).read_text())
        for relative in ("tools/build-app.py", "tools/compatibility.py", "tools/env.sh"):
            path = self.sdk / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("fixture production helper: " + relative)
        (self.sdk / "compatibility").mkdir()
        (self.sdk / "compatibility/approved.json").write_text(json.dumps({
            "format": "cdk-rsx-compat-registry-v1", "qualifications": []}))
        (self.sdk / "Cargo.toml").write_text("[workspace]\n")
        (self.sdk / "Cargo.lock").write_text("version = 4\n")
        self.profile = tomllib.loads((self.sdk / ".cargo/config.toml").read_text())["target"][builder.WASM_TARGET]["rustflags"]
        self.toolchain = tomllib.loads((self.sdk / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
        self.manifest = self.root / "app ; $literal 'space'" / "Cargo.toml"
        self.manifest.parent.mkdir()
        self.manifest.write_text("[workspace]\n")
        self.manifest.with_name("Cargo.lock").write_text("version = 4\n")
        self.app = package("hyphenated-app", self.manifest, library="unrelated_library")
        self.output = self.root / "checked artifacts"
        self.host = "x86_64-unknown-linux-gnu"
        self.rustc = str(self.root / "compiler bin" / "rustc")
        self.compiler = f"rustc 1.99.0-nightly\nhost: {self.host}\n"
        objcopy = self.root / f"lib/rustlib/{self.host}/bin/rust-objcopy"
        objcopy.parent.mkdir(parents=True)
        objcopy.write_bytes(b"pinned objcopy fixture")
        self.tool = str(self.root / "native tool bin" / "cdk-rsx-wasm")
        Path(self.tool).parent.mkdir()
        Path(self.tool).write_bytes(b"native preparation tool fixture")
        self.tool_package = package("cdk-rsx-wasm", self.sdk / "Cargo.toml", library="cdk_rsx_wasm", crate_types=["lib"])
        self.tool_package["targets"].append({"name": "cdk-rsx-wasm", "kind": ["bin"], "crate_types": ["bin"],
                                             "src_path": str(self.sdk / "src/main.rs")})
        self.raw_wasm = self.root / "custom target" / "unexpected_filename.wasm"
        self.raw_wasm.parent.mkdir()
        self.raw_wasm.write_bytes(b"raw wasm fixture")
        self.rlib = self.root / "custom target" / "native deps" / "libunrelated_library-123.rlib"
        self.native_features = ["alpha", "beta", "default"]
        self.wasm_features = list(self.native_features)
        self.processes = []
        self.builds = []
        self.drivers = []
        self.fail_driver = False
        self.fail_tool_action = None
        self.compat_context = None
        node_path = self.root / "node bin/node"
        node_path.parent.mkdir()
        node_path.write_bytes(b"Node identity fixture; never executed")
        self.node = {"path": str(node_path), "version": "v24.11.1", "bytes": node_path.stat().st_size,
                     "sha256": hashlib.sha256(node_path.read_bytes()).hexdigest()}
        self.args = argparse.Namespace(
            manifest_path=str(self.manifest), out_dir=str(self.output), package=None,
            name="named artifact ; $literal", features=["alpha,beta", "gamma delta"],
            all_features=True, no_default_features=True, offline=True, locked=True, source_file=[],
            generated_dir=[], debug_artifacts=False, archive_sources=False,
        )
        self.environment = {
            "PATH": os.environ.get("PATH", ""),
            "CARGO_HOME": str(self.root / "cargo cache"),
            "CARGO_TARGET_DIR": str(self.root / "target override"),
            "TMPDIR": str(self.root / "temporary driver"),
            "RUSTUP_HOME": str(self.root / "compiler cache"),
            "CARGO_BUILD_JOBS": "2", "CARGO_INCREMENTAL": "1",
            "CARGO_UNSTABLE_CHECKSUM_FRESHNESS": "false", "CARGO_BUILD_FINGERPRINT": "mtime",
            "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS": "false",
            "CARGO_BUILD_RUSTC_WRAPPER": "untracked",
            "CARGO_TARGET_WASM64_UNKNOWN_UNKNOWN_LINKER": "untracked",
            "BUILD_APP_SENTINEL": "preserved value",
            "RUSTFLAGS": "--cfg hostile_global_flags",
            "CARGO_ENCODED_RUSTFLAGS": "--cfg\x1fhostile_encoded_flags",
            "RUSTUP_TOOLCHAIN": "unrelated-global-compiler",
            "CARGO_BUILD_TARGET": "unrelated-global-target",
            "CARGO_PROFILE_RELEASE_LTO": "false", "CARGO_PROFILE_RELEASE_OPT_LEVEL": "0",
            "CDK_RSX_COMPAT_PACKAGE_ROOTS": '{"unverified":"consumer input"}',
        }
        self.enterContext(patch.object(builder, "SDK", self.sdk))
        self.enterContext(patch.dict(os.environ, self.environment, clear=True))
        self.enterContext(patch.object(builder, "run", side_effect=self.run_process))
        self.enterContext(patch.object(builder, "cargo_build", side_effect=self.cargo_build))
        self.enterContext(redirect_stdout(io.StringIO()))

    def cargo_build(self, cargo, arguments, *, cwd, env, pass_fds=()):
        arguments = list(map(str, arguments))
        self.builds.append((arguments, cwd, dict(env)))
        self.assertTrue(pass_fds)
        if arguments[arguments.index("--package") + 1] == "cdk-rsx-wasm":
            return [{"reason": "compiler-artifact", "package_id": self.tool_package["id"],
                     "target": {"name": "cdk-rsx-wasm"}, "executable": self.tool}]
        if arguments[arguments.index("--target") + 1] in builder.WASM_TARGETS:
            config = Path(arguments[arguments.index("--config") + 1]).read_text()
            self.assertIn('CDK_RSX_COMPAT_PACKAGE_ROOTS = {value = "{}", force = true}', config)
            self.assertNotIn("CDK_RSX_COMPAT_PACKAGE_ROOTS", env)
            self.compat_context = env["CDK_RSX_COMPAT_CONTEXT"]
            return [artifact_message(self.app, self.raw_wasm, features=self.wasm_features)]
        return [
            artifact_message(self.app, self.rlib, self.rlib.with_suffix(".rmeta"), features=self.native_features),
            artifact_message(package("derive", Path("/macro/Cargo.toml")), "/proc macro output/libderive.so"),
            {"reason": "build-script-executed", "linked_paths": ["native=/native library path"]},
        ]

    def test_worktree_toolchain_symlink_uses_physical_compiler_paths(self):
        shared = self.root / "shared compiler"
        shared.mkdir()
        (self.sdk / ".rustup").symlink_to(shared, target_is_directory=True)
        compiler_bin = shared / "bin"
        compiler_bin.mkdir()
        compiler = compiler_bin / "rustc"
        compiler.write_bytes(b"compiler fixture")
        self.rustc = str(self.sdk / ".rustup/bin/rustc")
        original_run = self.run_process

        def run(argv, **kwargs):
            if list(map(str, argv)) == [str(compiler), "-Vv"]:
                return self.compiler
            if str(argv[0]) == str(compiler):
                argv = [self.rustc, *argv[1:]]
            return original_run(argv, **kwargs)

        with patch.object(builder, "run", side_effect=run):
            builder.build(self.args)
        for _, _, env in self.builds:
            self.assertEqual(env["RUSTUP_HOME"], str(shared))
            self.assertEqual(env["RUSTC"], str(compiler))
            self.assertEqual(env["RUSTDOC"], str(compiler_bin / "rustdoc"))

    def run_process(self, argv, *, cwd, env, capture=False, capture_stderr=False, label=None, pass_fds=()):
        argv = list(map(str, argv))
        self.processes.append((argv, cwd, dict(env)))
        if argv[0] == "rustup":
            return self.rustc + "\n"
        if argv == [self.rustc, "-Vv"]:
            return self.compiler
        if "metadata" in argv:
            return json.dumps(metadata(self.tool_package if Path(argv[argv.index("--manifest-path") + 1]) == self.sdk / "Cargo.toml" else self.app))
        if argv[0] == self.rustc:
            driver = next(Path(arg) for arg in argv if arg.endswith(".rs"))
            self.drivers.append(driver)
            self.assertIn("extern crate rsx_app;", driver.read_text())
            self.assertIn('unsafe extern "Rust"', driver.read_text())
            self.assertIn("unsafe { __cdk_rsx_wire_interface()? }", driver.read_text())
            self.assertNotIn("rsx_app::root", driver.read_text())
            self.assertEqual(driver.parent.parent, Path(self.environment["TMPDIR"]).resolve())
            self.assertIn(f"rsx_app={self.rlib}", argv)
            self.assertIn("native=/native library path", argv)
            self.assertIn("dependency=/proc macro output", argv)
            if self.fail_driver:
                raise subprocess.CalledProcessError(1, argv)
            return None
        if Path(argv[0]).name.endswith(".wasm-tool"):
            self.assertNotEqual(argv[0], self.tool)
            self.assertEqual(Path(argv[0]).read_bytes(), Path(self.tool).read_bytes())
            self.assertTrue(pass_fds)
            if argv[1] == self.fail_tool_action:
                raise subprocess.CalledProcessError(1, argv)
            if argv[1] == "prepare":
                self.assertEqual(Path(argv[2]).name,
                                 f"{self.args.name}.stripped.raw.wasm" if self.args.debug_artifacts else self.raw_wasm.name)
                final = Path(argv[3])
                final.write_bytes(b"checked wasm fixture")
                width = 64 if getattr(self.args, "wasm_target", builder.WASM_TARGET) == builder.WASM_TARGET else 32
                final.with_suffix(".memory.json").write_text(json.dumps({
                    "memory64": width == 64, "pointer_width": width,
                    "address_limit": 6 << 30 if width == 64 else (1 << 32) - 65536,
                }) + "\n")
                if "--page-profile" in argv:
                    final.with_suffix(".pages.json").write_text(json.dumps({
                        "format": "cdk-rsx-page-profile-v1",
                        "output_sha256": hashlib.sha256(final.read_bytes()).hexdigest(),
                    }))
                return None
            if argv[1] == "inspect":
                return '{"memory64": true}\n'
            if argv[1] == "compatibility":
                return json.dumps({"format": "cdk-rsx-policy-inputs-v1", "entries": [
                    {"context": self.compat_context, "scope": scope, "raw": "a" * 64, "identity": "a" * 64}
                    for scope in (f"compiler/{getattr(self.args, 'wasm_target', builder.WASM_TARGET)}",
                                  "recipe/cdk-rsx-source-policy")]})
            if argv[1] == "wire-bindings":
                self.assertEqual(argv[4:], ["--javascript"])
                output = Path(argv[3])
                output.write_text("// generated bindings")
                for part, content in (("runtime", "// SDK semantic adapter"),
                                      ("codec", "// published upstream codec")):
                    source = output.with_name(f"{output.stem}.{part}.mts")
                    source.write_text(content)
                    source.with_suffix(".mjs").write_text("// transformed fixture\n" + content)
                return json.dumps({"node": self.node})
            if argv[1] == "check-wire":
                return None
            if argv[1] == "check-debug-strip":
                return None
            if argv[1] == "origin-map":
                Path(argv[4]).write_text('{"format":"cdk-rsx-sdk-origin-v1"}\n')
                return None
        if Path(argv[0]).name == "rust-objcopy":
            if argv[1] == "--version":
                return "LLVM 23 fixture\n"
            self.assertEqual(argv[1], "--strip-debug")
            Path(argv[3]).write_bytes(b"stripped raw wasm fixture")
            return None
        if self.drivers and Path(argv[0]).parent == self.drivers[-1].parent:
            return "service : { hello : () -> (text) query }\n"
        self.fail(f"unexpected process: {argv}")

    def test_features_profile_environment_and_artifacts(self):
        builder.build(self.args)
        self.assertEqual(len(self.builds), 3)
        native, wasm = self.builds[1:]
        feature_options = ["--features", "alpha,beta", "--features", "gamma delta", "--all-features", "--no-default-features"]
        for arguments, cwd, env in (native, wasm):
            start = arguments.index("--features")
            self.assertEqual(arguments[start:start + len(feature_options)], feature_options)
            self.assertEqual(arguments[arguments.index("--manifest-path") + 1], str(self.manifest))
            self.assertEqual(arguments[arguments.index("--package") + 1], "hyphenated-app")
            self.assertIn("--locked", arguments)
            self.assertIn("--offline", arguments)
            self.assertEqual(cwd, self.manifest.parent)
            for key in ("CARGO_HOME", "CARGO_TARGET_DIR", "TMPDIR", "CARGO_BUILD_JOBS", "CARGO_INCREMENTAL", "BUILD_APP_SENTINEL"):
                self.assertEqual(env[key], self.environment[key], key)
            self.assertEqual(env["RUSTUP_HOME"], str(self.sdk / ".rustup"))
            self.assertEqual(env["RUSTUP_TOOLCHAIN"], self.toolchain)
            self.assertEqual(env["RUSTC"], self.rustc)
            self.assertEqual(env["CARGO_PROFILE_RELEASE_LTO"], "thin")
            self.assertEqual(env["CARGO_PROFILE_RELEASE_OPT_LEVEL"], "3")
            self.assertEqual(env["CARGO_PROFILE_RELEASE_CODEGEN_UNITS"], "1")
            self.assertEqual(env["CARGO_PROFILE_RELEASE_DEBUG"], "0")
            self.assertEqual(env["CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS"], "false")
            self.assertNotIn("CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS", env)
            self.assertNotIn("CARGO_BUILD_RUSTC_WRAPPER", env)
            self.assertNotIn("CARGO_TARGET_WASM64_UNKNOWN_UNKNOWN_LINKER", env)
            self.assertEqual(env["CARGO_UNSTABLE_CHECKSUM_FRESHNESS"], "true")
            self.assertEqual(env["CARGO_BUILD_FINGERPRINT"], "content")
        self.assertEqual(native[2]["CARGO_BUILD_TARGET"], self.host)
        self.assertEqual(native[2]["CARGO_ENCODED_RUSTFLAGS"], "")
        self.assertEqual(native[2]["RUSTFLAGS"], "")
        self.assertEqual(native[2]["CARGO_PROFILE_RELEASE_PANIC"], "unwind")
        self.assertEqual(wasm[2]["CARGO_BUILD_TARGET"], builder.WASM_TARGET)
        flags = wasm[2]["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
        self.assertEqual(flags[:len(self.profile)], self.profile)
        self.assertCountEqual(flags[len(self.profile):], [
            f"--remap-path-prefix={self.sdk}=/icrustmem",
            f"--remap-path-prefix={self.manifest.parent}=/workspace",
            f"--remap-path-prefix={self.environment['CARGO_HOME']}=/cargo",
            f"--remap-path-prefix={self.environment['CARGO_TARGET_DIR']}=/build",
            f"--remap-path-prefix={Path(self.rustc).parent.parent / 'lib/rustlib/src/rust'}=/rust-src",
        ])
        self.assertEqual(wasm[2]["CARGO_PROFILE_RELEASE_PANIC"], "abort")
        self.assertIn("-Zbuild-std=std,panic_abort", wasm[0])
        tool_arguments, _, tool_env = self.builds[0]
        self.assertNotIn("--features", tool_arguments)
        self.assertNotIn("--all-features", tool_arguments)
        self.assertNotIn("--no-default-features", tool_arguments)
        self.assertIn("--locked", tool_arguments)
        self.assertIn("--offline", tool_arguments)
        self.assertEqual(tool_env["CARGO_BUILD_TARGET"], self.host)
        self.assertEqual(tool_env["CARGO_UNSTABLE_CHECKSUM_FRESHNESS"], "true")
        self.assertEqual(tool_env["CARGO_BUILD_FINGERPRINT"], "content")
        self.assertEqual(dict(os.environ), self.environment)
        self.assertTrue(self.drivers)
        self.assertTrue(all(not driver.parent.exists() for driver in self.drivers))
        report = json.loads((self.output / f"{self.args.name}.build.json").read_text())
        self.assertEqual(report["library"], "unrelated_library")
        self.assertEqual(report["target"], builder.WASM_TARGET)
        self.assertEqual(report["features"], self.wasm_features)
        self.assertEqual(report["cargo_fingerprint"], "content")
        self.assertEqual(report["rustflags"], flags)
        self.assertEqual(report["raw_wasm"], str(self.raw_wasm))
        self.assertEqual(report["raw_wasm_sha256"], hashlib.sha256(self.raw_wasm.read_bytes()).hexdigest())
        self.assertEqual(report["wasm_tool_sha256"], hashlib.sha256(Path(self.tool).read_bytes()).hexdigest())
        self.assertEqual(report["wire_runtime_transform"],
                         {"implementation": "node:module.stripTypeScriptTypes", **self.node})
        for part in ("runtime", "codec"):
            source = self.output / f"{self.args.name}.wire.{part}.mts"
            javascript = source.with_suffix(".mjs")
            self.assertEqual(javascript.read_bytes(), b"// transformed fixture\n" + source.read_bytes())
        checksums = (self.output / f"{self.args.name}.SHA256SUMS").read_text().splitlines()
        self.assertEqual(len(checksums), 19)
        for line in checksums:
            digest, filename = line.split("  ", 1)
            self.assertEqual(digest, hashlib.sha256((self.output / filename).read_bytes()).hexdigest())

    def test_runtime_transform_failure_preserves_previous_outputs_without_completion_marker(self):
        builder.build(self.args)
        previous = {path.name: path.read_bytes() for path in self.output.iterdir()
                    if path.is_file() and path.suffix != ".SHA256SUMS"}
        self.fail_tool_action = "wire-bindings"
        with self.assertRaises(subprocess.CalledProcessError):
            builder.build(self.args)
        self.assertFalse((self.output / f"{self.args.name}.SHA256SUMS").exists())
        self.assertEqual({path.name: path.read_bytes() for path in self.output.iterdir() if path.is_file()}, previous)

    def test_memory32_selects_only_the_wasm_profile_and_receipts(self):
        self.args.wasm_target = "wasm32-unknown-unknown"
        builder.build(self.args)
        tool, native, wasm = self.builds
        self.assertEqual(tool[2]["CARGO_BUILD_TARGET"], self.host)
        self.assertEqual(native[2]["CARGO_BUILD_TARGET"], self.host)
        self.assertEqual(wasm[0][wasm[0].index("--target") + 1], self.args.wasm_target)
        self.assertEqual(wasm[2]["CARGO_BUILD_TARGET"], self.args.wasm_target)
        flags = wasm[2]["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
        self.assertIn("-Clink-arg=--max-memory=4294901760", flags)
        self.assertNotIn("-Clink-arg=--max-memory=6442450944", flags)
        self.assertIn("-Zbuild-std=std,panic_abort", wasm[0])
        self.assert_application_feature_options([
            "--features", "alpha,beta", "--features", "gamma delta",
            "--all-features", "--no-default-features",
        ])
        receipt = json.loads((self.output / f"{self.args.name}.build.json").read_text())
        self.assertEqual(receipt["target"], self.args.wasm_target)
        self.assertEqual(receipt["rustflags"], flags)
        memory = json.loads((self.output / f"{self.args.name}.memory.json").read_text())
        self.assertEqual(memory["pointer_width"], 32)

    def test_wrong_prepared_geometry_rejects_without_a_completion_marker(self):
        builder.build(self.args)
        original_run = self.run_process
        for key, wrong in [("memory64", False), ("pointer_width", 32), ("address_limit", 4294901760)]:
            def run(argv, **kwargs):
                result = original_run(argv, **kwargs)
                if len(argv) > 1 and argv[1] == "prepare":
                    path = Path(argv[3]).with_suffix(".memory.json")
                    memory = json.loads(path.read_text())
                    memory[key] = wrong
                    path.write_text(json.dumps(memory))
                return result
            with self.subTest(key=key), patch.object(builder, "run", side_effect=run):
                with self.assertRaisesRegex(ValueError, "memory profile differs"):
                    builder.build(self.args)
            self.assertFalse((self.output / f"{self.args.name}.SHA256SUMS").exists())

    def test_cli_defaults_to_memory64_and_allows_explicit_memory32(self):
        required = ["--manifest-path", str(self.manifest), "--out-dir", str(self.output), "--offline", "--locked"]
        parser = builder.argument_parser()
        self.assertEqual(parser.parse_args(required).wasm_target, builder.WASM_TARGET)
        self.assertEqual(parser.parse_args([*required, "--wasm-target", "wasm32-unknown-unknown"]).wasm_target,
                         "wasm32-unknown-unknown")

    def assert_application_feature_options(self, expected):
        def options(command):
            result = []
            for index, value in enumerate(command):
                if value == "--features":
                    result.extend((value, command[index + 1]))
                elif value in ("--all-features", "--no-default-features"):
                    result.append(value)
            return result

        metadata_commands = [argv for argv, _, _ in self.processes if "metadata" in argv]
        self.assertEqual(len(metadata_commands), 2)
        self.assertEqual(options(metadata_commands[0]), expected)
        self.assertEqual(options(metadata_commands[1]), [])
        self.assertEqual(options(self.builds[0][0]), [])
        for command in (metadata_commands[0], *(arguments for arguments, _, _ in self.builds[1:])):
            self.assertEqual(options(command), expected)
            self.assertIn("--offline", command)
            self.assertIn("--locked", command)

    def test_featureless_metadata_and_both_application_builds_use_defaults(self):
        self.args.features = []
        self.args.all_features = self.args.no_default_features = False
        builder.build(self.args)
        self.assert_application_feature_options([])

    def test_specific_features_reach_metadata_and_both_application_builds(self):
        self.args.features = ["encrypted-wire"]
        self.args.all_features = self.args.no_default_features = False
        builder.build(self.args)
        self.assert_application_feature_options(["--features", "encrypted-wire"])

    def test_repeated_feature_arguments_reach_metadata_without_rewriting_values(self):
        self.args.features = ["alpha,beta", "gamma delta"]
        self.args.all_features = self.args.no_default_features = False
        builder.build(self.args)
        self.assert_application_feature_options(["--features", "alpha,beta", "--features", "gamma delta"])

    def test_all_features_reaches_metadata_and_both_application_builds(self):
        self.args.features = []
        self.args.all_features, self.args.no_default_features = True, False
        builder.build(self.args)
        self.assert_application_feature_options(["--all-features"])

    def test_no_default_features_reaches_metadata_and_both_application_builds(self):
        self.args.features = []
        self.args.all_features, self.args.no_default_features = False, True
        builder.build(self.args)
        self.assert_application_feature_options(["--no-default-features"])

    def test_combined_feature_selection_is_identical_for_metadata_native_and_wasm(self):
        builder.build(self.args)
        self.assert_application_feature_options([
            "--features", "alpha,beta", "--features", "gamma delta", "--all-features", "--no-default-features",
        ])
        metadata_commands = [argv for argv, _, _ in self.processes if "metadata" in argv]
        for command in metadata_commands:
            self.assertNotIn("--no-deps", command)
            self.assertNotIn("--filter-platform", command)

    def optional_source_fixture(self):
        self.args.archive_sources = True
        """Real files outside the app root; only enabled metadata reveals them."""
        files = {
            "optional-envelope/Cargo.toml": '[package]\nname="optional-envelope"\nversion="0.1.0"\n',
            "optional-envelope/src/lib.rs": 'pub const INPUT: &[u8] = include_bytes!("../assets/input.bin");\n',
            "optional-envelope/build.rs": 'fn main() { println!("cargo:rerun-if-changed=assets/input.bin"); }\n',
            "optional-envelope/assets/input.bin": "actual optional envelope asset\n",
            "vendor/hpke/Cargo.toml": '[package]\nname="hpke"\nversion="0.1.0"\n',
            "vendor/hpke/src/lib.rs": "pub fn hpke_fixture() {}\n",
            "vendor/curve/Cargo.toml": '[package]\nname="curve"\nversion="0.1.0"\n',
            "vendor/curve/src/lib.rs": "pub fn curve_fixture() {}\n",
        }
        paths = []
        for relative, contents in files.items():
            path = self.root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(contents)
            paths.append(path)
        optional = [package(name, self.root / directory / "Cargo.toml") for name, directory in (
            ("optional-envelope", "optional-envelope"), ("hpke", "vendor/hpke"), ("curve", "vendor/curve"),
        )]
        self.args.features = ["encrypted-wire"]
        self.args.all_features = self.args.no_default_features = False
        self.native_features = self.wasm_features = ["encrypted-wire"]
        original_run = self.run_process

        def feature_metadata(argv, **kwargs):
            command = list(map(str, argv))
            if "metadata" in command and command[command.index("--manifest-path") + 1] == str(self.manifest):
                original_run(argv, **kwargs)
                enabled = "--all-features" in command or any(
                    "encrypted-wire" in command[index + 1].replace(",", " ").split()
                    for index, value in enumerate(command) if value == "--features"
                )
                return json.dumps(metadata(self.app, *optional) if enabled else metadata(self.app))
            return original_run(argv, **kwargs)

        return paths, feature_metadata

    def assert_archive_contains_inputs(self, paths):
        archive = json.loads(gzip.decompress((self.output / f"{self.args.name}.source-archive.json.gz").read_bytes()))
        archived = {Path(archive["recorded_build_root"]) / row["path"]: row for row in archive["files"]}
        source_rows = json.loads((self.output / f"{self.args.name}.source-before.json").read_text())
        recorded = {Path(row["path"]): row for row in source_rows}
        for path in paths:
            self.assertIn(path, archived, f"missing required optional build input: {path}")
            self.assertIn(path, recorded)
            self.assertEqual(base64.b64decode(archived[path]["contents_base64"]), path.read_bytes())
            self.assertEqual(recorded[path]["sha256"], hashlib.sha256(path.read_bytes()).hexdigest())

    def test_enabled_optional_package_manifests_sources_build_script_and_asset_are_archived(self):
        paths, run = self.optional_source_fixture()
        with patch.object(builder, "run", side_effect=run):
            builder.build(self.args)
        self.assert_archive_contains_inputs(paths)
        documents = json.loads(gzip.decompress((self.output / f"{self.args.name}.metadata.json.gz").read_bytes()))
        self.assertEqual({package["name"] for package in documents[0]["packages"]},
                         {"hyphenated-app", "optional-envelope", "hpke", "curve"})

    def test_external_workspace_manifest_is_pinned_without_its_other_files(self):
        paths, run = self.optional_source_fixture()
        owner = self.root / "vendor/Cargo.toml"
        owner.write_text('[workspace]\nmembers = ["hpke", "curve"]\n'
                         '[workspace.package]\ndescription = "initial"\n')
        unrelated = owner.with_name("Cargo.lock")
        unrelated.write_text("unused dependency workspace lock")
        for name in ("hpke", "curve"):
            manifest = owner.parent / name / "Cargo.toml"
            manifest.write_text(manifest.read_text() + 'description.workspace = true\n')
        with patch.object(builder, "run", side_effect=run):
            builder.build(self.args)
        self.assert_archive_contains_inputs([*paths, owner])
        rows = json.loads((self.output / f"{self.args.name}.source-before.json").read_text())
        recorded = [Path(row["path"]) for row in rows]
        self.assertEqual(recorded.count(owner), 1)
        self.assertNotIn(unrelated, recorded)

        def edit_owner(argv, **kwargs):
            result = run(argv, **kwargs)
            if "prepare" in list(map(str, argv)):
                owner.write_text(owner.read_text().replace("initial", "changed"))
            return result

        with patch.object(builder, "run", side_effect=edit_owner):
            with self.assertRaisesRegex(ValueError, "source inputs changed during build") as error:
                builder.build(self.args)
        self.assertIn(str(owner), str(error.exception))

    def test_external_member_protects_explicit_workspace_outside_its_ancestors(self):
        _, run = self.optional_source_fixture()
        owner = self.root / "other/Cargo.toml"
        owner.parent.mkdir()
        owner.write_text('[workspace]\nmembers = ["../optional-envelope"]\n'
                         '[workspace.package]\ndescription = "initial"\n')
        member = self.root / "optional-envelope/Cargo.toml"
        member.write_text(member.read_text() + 'workspace = "../other"\ndescription.workspace = true\n')
        with patch.object(builder, "run", side_effect=run):
            builder.build(self.args)
            self.assert_archive_contains_inputs([owner])
            self.args.generated_dir = [str(owner.parent)]
            with self.assertRaisesRegex(ValueError, "overlaps a build input"):
                builder.build(self.args)

    def test_featureless_metadata_negative_control_misses_real_optional_inputs(self):
        paths, run = self.optional_source_fixture()

        def old_metadata_command(argv, **kwargs):
            command = list(map(str, argv))
            if "metadata" in command:
                index = command.index("--features") if "--features" in command else None
                if index is not None:
                    del command[index:index + 2]
            return run(command, **kwargs)

        with patch.object(builder, "run", side_effect=old_metadata_command):
            builder.build(self.args)
        # This reproduces the old mismatch, not a mocked file read: compilation
        # still selects the feature, but the real archive lacks required files.
        for arguments, _, _ in self.builds[1:]:
            self.assertIn("encrypted-wire", arguments)
        with self.assertRaisesRegex(AssertionError, "missing required optional build input"):
            self.assert_archive_contains_inputs(paths)

    def test_enabled_optional_source_change_rejects_publication(self):
        paths, run = self.optional_source_fixture()
        source = next(path for path in paths if path.suffix == ".rs")

        def changed_optional_source(argv, **kwargs):
            result = run(argv, **kwargs)
            if "prepare" in list(map(str, argv)):
                source.write_text(source.read_text() + "// changed during build\n")
            return result

        with patch.object(builder, "run", side_effect=changed_optional_source):
            with self.assertRaisesRegex(ValueError, "source inputs changed during build"):
                builder.build(self.args)
        self.assertFalse((self.output / f"{self.args.name}.SHA256SUMS").exists())

    def test_canonical_transform_and_opt_in_source_archive(self):
        self.args.archive_sources = True
        builder.build(self.args)
        prepare = next(argv for argv, _, _ in self.processes if "prepare" in argv)
        self.assertFalse(set(prepare) & {"--page-profile", "--static-root", "--typed-root"})
        metadata_commands = [argv for argv, _, _ in self.processes if "metadata" in argv]
        self.assertEqual(len(metadata_commands), 2)
        self.assertTrue(all("--no-deps" not in argv for argv in metadata_commands))
        manifest = json.loads((self.output / f"{self.args.name}.manifest.json").read_text())
        self.assertEqual(manifest["format"], "cdk-rsx-typed-root-artifacts-v1")
        self.assertTrue(manifest["sourceUnchangedDuringBuild"])
        self.assertEqual(manifest["canonicalBuild"]["runtime"], "typed-root")
        self.assertTrue(manifest["canonicalBuild"]["source_archive"])
        archive_path = self.output / f"{self.args.name}.source-archive.json.gz"
        self.assertEqual(archive_path.stat().st_mode & 0o777, 0o600)
        archive = json.loads(gzip.decompress(archive_path.read_bytes()))
        self.assertEqual(len(archive["files"]), len(manifest["sources"]))
        for row in archive["files"]:
            import base64
            self.assertEqual(hashlib.sha256(base64.b64decode(row["contents_base64"])).hexdigest(), row["sha256"])
        self.assertEqual((self.output / f"{self.args.name}.raw.wasm").read_bytes(), self.raw_wasm.read_bytes())

    def test_default_and_debug_builds_do_not_publish_source_bytes(self):
        app = self.manifest.parent
        ignored = app / ".env"
        ignored.write_text("test-only local configuration\n")
        (app / ".gitignore").write_text(".env\n")
        cargo_config = Path(self.environment["CARGO_HOME"]) / "config.toml"
        cargo_config.parent.mkdir()
        cargo_config.write_text('[env]\nLOCAL_TEST_SETTING = "test-only Cargo configuration"\n')
        archive_names = [f"{self.args.name}.{suffix}"
                         for suffix in ("source-archive.json.gz", "debug-sources.json.gz")]
        for debug in (False, True):
            with self.subTest(debug=debug):
                self.args.debug_artifacts = debug
                builder.build(self.args)
                manifest = json.loads((self.output / f"{self.args.name}.manifest.json").read_text())
                recorded = {Path(row["path"]) for row in manifest["sources"]}
                self.assertTrue({ignored, cargo_config} <= recorded)
                self.assertFalse(manifest["canonicalBuild"]["source_archive"])
                self.assertFalse(set(archive_names) & {Path(row["path"]).name for row in manifest["outputs"]})
                for name in archive_names:
                    self.assertFalse((self.output / name).exists())

    def test_rebuild_without_archival_removes_old_private_sidecars(self):
        self.args.debug_artifacts = self.args.archive_sources = True
        builder.build(self.args)
        paths = [self.output / f"{self.args.name}.{suffix}"
                 for suffix in ("source-archive.json.gz", "debug-sources.json.gz")]
        for path in paths:
            self.assertEqual(path.stat().st_mode & 0o777, 0o600)
        self.args.archive_sources = False
        builder.build(self.args)
        marker = (self.output / f"{self.args.name}.SHA256SUMS").read_text()
        for path in paths:
            self.assertFalse(path.exists())
            self.assertNotIn(path.name, marker)

    def test_generated_roots_keep_archives_stable_across_other_outputs_and_custom_targets(self):
        self.args.archive_sources = True
        app = self.manifest.parent
        source = app / "src/lib.rs"
        source.parent.mkdir()
        source.write_text("pub fn application() {}\n")
        roots = [app / name for name in ("artifacts", "playground", "target")]
        generated = [roots[0] / "benches/old.source-archive.json.gz",
                     roots[1] / "results/trace.json.gz", roots[2] / "previous/release/old.rlib"]
        for path in generated:
            path.parent.mkdir(parents=True)
            path.write_bytes(b"old generated output")
        self.args.generated_dir = [str(path) for path in roots] + [str(roots[0] / ".")]
        os.environ["CARGO_TARGET_DIR"] = str(roots[2] / "custom selected target")
        original = self.run_process

        def change_outputs(argv, **kwargs):
            result = original(argv, **kwargs)
            if "prepare" in list(map(str, argv)):
                for path in generated:
                    path.write_bytes(path.read_bytes() + b" changed")
            return result

        with patch.object(builder, "run", side_effect=change_outputs):
            builder.build(self.args)
            first = (self.output / f"{self.args.name}.source-archive.json.gz").read_bytes()
            builder.build(self.args)
        self.assertEqual(first, (self.output / f"{self.args.name}.source-archive.json.gz").read_bytes())
        manifest = json.loads((self.output / f"{self.args.name}.manifest.json").read_text())
        paths = {Path(row["path"]) for row in manifest["sources"]}
        self.assertIn(source, paths)
        self.assertIn(self.manifest, paths)
        self.assertTrue(all(not any(path.is_relative_to(root) for root in roots) for path in paths))
        self.assertEqual(manifest["canonicalBuild"]["generated_directories"], sorted(map(str, roots)))

    def test_explicit_generated_input_remains_pinned_and_changed_input_rejects(self):
        generated = self.manifest.parent / "generated"
        generated.mkdir()
        needed = generated / "schema.json"
        needed.write_text('{"version":1}\n')
        (generated / "unrelated.wasm").write_bytes(b"old artifact")
        self.args.generated_dir = [str(generated)]
        self.args.source_file = [str(needed)]
        builder.build(self.args)
        manifest = json.loads((self.output / f"{self.args.name}.manifest.json").read_text())
        paths = {row["path"] for row in manifest["sources"]}
        self.assertIn(str(needed), paths)
        self.assertNotIn(str(generated / "unrelated.wasm"), paths)
        original = self.run_process

        def change_input(argv, **kwargs):
            result = original(argv, **kwargs)
            if "prepare" in list(map(str, argv)):
                needed.write_text('{"version":2}\n')
            return result

        with patch.object(builder, "run", side_effect=change_input):
            with self.assertRaisesRegex(ValueError, "source inputs changed during build"):
                builder.build(self.args)

    def test_generated_roots_reject_manifests_sources_build_scripts_and_builder_helpers(self):
        app = self.manifest.parent
        build_script = app / "build/generate.rs"
        self.app["targets"].append({"name": "build-script", "kind": ["custom-build"],
                                     "src_path": str(build_script)})
        document = metadata(self.app, self.tool_package)
        document["workspace_root"] = str(self.root / "workspace")
        roots = [app, app / "src", app / "src/nested", build_script.parent,
                 build_script.parent / "nested", self.sdk, self.sdk / "tools",
                 self.sdk / ".cargo", self.root / "workspace", Path(builder.__file__).parent]
        alias = self.root / "source alias"
        alias.symlink_to(app / "src", target_is_directory=True)
        roots.append(alias)
        for root in roots:
            with self.subTest(root=root), self.assertRaisesRegex(ValueError, "overlaps a build input"):
                builder.generated_directories([document], [root])

    def test_debug_bundle_keeps_release_flags_strips_before_prepare_and_archives_generated_source(self):
        self.args.debug_artifacts = self.args.archive_sources = True
        generated = Path(self.environment["CARGO_TARGET_DIR"]) / "generated/workflow"
        generated.mkdir(parents=True)
        (generated / "flow.rs").write_text("pub fn generated() {}\n")
        (generated / "flow.rs.map.json").write_text('{"line":1,"pointer":"/nodes/start"}\n')
        unrelated = self.manifest.parent / "artifacts/previous"
        unrelated.mkdir(parents=True)
        (unrelated / "old.rs").write_text("pub fn obsolete_artifact() {}\n")
        self.args.generated_dir = [str(unrelated.parent), self.environment["CARGO_TARGET_DIR"]]
        original_build = self.cargo_build

        def build(cargo, arguments, **kwargs):
            messages = original_build(cargo, arguments, **kwargs)
            if builder.WASM_TARGET in list(map(str, arguments)):
                messages.append({"reason": "build-script-executed", "out_dir": str(generated)})
            return messages

        with patch.object(builder, "cargo_build", side_effect=build):
            builder.build(self.args)
        native, wasm = self.builds[1:]
        self.assertEqual(native[2]["CARGO_PROFILE_RELEASE_DEBUG"], "0")
        self.assertEqual(wasm[2]["CARGO_PROFILE_RELEASE_DEBUG"], "2")
        flags = wasm[2]["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
        self.assertEqual(flags[:len(self.profile)], self.profile)
        self.assertIn("-Cdebuginfo=2", flags)
        self.assertIn("-Cstrip=none", flags)
        self.assertEqual(wasm[2]["CARGO_PROFILE_RELEASE_OPT_LEVEL"], "3")
        self.assertEqual(wasm[2]["CARGO_PROFILE_RELEASE_LTO"], "thin")
        actions = [argv[1] for argv, _, _ in self.processes if Path(argv[0]).name.endswith(".wasm-tool")]
        self.assertLess(actions.index("check-debug-strip"), actions.index("prepare"))
        self.assertLess(actions.index("prepare"), actions.index("origin-map"))
        archive = json.loads(gzip.decompress((self.output / f"{self.args.name}.debug-sources.json.gz").read_bytes()))
        names = {row["path"] for row in archive["files"]}
        self.assertIn("/build/generated/workflow/flow.rs", names)
        self.assertIn("/build/generated/workflow/flow.rs.map.json", names)
        self.assertTrue(all(not Path(row["physical_path"]).is_relative_to(unrelated.parent)
                            for row in archive["files"]))
        self.assertEqual(archive["installed_sha256"], builder.record(self.output / f"{self.args.name}.wasm")["sha256"])

    def test_source_change_prevents_publication_and_preserves_prior_artifact(self):
        builder.build(self.args)
        previous = (self.output / f"{self.args.name}.wasm").read_bytes()
        run = self.run_process
        def change_source(argv, **kwargs):
            result = run(argv, **kwargs)
            if "prepare" in list(map(str, argv)):
                self.manifest.write_text(self.manifest.read_text() + "# changed during build\n")
            return result
        with patch.object(builder, "run", side_effect=change_source):
            with self.assertRaises(ValueError) as error:
                builder.build(self.args)
        self.assertIn(f"changed {str(self.manifest)!r}", str(error.exception))
        self.assertFalse((self.output / f"{self.args.name}.SHA256SUMS").exists())
        self.assertEqual((self.output / f"{self.args.name}.wasm").read_bytes(), previous)

    def test_links_in_rust_sources_cannot_hide_build_inputs(self):
        root = self.manifest.parent
        source = root / "src"
        source.mkdir(exist_ok=True)
        other = self.root / "shared"
        other.mkdir()
        (other / "lib.rs").write_text("pub const VALUE: u8 = 1;")
        (root / "manual").symlink_to(other)
        (root / "build.rs").write_text("fn main() {}")
        self.app["targets"].append({"kind": ["custom-build"], "src_path": str(root / "build.rs")})
        builder.source_snapshot([metadata(self.app)], output=self.output,
                                target=self.root / "target", cargo_home=self.root / "cargo")
        (source / "selected").symlink_to(other)
        with self.assertRaisesRegex(ValueError, "selected"):
            builder.source_snapshot([metadata(self.app)], output=self.output,
                                    target=self.root / "target", cargo_home=self.root / "cargo")

        (source / "selected").unlink()
        (root / "lib.rs").write_text("mod manual;")
        self.app["targets"][0]["src_path"] = str(root / "lib.rs")
        with self.assertRaisesRegex(ValueError, "manual"):
            builder.source_snapshot([metadata(self.app)], output=self.output,
                                    target=self.root / "target", cargo_home=self.root / "cargo")

    def test_source_snapshot_names_added_and_removed_inputs(self):
        log = self.manifest.parent / "build.log"
        original = self.run_process
        for action in ("added", "removed", "explicit source removed"):
            with self.subTest(action=action):
                self.args.source_file = [str(log)] if action == "explicit source removed" else []
                if action != "added":
                    log.write_text("log before the build\n")

                def mutate_log(argv, **kwargs):
                    result = original(argv, **kwargs)
                    if "prepare" in list(map(str, argv)):
                        if action == "added":
                            log.write_text("log during the build\n")
                        else:
                            log.unlink()
                    return result

                with patch.object(builder, "run", side_effect=mutate_log):
                    with self.assertRaises(ValueError) as error:
                        builder.build(self.args)
                self.assertIn(f"{action.split()[-1]} {str(log)!r}", str(error.exception))
                self.assertIn("--generated-dir", str(error.exception))
                self.assertFalse((self.output / f"{self.args.name}.SHA256SUMS").exists())

    def test_canonical_build_requires_offline_locked_dependencies(self):
        self.args.offline = False
        with self.assertRaisesRegex(ValueError, "--offline --locked"):
            builder.build(self.args)
        self.assertEqual(self.builds, [])

    def test_metadata_failure_preserves_cargo_error_and_hints_only_for_offline_dependency_misses(self):
        cases = (
            (self.manifest, "application",
             "error: no matching package named `serde` found\n"
             "note: offline mode (via `--offline`) can sometimes cause surprising resolution failures\n"),
            (self.manifest, "application",
             "error: failed to select a version for the requirement `ic-wire = \"=0.34.0\"`\n"
             "note: offline mode (via `--offline`) can sometimes cause surprising resolution failures\n"),
            (self.sdk / "Cargo.toml", "SDK workspace",
             "error: failed to download `cipher v0.5.2`\n\nCaused by:\n"
             "  attempting to make an HTTP request, but --offline was specified\n"),
            (self.manifest, None,
             "error: cannot update the lock file because --locked was passed\n"),
        )
        for manifest, stage, diagnostic in cases:
            stderr = io.StringIO()

            def run(argv, **kwargs):
                selected = "metadata" in argv and argv[argv.index("--manifest-path") + 1] == manifest
                if selected:
                    failure = subprocess.CompletedProcess(argv, 101, "", diagnostic)
                    with patch.object(builder, "execute", return_value=failure) as execute:
                        try:
                            return REAL_RUN(argv, **kwargs)
                        finally:
                            self.assertTrue(execute.call_args.kwargs["capture_stderr"])
                return self.run_process(argv, **kwargs)

            with (
                self.subTest(manifest=manifest, diagnostic=diagnostic),
                patch.object(builder, "run", side_effect=run),
                redirect_stderr(stderr),
            ):
                with self.assertRaises(subprocess.CalledProcessError) as error:
                    builder.build(self.args)
                self.assertEqual(error.exception.returncode, 101)
                self.assertEqual(error.exception.stderr, diagnostic)
                output = stderr.getvalue()
                self.assertIn(diagnostic, output)
                if stage:
                    self.assertIn(f"{stage} Cargo metadata", output)
                    self.assertIn(f"cargo fetch --locked --manifest-path {shlex.quote(str(manifest))}", output)
                    self.assertEqual(output.count("cargo fetch --locked --manifest-path"), 1)
                else:
                    self.assertNotIn("cargo fetch", output)
                self.assertEqual(self.builds, [])

    def test_relative_environment_paths_resolve_from_invocation_directory(self):
        for key in ("CARGO_HOME", "CARGO_TARGET_DIR", "TMPDIR"):
            self.environment[key] = f"relative {key.lower()}"
        os.environ.update(self.environment)
        with chdir(self.root):
            builder.build(self.args)
        for _, _, env in self.builds:
            for key in ("CARGO_HOME", "CARGO_TARGET_DIR", "TMPDIR"):
                self.assertEqual(env[key], str(self.root / self.environment[key]))
                self.assertTrue(Path(env[key]).is_dir())

    def test_mismatched_resolved_features_reject_before_prepare(self):
        self.wasm_features = ["alpha", "extra-wasm-feature"]
        with self.assertRaisesRegex(ValueError, "feature sets differ"):
            builder.build(self.args)
        self.assertEqual(len(self.builds), 3)
        self.assertFalse(any(Path(argv[0]).name.endswith(".wasm-tool") for argv, _, _ in self.processes))
        self.assertFalse((self.output / f"{self.args.name}.wasm").exists())
        self.assertTrue(all(not driver.parent.exists() for driver in self.drivers))

    def test_driver_failure_cleans_temporary_source_and_skips_wasm(self):
        self.fail_driver = True
        with self.assertRaises(subprocess.CalledProcessError):
            builder.build(self.args)
        self.assertEqual(len(self.builds), 2)
        self.assertTrue(self.drivers)
        self.assertTrue(all(not driver.parent.exists() for driver in self.drivers))

    def test_missing_compiler_host_fails_before_builds(self):
        self.compiler = "rustc 1.99.0-nightly\nrelease: 1.99.0-nightly\n"
        with self.assertRaisesRegex(ValueError, "native host target"):
            builder.build(self.args)
        self.assertEqual(self.builds, [])
        self.assertFalse(any("metadata" in argv for argv, _, _ in self.processes))

    def test_missing_tool_executable_reports_a_build_error(self):
        tool_path = self.tool
        self.tool = None
        with self.assertRaisesRegex(ValueError, "cdk-rsx-wasm executable"):
            builder.build(self.args)
        self.assertEqual(len(self.builds), 1)
        self.assertFalse(any(argv[0] == tool_path for argv, _, _ in self.processes))
        self.assertFalse((self.output / f"{self.args.name}.SHA256SUMS").exists())

    def test_failed_rebuild_invalidates_only_its_success_marker_before_compilation(self):
        self.output.mkdir()
        previous = self.output / f"{self.args.name}.SHA256SUMS"
        unrelated = self.output / "another-application.SHA256SUMS"
        previous.write_text("previous successful build\n")
        unrelated.write_text("another successful build\n")

        def fail_compile(*args, **kwargs):
            self.assertFalse(previous.exists())
            self.assertEqual(unrelated.read_text(), "another successful build\n")
            raise subprocess.CalledProcessError(101, ["cargo", "build"])

        with patch.object(builder, "cargo_build", side_effect=fail_compile) as compile:
            with self.assertRaises(subprocess.CalledProcessError):
                builder.build(self.args)
        compile.assert_called_once()
        self.assertFalse(previous.exists())
        self.assertEqual(unrelated.read_text(), "another successful build\n")

    def test_failed_validation_preserves_previous_data_and_releases_destination(self):
        builder.build(self.args)
        previous = {p.name: p.read_bytes() for p in self.output.iterdir() if p.is_file() and p.suffix != ".SHA256SUMS"}
        for action in ("prepare", "inspect", "check-wire"):
            with self.subTest(action=action):
                self.fail_tool_action = action
                with self.assertRaises(subprocess.CalledProcessError):
                    builder.build(self.args)
                self.assertFalse((self.output / f"{self.args.name}.SHA256SUMS").exists())
                self.assertEqual({p.name: p.read_bytes() for p in self.output.iterdir() if p.is_file()}, previous)
                self.assertEqual([p.name for p in self.output.glob(".cdk-rsx-build-*")], [".cdk-rsx-build-locks"])
        self.fail_tool_action = None
        builder.build(self.args)
        self.assertTrue((self.output / f"{self.args.name}.SHA256SUMS").exists())

    def test_failed_publication_has_no_marker_and_can_be_rebuilt(self):
        original_replace = Path.replace

        def fail_marker(path, target):
            if str(target).endswith(".SHA256SUMS"):
                raise OSError("publication interrupted")
            return original_replace(path, target)

        with patch.object(Path, "replace", fail_marker):
            with self.assertRaisesRegex(OSError, "publication interrupted"):
                builder.build(self.args)
        self.assertFalse((self.output / f"{self.args.name}.SHA256SUMS").exists())
        self.assertEqual([p.name for p in self.output.glob(".cdk-rsx-build-*")], [".cdk-rsx-build-locks"])
        builder.build(self.args)
        self.assertTrue((self.output / f"{self.args.name}.SHA256SUMS").exists())

    def test_invalid_package_preserves_previous_success_marker(self):
        self.output.mkdir()
        previous = self.output / f"{self.args.name}.SHA256SUMS"
        previous.write_text("previous successful build\n")
        self.args.package = "not-a-workspace-member"
        with self.assertRaisesRegex(ValueError, "--package"):
            builder.build(self.args)
        self.assertEqual(self.builds, [])
        self.assertEqual(previous.read_text(), "previous successful build\n")

    def test_invalid_output_names_fail_before_compilation(self):
        for name in (".", "..", "../escaped", "directory/file", "directory\\file",
                     "app.raw", "app.stripped", "build#123", "build?123", "build%23", "build\t123"):
            with self.subTest(name=name):
                self.args.name = name
                with self.assertRaisesRegex(ValueError, "filename stem"):
                    builder.build(self.args)
        self.assertEqual(self.builds, [])



class CliTests(unittest.TestCase):
    def test_equal_length_remappings_are_stable_across_hash_seeds(self):
        probe = """
import json
from pathlib import Path
import runpy
import sys

remap = runpy.run_path(sys.argv[1])["source_remappings"]
remap.__globals__["SDK"] = Path("/remap-test/sdk-source")
metadata = {"workspace_root": "/remap-test/application", "packages": []}
print(json.dumps(remap(metadata, "/remap-test/cargo-home", "/remap-test/build", "/remap-test/rust/src")))
"""
        expected = ["/build", "/rust-src", "/cargo", "/icrustmem", "/workspace"]
        for seed in ("0", "1", "4", "8"):
            with self.subTest(seed=seed):
                output = subprocess.check_output(
                    [sys.executable, "-c", probe, SPEC.origin],
                    env=dict(os.environ, PYTHONHASHSEED=seed),
                    text=True,
                )
                self.assertEqual([logical for _, logical in json.loads(output)], expected)

    def test_cli_preserves_repeated_feature_arguments_and_switches(self):
        argv = ["build-app.py", "--manifest-path", "app space/Cargo.toml", "--out-dir", "output space",
                "-p", "hyphenated-app", "-F", "one,two", "--features", "three four",
                "--all-features", "--no-default-features", "--offline", "--locked", "--name", "custom output",
                "--generated-dir", "artifact space", "--generated-dir", "previous targets"]
        with patch.object(sys, "argv", argv), patch.object(builder, "build") as build:
            builder.main()
        args = build.call_args.args[0]
        self.assertEqual(args.manifest_path, "app space/Cargo.toml")
        self.assertEqual(args.out_dir, "output space")
        self.assertEqual(args.package, "hyphenated-app")
        self.assertEqual(args.features, ["one,two", "three four"])
        self.assertEqual(args.name, "custom output")
        self.assertEqual(args.generated_dir, ["artifact space", "previous targets"])
        self.assertTrue(all((args.all_features, args.no_default_features, args.offline, args.locked)))

    def test_cli_reports_validation_and_process_failures_without_tracebacks(self):
        argv = ["build-app.py", "--manifest-path", "Cargo.toml", "--out-dir", "out", "--offline", "--locked"]
        errors = [
            (ValueError("select one application with --package"), "select one application with --package"),
            (subprocess.CalledProcessError(101, ["/compiler space/cargo", "build"]), "cargo failed (exit 101)"),
        ]
        for failure, expected in errors:
            stderr = io.StringIO()
            with self.subTest(failure=failure), patch.object(sys, "argv", argv), patch.object(builder, "build", side_effect=failure), redirect_stderr(stderr):
                with self.assertRaises(SystemExit) as error:
                    builder.main()
            self.assertEqual(error.exception.code, 1)
            self.assertIn(expected, stderr.getvalue())
            self.assertNotIn("Traceback", stderr.getvalue())


def load_tests(loader, tests, pattern):
    spec = importlib.util.spec_from_file_location("build_app_concurrency", Path(__file__).with_name("test-build-app-concurrency.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    tests.addTests(loader.loadTestsFromModule(module))
    return tests


class DependencyPreparationTests(unittest.TestCase):
    def test_fetch_includes_same_std_and_target_as_canonical_build(self):
        command = builder.fetch_command("app/Cargo.toml")
        self.assertIn("-Zbuild-std=std,panic_abort", command)
        self.assertEqual(command[command.index("--target") + 1], builder.WASM_TARGET)
        self.assertIn("--locked", command)
        self.assertNotIn("--offline", command)

    def test_fetch_accepts_the_alternate_canonical_target(self):
        command = builder.fetch_command("app/Cargo.toml", target="wasm32-unknown-unknown")
        self.assertEqual(command[command.index("--target") + 1], "wasm32-unknown-unknown")
        self.assertNotIn("--features", command)


if __name__ == "__main__":
    unittest.main()
