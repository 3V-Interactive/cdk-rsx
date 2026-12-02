#!/usr/bin/env python3
"""Build-helper contract tests; no Cargo, C compilation or servers."""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest import mock

sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("crypto_build", Path(__file__).with_name("build.py"))
BUILD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BUILD)


class BuildTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="crypto-build-test-")
        self.root = Path(self.temporary.name)
        self.crypto = self.root / "cdk-rsx/crates/crypto"
        self.bench = self.root / "benches/crypto"
        self.sdk = self.root / "cdk-rsx"
        for path in (self.bench,self.sdk / "tools",self.crypto / "rsa",self.crypto / "fourq"):
            path.mkdir(parents=True)
        (self.sdk / "tools/build-app.py").write_text("# canonical fixture; never executed\n")
        (self.sdk / "rust-toolchain.toml").write_text('[toolchain]\nchannel="pinned-test-compiler"\n')
        for family in ("rsa","fourq"):
            (self.crypto / family / "build.rs").write_text("fn main() {}\n")
        self.patches = [mock.patch.object(BUILD,"REPOSITORY",self.root),
                        mock.patch.object(BUILD,"CRYPTO",self.crypto),mock.patch.object(BUILD,"BENCH",self.bench)]
        for patch in self.patches:
            patch.start()

    def tearDown(self):
        for patch in reversed(self.patches):
            patch.stop()
        self.temporary.cleanup()

    def compiler(self, name="clang", wasm=True, resource=None):
        resource = resource or self.root / (name + "-resources")
        (resource / "include").mkdir(parents=True,exist_ok=True)
        for header in ("stddef.h","stdint.h","stdbool.h"):
            (resource / "include" / header).write_text("/* test builtin header */\n")
        path = self.root / "tools" / name
        path.parent.mkdir(exist_ok=True)
        path.write_text(f'''#!{sys.executable}
import sys
args=sys.argv[1:]
if "--version" in args: print("clang version 21.1.8 test")
elif "--print-targets" in args: print({"wasm64 - WebAssembly64" if wasm else "x86 - Native only"!r})
elif "-print-resource-dir" in args:
    resource={str(resource)!r}
    for i,arg in enumerate(args):
        if arg.startswith(("-resource-dir=","--resource-dir=")): resource=arg.split("=",1)[1]
        elif arg in ("-resource-dir","--resource-dir"): resource=args[i+1]
    print(resource)
else: raise SystemExit("unexpected compiler invocation")
''')
        path.chmod(0o755)
        return path,resource

    def args(self,*extra):
        return BUILD.parser().parse_args(["--out-dir",str(self.bench / "artifacts/new"),*extra])

    def test_missing_clang_is_actionable_and_does_not_create_output(self):
        args=self.args()
        with self.assertRaisesRegex(ValueError,"never installs tools"):
            BUILD.plan(args,{"PATH":str(self.root / "missing")})
        self.assertFalse(Path(args.out_dir).exists())

    def test_path_versioned_discovery_and_separate_explicit_overrides(self):
        first,_=self.compiler("clang-20")
        newest,_=self.compiler("clang-21")
        discovered=BUILD.discover_clang({"PATH":str(first.parent)})
        self.assertEqual(discovered,newest)
        env={"PATH":"","RSA_CLANG":str(first),"FOURQ_CLANG":str(newest)}
        tools=BUILD.configure_compilers(self.args(),env)
        self.assertEqual(tools["rsa"]["executable"]["path"],str(first))
        self.assertEqual(tools["fourq"]["executable"]["path"],str(newest))

    def test_nix_orig_cc_resolves_bare_compiler_without_store_paths(self):
        bare,_=self.compiler()
        package=self.root / "wrapped"
        (package / "bin").mkdir(parents=True)
        (package / "nix-support").mkdir()
        wrapper=package / "bin/clang"
        wrapper.write_text("#!/bin/sh\nexit 99\n")
        wrapper.chmod(0o755)
        original=self.root / "bare"
        (original / "bin").mkdir(parents=True)
        (original / "bin/clang").symlink_to(bare)
        (package / "nix-support/orig-cc").write_text(str(original)+"\n")
        env={"PATH":str(package / "bin")}
        tools=BUILD.configure_compilers(self.args(),env)
        self.assertEqual(tools["rsa"]["executable"]["path"],str(bare))
        self.assertEqual(tools["rsa"]["nix_wrapper"]["entry"]["path"],str(wrapper))

    def test_cflags_order_and_quoted_resource_override_are_preserved(self):
        compiler,resource=self.compiler()
        env={"PATH":str(compiler.parent),"CFLAGS":"-DFIRST=1","TARGET_CFLAGS":"-DSECOND=2",
             "CC_SHELL_ESCAPED_FLAGS":"1","CFLAGS_wasm64_unknown_unknown":f'-resource-dir="{resource}"',
             "CFLAGS_wasm64-unknown-unknown":"-DLAST=3"}
        before=dict(env)
        tools=BUILD.configure_compilers(self.args(),env)
        self.assertEqual(tools["rsa"]["effective_cflags"],
                         ["-DFIRST=1","-DSECOND=2",f"-resource-dir={resource}","-DLAST=3"])
        for key,value in before.items():
            self.assertEqual(env[key],value)
        with self.assertRaisesRegex(ValueError,"conflicts"):
            BUILD.configure_compilers(self.args("--clang-resource-dir",str(self.root)),env)

    def test_wrong_backend_or_missing_resources_reject_before_build(self):
        compiler,_=self.compiler(wasm=False)
        with self.assertRaisesRegex(ValueError,"does not report the wasm64 backend"):
            BUILD.plan(self.args(),{"PATH":str(compiler.parent)})
        compiler,_=self.compiler()
        env={"PATH":str(compiler.parent),"CFLAGS_wasm64_unknown_unknown":"-resource-dir=/missing-test-resources"}
        with self.assertRaisesRegex(ValueError,"resource headers are missing"):
            BUILD.plan(self.args(),env)

    def test_fresh_output_command_debug_and_generated_roots(self):
        compiler,_=self.compiler()
        args=self.args("--debug-artifacts")
        build=BUILD.plan(args,{"PATH":str(compiler.parent)})
        command=build["command"]
        self.assertIn("--offline",command)
        self.assertIn("--locked",command)
        self.assertIn("--debug-artifacts",command)
        self.assertIn(BUILD.TARGET,command)
        self.assertEqual(command[command.index("--manifest-path")+1],str(self.bench / "Cargo.toml"))
        self.assertEqual(Path(build["compilers"]["rsa"]["package_build_script"]["path"]),self.crypto / "rsa/build.rs")
        for directory in (self.bench / "tmp",self.bench / "artifacts",self.bench / "results"):
            self.assertIn(str(directory),build["generated"])
        Path(args.out_dir).mkdir(parents=True)
        with self.assertRaisesRegex(ValueError,"already exists"):
            BUILD.plan(args,{"PATH":str(compiler.parent)})

    def finished_build(self):
        compiler,_=self.compiler()
        build=BUILD.plan(self.args(),{"PATH":str(compiler.parent)})
        output=build["output"]
        output.mkdir(parents=True)
        rustc=self.root / "rustc"
        rustc.write_bytes(b"pinned compiler fixture")
        wasm=output / "crypto-bench.wasm"
        wasm.write_bytes(b"completed artifact fixture")
        receipt={"compiler_path":str(rustc),"toolchain":"pinned-test-compiler","host":"native-test",
                 "target":BUILD.TARGET,"rustflags":["pinned-test-flag"],"profile":{"opt_level":3},"debug_artifacts":True}
        (output / "crypto-bench.build.json").write_text(json.dumps(receipt))
        (output / "crypto-bench.manifest.json").write_text(json.dumps({"wasmSha256":BUILD.identity(wasm)["sha256"]}))
        (output / "crypto-bench.toolchain.txt").write_text("rustc pinned-test-compiler\n")
        files=[wasm,output / "crypto-bench.build.json",output / "crypto-bench.manifest.json"]
        (output / "crypto-bench.SHA256SUMS").write_text("".join(f"{BUILD.identity(p)['sha256']}  {p.name}\n" for p in files))
        return build,compiler

    def test_companion_links_c_and_sdk_facts_without_changing_canonical_marker(self):
        build,_=self.finished_build()
        marker=build["output"] / "crypto-bench.SHA256SUMS"
        before=marker.read_bytes()
        evidence=BUILD.write_evidence(build)
        document=json.loads(evidence.read_text())
        self.assertEqual(document["sdk"]["canonical_facts"]["toolchain"],"pinned-test-compiler")
        self.assertEqual(document["c_compilers"]["rsa"]["executable"]["sha256"],build["compilers"]["rsa"]["executable"]["sha256"])
        self.assertEqual(marker.read_bytes(),before)
        self.assertTrue(evidence.with_name("crypto-bench.c-toolchains.SHA256SUMS").is_file())

    def test_changed_compiler_or_artifact_never_gets_successful_companion(self):
        build,compiler=self.finished_build()
        compiler.write_text(compiler.read_text()+"\n# changed\n")
        with self.assertRaisesRegex(ValueError,"compiler changed"):
            BUILD.write_evidence(build)
        self.assertFalse((build["output"] / "crypto-bench.c-toolchains.SHA256SUMS").exists())
        (build["output"] / "crypto-bench.wasm").write_bytes(b"changed artifact")
        with self.assertRaisesRegex(ValueError,"completion hash mismatch"):
            BUILD.write_evidence(build)

    def test_check_tools_does_not_run_cargo_or_make_artifacts(self):
        compiler,_=self.compiler()
        output=self.bench / "unused"
        with mock.patch.dict(os.environ,{"PATH":str(compiler.parent)},clear=True):
            with contextlib.redirect_stdout(io.StringIO()) as captured:
                status=BUILD.main(["--check-tools","--out-dir",str(output)])
        self.assertEqual(status,0)
        self.assertIn('"rsa"',captured.getvalue())
        self.assertFalse(output.exists())

    def test_successful_build_prepares_runtime_from_its_frozen_tool_before_evidence(self):
        compiler,_=self.compiler()
        runtime = self.root / "run/wire-runtime.mjs"
        build=BUILD.plan(self.args(),{"PATH":str(compiler.parent), "CDK_RSX_WIRE_RUNTIME":str(runtime)})
        self.assertIn(str(runtime.parent), build["generated"])
        events=[]
        def run(command,**kwargs):
            events.append("canonical" if command==build["command"] else "runtime")
            return mock.Mock(returncode=0)
        def evidence(actual):
            self.assertIs(actual,build)
            self.assertEqual(events,["canonical","runtime"])
            return build["output"] / "companion.json"
        with mock.patch.object(BUILD,"plan",return_value=build), \
             mock.patch.object(BUILD.subprocess,"run",side_effect=run) as execute, \
             mock.patch.object(BUILD,"write_evidence",side_effect=evidence), \
             contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(BUILD.main([]),0)
        self.assertEqual(execute.call_args_list,[
            mock.call(build["command"],cwd=self.root,env=build["env"]),
            mock.call([build["output"] / "crypto-bench.wasm-tool", "wire-runtime-js",
                       runtime.parent],cwd=self.root,env=build["env"])])

    def test_failed_runtime_preparation_does_not_publish_companion_evidence(self):
        compiler,_=self.compiler()
        build=BUILD.plan(self.args(),{"PATH":str(compiler.parent)})
        with mock.patch.object(BUILD,"plan",return_value=build), \
             mock.patch.object(BUILD.subprocess,"run",side_effect=[mock.Mock(returncode=0),mock.Mock(returncode=7)]), \
             mock.patch.object(BUILD,"write_evidence") as evidence:
            self.assertEqual(BUILD.main([]),7)
        evidence.assert_not_called()


if __name__ == "__main__":
    unittest.main()
