#!/usr/bin/env python3
"""Record native algorithm counters; these are not IC instruction measurements."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT=Path(__file__).resolve().parents[2]
HERE=Path(__file__).resolve().parent
def git(path,*args):
    return subprocess.check_output(["git","-C",str(path),*args],text=True).strip()
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output",type=Path,required=True)
    parser.add_argument("--target-dir",type=Path,required=True)
    parser.add_argument("--engines",default="nyxus,hylix,minima")
    parser.add_argument("--roles",default="ashroot,reference,flat")
    parser.add_argument("--corpus",type=Path)
    args=parser.parse_args()
    output=args.output.resolve();target=args.target_dir.resolve()
    if not output.is_relative_to(HERE/"tmp") or target.is_relative_to(output):
        parser.error("fresh output below benchmark tmp; exclusive target outside it")
    output.mkdir(parents=True,exist_ok=False)
    receipt={"format":"ashroot-overhead-native-builds-v1","startedUtc":datetime.now(timezone.utc).isoformat(),
        "newstackHead":git(ROOT,"rev-parse","HEAD"),"newstackStatus":git(ROOT,"status","--porcelain=v1"),
        "sdkHead":git(ROOT/"cdk-rsx","rev-parse","HEAD"),"sdkStatus":git(ROOT/"cdk-rsx","status","--porcelain=v1"),
        "nativeTestOptLevel":0,"commands":[]}
    if args.corpus:
        corpus=args.corpus.resolve()
        receipt["corpus"]={"path":str(corpus),"bytes":corpus.stat().st_size,
            "sha256":hashlib.sha256(corpus.read_bytes()).hexdigest()}
    for engine in args.engines.split(","):
        if engine not in ("nyxus","hylix","minima"):parser.error("unknown engine")
        for role in args.roles.split(","):
            if role not in ("ashroot","reference","flat"):parser.error("unknown role")
            name=f"{engine}-{role}";features=["counted"]
            if engine!="nyxus":features.append(engine)
            if role!="ashroot":features.append(role)
            command=["cargo","test","--manifest-path",str(HERE/"Cargo.toml"),"--locked","--offline",
                "--features",",".join(features),"--lib","root::tests::structural_counters","--","--exact","--test-threads=1"]
            env=dict(os.environ,CARGO_TARGET_DIR=str(target),CARGO_PROFILE_TEST_OPT_LEVEL="0",ASHROOT_COUNTS_OUTPUT=str(output/f"{name}.json"))
            if args.corpus:
                env["ASHROOT_NATIVE_CORPUS"]=str(args.corpus.resolve())
                env["ASHROOT_NATIVE_FAILURES"]=str(output/f"{name}.corpus-failures.json")
                command=[x for x in command if x!="--exact"]
                command[command.index("root::tests::structural_counters")]="root::tests"
            entry={"name":name,"command":command,"log":str(output/f"{name}.log")}
            receipt["commands"].append(entry)
            print(name,flush=True)
            with open(entry["log"],"x") as stream:
                result=subprocess.run(command,cwd=ROOT,env=env,stdout=stream,stderr=subprocess.STDOUT)
            entry["exitCode"]=result.returncode
            (output/"receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
            if result.returncode:
                print(Path(entry["log"]).read_text()[-14000:],file=sys.stderr)
                raise subprocess.CalledProcessError(result.returncode,command)
    receipt["completedUtc"]=datetime.now(timezone.utc).isoformat()
    (output/"receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
if __name__=="__main__":main()
