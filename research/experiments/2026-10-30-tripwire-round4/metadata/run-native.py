#!/usr/bin/env python3
"""Run the explicit leased native gate plan; preserve every attempt."""
from pathlib import Path
import datetime, gzip, hashlib, json, os, re, subprocess, sys, time
ROOT = Path("/srv/shared/code/newstack/playground/tripwire-r4-20261030/metadata")
EVIDENCE = Path(__file__).resolve().parent
attempt = int(sys.argv[1])
output = EVIDENCE / f"native-{attempt}"
output.mkdir()
plan = json.loads((EVIDENCE / "gate-plan.json").read_text())
assert Path(os.environ["CARGO_TARGET_DIR"]).resolve() == Path(plan["target"])
names = ["rrt-metadata", "sdk-metadata", "reactor-tripwire", "reactor-default", "fourcans-tripwire", "callback-tripwire-check"]
def git(*args, cwd=ROOT):
    return subprocess.check_output(["git", *args], cwd=cwd, text=True).strip()
def sources():
    return {
        "factory": git("rev-parse", "HEAD"),
        "factory_status": git("status", "--short"),
        "sdk": git("rev-parse", "HEAD", cwd=ROOT / "cdk-rsx"),
        "sdk_status": git("status", "--short", cwd=ROOT / "cdk-rsx"),
        "gitlink": git("ls-tree", "HEAD", "cdk-rsx"),
        "files": {f["path"]: hashlib.sha256((ROOT / f["path"]).read_bytes()).hexdigest()
                  for f in json.loads((EVIDENCE / "source-before-native.json").read_text())["files"]},
    }
receipt = {
    "factory_root": str(ROOT), "target": os.environ["CARGO_TARGET_DIR"],
    "started_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "rustc": subprocess.check_output([os.environ["RUSTC"], "-vV"], text=True),
    "before": sources(), "commands": [], "pass": False,
}
assert receipt["before"]["factory_status"] == ""
assert receipt["before"]["sdk_status"] == ""
try:
    for name, command in zip(names, plan["native_commands"]):
        print(f"START {name}: {' '.join(command)}", flush=True)
        start = time.monotonic()
        log = output / f"{name}.log"
        with log.open("wb") as stream:
            result = subprocess.run(command, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT,
                                    env={**os.environ, "CARGO_TERM_COLOR": "never"})
        data = log.read_bytes()
        entry = {"name": name, "argv": command, "exit_code": result.returncode,
                 "seconds": time.monotonic() - start,
                 "log_sha256": hashlib.sha256(data).hexdigest(),
                 "test_results": re.findall(r"test result: (?:ok|FAILED)\. [^\n]+", data.decode(errors="replace"))}
        if name.endswith("metadata"):
            packed = log.with_suffix(".log.gz")
            with gzip.GzipFile(filename=str(packed), mode="wb", mtime=0) as stream:
                stream.write(data)
            log.unlink()
            entry["log"] = str(packed.relative_to(EVIDENCE))
        else:
            entry["log"] = str(log.relative_to(EVIDENCE))
        receipt["commands"].append(entry)
        print(f"END {name}: exit={result.returncode} seconds={entry['seconds']:.2f}", flush=True)
        if result.returncode:
            print(data.decode(errors="replace")[-12000:], flush=True)
            break
    receipt["pass"] = len(receipt["commands"]) == len(names) and all(r["exit_code"] == 0 for r in receipt["commands"])
finally:
    receipt["after"] = sources()
    receipt["source_unchanged"] = receipt["before"] == receipt["after"]
    receipt["finished_utc"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
print(json.dumps({"pass": receipt["pass"], "source_unchanged": receipt["source_unchanged"], "receipt": str(output / "receipt.json")}), flush=True)
sys.exit(0 if receipt["pass"] and receipt["source_unchanged"] else 1)
