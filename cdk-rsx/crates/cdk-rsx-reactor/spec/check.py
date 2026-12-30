#!/usr/bin/env python3
"""Run bounded Reactor models and require each deliberate mutant to fail."""

import argparse
import hashlib
import json
import os
import re
import subprocess
import tempfile
from datetime import datetime, timezone
from pathlib import Path

VERSION = "1.7.4"
SHA256 = "936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88"
URL = f"https://github.com/tlaplus/tlaplus/releases/download/v{VERSION}/tla2tools.jar"
SPEC = Path(__file__).resolve().parent
CASES = [
    ("Delivery", "Delivery", None),
    ("DeliveryBatched", "Delivery", None),
    ("Slots", "Slots", None),
    ("Subscription", "Subscription", None),
    ("Scheduler", "Scheduler", None),
    ("RoundTrip", "RoundTrip", None),
    ("DeliveryForgetBug", "Delivery", "PrefixAcknowledgement"),
    ("DeliveryOriginBug", "Delivery", "ImmutableOrigin"),
    ("DeliveryRecoveryBug", "Delivery", "PrefixAcknowledgement"),
    ("SlotsTimeoutBug", "Slots", "CallbackCap"),
    ("SubscriptionLateBug", "Subscription", "NoMissedCompletion"),
    ("SchedulerPriorityBug", "Scheduler", "PriorityRespected"),
    ("SchedulerWakeBug", "Scheduler", "ImmediateCoalesced"),
    ("SchedulerDeadlineBug", "Scheduler", "AbsoluteDeadlines"),
    ("RoundTripNoReserveBug", "RoundTrip", "CanMakeDurableProgress"),
    ("RoundTripEarlyEventBug", "RoundTrip", "CanMakeDurableProgress"),
]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", type=Path, help="Existing pinned TLC jar; hash is always checked")
    parser.add_argument("--output", type=Path, default=Path(tempfile.gettempdir()) / "reactor-tlc-results")
    args = parser.parse_args()
    cache = Path(os.environ.get("REACTOR_TLC_CACHE", Path(tempfile.gettempdir()) / "reactor-tlc-cache"))
    jar = args.jar or cache / f"tla2tools-{VERSION}.jar"
    if not jar.exists():
        if args.jar:
            raise SystemExit(f"Missing jar: {jar}")
        cache.mkdir(parents=True, exist_ok=True)
        subprocess.run(["curl", "--fail", "--location", "--silent", "--show-error", URL, "-o", str(jar)], check=True)
    if digest(jar) != SHA256:
        raise SystemExit(f"TLC jar hash mismatch: {jar}; expected {SHA256}")
    jar = jar.resolve()
    args.output.mkdir(parents=True, exist_ok=True)
    results = []
    for name, module, violation in CASES:
        with tempfile.TemporaryDirectory(prefix="reactor-tlc-state-") as states:
            command = ["java", "-XX:+UseParallelGC", "-Xmx512m", "-cp", str(jar), "tlc2.TLC",
                       "-workers", "1", "-fp", "0", "-seed", "1", "-metadir", states,
                       "-config", str(SPEC / f"{name}.cfg"), str(SPEC / f"{module}.tla")]
            process = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                     text=True, timeout=120)
        output = process.stdout
        (args.output / f"{name}.txt").write_text(output)
        if violation:
            expected = f"Error: Invariant {violation} is violated."
            passed = process.returncode == 12 and expected in output
        else:
            passed = process.returncode == 0 and "Model checking completed. No error has been found." in output
            passed = passed and "Finished checking temporal properties" in output
        if not passed or "Warning: The EXCEPT was applied to non-existing fields" in output:
            raise SystemExit(f"Unexpected TLC result for {name}; see {args.output / (name + '.txt')}")
        counts = re.search(r"^(\d+) states generated, (\d+) distinct states found, (\d+) states left on queue\.", output, re.M)
        depth = re.search(r"The depth of the complete state graph search is (\d+)\.", output)
        result = {
            "case": name,
            "expectedViolation": violation,
            "exitCode": process.returncode,
            "statesGenerated": int(counts[1]),
            "distinctStates": int(counts[2]),
            "queuedStatesAtExit": int(counts[3]),
            "depth": int(depth[1]),
            "modelSha256": digest(SPEC / f"{module}.tla"),
            "configSha256": digest(SPEC / f"{name}.cfg"),
        }
        results.append(result)
        label = "expected counterexample" if violation else "safety + liveness pass"
        print(f"{name}: {label}; {counts[2]} distinct states", flush=True)
    summary = {
        "checkedAt": datetime.now(timezone.utc).isoformat(),
        "tlaToolsRelease": VERSION,
        "jarSha256": SHA256,
        "settings": {"workers": 1, "fingerprint": 0, "seed": 1, "heapMiB": 512},
        "results": results,
    }
    (args.output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(f"All {len(CASES)} checks met their expected result. Logs: {args.output}")


if __name__ == "__main__":
    main()
