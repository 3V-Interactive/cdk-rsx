#!/usr/bin/env python3
"""Build, replay and fuzz native SDK targets; every writable path stays in tests/fuzz/."""
import argparse
import fcntl
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parent
REPOSITORY = ROOT.parents[1]
TMP = ROOT / "tmp"
TARGETS = tuple(target["name"] for target in tomllib.loads((ROOT / "Cargo.toml").read_text())["bin"]
                if target["name"] != "smoke")
CARGO_FUZZ_VERSION = "0.13.2"
FAILURE_PREFIXES = ("crash-", "timeout-", "oom-", "leak-")


def environment():
    inherited = dict(os.environ)
    for name in ("BASH_ENV", "ENV", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER",
                 "RUSTC_WORKSPACE_WRAPPER", "LD_PRELOAD", "LD_AUDIT", "ASAN_OPTIONS",
                 "LSAN_OPTIONS", "UBSAN_OPTIONS", "TSAN_OPTIONS", "MSAN_OPTIONS",
                 "LLVM_PROFILE_FILE", "MALLOC_TRACE"):
        inherited.pop(name, None)
    process = subprocess.run(
        ["bash", "--noprofile", "--norc", "-c", 'source "$1" >&2 && env -0',
         "fuzz-env", str(ROOT / "scripts/env.sh")],
        cwd=ROOT, capture_output=True, check=True,
        env={**inherited, "RUSTUP_AUTO_INSTALL": "0"},
    )
    return dict(entry.split("=", 1) for entry in process.stdout.decode().split("\0") if entry)


def call(command, env, **kwargs):
    subprocess.run(list(map(str, command)), cwd=ROOT, env=env, check=True, **kwargs)


def cargo(env):
    return Path(env["RUSTC"]).parent / "cargo"


def cached_archives(env):
    """Copy immutable cached archives; never let Cargo write another checkout's cache."""
    caches = [REPOSITORY / "cdk-rsx/.cargo-home", Path.home() / ".cargo",
              REPOSITORY / "verification/tmp/product-cargo-home"]
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text())
    for package in lock["package"]:
        if not package.get("source", "").startswith("registry+"):
            continue
        filename = f"{package['name']}-{package['version']}.crate"
        for home in caches:
            matches = list((home / "registry/cache").glob("*/" + filename))
            if not matches:
                continue
            source = matches[0]
            destination = Path(env["CARGO_HOME"]) / "registry/cache" / source.parent.name / filename
            destination.parent.mkdir(parents=True, exist_ok=True)
            if not destination.exists():
                shutil.copyfile(source, destination)
            break


def prepare(env, coverage):
    cached_archives(env)
    # Preparation is the only command allowed to fetch packages, into the private home.
    online = {**env, "CARGO_NET_OFFLINE": "false"}
    call([cargo(env), "fetch", "--locked", "--manifest-path", ROOT / "Cargo.toml"], online)
    if coverage:
        call([cargo(env), "install", "cargo-fuzz", "--version", "=" + CARGO_FUZZ_VERSION,
              "--locked", "--root", TMP / "tools", "--target-dir", TMP / "tool-target"], online)


def check_registration(binary, env=None):
    registered = subprocess.check_output([str(binary), "--list"], env=env, text=True).splitlines()
    if set(registered) != set(TARGETS) or len(registered) != len(set(registered)):
        raise RuntimeError("Cargo fuzz targets and native smoke registration differ")
    return registered


def build_smoke(env):
    selected = {**env, "CARGO_TARGET_DIR": str(TMP / "smoke-target")}
    call([cargo(env), "build", "--release", "--locked", "--offline", "--bin", "smoke",
          "--manifest-path", ROOT / "Cargo.toml"], selected)
    binary = TMP / "smoke-target" / selected["CARGO_BUILD_TARGET"] / "release/smoke"
    check_registration(binary, selected)
    return binary, selected


def decode_hex(path):
    return bytes.fromhex("".join(line.split("#", 1)[0] for line in path.read_text().splitlines()))


def coverage_run(env, args):
    tool = TMP / "tools/bin/cargo-fuzz"
    if not tool.is_file():
        raise RuntimeError("run ./tests/fuzz/run.py prepare --coverage once to install private fuzz tools")
    version = subprocess.check_output([str(tool), "--version"], env=env, text=True).strip()
    if version != f"cargo-fuzz {CARGO_FUZZ_VERSION}":
        raise RuntimeError("private cargo-fuzz version differs: " + version)
    env = {**env, "CARGO_TARGET_DIR": str(TMP / "coverage-target")}
    # cargo-fuzz has no --locked option; reject a stale lock before its build.
    call([cargo(env), "metadata", "--locked", "--offline", "--features", "coverage",
          "--format-version", "1", "--manifest-path", ROOT / "Cargo.toml"], env,
         stdout=subprocess.DEVNULL)
    names = TARGETS if args.target == "all" else (args.target,)
    # Keep the corpus across runs, but never mix failure evidence. Even the
    # same crashing input (and thus the same filename) can recur on a rerun.
    artifact_root = TMP / "artifacts"
    artifact_root.mkdir(exist_ok=True)
    run_dir = Path(tempfile.mkdtemp(prefix="run-", dir=artifact_root))
    failed, found = {}, {}
    for name in names:
        corpus = TMP / "corpus" / name
        artifacts = run_dir / name
        corpus.mkdir(parents=True, exist_ok=True)
        artifacts.mkdir()
        if args.action == "replay":
            selected_input = args.input.resolve()
            if not selected_input.is_file():
                raise ValueError("replay input must be a file: " + str(selected_input))
            if selected_input.suffix == ".hex":
                decoded = decode_hex(selected_input)
                selected_input = TMP / "replay-input"
                selected_input.write_bytes(decoded)
            budget = "-runs=1"
        else:
            for path in sorted((ROOT / "seeds" / name).glob("*.hex")):
                destination = corpus / ("seed-" + path.stem)
                destination.write_bytes(decode_hex(path))
            selected_input = corpus
            budget = f"-max_total_time={args.seconds}"
        timeout = getattr(args, "timeout", 30)
        command = [tool, "fuzz", "run", "--fuzz-dir", ROOT, "--features", "coverage",
                   name, selected_input, "--", budget, f"-timeout={timeout}",
                   "-rss_limit_mb=2048", "-malloc_limit_mb=256", "-max_len=4096",
                   f"-seed={getattr(args, 'seed', 1)}",
                   "-print_final_stats=1", "-artifact_prefix=" + str(artifacts) + "/"]
        jobs = getattr(args, "jobs", 1)
        if jobs > 1:
            command += [f"-fork={jobs}", "-ignore_crashes=1", "-ignore_timeouts=1", "-ignore_ooms=1"]
        print(f"coverage target={name} input={selected_input} budget={budget} artifacts={artifacts}", flush=True)
        try:
            call(command, env)
        except subprocess.CalledProcessError as error:
            if args.action == "replay":
                raise
            # One target's failure must not hide every target after it.
            failed[name] = f"exit {error.returncode}"
        saved = sorted(path.name for path in artifacts.iterdir() if path.is_file())
        if saved:
            found[name] = saved
            # libFuzzer fork mode returns the last child's status. Earlier
            # workers can leave failures even on exit 0. Slow units are advisory.
            if any(filename.startswith(FAILURE_PREFIXES) for filename in saved):
                failed.setdefault(name, "saved failure input")
    if args.action != "replay" or failed:
        print(f"summary: {len(names)} targets, {len(failed)} failed, {len(found)} with saved inputs", flush=True)
        for name, reason in failed.items():
            print(f"  failed {name}: {reason}", flush=True)
        for name, saved in found.items():
            print(f"  saved {name} in {run_dir / name}: {', '.join(saved)}", flush=True)
        if failed:
            raise RuntimeError("fuzz targets failed: " + ", ".join(failed))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    prep = sub.add_parser("prepare", help="fetch locked dependencies; optionally install private cargo-fuzz")
    prep.add_argument("--coverage", action="store_true")
    registration = sub.add_parser("check-registration", help="check a privately built smoke binary without opening shared caches")
    registration.add_argument("binary", type=Path)
    smoke = sub.add_parser("smoke", help="fast native deterministic seeds and mutation sequences")
    smoke.add_argument("target", choices=("all", *TARGETS), nargs="?", default="all")
    smoke.add_argument("--cases", type=int, default=64)
    smoke.add_argument("--seed", default="0x6e6577737461636b")
    replay = sub.add_parser("replay", help="replay one authored hex seed or raw libFuzzer artifact")
    replay.add_argument("target", choices=TARGETS)
    replay.add_argument("input", type=Path)
    replay.add_argument("--coverage", action="store_true", help="use the instrumented libFuzzer binary")
    fuzz = sub.add_parser("fuzz", help="coverage-guided native fuzzing with AddressSanitizer")
    fuzz.add_argument("target", choices=("all", *TARGETS))
    fuzz.add_argument("--seconds", type=int, default=10)
    fuzz.add_argument("--seed", type=int, default=1)
    fuzz.add_argument("--jobs", type=int, default=1, help="parallel workers per target; continues past crashes")
    fuzz.add_argument("--timeout", type=int, default=30, help="seconds per input under AddressSanitizer")
    args = parser.parse_args()
    if args.action == "check-registration":
        names = check_registration(args.binary.resolve())
        print(f"All {len(names)} Cargo fuzz targets are registered in the smoke binary")
        return
    if (args.action == "smoke" and args.cases < 0) or (args.action == "fuzz" and (args.seconds < 1 or args.jobs < 1)):
        parser.error("cases must be nonnegative; seconds and jobs positive")
    TMP.mkdir(exist_ok=True)
    with (TMP / ".runner.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error:
            raise RuntimeError("another fuzz build/run owns the private cache") from error
        env = environment()
        if args.action == "prepare":
            prepare(env, args.coverage)
        elif args.action == "replay" and args.coverage:
            coverage_run(env, args)
        elif args.action in ("smoke", "replay"):
            binary, env = build_smoke(env)
            options = ([args.target, "--cases", str(args.cases), "--seed", args.seed]
                       if args.action == "smoke" else [args.target, "--replay", str(args.input.resolve())])
            call([binary, *options], env)
        else:
            coverage_run(env, args)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError, subprocess.CalledProcessError) as error:
        print("fuzz: " + str(error), file=sys.stderr)
        sys.exit(1)
