#!/usr/bin/env python3
"""Alternate immutable native binaries; retain every case, status and output."""
import argparse, csv, hashlib, io, json, statistics, subprocess
from pathlib import Path

ap=argparse.ArgumentParser()
ap.add_argument("--artifacts",type=Path,required=True)
ap.add_argument("--output",type=Path,required=True)
ap.add_argument("--pairs",type=int,default=7)
ap.add_argument("--models",default="cell,indirect")
ap.add_argument("--control",default="cell")
ap.add_argument("--candidate",default="indirect")
a=ap.parse_args();a.output.mkdir(parents=True,exist_ok=True)
models=a.models.split(",");assert len(models)==len(set(models)) and a.control in models and a.candidate in models and a.control!=a.candidate
header="case,mode,trial,executions,steps,slot_bytes,work_ns,commands,cleanup_ns,due,reclaim_work,initial_resources,retained_resources,retired_resources,allocated_blocks,allocated_bytes,private_slots,private_slot_bytes,pool_reserved_bytes,physical_bytes,logical_bytes,final_allocated_bytes,final_physical_bytes"
runs=[];rows=[]
for pair in range(a.pairs):
 for kind,count in [("workflows",1),("workflows",16),("workflows",128),("parallel",4)]:
  for model in models[pair%len(models):]+models[:pair%len(models)]:
   binary=a.artifacts/("takt-"+model+"-"+kind+".bin")
   args=[str(binary)]+([str(count),"8","1"] if kind=="workflows" else [])
   result=subprocess.run(args,text=True,capture_output=True)
   label=f"{pair}-{kind}-{count}-{model}"
   (a.output/(label+".csv")).write_text(result.stdout)
   (a.output/(label+".stderr")).write_text(result.stderr)
   runs.append({"pair":pair,"kind":kind,"count":count,"model":model,"args":args,"exit":result.returncode,"binary_sha256":hashlib.sha256(binary.read_bytes()).hexdigest()})
   if result.returncode: raise SystemExit(f"{label}: {result.returncode}: {result.stderr}")
   text=result.stdout if kind=="workflows" else header+"\n"+result.stdout
   for row in csv.DictReader(io.StringIO(text)):
    row.update(pair=pair,kind=kind,model=model)
    for key in header.split(",")[2:]:row[key]=int(row[key])
    row["total_ns"]=row["work_ns"]+row["cleanup_ns"]
    rows.append(row)
summary=[]
keys=sorted(set((r["kind"],r["executions"],r["case"],r["mode"]) for r in rows))
for key in keys:
 selected=[r for r in rows if (r["kind"],r["executions"],r["case"],r["mode"])==key]
 item={"kind":key[0],"executions":key[1],"case":key[2],"mode":key[3]}
 for metric in ["work_ns","cleanup_ns","total_ns","allocated_bytes","retained_resources","reclaim_work","final_allocated_bytes"]:
  ratio=[]
  for pair in range(a.pairs):
   b=next(r for r in selected if r["pair"]==pair and r["model"]==a.control)
   c=next(r for r in selected if r["pair"]==pair and r["model"]==a.candidate)
   for invariant in ["commands","due","slot_bytes","steps","initial_resources"]:
    assert b[invariant]==c[invariant],(key,invariant,b[invariant],c[invariant])
   ratio.append(c[metric]/b[metric] if b[metric] else None)
  item[metric+"_ratio_median"]=statistics.median(x for x in ratio if x is not None) if any(x is not None for x in ratio) else None
  for model in models:item[metric+"_"+model]=statistics.median(r[metric] for r in selected if r["model"]==model)
 for control in models:
  if control==a.candidate:continue
  for metric in ["work_ns","cleanup_ns","total_ns"]:
   ratios=[]
   for pair in range(a.pairs):
    b=next(r for r in selected if r["pair"]==pair and r["model"]==control)
    c=next(r for r in selected if r["pair"]==pair and r["model"]==a.candidate)
    for invariant in ["commands","due","slot_bytes","steps","initial_resources"]:assert b[invariant]==c[invariant]
    ratios.append(c[metric]/b[metric])
   item[metric+"_ratio_to_"+control]=statistics.median(ratios)
 summary.append(item)
(a.output/"runs.json").write_text(json.dumps(runs,indent=2)+"\n")
(a.output/"rows.json").write_text(json.dumps(rows,indent=2)+"\n")
(a.output/"summary.json").write_text(json.dumps(summary,indent=2)+"\n")
for r in summary:print(r["kind"],r["executions"],r["case"],r["mode"],"work",round(r["work_ns_ratio_median"],3),"total",round(r["total_ns_ratio_median"],3),"allocated",r["allocated_bytes_"+a.control],r["allocated_bytes_"+a.candidate])
