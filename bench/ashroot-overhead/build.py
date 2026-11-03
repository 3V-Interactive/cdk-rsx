#!/usr/bin/env python3
"""Build matched, source-identified Ashroot/direct images with the SDK builder."""
import argparse
from datetime import datetime, timezone
import hashlib
import gzip
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent

def git(path, *args):
    return subprocess.check_output(["git", "-C", str(path), *args], text=True).strip()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--engines", default="nyxus,hylix,minima")
    parser.add_argument("--roles", default="ashroot,reference,flat")
    parser.add_argument("--versions", default="v1,v2")
    parser.add_argument("--debug-artifacts", action="store_true",
                        help="Retain canonical DWARF/body maps for exact-artifact instruction profiles")
    args = parser.parse_args()
    output, target = args.output.resolve(), args.target_dir.resolve()
    if not output.is_relative_to(HERE / "tmp") or output == HERE / "tmp":
        parser.error("--output must be a fresh child of bench/ashroot-overhead/tmp")
    if target == output or target.is_relative_to(output):
        parser.error("use an exclusive target outside the artifact directory")
    if not os.environ.get("RUSTC") or not os.environ.get("CARGO_HOME"):
        parser.error("source tools/env.sh and select the cached CARGO_HOME")
    engines, roles, versions = (s.split(",") for s in (args.engines,args.roles,args.versions))
    if set(engines) - {"nyxus","hylix","minima"} or set(roles) - {"ashroot","reference","flat"} or set(versions) - {"v1","v2"}:
        parser.error("unknown engine, role or version")
    output.mkdir(parents=True, exist_ok=False)
    (output / "logs").mkdir()
    receipt = {
        "format": "ashroot-overhead-artifacts-v1",
        "startedUtc": datetime.now(timezone.utc).isoformat(),
        "source": {
            "newstackHead": git(ROOT,"rev-parse","HEAD"),
            "newstackStatus": git(ROOT,"status","--porcelain=v1"),
            "sdkHead": git(ROOT/"cdk-rsx","rev-parse","HEAD"),
            "sdkStatus": git(ROOT/"cdk-rsx","status","--porcelain=v1"),
        },
        "builderSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "target": str(target), "engines": {}, "builds": [],
    }
    path = output / "matrix.json"
    def save(): path.write_text(json.dumps(receipt,indent=2)+"\n")
    env = dict(os.environ,CARGO_TARGET_DIR=str(target))
    for engine in engines:
        receipt["engines"][engine] = {}
        for role in roles:
            images = receipt["engines"][engine][role] = {}
            for version in versions:
                name = f"{engine}-{role}-{version}"
                artifact = output / "artifacts" / name
                features = ([] if engine == "nyxus" else [engine]) + ([] if role == "ashroot" else [role]) + ([] if version == "v1" else [version])
                command = [sys.executable,str(ROOT/"cdk-rsx/ver1/tools/build-app.py"),
                           "--manifest-path",str(HERE/"Cargo.toml"),"--package","ashroot-overhead-canister",
                           "--out-dir",str(artifact),"--name","overhead","--offline","--locked",
                           "--generated-dir",str(HERE/"tmp"),"--generated-dir",str(ROOT/"ashroot/tmp"),
                           "--generated-dir",str(ROOT/"tests/tmp")]
                for generated in sorted((ROOT/"ashroot/research").glob("*/evidence")):
                    command += ["--generated-dir",str(generated)]
                if args.debug_artifacts: command += ["--debug-artifacts"]
                if features: command += ["--features",",".join(features)]
                log = output / "logs" / f"{name}.log"
                build = {"name":name,"command":command,"log":str(log)}
                receipt["builds"].append(build)
                save()
                print(name,flush=True)
                with log.open("x") as stream:
                    result = subprocess.run(command,cwd=ROOT,env=env,stdout=stream,stderr=subprocess.STDOUT)
                build["exitCode"] = result.returncode
                save()
                if result.returncode:
                    print(log.read_text()[-16000:],file=sys.stderr)
                    raise subprocess.CalledProcessError(result.returncode,command)
                wasm=artifact/"overhead.wasm"
                objdump=Path(shutil.which("wasm-objdump") or "").resolve()
                if not objdump.is_file():raise RuntimeError("WABT wasm-objdump is required for Code-section sizes")
                sections=subprocess.check_output([str(objdump),"-h",str(wasm)],text=True)
                (artifact/"overhead.sections.txt").write_text(sections)
                code=re.search(r"^\s*Code\s+.*?size=0x([0-9a-fA-F]+)",sections,re.MULTILINE)
                if not code:raise RuntimeError("WABT did not report a Code section")
                data=wasm.read_bytes();compressed=gzip.compress(data,compresslevel=6,mtime=0)
                sizes={"format":"ashroot-overhead-sizes-v1","preparedBytes":len(data),
                    "codeSectionBytes":int(code.group(1),16),"preparedSha256":hashlib.sha256(data).hexdigest(),
                    "gzipLevel6Bytes":len(compressed),"gzipLevel6Sha256":hashlib.sha256(compressed).hexdigest(),
                    "objdump":{"path":str(objdump),"sha256":hashlib.sha256(objdump.read_bytes()).hexdigest(),
                        "version":subprocess.check_output([str(objdump),"--version"],text=True).strip()},
                    "scope":"Prepared bytes, WABT Code bytes and local level6 gzip; installed module accounting is measured separately."}
                size_path=artifact/"overhead.sizes.json"
                size_path.write_text(json.dumps(sizes,indent=2)+"\n")
                images[version] = {"stem":str(artifact/"overhead"),"sizes":str(size_path),
                    "sizesSha256":hashlib.sha256(size_path.read_bytes()).hexdigest()}
                save()
    receipt["completedUtc"] = datetime.now(timezone.utc).isoformat()
    save()
    print(path)

if __name__ == "__main__": main()
