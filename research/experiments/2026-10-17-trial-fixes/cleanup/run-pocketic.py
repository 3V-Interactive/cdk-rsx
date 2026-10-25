#!/usr/bin/env python3
"""Run an unmodified native qualifier and stop/reap its own PocketIC descendants."""
import argparse
import ctypes
import json
import os
from pathlib import Path
import signal
import subprocess
import time


parser = argparse.ArgumentParser()
parser.add_argument("--log", type=Path, required=True)
parser.add_argument("--receipt", type=Path, required=True)
parser.add_argument("command", nargs=argparse.REMAINDER)
args = parser.parse_args()
command = args.command[1:] if args.command[:1] == ["--"] else args.command
if not command:
    parser.error("supply the existing qualifier executable and its arguments")

# PocketIC starts a separate process group and the Rust client discards its
# Child. Adopt only this runner's orphaned descendants so they can be reaped.
libc = ctypes.CDLL(None, use_errno=True)
if libc.prctl(36, 1, 0, 0, 0) != 0:  # Linux PR_SET_CHILD_SUBREAPER
    raise OSError(ctypes.get_errno(), "cannot become the qualification subreaper")
children_file = Path(f"/proc/self/task/{os.getpid()}/children")
reaped = []
signalled = set()
started = time.time()
process = None
code = None
print(f"Running {command[0]}; output: {args.log}", flush=True)
try:
    with args.log.open("w") as log:
        process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT)
        code = process.wait()
finally:
    deadline = time.monotonic() + 10
    while True:
        while True:
            try:
                pid, status = os.waitpid(-1, os.WNOHANG)
            except ChildProcessError:
                break
            if pid == 0:
                break
            reaped.append({"pid": pid, "status": status})
        children = list(map(int, children_file.read_text().split()))
        if not children:
            break
        for pid in children:
            sig = signal.SIGKILL if time.monotonic() >= deadline else signal.SIGTERM
            if pid in signalled and sig == signal.SIGTERM:
                continue
            try:
                os.kill(pid, sig)
                signalled.add(pid)
            except ProcessLookupError:
                pass
        if time.monotonic() >= deadline + 5:
            raise RuntimeError(f"owned qualification descendants remain: {children}")
        time.sleep(0.05)
    receipt = {
        "command": command,
        "returncode": code,
        "started_unix": started,
        "elapsed_seconds": time.time() - started,
        "runner_pid": None if process is None else process.pid,
        "signalled_owned_descendants": sorted(signalled),
        "reaped_owned_descendants": reaped,
        "remaining_owned_descendants": [],
    }
    args.receipt.write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt), flush=True)
raise SystemExit(code)
