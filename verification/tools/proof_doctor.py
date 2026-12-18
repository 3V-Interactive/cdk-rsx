"""Check the local tools used by a proof workspace without invoking app commands."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

if sys.version_info < (3, 11):
    sys.exit("Install Python 3.11 or newer as python3 on PATH.")
import tomllib

TOOLS = Path(__file__).resolve().parent
JAR_SHA256 = tomllib.loads((TOOLS / "app_kit.toml").read_text())["jar_sha256"]


def values(words, flag):
    for i, word in enumerate(words):
        if word == flag:
            yield words[i + 1] if i + 1 < len(words) else ""
        elif word.startswith(flag + "="):
            yield word[len(flag) + 1:]


def requirements(checks, args):
    # Only inspect CLI arguments. A command after -- can use unrelated flags.
    tools = {}
    notes = []
    for item in checks:
        kind, cmd, name = item["kind"], item["command"], item["name"]
        if args.design_only and kind not in {"model", "control"}:
            continue
        if kind == "custom":
            notes.append(f"{name}: review the custom command's dependencies separately.")
            continue
        flags = cmd[:cmd.index("--")] if "--" in cmd else cmd
        options = {word.partition("=")[0] for word in flags}
        if len(flags) != len(cmd):
            notes.append(f"{name}: review the native command after -- separately.")
        if (kind in {"model", "control", "native", "workflow"} or
                cmd[1:3] == ["model", "compare"] or options & {"--owner-law", "--workflow"}):
            jar = next(values(flags, "--tlc-jar"), None)
            if jar is None:
                raise ValueError(f"{name}: add --tlc-jar and {{tlc}} to the command.")
            tools.setdefault("Java", {"runtime"})
            if "--edges" in options:
                tools["Java"] = {"compiler"}
            tools.setdefault("TLC", set()).add(jar.replace("{tlc}", args.tlc_jar))
        if kind in {"build", "contracts", "installed", "workflow"}:
            tools["Rust"] = {args.toolchain}
        if kind in {"induction", "steps"} or "owner-index" in values(flags, "--require"):
            tools["Z3"] = {None}
        if kind == "installed" or options & {"--trace-scenario", "--replay-scenario", "--installed-scenario"}:
            binary = next(values(flags, "--pocket-ic"), "{pocketic}")
            tools["Node.js"] = {None}
            tools.setdefault("PocketIC", set()).add(binary.replace("{pocketic}", args.pocket_ic))
        for checkout in values(flags, "--takt-producer"):
            tools.setdefault("Kani", set()).add(checkout)
    return [(tool, value) for tool, selections in tools.items() for value in sorted(selections)], notes


def probe(*cmd):
    # Never invoke a binary named by an application or by an input file.
    result = subprocess.run(cmd, cwd=TOOLS, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                            timeout=10, check=True, env=dict(os.environ, RUSTUP_AUTO_INSTALL="0"))
    return result.stdout.strip()


def executable(path):
    return bool(path) and Path(path).is_file() and os.access(path, os.X_OK)


def check(tool, value):
    if tool == "Java":
        if value != "compiler":
            return "version" in probe("java", "-XX:+UseParallelGC", "-version")
        modules = probe("java", "--list-modules")
        major = re.search(r"^java\.base@(\d+)", modules, flags=re.MULTILINE)
        return major and int(major[1]) >= 21 and "jdk.compiler@" in modules
    if tool == "TLC":
        if not value or not Path(value).is_file():
            return False
        with Path(value).open("rb") as stream:
            return hashlib.file_digest(stream, "sha256").hexdigest() == JAR_SHA256
    if tool == "Rust":
        rustc = Path(probe("rustup", "which", "--toolchain", value, "rustc")).resolve()
        return (executable(rustc) and executable(rustc.with_name("cargo")) and
                (rustc.parent.parent / "lib/rustlib/src/rust/library/Cargo.toml").is_file())
    if tool == "Z3":
        return probe("z3", "-version") == "Z3 version 4.15.4 - 64 bit"
    if tool == "Node.js":
        return int(probe("node", "--version").lstrip("v").split(".")[0]) >= 24
    if tool == "PocketIC":
        return executable(value)
    if tool == "Kani":
        pin = tomllib.loads((TOOLS / "kani.toml").read_text())
        root = Path(value) / "verification/tmp"
        kani = root / pin["home_dir"] / ("kani-" + pin["version"])
        return (value and executable(root / "kani-launcher/bin/kani") and
                executable(kani / "toolchain/bin/rustc") and executable(kani / "bin/cbmc"))
    raise ValueError(f"unknown tool {tool}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--toolchain", required=True)
    parser.add_argument("--tlc-jar", default=os.environ.get("TLC_JAR", ""))
    parser.add_argument("--pocket-ic", default=os.environ.get("POCKET_IC_BIN", ""))
    parser.add_argument("--design-only", action="store_true")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    hints = {
        "Java": "Put Java on PATH. Use JDK 21 including jdk.compiler for --edges.",
        "TLC": f"Set TLC_JAR or pass --tlc-jar with the TLA+ tools 1.7.4 JAR (SHA-256 {JAR_SHA256}).",
        "Rust": f"Install Rustup and run rustup toolchain install {args.toolchain} --profile minimal --component rust-src.",
        "Z3": "Put 64-bit Z3 4.15.4 on PATH.",
        "Node.js": "Put Node.js 24 or newer on PATH.",
        "PocketIC": "Set POCKET_IC_BIN or pass --pocket-ic with a local executable.",
        "Kani": "Point --takt-producer at a matching SDK checkout provisioned with the isolated Kani verifier.",
    }
    rows = [{"tool": "Python", "ready": True}]
    notes = []
    try:
        runner = runpy.run_path(str(TOOLS / "proof_workspace.py"))
        path = runner["PLAN"]
        if not path.is_file():
            raise ValueError(f"Missing {path}. Run cdk-rsx proof init from the app root.")
        plan = tomllib.loads(path.read_text())
        runner["validate"](plan)
        tools, notes = requirements(plan["check"], args)
        for tool, value in tools:
            row = {"tool": tool}
            if tool in {"TLC", "PocketIC", "Kani"}:
                row["path"] = value
            try:
                row["ready"] = bool(check(tool, value))
            except (OSError, ValueError, subprocess.SubprocessError):
                row["ready"] = False
            if not row["ready"]:
                row["fix"] = hints[tool]
            rows.append(row)
    except (OSError, ValueError, TypeError, KeyError) as error:
        rows.append({"tool": "plan", "ready": False, "fix": str(error)})
    ready = all(row["ready"] for row in rows)
    if args.json:
        print(json.dumps(dict(ready=ready, designOnly=args.design_only, checks=rows, notes=notes)))
    else:
        for row in rows:
            print("ok" if row["ready"] else "missing", row["tool"],
                  *[row[key] for key in ("path", "fix") if row.get(key)])
        for note in notes:
            print(note)
        print("Checked SDK prerequisites only. No application commands were run.")
    return int(not ready)


if __name__ == "__main__":
    sys.exit(main())
