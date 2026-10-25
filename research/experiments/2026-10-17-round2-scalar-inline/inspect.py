#!/usr/bin/env python3
"""Read final Wasm via wabt; report static code shape, not execution cost."""
import argparse, collections, hashlib, json, pathlib, re, subprocess
ap=argparse.ArgumentParser();ap.add_argument("wasm", type=pathlib.Path);ap.add_argument("--label",required=True)
a=ap.parse_args(); out=pathlib.Path(__file__).parent
wat=subprocess.check_output(["wasm2wat","--enable-memory64",str(a.wasm)],text=True)
lines=wat.splitlines(keepends=True); funcs=[]
for name in ("get64", "put64", "id_at", "decode_block"):
    needle=("storage" if name != "decode_block" else "")+str(len(name))+name
    matches=[i for i,l in enumerate(lines) if l.startswith("  (func ") and needle in l]
    for j,s in enumerate(matches):
        e=next((i for i in range(s+1,len(lines)) if lines[i].startswith("  (func ")),len(lines))
        symbol=re.search(r"\(func (\$\S+)",lines[s]).group(1)
        snippet="".join(lines[s:e]);(out/f"{a.label}-{name}-{j}.wat.txt").write_text(snippet)
        funcs.append({"name":name,"symbol":symbol,"lines":e-s,"static_call_sites":sum(l.strip() == "call "+symbol for l in lines),"sha256":hashlib.sha256(snippet.encode()).hexdigest()})
    if not matches: funcs.append({"name":name,"defined":False,"static_call_sites":sum("call $" in l and needle in l for l in lines)})
ops=collections.Counter()
for l in lines:
    s=l.strip().split()
    if s and not s[0].startswith(("(",";")): ops[s[0]]+=1
selected={k:ops[k] for k in ("memory.copy","memory.fill","call","call_indirect","return_call","return_call_indirect","v128.load","v128.store","i64.load","i64.store","memory.grow")}
info={"wasm":str(a.wasm),"sha256":hashlib.sha256(a.wasm.read_bytes()).hexdigest(),"bytes":a.wasm.stat().st_size,"static_opcode_counts":selected,"functions":funcs,"note":"Static code inventory, not dynamic frequency or metered runtime cost."}
(out/f"{a.label}-codegen.json").write_text(json.dumps(info,indent=2)+"\n"); print(json.dumps(info,indent=2))
