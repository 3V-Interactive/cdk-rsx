#!/usr/bin/env python3
"""Process-boundary builder regressions. Every compiler/tool here is a fake.

Real Wasm validation of the original failure is retained in the dated trial
investigation. These tests force its file interleavings without compiling Rust.
"""

from contextlib import contextmanager
import fcntl
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest

sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("builder_under_test", Path(__file__).resolve().parents[2] / "cdk-rsx/ver1/tools/build-app.py")
builder = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(builder)
HOST = "x86_64-unknown-linux-gnu"
HERE = Path(__file__).resolve()


def root():
    return Path(os.environ["FAKE_ROOT"])


def config():
    return json.loads((root() / "workers" / (os.environ["FAKE_WORKER"] + ".json")).read_text())


def event(stage, **details):
    worker = os.environ["FAKE_WORKER"]
    data = {"worker": worker, "stage": stage, "pid": os.getpid(), **details}
    with (root() / "events.jsonl").open("a") as log:
        fcntl.flock(log, fcntl.LOCK_EX)
        log.write(json.dumps(data) + "\n")
    (root() / "events" / f"{worker}.{stage}").touch()


def wait_for(path, timeout=15):
    deadline = time.monotonic() + timeout
    while not path.exists():
        if time.monotonic() > deadline:
            raise TimeoutError(f"missing process barrier {path}")
        time.sleep(0.01)


def checkpoint(stage):
    event(stage)
    if config().get("pause") == stage:
        wait_for(root() / "events" / f"{os.environ['FAKE_WORKER']}.{stage}.release")


def stub(tool, version="original"):
    return ("#!/usr/bin/env python3\nimport runpy, sys\n"
            f"sys.argv = [sys.argv[0], '--fake', {tool!r}, {version!r}, *sys.argv[1:]]\n"
            f"runpy.run_path({str(HERE)!r}, run_name='__main__')\n")


def write_executable(path, contents):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(contents)
    path.chmod(0o755)


def app_package():
    cfg = config()
    return {"id": "path+file://" + cfg["manifest"] + "#" + cfg["package"], "name": cfg["package"],
            "version": "0.1.0", "source": None,
            "manifest_path": cfg["manifest"], "targets": [{"name": cfg["library"],
            "kind": ["cdylib", "rlib"], "crate_types": ["cdylib", "rlib"]}]}


def tool_package():
    targets = [{"name": "cdk_rsx_wasm", "kind": ["lib"], "crate_types": ["lib"]},
               {"name": "cdk-rsx-wasm", "kind": ["bin"], "crate_types": ["bin"]}]
    if os.environ["FAKE_WORKER"] == "b":
        targets.reverse()
    return {"id": "path+file://sdk#cdk-rsx-wasm", "name": "cdk-rsx-wasm",
            "version": "0.1.0", "source": None,
            "manifest_path": str(root() / "sdk/Cargo.toml"), "targets": targets}


def metadata(package):
    return {"packages": [package], "workspace_members": [package["id"]],
            "workspace_default_members": [package["id"]],
            "workspace_root": str(Path(package["manifest_path"]).parent),
            "resolve": {"nodes": [{"id": package["id"], "features": [], "dependencies": []}]}}


def inherited_locks():
    # Linux is the qualified test host. Pass the actual inherited lock FDs to a
    # simulated compiler grandchild, as native Rust process spawning does.
    descriptors = []
    for entry in Path("/proc/self/fd").iterdir():
        try:
            if ".cdk-rsx-build-locks/" in os.readlink(entry):
                descriptors.append(int(entry.name))
        except OSError:
            pass
    return tuple(descriptors)


def fake_cargo(arguments):
    cfg = config()
    if arguments[0] == "metadata":
        is_tool = Path(arguments[arguments.index("--manifest-path") + 1]) == root() / "sdk/Cargo.toml"
        print(json.dumps(metadata(tool_package() if is_tool else app_package())))
        return 0
    package = arguments[arguments.index("--package") + 1]
    target = arguments[arguments.index("--target") + 1]
    target_dir = Path(os.environ["CARGO_TARGET_DIR"])
    target_dir.mkdir(parents=True, exist_ok=True)
    # Cargo's lock alone is deliberately insufficient: it ends before the driver
    # and preparation processes. Preserve that individual-command serialization.
    with (target_dir / ".fake-cargo-lock").open("a+b") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if package == "cdk-rsx-wasm":
            checkpoint("tool")
            executable = target_dir / HOST / "release/cdk-rsx-wasm"
            write_executable(executable, stub("tool", cfg.get("tool_version", "original")))
            rlib = executable.with_name("libcdk_rsx_wasm.rlib")
            rlib.write_text('{"owner":"tool"}')
            print(json.dumps({"reason": "compiler-artifact", "package_id": tool_package()["id"],
                              "target": {"name": "cdk-rsx-wasm"}, "executable": str(executable)}))
            return 0
        stage = "native" if target == HOST else "wasm"
        if cfg.get("spawn_writer") and stage == "native":
            child = subprocess.Popen([sys.executable, str(HERE), "--background"], pass_fds=inherited_locks())
            event("grandchild", child_pid=child.pid)
            wait_for(root() / "events" / f"{os.environ['FAKE_WORKER']}.background")
        checkpoint(stage)
        if cfg.get("fail") == stage:
            return 101
        methods = ["value", *(["set_summary"] if cfg.get("extra") and cfg["revision"] == "v2" else [])]
        contents = json.dumps({"revision": cfg["revision"], "methods": methods,
                               **({"context": os.environ["CDK_RSX_COMPAT_CONTEXT"]} if stage == "wasm" else {})})
        if target == HOST:
            rlib = target_dir / HOST / "release" / f"lib{cfg['library']}.rlib"
            rmeta = rlib.parent / "build" / cfg["package"] / cfg["revision"] / "out" / rlib.with_suffix(".rmeta").name
            for path in (rlib, rmeta):
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(contents)
            files = [str(rlib), str(rmeta)]
        else:
            wasm = target_dir / builder.WASM_TARGET / "release" / f"{cfg['library']}.wasm"
            wasm.parent.mkdir(parents=True, exist_ok=True)
            wasm.write_text(contents)
            files = [str(wasm)]
        print(json.dumps({"reason": "compiler-artifact", "package_id": app_package()["id"],
                          "target": app_package()["targets"][0], "filenames": files,
                          "features": ["revision-two"] if cfg["revision"] == "v2" else [],
                          "fresh": cfg.get("fresh", False), "profile": {"opt_level": "3", "debuginfo": 0}}))
        event(stage + "-finished")
    return 0


def fake_rustc(arguments):
    if arguments == ["-Vv"]:
        print(f"rustc fake\nhost: {HOST}")
        return 0
    checkpoint("driver")
    if config().get("fail") == "driver":
        return 1
    paths = [Path(arg.removeprefix("rsx_app=")) for arg in arguments if arg.startswith("rsx_app=")]
    descriptions = [json.loads(path.read_text()) for path in paths]
    if descriptions[0] != descriptions[1]:
        raise ValueError("mixed native metadata/library")
    executable = Path(arguments[arguments.index("-o") + 1])
    write_executable(executable, "#!/usr/bin/env python3\nprint(" + repr(json.dumps(descriptions[0])) + ")\n")
    return 0


def fake_tool(arguments, version):
    action = arguments[0]
    checkpoint(action)
    if config().get("fail") == action:
        return 1
    wasm = Path(arguments[1])
    if action == "prepare":
        raw = json.loads(wasm.read_text())
        did = json.loads(Path(arguments[arguments.index("--wire-interface") + 1]).read_text())
        if raw["methods"] != did["methods"]:
            raise ValueError("Wire methods/modes differ")
        final = Path(arguments[2])
        final.write_text(json.dumps({**raw, "tool_version": version}))
        final.with_suffix(".memory.json").write_text(json.dumps({
            "revision": raw["revision"], "memory64": True,
            "pointer_width": 64, "address_limit": 6 << 30,
        }))
    elif action == "inspect":
        print(json.dumps({"revision": json.loads(wasm.read_text())["revision"]}))
    elif action == "compatibility":
        print(json.dumps({"format": "cdk-rsx-policy-inputs-v1", "entries": [
            {"context": json.loads(wasm.read_text())["context"], "scope": scope,
             "raw": "a" * 64, "identity": "a" * 64}
            for scope in (f"compiler/{builder.WASM_TARGET}", "recipe/cdk-rsx-source-policy")]}))
    elif action == "origin-map":
        installed = Path(arguments[2])
        raw = json.loads(wasm.read_text())
        prepared = json.loads(installed.read_text())
        if any(raw[key] != prepared[key] for key in ("revision", "methods")):
            raise ValueError("origin map mixed raw and installed revisions")
        Path(arguments[3]).write_text(json.dumps({
            "format": "cdk-rsx-sdk-origin-v1",
            "raw_sha256": hashlib.sha256(wasm.read_bytes()).hexdigest(),
            "installed_sha256": hashlib.sha256(installed.read_bytes()).hexdigest(),
            "functions": [],
        }))
    elif action == "wire-bindings":
        output = Path(arguments[2])
        output.write_text("// generated test bindings")
        output.with_name(output.stem + ".runtime.mts").write_text("// SDK semantic adapter")
        output.with_name(output.stem + ".codec.mts").write_text("// published upstream codec")
    elif action == "check-wire":
        if json.loads(wasm.read_text())["methods"] != json.loads(Path(arguments[2]).read_text())["methods"]:
            raise ValueError("Wire methods/modes differ")
    else:
        raise ValueError(f"unsupported fake Wasm tool action: {action}")
    return 0


def fake_node_identity(executable=None):
    path = root() / "sdk/bin/node"
    return {"path": str(path), "version": "v24.11.1", "bytes": path.stat().st_size, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}


def fake_transform_runtime(sources, node):
    if node != fake_node_identity():
        raise ValueError("unexpected Node fixture identity")
    outputs = []
    for source in sources:
        output = source.with_suffix(".mjs")
        output.write_bytes(b"// transformed fixture\n" + source.read_bytes())
        outputs.append(output)
    return outputs


def worker():
    cfg = config()
    builder.SDK = root() / "sdk"
    builder.node_identity = fake_node_identity
    builder.transform_wire_runtime = fake_transform_runtime
    original = builder.locked
    count = 0

    @contextmanager
    def traced(paths):
        nonlocal count
        count += 1
        index = count
        event(f"lock-{index}-attempt", paths=list(map(str, paths)))
        with original(paths) as descriptors:
            event(f"lock-{index}-acquired")
            yield descriptors

    builder.locked = traced
    sys.argv = ["build-app.py", "--manifest-path", cfg["manifest"], "--out-dir", cfg["output"],
                "--name", cfg["name"], "--offline", "--locked"]
    if cfg["revision"] == "v2":
        sys.argv.extend(["--features", "revision-two"])
    builder.main()
    event("success")


def lock_order_worker():
    cfg = config()
    original = builder.fcntl.flock
    count = 0

    def traced(handle, operation):
        nonlocal count
        count += 1
        index = count
        event(f"order-{index}-attempt")
        original(handle, operation)
        if index == 1 and os.environ["FAKE_WORKER"] == "a":
            event("order-first-held")
            wait_for(root() / "events/a.order.release")

    # Keep event logging from using this patched flock recursively.
    def unlocked_event(stage, **details):
        (root() / "events" / f"{os.environ['FAKE_WORKER']}.{stage}").touch()
    globals()["event"] = unlocked_event
    builder.fcntl.flock = traced
    paths = [root() / "locks" / name for name in cfg["order"]]
    with builder.locked(paths):
        event("order-complete")


class ConcurrencyTests(unittest.TestCase):
    def setUp(self):
        evidence = os.environ.get("BUILD_APP_TEST_EVIDENCE_DIR")
        if evidence:
            Path(evidence).mkdir(parents=True, exist_ok=True)
            self.root = Path(tempfile.mkdtemp(prefix=self._testMethodName + "-", dir=evidence)).resolve()
        else:
            temporary = tempfile.TemporaryDirectory(prefix="build-app-concurrency-")
            self.addCleanup(temporary.cleanup)
            self.root = Path(temporary.name)
        self.children = []
        self.logs = []
        self.configs = {}
        for relative in ("sdk/bin", "sdk/.cargo", "events", "workers", "output", "temporary"):
            (self.root / relative).mkdir(parents=True)
        for relative in ("rust-toolchain.toml", ".cargo/config.toml"):
            (self.root / "sdk" / relative).write_bytes((builder.SDK / relative).read_bytes())
        (self.root / "sdk/Cargo.toml").write_text("[workspace]\n")
        (self.root / "sdk/Cargo.lock").write_text("version = 4\n")
        for relative in ("tools/build-app.py", "tools/wire_runtime.py", "tools/compatibility.py", "tools/env.sh",
                         "compatibility/resolve.rs"):
            path = self.root / "sdk" / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("fixture production helper: " + relative)
        (self.root / "sdk/compatibility/approved.json").write_text(json.dumps({
            "format": "cdk-rsx-compat-registry-v1", "qualifications": []}))
        (self.root / "sdk/bin/node").write_bytes(b"Node identity fixture; never executed")
        for tool in ("rustup", "rustc", "cargo"):
            write_executable(self.root / "sdk/bin" / tool, stub(tool))
        self.addCleanup(self.reap)

    def reap(self):
        for child in self.children:
            if child.poll() is None:
                child.kill()
            child.wait()
        events = self.root / "events.jsonl"
        if events.exists():
            for line in events.read_text().splitlines():
                entry = json.loads(line)
                # execute() owns a session for each direct fake command.
                for pid in (entry["pid"], entry.get("child_pid")):
                    if pid and pid != os.getpid() and self.live(pid):
                        try:
                            os.kill(pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
        for log in self.logs:
            log.close()

    @staticmethod
    def live(pid):
        try:
            return Path(f"/proc/{pid}/stat").read_text().split(") ", 1)[1][0] != "Z"
        except (FileNotFoundError, ProcessLookupError):
            return False

    def launch(self, identifier, *, revision="v1", library="application", name=None,
               target="target", pause=None, fail=None, extra=False, fresh=False,
               tool_version="original", spawn_writer=False, order=None):
        app = self.root / "apps" / identifier
        app.mkdir(parents=True, exist_ok=True)
        manifest = app / "Cargo.toml"
        manifest.write_text("[workspace]\n")
        manifest.with_name("Cargo.lock").write_text("version = 4\n")
        cfg = dict(manifest=str(manifest), package="package-" + identifier, library=library,
                   output=str(self.root / "output"), name=name or identifier, revision=revision,
                   pause=pause, fail=fail, extra=extra, fresh=fresh, tool_version=tool_version,
                   spawn_writer=spawn_writer, order=order)
        self.configs[identifier] = cfg
        (self.root / "workers" / f"{identifier}.json").write_text(json.dumps(cfg))
        env = dict(os.environ, FAKE_ROOT=str(self.root), FAKE_WORKER=identifier,
                   CARGO_TARGET_DIR=str(self.root / target), CARGO_HOME=str(self.root / "cargo-home"),
                   TMPDIR=str(self.root / "temporary"), CARGO_BUILD_JOBS="3", CARGO_INCREMENTAL="0",
                   PYTHONDONTWRITEBYTECODE="1")
        env["PATH"] = str(self.root / "sdk/bin") + os.pathsep + env["PATH"]
        log = (self.root / f"{identifier}.log").open("w")
        self.logs.append(log)
        child = subprocess.Popen([sys.executable, str(HERE), "--lock-order" if order else "--worker"],
                                 env=env, stdout=log, stderr=subprocess.STDOUT)
        self.children.append(child)
        return child

    def seen(self, identifier, stage):
        return self.root / "events" / f"{identifier}.{stage}"

    def await_event(self, identifier, stage):
        try:
            wait_for(self.seen(identifier, stage), timeout=8)
        except TimeoutError:
            self.fail("missing " + identifier + "." + stage + "\n" + (self.root / f"{identifier}.log").read_text())

    def release(self, identifier, stage):
        self.seen(identifier, stage + ".release").touch()

    def finish(self, child, code=0):
        self.assertEqual(child.wait(timeout=10), code, "\n".join(p.read_text() for p in self.root.glob("*.log")))

    def verify(self, identifier, *, tool_version="original"):
        cfg = self.configs[identifier]
        name = cfg["name"]
        output = self.root / "output"
        prepared = json.loads((output / f"{name}.wasm").read_text())
        self.assertEqual(prepared["revision"], cfg["revision"])
        self.assertEqual(prepared["tool_version"], tool_version)
        self.assertEqual(json.loads((output / f"{name}.wire.json").read_text())["revision"], cfg["revision"])
        origin = json.loads((output / f"{name}.origin.json").read_text())
        self.assertEqual(origin["format"], "cdk-rsx-sdk-origin-v1")
        self.assertEqual(origin["raw_sha256"], hashlib.sha256((output / f"{name}.raw.wasm").read_bytes()).hexdigest())
        self.assertEqual(origin["installed_sha256"], hashlib.sha256((output / f"{name}.wasm").read_bytes()).hexdigest())
        receipt = json.loads((output / f"{name}.build.json").read_text())
        self.assertEqual(receipt["features"], ["revision-two"] if cfg["revision"] == "v2" else [])
        self.assertEqual(receipt["wasm_tool_sha256"], hashlib.sha256(stub("tool", tool_version).encode()).hexdigest())
        self.assertEqual(receipt["wire_runtime_transform"], {
            "implementation": "node:module.stripTypeScriptTypes", "version": "v24.11.1",
            "path": str(self.root / "sdk/bin/node"),
            "bytes": (self.root / "sdk/bin/node").stat().st_size,
            "sha256": hashlib.sha256((self.root / "sdk/bin/node").read_bytes()).hexdigest()})
        lines = (output / f"{name}.SHA256SUMS").read_text().splitlines()
        self.assertEqual(len(lines), 20)
        for line in lines:
            digest, filename = line.split("  ", 1)
            self.assertEqual(hashlib.sha256((output / filename).read_bytes()).hexdigest(), digest)
        self.assertFalse([path for path in output.glob(".cdk-rsx-build-*")
                          if (path / f"{name}.wasm").exists() or (path / f"{name}.wire.json").exists()])

    def test_sequential_revision_control(self):
        for identifier, revision in (("a", "v1"), ("b", "v2")):
            self.finish(self.launch(identifier, revision=revision, extra=True))
            self.verify(identifier)

    def test_same_library_serializes_native_and_wasm_reads_with_cached_messages(self):
        for index, stage in enumerate(("driver", "prepare")):
            a, b = "a" + str(index), "b" + str(index)
            first = self.launch(a, pause=stage, fresh=bool(index))
            self.await_event(a, stage)
            alias = self.root / ("target-alias" + str(index))
            alias.symlink_to(self.root / "target", target_is_directory=True)
            second = self.launch(b, revision="v2", target=alias.name, fresh=bool(index))
            self.await_event(b, "lock-3-attempt")
            self.assertFalse(self.seen(b, "native").exists())
            self.release(a, stage)
            self.finish(first)
            self.finish(second)
            self.verify(a)
            self.verify(b)

    def test_added_method_revisions_both_succeed_when_serialized(self):
        first = self.launch("a", pause="prepare", extra=True)
        self.await_event("a", "prepare")
        second = self.launch("b", revision="v2", extra=True)
        self.await_event("b", "lock-3-attempt")
        self.assertFalse(self.seen("b", "native").exists())
        self.release("a", "prepare")
        self.finish(first)
        self.finish(second)
        self.verify("a")
        self.verify("b")

    def test_unrelated_libraries_progress_and_use_private_tool_bytes(self):
        first = self.launch("a", library="first", pause="driver")
        self.await_event("a", "driver")
        second = self.launch("b", library="second", revision="v2", tool_version="replacement")
        self.finish(second)  # Must finish while A still holds its application gate.
        self.verify("b", tool_version="replacement")
        self.release("a", "driver")
        self.finish(first)
        self.verify("a")

    def test_same_destination_serializes_separate_targets_and_failed_rebuild(self):
        for index, fail in enumerate((None, "wasm")):
            a, b, name = "a" + str(index), "b" + str(index), "shared" + str(index)
            first = self.launch(a, name=name, target="target-a", pause="check-wire")
            self.await_event(a, "check-wire")
            second = self.launch(b, name=name, target="target-b", revision="v2", fail=fail, extra=True)
            self.await_event(b, "lock-1-attempt")
            self.assertFalse(self.seen(b, "tool").exists())
            self.release(a, "check-wire")
            self.finish(first)
            self.finish(second, 1 if fail else 0)
            if fail:
                self.assertFalse((self.root / "output" / f"{name}.SHA256SUMS").exists())
                for suffix in ("wasm", "wire.json", "memory.json", "inspect.json"):
                    self.assertEqual(json.loads((self.root / "output" / f"{name}.{suffix}").read_text())["revision"], "v1")
            else:
                self.verify(b)

    def test_tool_library_collision_does_not_deadlock_or_overwrite_native_input(self):
        first = self.launch("a", library="cdk_rsx_wasm", pause="driver")
        self.await_event("a", "driver")
        second = self.launch("b", library="unrelated", revision="v2", tool_version="replacement")
        self.await_event("b", "lock-2-attempt")
        self.assertFalse(self.seen("b", "tool").exists())
        self.release("a", "driver")
        self.finish(first)
        self.finish(second)
        self.verify("a")
        self.verify("b", tool_version="replacement")

    def test_multiple_locks_have_one_order_even_when_callers_reverse_them(self):
        first = self.launch("a", order=["second", "first"])
        self.await_event("a", "order-first-held")
        second = self.launch("b", order=["first", "second"])
        self.await_event("b", "order-1-attempt")
        self.seen("a", "order.release").touch()
        self.finish(first)
        self.finish(second)
        self.assertTrue(self.seen("a", "order-complete").exists())
        self.assertTrue(self.seen("b", "order-complete").exists())

    def gates_for(self, identifier, stage):
        cfg = self.configs[identifier]
        paths = [builder.lock_path(self.root / "output", "destination", cfg["name"])]
        if stage == "tool":
            paths.extend([builder.library_lock(self.root / "target", "cdk_rsx_wasm"),
                          builder.lock_path(self.root / "target", "release", "binary", HOST, "cdk-rsx-wasm")])
        else:
            paths.append(builder.library_lock(self.root / "target", cfg["library"]))
        return paths

    def assert_gate_state(self, paths, *, blocked):
        for path in paths:
            with path.open("a+b") as handle:
                if blocked:
                    with self.assertRaises(BlockingIOError, msg=str(path)):
                        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
                else:
                    fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def stage_pid(self, identifier, stage):
        return next(json.loads(line)["pid"] for line in (self.root / "events.jsonl").read_text().splitlines()
                    if json.loads(line)["worker"] == identifier and json.loads(line)["stage"] == stage)

    def await_exit(self, pid):
        deadline = time.monotonic() + 8
        while self.live(pid) and time.monotonic() < deadline:
            time.sleep(0.01)
        self.assertFalse(self.live(pid), f"writer {pid} is still active")

    def test_sigkill_orphan_writers_keep_destination_application_and_tool_locks(self):
        for stage in ("native", "driver", "prepare", "tool"):
            with self.subTest(stage=stage):
                identifier = stage
                child = self.launch(identifier, pause=stage)
                self.await_event(identifier, stage)
                pid = self.stage_pid(identifier, stage)
                paths = self.gates_for(identifier, stage)
                child.kill()
                child.wait(timeout=5)
                self.assertTrue(self.live(pid))
                self.assert_gate_state(paths, blocked=True)
                self.release(identifier, stage)
                self.await_exit(pid)
                self.assert_gate_state(paths, blocked=False)
                self.assertFalse((self.root / "output" / f"{identifier}.SHA256SUMS").exists())

    def test_cancellation_kills_and_reaps_the_command_process_group(self):
        child = self.launch("a", pause="native", spawn_writer=True)
        self.await_event("a", "native")
        self.await_event("a", "background")
        direct = self.stage_pid("a", "native")
        descendant = self.stage_pid("a", "background")
        os.kill(child.pid, signal.SIGINT)
        self.assertNotEqual(child.wait(timeout=8), 0)
        self.await_exit(direct)
        self.await_exit(descendant)
        self.assert_gate_state(self.gates_for("a", "native"), blocked=False)
        self.assertEqual([p.name for p in (self.root / "output").glob(".cdk-rsx-build-*")], [".cdk-rsx-build-locks"])
        self.finish(self.launch("b"))
        self.verify("b")


def main():
    if sys.argv[1:2] == ["--fake"]:
        tool, version, *arguments = sys.argv[2:]
        if tool == "rustup":
            print(root() / "sdk/bin/rustc")
            return
        action = {"cargo": lambda: fake_cargo(arguments), "rustc": lambda: fake_rustc(arguments),
                  "tool": lambda: fake_tool(arguments, version)}[tool]
        try:
            raise SystemExit(action())
        except BrokenPipeError:
            os._exit(0)  # A deliberately SIGKILLed builder closed its capture pipe.
    elif sys.argv[1:] == ["--worker"]:
        worker()
    elif sys.argv[1:] == ["--lock-order"]:
        lock_order_worker()
    elif sys.argv[1:] == ["--background"]:
        event("background")
        wait_for(root() / "events" / f"{os.environ['FAKE_WORKER']}.background.release")
        (root() / "unexpected-background-write").write_text("writer survived cancellation")
    else:
        unittest.main()


if __name__ == "__main__":
    main()
