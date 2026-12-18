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


def option(cmd, name):
    flags = cmd[:cmd.index("--")] if "--" in cmd else cmd
    return any(arg.partition("=")[0] == name for arg in flags)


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
        claims[key] = dict(claim, checks=[], qualified=False, qualifiedEvidence=[], implementation="unresolved")
    require(claims, "add at least one claim")
    for item in plan["check"]:
        name, kind = item["name"], item["kind"]
        require(identifier(name) and name != "report" and name not in names and kind in KINDS,
                f"invalid or duplicate check {name} ({kind})")
        names.add(name)
        allowed = {"kind", "name", "command", "claims"}
        if kind in {"model", "workflow", "installed"}:
            allowed.add("invariant")
        if kind in {"workflow", "steps"}:
            allowed.add("mapping")
        if kind == "control":
            allowed.add("violation")
        require(set(item) <= allowed and strings(item["command"]), f"invalid fields or command for {name}")
        keys = item.get("claims", [])
        require(strings(keys, empty=kind in {"build", "contracts"}) and
                len(set(keys)) == len(keys) and set(keys) <= claims.keys(), f"invalid claims for {name}")
        if kind in DESIGN or "invariant" in item:
            require(len(keys) == 1 and identifier(item.get("invariant", keys[0])),
                    f"{name} must select one claim and one operator")
        if "mapping" in item:
            require(len(keys) == 1 and strings([item["mapping"]]),
                    f"{name} needs one claim and a nonempty explanation of the {kind} mapping")
        if kind != "custom":
            cmd = item["command"]
            require(cmd[0] == "{cli}" and any(cmd[1:1+len(op.split())] == op.split() for op in COMMANDS[kind]),
                    f"{name} requires {{cli}} {' or '.join(COMMANDS[kind])}. Use custom for app commands.")
            if kind in DESIGN or cmd[1:3] == ["model", "compare"]:
                require(option(cmd, "--model") and not option(cmd, "--example"),
                        f"{name} requires an explicit app --model, not a CLI demo")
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
    online = (item["kind"] in {"build", "workflow"} or
              (item["kind"] == "installed" and cmd[1] in {"prove", "model"}))
    if online and args.offline and not option(cmd, "--offline"):
        cmd.insert(cmd.index("--") if "--" in cmd else len(cmd), "--offline")
    if item["kind"] == "build" and args.compatibility_package_archives and not option(cmd, "--compatibility-package-archives"):
        cmd.extend(["--compatibility-package-archives", args.compatibility_package_archives])
    if item["kind"] == "build" and run.is_relative_to(Path.cwd()):
        # A growing build.log next to the artifact changes the canonical
        # snapshot even when Cargo uses a target outside this app.
        generated = run.parent if run.parent == Path.cwd() / "target/rsx-proof" else run
        cmd.extend(["--generated-dir", str(generated)])
    return cmd


def bind_build(row, earlier, manifest, wasm):
    """Only contracts omit the manifest path. KEEP records the verified candidate manifest alone."""
    for build in earlier:
        if (build["kind"] == "build" and set(row["claims"]) <= set(build["claims"])
                and build["sha256"] == manifest["sha256"]
                and (row["kind"] == "contracts" or Path(build["report"]).resolve() == Path(manifest["path"]))
                and (row["command"][1] == "upgrade" or build["wasmSha256"] == wasm)):
            row.update(build=build["name"], manifestSha256=build["sha256"], wasmSha256=build["wasmSha256"])
            return
    raise ValueError(f"{row['name']} requires this run's prior build for the same claims, manifest and Wasm")


def bind_steps(row, earlier, data):
    def source(field, kinds):
        for check in earlier:
            if (check["kind"] in kinds and check["sha256"] == data[field]
                    and set(row["claims"]) <= set(check["claims"])
                    and (check["kind"] == "induction" or check["command"][1:3] == ["model", "compare"])):
                return check
        raise ValueError(f"{row['name']} requires a fresh {field} for the same claims in this plan")

    graph = source("comparisonSha256", {"native", "installed"})
    induction = source("inductionSha256", {"induction"})
    phases = data["phases"]
    expected = {"native": graph["transitions"]}
    if graph["kind"] == "installed":
        expected["installed"] = graph["installed"]["steps"]
    require(data["final"] is True and set(phases) == set(expected)
            and data["target"] == graph["target"] and data["inductionTarget"] == induction["target"]
            and (graph["target"] == induction["target"] or strings([data["boundary"]]))
            and data["entry"] in ("initial", "invariant")
            and all(type(stats[key]) is int and stats[key] > 0
                    for stats in phases.values() for key in ("rows", "actions", "selectedCommits")),
            "expected final matched steps with selected actions and commits in each comparison phase")
    for phase, stats in phases.items():
        exclusions = stats["exclusions"]
        require(stats["rows"] == expected[phase] and isinstance(exclusions, dict)
                and all(type(n) is int and n > 0 for n in exclusions.values())
                and stats["selectedCommits"] <= min(stats["actions"], stats["rows"] - sum(exclusions.values())),
                f"{phase} step counts do not match the comparison and exclusions")
    if "installed" in expected:
        install = data["installation"]
        bind_build(row, earlier, install["manifest"], install["wasmSha256"])
        require(row["build"] == graph["build"], "steps and comparison used different builds")
    row.update(comparison=graph["name"], induction=induction["name"], phases=phases, scope=data["scope"],
               guarantees=induction["composition"].get("guarantees", []),
               target=data["target"], entry=data["entry"], boundary=data["boundary"], abstractions=data["abstractions"])


def accept(item, row, out, models, log, earlier):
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
        wasm = path.with_name(path.name.removesuffix(".manifest.json") + ".wasm")
        require(digest(wasm) == data["wasmSha256"], "verified build Wasm changed")
        row.update(wasm=str(wasm), wasmSha256=data["wasmSha256"])
        return
    if kind in DESIGN:
        key = keys[0]
        identity = (data["module"], data["target"], data["standards"], data["sourceSha256"])
        if kind == "model":
            op = item.get("invariant", key)
            require(key not in models and data["status"] == "bounded" and
                    op in data["invariants"] + data["properties"], f"expected one bounded model for {key} checking {op}")
            row["witnesses"] = [r["case"] for r in data["results"] if r["outcome"] == "witness" and r["actions"]]
            require(strings(row["witnesses"]), f"{key} needs a reached, noninitial --witness")
            safety = [r for r in data["results"] if r["case"] == "Safety" and r["outcome"] == "bounded"]
            require(len(safety) == 1 and type(safety[0]["distinctStates"]) is int and safety[0]["distinctStates"] > 1
                    and strings(data["loadedModules"]) and data["module"] in data["loadedModules"],
                    f"{key} needs a completed safety check and loaded module inventory")
            row.update(operator=op, propertyKind="temporal" if op in data["properties"] else "invariant",
                       distinctStates=safety[0]["distinctStates"], module=data["module"], target=data["target"],
                       standards=data["standards"], loadedModules=data["loadedModules"],
                       configSha256=data["configSha256"], scope=data["scope"])
            models[key] = (op, identity, op in data["properties"])
        else:
            op = item["violation"]
            require(models.get(key) == (op, identity, op in data["properties"]),
                    f"check the same {key} operator, model sources and target first. Select the fault in the config.")
            trace = data["counterexample"]
            if op in data["properties"]:
                # TLC reports the set checked, not which member failed.
                hit = (trace.get("properties") == [op] == data["properties"] and
                       1 <= trace["cycleStart"] <= len(trace["actions"]) + 1)
            else:
                hit = trace.get("invariant") == op and trace["initial"] is False and trace["actions"]
            require(data["status"] == "refuted" and hit, f"expected a reachable {op} counterexample")
            row.update(status="fault-detected", operator=op, counterexample=trace)
    elif kind in ("steps", "induction", "contracts"):
        expected = {"steps": "bounded", "induction": "inductive", "contracts": "scenarios-checked"}[kind]
        require(data["status"] == expected, f"expected {expected}")
        if kind == "steps":
            bind_steps(row, earlier, data)
            if "mapping" in item:
                row["mapping"] = item["mapping"]
        elif kind == "induction":
            require(isinstance(data["composition"], dict)
                    and strings(data["composition"].get("guarantees", []), empty=True),
                    "expected a list of induction guarantees")
            row.update(scope=data["scope"], target=data["target"], composition=data["composition"],
                       covers=data["covers"])
        else:
            bind_build(row, earlier, {"sha256": data["manifestSha256"]}, data["wasmSha256"])
            require(strings(data["checked"]) and data["evidence"] == "native-scenarios"
                    and all(data["families"][family]["status"] == expected for family in data["checked"]),
                    "expected checked native SDK scenarios")
            row.update(checked=data["checked"], scope=data["evidence"], remaining=data["remaining"])
    elif cmd[1] == "prove":
        require(data["status"] == "conditional" and isinstance(data["assumptions"], list),
                "expected conditional proof with explicit assumptions")
        inputs = data["inputs"]
        bind_build(row, earlier, inputs["build"]["manifest"], inputs["build"]["wasmSha256"])
        row.update(operators={}, target=inputs["proofTarget"], assumptions=data["assumptions"])
        for key in keys:
            op = item.get("invariant", key)
            def matches(claim):
                if kind == "workflow":
                    return (claim["status"] in {"bounded", "conditional"} and
                            claim["modelStatus"] == "bounded" and claim["witnessReached"] is True)
                return claim["observationStatus"] == "bounded"
            require(any(c["name"] == op and matches(c) for c in data["claims"]),
                    f"missing {kind} claim or witness for {op}")
            row["operators"][key] = op
        if kind == "installed":
            return  # installed owner/scenario reports have no workflow trace or composition
        limits = inputs["composition"]
        require(limits is None or (isinstance(limits, dict) and type(limits.get("executions")) is int
                                   and limits["executions"] > 0), "invalid workflow composition bounds")
        row["composition"] = limits
        if "mapping" in item:
            row["mapping"] = item["mapping"]
        trace = data["workflowTrace"]
        if trace is not None or inputs["traceScenario"] is not None:
            require(trace and trace["status"] == "matched" and inputs["traceScenario"],
                    "expected a matched installed workflow trace")
            hits = trace["matches"]
            steps = [hit["modelStep"] for hit in hits]
            names = [hit["step"] for hit in hits]
            require(len(hits) >= 2 and strings(names) and len(set(names)) == len(hits)
                    and names == [sample["step"] for sample in trace["observations"]["checkpoints"]]
                    and all(type(step) is int and step > 0 for step in steps) and steps == sorted(set(steps)),
                    "expected at least two distinct installed checkpoints in order on one modeled execution")
            row["workflowTrace"] = dict(status="matched", matches=hits, scope=trace["scope"])
    elif cmd[1] == "model":
        require(data["final"] is True and data["status"] == "bounded" and data["command"]
                and data["phase"] == kind and data["native"]["status"] == "matched"
                and type(data["transitions"]) is int and data["transitions"] > 0,
                "expected final matched native comparison")
        row.update(target=data["target"], scope=data["scope"], states=data["states"],
                   transitions=data["transitions"], loadedModules=data["loadedModules"])
        if kind == "installed":
            require(data["installed"]["status"] == "matched" and type(data["installed"]["steps"]) is int
                    and data["installed"]["steps"] > 0,
                    "expected matched installed comparison")
            install = data["installation"]
            bind_build(row, earlier, install["manifest"], install["wasmSha256"])
            row["installed"] = data["installed"]
    else:
        require(data["status"] == "PASS" and
                (data["assertionsPassed"] is True if cmd[1] == "test" else
                 data["stages"] and all(stage["verified"] is True for stage in data["stages"])),
                "expected successful installed assertions")
        # A rehearsal can deliberately install older artifacts. Only the last
        # candidate (or the sole fresh image) must be this run's build.
        image = data["artifact"] if cmd[1] == "test" else data["stages"][-1]["candidate"]
        bind_build(row, earlier, image, data.get("installedWasmSha256"))
        row["scope"] = ("fresh installation assertions" if cmd[1] == "test" else
                        "KEEP rejection and rollback" if "rejection" in data["stages"][-1] else "KEEP assertions")


def summarize(claim, checks):
    rows = [row for row in checks if row["name"] in claim["checks"]]
    claim["evidenceKinds"] = sorted({row["kind"] for row in rows})
    for row in rows:
        if row["kind"] == "model":
            claim["model"] = {key: row[key] for key in (
                "name", "status", "target", "module", "operator", "propertyKind", "loadedModules", "standards",
                "configSha256", "scope", "distinctStates", "witnesses")}
            if row["propertyKind"] == "temporal":
                claim["progress"] = "design-only"
    return rows


def qualify(claim, rows):
    key = claim["id"]
    # Neither a finite trace nor one-step safety induction establishes
    # fairness or eventual progress of the installed application.
    require(claim.get("model", {}).get("propertyKind") != "temporal",
            f"{key} is temporal. Finite observations cannot qualify implementation progress. "
            "Run proof check without --qualify and review the temporal model and fairness assumptions.")
    evidence = set()
    for row in rows:
        if row["kind"] == "workflow":
            op = row["operators"][key]
            require(op == claim["model"]["operator"] or row.get("mapping"),
                    f"{row['name']} needs a mapping explaining how workflow operator {op} supports {key}")
            if "workflowTrace" in row:
                evidence.add("workflow-trace")
        elif row["kind"] == "steps" and "installed" in row["phases"]:
            op = claim["model"]["operator"]
            require(op in row["guarantees"] or row.get("mapping"),
                    f"{row['name']} needs a mapping explaining how {row['induction']} supports {op}")
            evidence.add("installed-steps")
    require(evidence, f"{key} needs a matched installed workflow trace or installed and native steps "
            "linked to induction for --qualify")
    return sorted(evidence)


def describe(row, key):
    kind = row["kind"]
    if kind == "model":
        modules = ", ".join(row["loadedModules"])
        return (f"Finite {row['propertyKind']} {row['module']}!{row['operator']} on {row['target']}, "
                f"{row['distinctStates']} distinct states. Loaded {modules}. "
                f"Witnesses {', '.join(row['witnesses'])}.")
    if kind == "control":
        return f"Expected fault detected for {row['operator']}."
    if kind == "contracts":
        return f"Native SDK scenarios checked for {', '.join(row['checked'])}. Caller obligations remain open."
    if kind == "induction":
        names = row["composition"].get("guarantees", [])
        suffix = f" Step guarantees {', '.join(names)}." if names else ""
        return f"Inductive in {row['scope']} ({row['target']})." + suffix
    if kind == "steps":
        counts = ", ".join(
            f"{phase} {stats['selectedCommits']} selected commits of {stats['rows']} rows, "
            f"{sum(stats['exclusions'].values())} excluded"
            for phase, stats in row["phases"].items())
        text = f"Selected steps compatible with {row['induction']} from {row['entry']} ({counts})."
        if row.get("mapping"):
            text += f" App mapping  {row['mapping']}"
        if row["boundary"]:
            text += f" Projection boundary is {row['boundary']}."
        return text
    if "operators" in row:
        text = f"Conditional {kind} check of {row['operators'][key]} on {row['target']}."
        if row.get("composition"):
            limits = row["composition"]
            text += f" Composed executions {limits['executions']}."
            for label, field in (("Window", "window"), ("Fault limit", "faultLimit")):
                if limits.get(field) is not None:
                    text += f" {label} {limits[field]}."
        if "workflowTrace" in row:
            text += f" Matched {len(row['workflowTrace']['matches'])} installed checkpoints on one finite path."
        if "mapping" in row:
            text += f" App mapping  {row['mapping']}"
        if row["assumptions"]:
            text += f" See {len(row['assumptions'])} assumptions in this check."
        return text
    if "transitions" in row:
        text = f"Native projected graph matched {row['transitions']} transitions on {row['target']}."
        if "installed" in row:
            text += f" Installed trace matched {row['installed']['steps']} steps."
        return text
    if kind == "installed":
        return f"Passed {row['scope']}."
    if kind == "build":
        return f"Verified Wasm SHA-256 {row['wasmSha256']}."
    return "App command passed."


def print_summary(report):
    print(report["scope"])
    for claim in report.get("claims", []):
        print(f"{claim['id']}  {claim['property']}")
        for assumption in claim["assumptions"]:
            print(f"  Assumption  {assumption}")
        for row in summarize(claim, report["checks"]):
            binding = f" [build {row['build']}, Wasm {row['wasmSha256'][:12]}]" if "build" in row else ""
            print(f"  {row['name']}{binding}  {describe(row, claim['id'])}")
        if report["qualificationRequested"]:
            print("  Qualified evidence  " + (", ".join(claim["qualifiedEvidence"]) or "unresolved"))
        if claim.get("progress") == "design-only":
            print("  Temporal evidence covers the design only. Installed progress remains unresolved.")
        print("  Universal implementation correspondence remains unresolved.")


def execute(args, run, report):
    report.update(qualificationRequested=args.qualify, qualified=False)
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
            try:
                accept(item, row, out, models, log, report["checks"][:-1])
            except Exception:
                row["status"] = "unresolved"
                raise
        for key in row["claims"]:
            claims[key]["checks"].append(name)
    evidence = {}
    for key, claim in claims.items():
        rows = summarize(claim, report["checks"])
        kinds = set(claim["evidenceKinds"])
        require(DESIGN <= kinds, f"{key} needs both model and control checks")
        require(args.design_only or kinds & EVIDENCE,
                f"{key} needs native, workflow, installed, steps or custom implementation evidence")
        if args.qualify:
            evidence[key] = qualify(claim, rows)
    require(report["inputs"] == snapshot(plan, args.design_only, run) and report["cliSha256"] == digest(Path(args.cli)),
            "app inputs or CLI changed during the run, review the changes and rerun")
    for row in report["checks"]:
        if "report" in row:
            require(digest(Path(row["report"])) == row["sha256"], f"{row['name']} report changed during the run")
        if row["kind"] == "build":
            require(digest(Path(row["wasm"])) == row["wasmSha256"], f"{row['name']} Wasm changed during the run")
    for key, kinds in evidence.items():
        claims[key].update(qualified=True, qualifiedEvidence=kinds)
    report["qualified"] = args.qualify
    report["status"] = "design-checked" if args.design_only else "checks-passed"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True)
    profile = parser.add_mutually_exclusive_group()
    profile.add_argument("--design-only", action="store_true")
    profile.add_argument("--qualify", action="store_true",
                         help="require matched installed workflow checkpoints or installed and native steps "
                              "linked to induction for each claim")
    parser.add_argument("--offline", action="store_true", default=os.environ.get("RSX_PROOF_OFFLINE") == "1")
    parser.add_argument("--compatibility-package-archives", default=os.environ.get("RSX_PROOF_ARCHIVES"))
    parser.add_argument("--out-dir", type=Path)
    parser.add_argument("--tlc-jar", default=os.environ.get("TLC_JAR"))
    parser.add_argument("--pocket-ic", default=os.environ.get("POCKET_IC_BIN"))
    args = parser.parse_args()
    if args.pocket_ic:
        os.environ["POCKET_IC_BIN"] = args.pocket_ic
    if args.tlc_jar:
        os.environ["TLC_JAR"] = args.tlc_jar
    if args.out_dir:
        run = args.out_dir.absolute()
        try:
            run.mkdir(parents=True)
        except FileExistsError:
            parser.error(f"choose a new --out-dir, {run} already exists")
    else:
        parent = Path("target/rsx-proof")
        parent.mkdir(parents=True, exist_ok=True)
        run = Path(tempfile.mkdtemp(dir=parent)).absolute()
    report = dict(schema="cdk-rsx-proof-workspace-v1", status="unresolved", implementation="unresolved",
                  scope="App authors own all claim mappings, models, adapters and test assertions.",
                  designOnly=args.design_only, checks=[], skipped=[])
    try:
        execute(args, run, report)
    except (OSError, ValueError, TypeError, KeyError, AttributeError, subprocess.SubprocessError) as error:
        report["error"] = str(error)
        print(f"Unresolved: {error}", file=sys.stderr)
    print_summary(report)
    with (run / "report.json").open("x") as stream:
        json.dump(report, stream, indent=2)
        stream.write("\n")
    print(f"{report['status']}  {run / 'report.json'}")
    return int(report["status"] == "unresolved")


if __name__ == "__main__":
    sys.exit(main())
