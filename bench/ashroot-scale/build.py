#!/usr/bin/env python3
"""Build one source-pinned schema-scale cell; capacity uses uncompressed bytes."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import shlex
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(path, *args):
    return subprocess.check_output(["git", "-C", str(path), *args], text=True).strip()


def measure(wasm, objdump, prepared):
    """Section payloads, with linked failures explicitly separate from prepared images."""
    sections = subprocess.check_output([objdump, "-h", str(wasm)], text=True)
    parsed = []
    for line in sections.splitlines():
        match = re.match(r'\s*(\w+) start=0x[0-9a-f]+ end=0x[0-9a-f]+ \(size=0x([0-9a-f]+)\)(.*)$', line)
        if not match:
            continue
        kind, size, extra = match.groups()
        name = re.search(r'"(.*)"', extra)
        count = re.search(r'count: (\d+)', extra)
        parsed.append({"kind": kind, "bytes": int(size, 16),
                       "name": name[1] if name else None,
                       "count": int(count[1]) if count else None})
    code = next(s["bytes"] for s in parsed if s["kind"] == "Code")
    sizes = {"format": "ashroot-schema-scale-sizes-v2", "prepared": prepared,
             "uncompressedBytes": wasm.stat().st_size, "sha256": sha(wasm),
             "codeSectionBytes": code,
             "dataSectionBytes": sum(s["bytes"] for s in parsed if s["kind"] == "Data"),
             "nameSectionBytes": sum(s["bytes"] for s in parsed if s["name"] == "name"),
             "otherCustomSectionBytes": sum(s["bytes"] for s in parsed if s["kind"] == "Custom" and s["name"] != "name"),
             "definedFunctions": next(s["count"] for s in parsed if s["kind"] == "Function"),
             "sections": parsed, "planningBudgetBytes": 10 * 1024**2,
             "totalBudgetRemaining": 10 * 1024**2 - wasm.stat().st_size,
             "codeBudgetRemaining": 10 * 1024**2 - code,
             "objdump": {"path": objdump, "sha256": sha(Path(objdump)),
                         "version": subprocess.check_output([objdump, "--version"], text=True).strip()},
             "scope": "Uncompressed Wasm and WABT section payload bytes. No compressed size used."}
    if prepared:
        sizes.update(preparedBytes=wasm.stat().st_size, preparedSha256=sha(wasm))
    return sizes, sections


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--engine", choices=("nyxus", "hylix", "minima"), default="nyxus")
    p.add_argument("--tables", type=int, choices=(0, 1, 10, 25, 50, 100), required=True)
    p.add_argument("--indexes", type=int, choices=(0, 4, 8), default=4)
    p.add_argument("--relations", choices=("on", "off"), default="on")
    p.add_argument("--rows", choices=("varied", "repeated"), default="varied")
    p.add_argument("--public-api", type=int, choices=(0, 10, 100), default=0,
                   help="additional distinct public methods and request/response DTO pairs")
    p.add_argument("--versions", default="v1")
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--target-dir", type=Path, required=True)
    p.add_argument("--debug-artifacts", action="store_true")
    a = p.parse_args()
    out, target = a.output.resolve(), a.target_dir.resolve()
    if not out.is_relative_to(HERE / "tmp") or out == HERE / "tmp":
        p.error("fresh output must be below bench/ashroot-scale/tmp")
    if target == out or target.is_relative_to(out):
        p.error("target must be exclusive and outside artifact output")
    versions = a.versions.split(",")
    if not versions or len(set(versions)) != len(versions) or set(versions) - {"v1", "v2"}:
        p.error("versions must be v1, v2, or v1,v2")
    if not os.environ.get("RUSTC") or not os.environ.get("CARGO_HOME"):
        p.error("source tools/env.sh and select the cached CARGO_HOME")
    objdump = shutil.which("wasm-objdump")
    if not objdump:
        p.error("WABT wasm-objdump is required")
    out.mkdir(parents=True, exist_ok=False)
    (out / "logs").mkdir()
    receipt = {
        "format": "ashroot-schema-scale-artifacts-v1",
        "startedUtc": datetime.now(timezone.utc).isoformat(),
        "source": {"newstackHead": git(ROOT, "rev-parse", "HEAD"),
                   "newstackStatus": git(ROOT, "status", "--porcelain=v1"),
                   "sdkHead": git(ROOT / "cdk-rsx", "rev-parse", "HEAD"),
                   "sdkStatus": git(ROOT / "cdk-rsx", "status", "--porcelain=v1")},
        "configuration": {"engine": a.engine, "tables": a.tables,
                          "ordinaryIndexesPerTable": a.indexes,
                          "relationships": a.relations, "rowShapes": a.rows,
                          "additionalPublicMethods": a.public_api},
        "builderSha256": sha(Path(__file__)), "target": str(target),
        "capacity": {"unit": "uncompressed bytes", "planningBudgetBytes": 10 * 1024**2,
                     "gzipUsed": False,
                     "scope": "Total prepared module and Code are reported separately; planning budget is not a mainnet limit assertion."},
        "builds": [], "versions": {},
    }
    path = out / "matrix.json"

    def save():
        path.write_text(json.dumps(receipt, indent=2) + "\n")

    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    for version in versions:
        features = [f"tables{a.tables}", f"indexes{a.indexes}"]
        if a.engine != "nyxus":
            features.append(a.engine)
        if a.relations == "on":
            features.append("relations")
        if a.rows == "repeated":
            features.append("repeated")
        if version == "v2":
            features.append("v2")
        if a.public_api:
            features.append(f"api{a.public_api}")
        artifact = out / "artifacts" / version
        command = [sys.executable, str(ROOT / "cdk-rsx/ver1/tools/build-app.py"),
                   "--manifest-path", str(HERE / "Cargo.toml"),
                   "--package", "ashroot-scale-canister", "--features", ",".join(features),
                   "--out-dir", str(artifact), "--name", "scale", "--offline", "--locked",
                   "--generated-dir", str(HERE / "tmp"),
                   "--generated-dir", str(ROOT / "ashroot/tmp"),
                   "--generated-dir", str(ROOT / "tests/tmp")]
        for generated in sorted((ROOT / "ashroot/research").glob("*/evidence")):
            command += ["--generated-dir", str(generated)]
        if a.debug_artifacts:
            command.append("--debug-artifacts")
        log = out / "logs" / (version + ".log")
        build = {"version": version, "features": features, "command": command,
                 "log": str(log)}
        receipt["builds"].append(build)
        save()
        print(f"BUILD {a.engine} tables={a.tables} indexes={a.indexes} {version}", flush=True)
        with log.open("x") as stream:
            result = subprocess.run(command, cwd=ROOT, env=env,
                                    stdout=stream, stderr=subprocess.STDOUT)
        build["exitCode"] = result.returncode
        save()
        if result.returncode:
            # A successful link can fail protected-memory validation. Preserve
            # that exact selected input; never present it as a prepared image.
            for line in reversed(log.read_text().splitlines()):
                if not line.startswith("+ "):
                    continue
                args = shlex.split(line[2:])
                if len(args) > 3 and args[1] == "prepare":
                    linked = Path(args[2])
                    if linked.is_file():
                        artifact.mkdir(parents=True, exist_ok=True)
                        captured = artifact / "scale.linked-unprepared.wasm"
                        shutil.copy2(linked, captured)
                        sizes, sections = measure(captured, objdump, False)
                        (artifact / "scale.linked.sections.txt").write_text(sections)
                        size_path = artifact / "scale.linked.sizes.json"
                        size_path.write_text(json.dumps(sizes, indent=2) + "\n")
                        build["linkedFailure"] = {"wasm": str(captured), "sizes": str(size_path),
                                                  "sizesSha256": sha(size_path)}
                        save()
                    break
            print(log.read_text()[-12000:], file=sys.stderr)
            raise subprocess.CalledProcessError(result.returncode, command)
        wasm = artifact / "scale.wasm"
        sizes, sections = measure(wasm, objdump, True)
        (artifact / "scale.sections.txt").write_text(sections)
        interface = json.loads((artifact / "scale.wire.json").read_text())
        sizes["publicInterface"] = {
            "applicationMethods": len(interface["methods"]),
            "queries": sum(m["mode"] == "query" for m in interface["methods"]),
            "updates": sum(m["mode"] == "update" for m in interface["methods"]),
            "declaredRustDtos": 8 + 2 * a.public_api,
            "declaredRustDtosBasis": "maintained fixture config::NAMED_DTOS (source declaration)",
            "publishedWireDefinitions": len(interface["types"]),
            "methodNames": [m["name"] for m in interface["methods"]],
            "wireJsonBytes": (artifact / "scale.wire.json").stat().st_size,
        }
        size_path = artifact / "scale.sizes.json"
        size_path.write_text(json.dumps(sizes, indent=2) + "\n")
        receipt["versions"][version] = {"stem": str(artifact / "scale"),
                                      "sizes": str(size_path), "sizesSha256": sha(size_path)}
        save()
        print(json.dumps({"version": version, "tables": a.tables,
                          "preparedBytes": sizes["preparedBytes"],
                          "codeSectionBytes": sizes["codeSectionBytes"],
                          "publicInterface": sizes["publicInterface"]}), flush=True)
    receipt["completedUtc"] = datetime.now(timezone.utc).isoformat()
    save()
    print(path, flush=True)


if __name__ == "__main__":
    main()
