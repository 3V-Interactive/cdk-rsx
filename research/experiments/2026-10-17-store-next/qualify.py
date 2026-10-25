#!/usr/bin/env python3
"""Record existing qualification commands against one frozen integrated SDK."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "research/artifacts/2026-10-17-store-next/qualification"
HELPERS = ROOT / "research/experiments/2026-10-17-trial-fixes/cleanup"
COMMANDS = {
    "native": '''bash ver1/tools/check.sh
cargo test --offline --locked --target "$ICRUSTMEM_HOST_TARGET" --all-features \
  --manifest-path ver1/tests/fixtures/recursive-folders/Cargo.toml
''',
    "apps": '''cp ver1/tests/apps/report.json "$TASK_QUAL_OUT/apps-report.before.json"
bash ver1/tools/run-examples.sh
cp ver1/tests/apps/report.json "$TASK_QUAL_OUT/apps-report.json"
python3 research/experiments/2026-10-17-trial-fixes/cleanup/archive-canonical.py \
  "$PWD" "$TASK_QUAL_OUT/canonical"
CARGO_BUILD_JOBS=4 bash ver1/tools/run-standalone.sh "$TASK_QUAL_OUT/standalone"
''',
    "memory": '''export ICRUSTMEM_IC_REPORT=tmp/store-next-memory-demo.json
bash ver1/tools/wasm-retain/smoke.sh
cp "ver1/$ICRUSTMEM_IC_REPORT" "$TASK_QUAL_OUT/memory-demo-report.json"
mkdir "$TASK_QUAL_OUT/memory-demo-artifacts"
cp ver1/target/ic/memory-demo-{v1,v2,stable-placement}.{wasm,memory.json,inspect.json} \
  ver1/target/ic/{SHA256SUMS,toolchain.txt,source-before-build.sha256,source-after-build.sha256} \
  "$TASK_QUAL_OUT/memory-demo-artifacts/"
''',
    "collections": '''qual=research/experiments/2026-10-17-new-collections/qualification
export RSX_NEW_COLLECTIONS_QUALIFICATION_OUT="$TASK_QUAL_OUT/new-collections"
bash "$qual/build.sh"
python3 "$qual/run.py"
git diff --exit-code -- "$qual/runner/Cargo.lock" "$qual/conversion-canister/Cargo.lock"
''',
    "raw": '''lane=research/experiments/2026-10-17-store-next/lifetimes
python3 ver1/tools/build-app.py --manifest-path "$lane/ic-fixture/Cargo.toml" \
  --offline --locked --out-dir "$TASK_QUAL_OUT/raw-lifetimes" --name raw-lifetimes
cargo run --offline --locked --target "$ICRUSTMEM_HOST_TARGET" \
  --manifest-path "$lane/ic-runner/Cargo.toml" -- \
  "$TASK_QUAL_OUT/raw-lifetimes/raw-lifetimes.wasm" "$TASK_QUAL_OUT/raw-lifetimes-report.json"
''',
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=COMMANDS)
    parser.add_argument("--output-dir", type=Path, default=OUT)
    args = parser.parse_args()
    out = args.output_dir.resolve()
    if not out.is_relative_to((ROOT / "research/artifacts").resolve()):
        parser.error("output must be inside this repository research/artifacts directory")
    out.mkdir(parents=True, exist_ok=True)
    name = args.phase
    receipt = out / f"{name}.json"
    if receipt.exists():
        parser.error(f"preserve existing receipt before another attempt: {receipt}")
    before, after = [out / f"{name}-source-{stage}.sha256" for stage in ("before", "after")]
    manifest = [sys.executable, str(ROOT / "ver1/tools/source-manifest.py")]
    subprocess.run(manifest + [str(before)], check=True)
    env = dict(os.environ)
    env.update(CARGO_HOME=str(ROOT / "ver1/.cargo-home"),
               CARGO_TARGET_DIR=str(ROOT / "ver1/target"), TMPDIR=str(ROOT / "ver1/tmp"),
               CARGO_BUILD_JOBS="4", CARGO_INCREMENTAL="0", CARGO_NET_OFFLINE="true",
               CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0",
               POCKET_IC_BIN=str(ROOT / "ver1/tmp/pocketic16/pocket-ic"),
               TASK_QUAL_OUT=str(out))
    script = '''source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_PANIC
''' + COMMANDS[name]
    script_path = out / f"{name}.sh"
    script_path.write_text("#!/usr/bin/env bash\nset -euo pipefail\n" + script)
    log = out / f"{name}.log"
    command = [sys.executable, str(HELPERS / "run-pocketic.py"), "--log", str(log),
               "--receipt", str(out / f"{name}-processes.json"), "--",
               "bash", str(script_path)]
    started = datetime.now(timezone.utc).isoformat()
    code = subprocess.run(command, cwd=ROOT, env=env).returncode
    subprocess.run(manifest + [str(after)], check=True)
    content = log.read_text()
    tests = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", content, re.M)
    result = dict(phase=name, started_utc=started,
                  finished_utc=datetime.now(timezone.utc).isoformat(), exit_code=code,
                  source_unchanged=before.read_bytes() == after.read_bytes(),
                  source_inventory_sha256=sha(before), source_files=len(before.read_text().splitlines()),
                  command=command, qualifier_sha256=sha(Path(__file__)),
                  process_helper_sha256=sha(HELPERS / "run-pocketic.py"),
                  script_sha256=sha(script_path), log_sha256=sha(log),
                  rust_test_executions=sum(int(p) for p, _, _ in tests),
                  rust_suites=len(tests), ignored=sum(int(i) for _, _, i in tests))
    receipt.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result))
    raise SystemExit(code or (0 if result["source_unchanged"] else 1))


if __name__ == "__main__":
    main()
