#!/usr/bin/env python3
"""Research-only canonical native/raw-Wasm overlap, with fresh interface checks."""
from concurrent.futures import ThreadPoolExecutor, as_completed
from contextlib import contextmanager
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import signal
import subprocess
import threading
import time

SDK = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("parallel_build_app", SDK / "tools/build-app.py")
builder = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(builder)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


class FrozenInputs:
    """Explicit reviewed input closure; not automatic dependency discovery."""

    def __init__(self, manifest, root):
        self.path = Path(manifest).resolve(strict=True)
        self.root = Path(root).resolve(strict=True)
        self.manifest_sha = sha(self.path)
        self.data = json.loads(self.path.read_text())
        if self.data.get("format") != 1:
            raise ValueError("input manifest format must be 1")
        self.inputs = {}
        for relative, digest in self.data["inputs"].items():
            path = (self.root / relative).resolve(strict=True)
            if Path(relative).is_absolute() or not path.is_relative_to(self.root):
                raise ValueError("frozen inputs must remain inside source root")
            self.inputs[path] = digest
        self.verify()

    def verify(self):
        if sha(self.path) != self.manifest_sha:
            raise ValueError("input manifest changed during build")
        for path, digest in self.inputs.items():
            if sha(path) != digest:
                raise ValueError(f"frozen input changed: {path}")

    def validate(self, package, library, metadata, feature_options, args):
        if not args.locked:
            raise ValueError("stage experiment requires --locked")
        if (package["name"], library["name"], feature_options) != (
            self.data["package"], self.data["library"], self.data["feature_options"],
        ):
            raise ValueError("package, library or features differ from input manifest")
        if bool(args.page_profile) != bool(self.data.get("page_profile", False)):
            raise ValueError("page-profile artifact mode differs from frozen input manifest")
        required = {
            Path(args.manifest_path).resolve(), Path(package["manifest_path"]).resolve(),
            Path(metadata["workspace_root"]).resolve() / "Cargo.lock",
            SDK / "Cargo.lock", SDK / "rust-toolchain.toml", SDK / ".cargo/config.toml",
            SDK / "tools/build-app.py", Path(__file__).resolve(),
        }
        missing = required - self.inputs.keys()
        if missing:
            raise ValueError(f"input manifest omits required input: {sorted(map(str, missing))}")
        self.verify()


class Processes:
    """Own process sessions across worker threads and spawn/cancel races."""

    def __init__(self, grace=0.5, evidence=None):
        self.grace = grace
        self.lock = threading.Lock()
        self.cancel_lock = threading.Lock()
        self.children = set()
        self.cancelled = False
        self.evidence = evidence

    def artifacts(self, command, messages):
        if self.evidence is None:
            return
        target = command[command.index("--target") + 1]
        label = "wasm" if target == builder.WASM_TARGET else "native"
        fingerprints = {}
        for message in messages:
            if message.get("reason") != "compiler-artifact":
                continue
            for filename in message["filenames"]:
                for path in (Path(filename).parent.parent / "fingerprint").glob("*.json"):
                    fingerprints[str(path)] = {"sha256": sha(path), "data": json.loads(path.read_text())}
        (self.evidence / f"{label}-cargo.json").write_text(json.dumps({
            "command": command, "messages": messages, "fingerprints": fingerprints,
        }, indent=2) + "\n")

    def check(self):
        with self.lock:
            if self.cancelled:
                raise RuntimeError("application stage cancelled")

    def add(self, child):
        with self.lock:
            self.children.add(child)
            cancelled = self.cancelled
        if cancelled:
            self._signal([child], signal.SIGKILL)

    def remove(self, child):
        with self.lock:
            self.children.discard(child)

    @staticmethod
    def _signal(children, sig):
        for child in children:
            try:
                os.killpg(child.pid, sig)
            except ProcessLookupError:
                pass

    def cancel(self):
        with self.cancel_lock:
            with self.lock:
                if self.cancelled:
                    return
                self.cancelled = True
                children = list(self.children)
            try:
                self._signal(children, signal.SIGTERM)
                deadline = time.monotonic() + self.grace
                while time.monotonic() < deadline:
                    with self.lock:
                        if not self.children:
                            break
                    time.sleep(0.01)
            finally:
                # A second interruption during the grace period must still
                # stop TERM-resistant children before worker join/reap.
                with self.lock:
                    self._signal(list(self.children), signal.SIGKILL)


class Stages:
    def __init__(self, native_target, frozen, evidence, *, parallel=True):
        self.native_target = Path(native_target).resolve()
        self.native_target.mkdir(parents=True, exist_ok=True)
        self.frozen = frozen
        self.evidence = Path(evidence).resolve()
        self.evidence.mkdir(parents=True, exist_ok=True)
        self.parallel = parallel
        self.processes = Processes(evidence=self.evidence)
        self.log_lock = threading.Lock()
        self.results = {}

    def record(self, event, **details):
        with self.log_lock:
            with (self.evidence / "events.jsonl").open("a") as log:
                log.write(json.dumps({"event": event, "monotonic": time.monotonic(), **details}) + "\n")

    def validate(self, package, library, metadata, feature_options, args, env):
        self.wasm_target = Path(env["CARGO_TARGET_DIR"]).resolve()
        if self.native_target == self.wasm_target:
            raise ValueError("native and Wasm stages require distinct physical target directories")
        output = Path(args.out_dir).resolve()
        if self.evidence == output:
            raise ValueError("stage evidence must be separate from canonical artifact directory")
        self.frozen.validate(package, library, metadata, feature_options, args)
        self.record("targets", native=str(self.native_target), wasm=str(self.wasm_target))

    def verify(self):
        self.frozen.verify()

    def _one(self, label, action, interface_path):
        token = builder._process_scope.set(self.processes)
        started = time.monotonic()
        self.record("stage-start", stage=label)
        try:
            self.processes.check()
            result = action()
            details = {"seconds": time.monotonic() - started, "status": "passed"}
            if label == "native":
                details.update(features=result["features"], fresh=result.get("fresh"), interface_sha256=sha(interface_path))
                (self.evidence / "native-success.wire.json").write_bytes(interface_path.read_bytes())
            else:
                raw, app = result
                details.update(features=app["features"], fresh=app.get("fresh"),
                               raw_wasm=str(raw), raw_sha256=sha(raw))
                (self.evidence / "wasm-success.raw.wasm").write_bytes(raw.read_bytes())
            return result
        except BaseException as error:
            details = {"seconds": time.monotonic() - started, "status": "failed", "error": repr(error)}
            raise
        finally:
            self.results[label] = details
            self.record("stage-end", stage=label, **details)
            builder._process_scope.reset(token)

    def run(self, native, wasm, interface_path):
        self.verify()
        pool = ThreadPoolExecutor(max_workers=2)
        failure = None
        try:
            if self.parallel:
                futures = {pool.submit(self._one, label, action, interface_path): label
                           for label, action in (("native", native), ("wasm", wasm))}
                values = {}
                for future in as_completed(futures):
                    values[futures[future]] = future.result()
                return values["native"], values["wasm"]
            return self._one("native", native, interface_path), self._one("wasm", wasm, interface_path)
        except BaseException as error:
            failure = error
            self.processes.cancel()
            raise
        finally:
            pool.shutdown(wait=True, cancel_futures=True)
            self.record("workers-reaped", failed=failure is not None)
            try:
                self.verify()
            except (ValueError, OSError) as error:
                self.record("source-check-failed", error=repr(error))
                if failure is None:
                    raise
                failure.add_note(f"source verification after failure also failed: {error}")

    def receipt(self):
        return {"mode": "parallel" if self.parallel else "sequential", "stages": self.results,
                "native_target": str(self.native_target), "wasm_target": str(self.wasm_target),
                "input_manifest": str(self.frozen.path), "input_manifest_sha256": self.frozen.manifest_sha}


def main():
    parser = builder.argument_parser()
    parser.description = __doc__
    parser.add_argument("--native-target", required=True)
    parser.add_argument("--frozen-inputs", required=True)
    parser.add_argument("--source-root", required=True)
    parser.add_argument("--evidence", required=True)
    parser.add_argument("--sequential", action="store_true", help="matched two-target sequential control")
    args = parser.parse_args()
    stages = Stages(args.native_target, FrozenInputs(args.frozen_inputs, args.source_root),
                    args.evidence, parallel=not args.sequential)
    original_locked = builder.locked

    @contextmanager
    def observed(paths):
        started = time.monotonic()
        with original_locked(paths) as fds:
            stages.record("locks-acquired", paths=list(map(str, paths)), seconds=time.monotonic() - started)
            yield fds

    builder.locked = observed
    def interrupted(*_):
        raise KeyboardInterrupt()

    previous_term = signal.signal(signal.SIGTERM, interrupted)
    try:
        builder.build(args, _application_stages=stages)
    except subprocess.CalledProcessError as error:
        parser.exit(1, f"parallel-build: stage failed (exit {error.returncode})\n")
    except KeyboardInterrupt:
        parser.exit(130, "parallel-build: interrupted after stopping/reaping stages\n")
    except (ValueError, OSError, RuntimeError) as error:
        parser.exit(1, f"parallel-build: {error}\n")
    finally:
        try:
            stages.verify()
        except (ValueError, OSError) as error:
            stages.record("final-source-check-failed", error=repr(error))
        signal.signal(signal.SIGTERM, previous_term)


if __name__ == "__main__":
    main()
