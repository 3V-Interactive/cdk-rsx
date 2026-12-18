"""Run an app's reviewed commands and collect scoped, fresh evidence for named claims."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib

PLAN = Path("proof/verification.toml")
DESIGN = {"model", "control"}
EVIDENCE = {"workflow", "native", "installed", "steps", "custom"}
KINDS = DESIGN | EVIDENCE | {"build", "contracts", "induction"}
COMMANDS = {
    "model": ["model check"], "control": ["model check"], "build": ["build"],
    "workflow": ["prove"], "native": ["model compare"], "steps": ["model steps"],
    "installed": ["test", "upgrade rehearse", "model compare", "prove"],
    "contracts": ["proof contracts"], "induction": ["model induct"],
}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def strings(values, *, empty=False):
    return isinstance(values, list) and (empty or bool(values)) and all(
        isinstance(value, str) and value.strip() for value in values)


def identifier(name):
    return isinstance(name, str) and re.fullmatch(r"[a-zA-Z][a-zA-Z0-9_-]*", name)


def validate(plan):
    require(set(plan) == {"version", "inputs", "claim", "check"} and
            type(plan["version"]) is int and plan["version"] == 1 and strings(plan["inputs"]),
            "expected version = 1, inputs, [[claim]] and [[check]] in proof/verification.toml")
    claims, names = {}, set()
    for claim in plan["claim"]:
        key = claim["id"]
        require(set(claim) == {"id", "property", "assumptions"} and identifier(key) and
                key not in claims and strings([claim["property"]]) and strings(claim["assumptions"], empty=True),
                f"invalid or duplicate claim {key}, expected id, property and assumptions")
        claims[key] = dict(claim, checks=[], implementation="unresolved")
    require(claims, "add at least one claim")
    for item in plan["check"]:
        name, kind = item["name"], item["kind"]
        require(identifier(name) and name not in names and kind in KINDS, f"invalid or duplicate check {name} ({kind})")
        names.add(name)
        allowed = {"kind", "name", "command", "claims"}
        if kind in {"model", "workflow", "installed"}:
            allowed.add("invariant")
        if kind == "control":
            allowed.add("violation")
        require(set(item) <= allowed and strings(item["command"]), f"invalid fields or command for {name}")
        keys = item.get("claims", [])
        require(strings(keys, empty=kind in {"build", "contracts"}) and
                len(set(keys)) == len(keys) and set(keys) <= claims.keys(), f"invalid claims for {name}")
        if kind in DESIGN or "invariant" in item:
            require(len(keys) == 1 and identifier(item.get("invariant", keys[0])),
                    f"{name} must select one claim and one operator")
        if kind != "custom":
            cmd = item["command"]
            require(cmd[0] == "{cli}" and any(cmd[1:1+len(op.split())] == op.split() for op in COMMANDS[kind]),
                    f"{name} requires {{cli}} {' or '.join(COMMANDS[kind])}. Use custom for app commands.")
    return claims


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def snapshot(plan, design_only, run):
    files = {}

    def add(path):
        require(not path.is_symlink(), f"symlink in proof inputs: {path}")
        if path.is_dir():
            require(not run.is_relative_to(path.resolve()), f"keep --out-dir outside inputs: {path}")
            for child in sorted(path.iterdir()):
                if child.name not in (".git", "node_modules", "target"):
                    add(child)
        else:
            require(path.is_file(), f"missing or unsupported proof input: {path}")
            files[str(path)] = digest(path)

    paths = {"proof", *plan["inputs"]}
    if not design_only:
        paths.update(name for name in ("Cargo.toml", "Cargo.lock", "build.rs", "src") if Path(name).exists())
    for name in sorted(paths):
        path = Path(name)
        require(not path.is_absolute() and ".." not in path.parts and not any(p.is_symlink() for p in path.parents),
                f"input must be inside the app: {name}")
        if design_only and not path.exists() and not path.is_symlink():
            continue  # implementation files need not exist before design
        add(path)
    return files


def expand(item, args, run):
    out = run / item["name"]
    values = {"cli": args.cli, "out": out, "run": run, "tlc": args.tlc_jar, "pocketic": args.pocket_ic}

    def substitute(match):
        key = match[1]
        require(values[key], f"set {'TLC_JAR' if key == 'tlc' else 'POCKET_IC_BIN'} or pass the corresponding CLI option")
        return str(values[key])

    cmd = [re.sub(r"\{(cli|out|run|tlc|pocketic)\}", substitute, word) for word in item["command"]]
    if item["kind"] in {"build", "workflow"} or (item["kind"] == "installed" and cmd[1] == "prove"):
        if args.offline and "--offline" not in cmd:
            cmd.append("--offline")
        if item["kind"] == "build" and args.compatibility_package_archives and "--compatibility-package-archives" not in cmd:
            cmd.extend(["--compatibility-package-archives", args.compatibility_package_archives])
    return cmd


def accept(item, row, out, models, log):
    kind, cmd, keys = item["kind"], row["command"], row["claims"]
    code = row["exitCode"]
    require(code == (1 if kind == "control" else 0), f"unexpected exit {code}, see {log.name}")
    if kind == "custom":
        row["status"] = "app-command-passed"
        return
    if kind == "build":
        manifests = list(out.glob("*.manifest.json"))
        require(len(manifests) == 1, "expected one build manifest under {out}")
        subprocess.run([cmd[0], "verify", manifests[0]], stdout=log, stderr=subprocess.STDOUT, check=True)
        path = manifests[0]
    elif kind in DESIGN:
        path = out / "summary.json"
    elif kind in {"induction", "steps"}:
        path = out / "result.json"
    elif kind == "installed" and cmd[1] in ("test", "upgrade"):
        path = out.with_suffix(".json")
    else:
        path = out / "report.json"
    require(path.is_file() and not path.is_symlink(), f"missing fresh report {path}")
    data = json.loads(path.read_text())
    row.update(report=str(path), sha256=digest(path), status=data.get("status", "verified" if kind == "build" else None))
    if kind == "build":
        return
    if kind in DESIGN:
        key = keys[0]
        if kind == "model":
            op = item.get("invariant", key)
            require(key not in models and data["status"] == "bounded" and
                    op in data["invariants"] + data["properties"], f"expected one bounded model for {key} checking {op}")
            row["witnesses"] = [r["case"] for r in data["results"] if r["outcome"] == "witness" and r["actions"]]
            require(row["witnesses"], f"{key} needs a reached, noninitial --witness")
            models[key] = (op, data["module"], data["target"])
            row["operator"] = op
        else:
            op = item["violation"]
            require(models.get(key) == (op, data["module"], data["target"]),
                    f"check the same {key} operator, module and target first")
            trace = data["counterexample"]
            require(data["status"] == "refuted" and trace["invariant"] == op and
                    trace["initial"] is False and trace["actions"], f"expected a reachable {op} counterexample")
            row.update(status="fault-detected", counterexample=trace)
    elif kind in ("steps", "induction", "contracts"):
        expected = {"steps": "bounded", "induction": "inductive", "contracts": "scenarios-checked"}[kind]
        require(data["status"] == expected, f"expected {expected}")
    elif cmd[1] == "prove":
        require(data["status"] == "conditional", "expected conditional proof")
        for key in keys:
            op = item.get("invariant", key)
            def matches(claim):
                if kind == "workflow":
                    return claim["modelStatus"] == "bounded" and claim["witnessReached"] is True
                return claim["observationStatus"] == "bounded"
            require(any(c["name"] == op and matches(c) for c in data["claims"]),
                    f"missing {kind} claim or witness for {op}")
        row["assumptions"] = data["assumptions"]
    elif cmd[1] == "model":
        require(data["final"] is True and data["status"] == "bounded" and data["native"]["status"] == "matched",
                "expected final matched native comparison")
        if kind == "installed":
            require(data["phase"] == "installed" and data["installed"]["status"] == "matched",
                    "expected matched installed comparison")
    else:
        require(data["status"] == "PASS" and
                (data["assertionsPassed"] is True if cmd[1] == "test" else
                 data["stages"] and all(stage["verified"] is True for stage in data["stages"])),
                "expected successful installed assertions")


def execute(args, run, report):
    plan = tomllib.loads(PLAN.read_text())
    claims = validate(plan)
    report.update(claims=list(claims.values()), cliSha256=digest(Path(args.cli)),
                  inputs=snapshot(plan, args.design_only, run))
    models = {}
    for item in plan["check"]:
        kind, name = item["kind"], item["name"]
        if args.design_only and kind not in DESIGN:
            report["skipped"].append(name)
            continue
        cmd = expand(item, args, run)
        out = run / name
        require(not any(path.exists() or path.is_symlink() for path in (out, out.with_suffix(".json"))),
                f"{name} output already exists")
        print(f"Checking {name} ({kind})", flush=True)
        row = dict(name=name, kind=kind, command=cmd, claims=item.get("claims", []), status="unresolved")
        report["checks"].append(row)
        with out.with_suffix(".log").open("xb") as log:
            row["exitCode"] = subprocess.run(cmd, stdout=log, stderr=subprocess.STDOUT).returncode
            accept(item, row, out, models, log)
        for key in row["claims"]:
            claims[key]["checks"].append(name)
    for claim in claims.values():
        kinds = {row["kind"] for row in report["checks"] if claim["id"] in row["claims"]}
        require(DESIGN <= kinds, f"{claim['id']} needs both model and control checks")
        require(args.design_only or kinds & EVIDENCE,
                f"{claim['id']} needs native, workflow, installed, steps or custom implementation evidence")
        claim["evidenceKinds"] = sorted(kinds)
    require(report["inputs"] == snapshot(plan, args.design_only, run) and report["cliSha256"] == digest(Path(args.cli)),
            "app inputs or CLI changed during the run, review the changes and rerun")
    for row in report["checks"]:
        if "report" in row:
            require(digest(Path(row["report"])) == row["sha256"], f"{row['name']} report changed during the run")
    report["status"] = "design-checked" if args.design_only else "checks-passed"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True)
    parser.add_argument("--design-only", action="store_true")
    parser.add_argument("--offline", action="store_true", default=os.environ.get("RSX_PROOF_OFFLINE") == "1")
    parser.add_argument("--compatibility-package-archives", default=os.environ.get("RSX_PROOF_ARCHIVES"))
    parser.add_argument("--out-dir", type=Path)
    parser.add_argument("--tlc-jar", default=os.environ.get("TLC_JAR"))
    parser.add_argument("--pocket-ic", default=os.environ.get("POCKET_IC_BIN"))
    args = parser.parse_args()
    if args.out_dir:
        run = args.out_dir.absolute()
        run.mkdir(parents=True)
    else:
        parent = Path("target/rsx-proof")
        parent.mkdir(parents=True, exist_ok=True)
        run = Path(tempfile.mkdtemp(dir=parent)).absolute()
    report = dict(schema="cdk-rsx-proof-workspace-v1", status="unresolved", implementation="unresolved",
                  scope="App authors own the claim mappings, models, adapters and test assertions.",
                  designOnly=args.design_only, checks=[], skipped=[])
    try:
        execute(args, run, report)
    except (OSError, ValueError, TypeError, KeyError, AttributeError, subprocess.SubprocessError) as error:
        report["error"] = str(error)
        print(f"Unresolved: {error}", file=sys.stderr)
    with (run / "report.json").open("x") as stream:
        json.dump(report, stream, indent=2)
        stream.write("\n")
    print(f"{report['status']}  {run / 'report.json'}")
    return int(report["status"] == "unresolved")


if __name__ == "__main__":
    sys.exit(main())
