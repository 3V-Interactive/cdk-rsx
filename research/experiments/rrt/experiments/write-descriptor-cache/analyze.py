#!/usr/bin/env python3
"""Replay all360 preliminary rows without compiling or changing source."""
import gzip,hashlib,json,pathlib,statistics
ROOT=pathlib.Path(__file__).resolve().parents[4]
PACKET=ROOT/"rrt/research/qualification/write-descriptor-cache-2026-10-19"
def read(name):return json.loads(gzip.decompress((PACKET/(name+".gz")).read_bytes()))
records={row["name"]:row for row in read("build-receipt.json")["variants"]}
for filename,expected in (("rows.json",144),("fixed-rows.json",216)):
 rows=read(filename)
 assert len(rows)==expected
 groups={}
 for r in rows:
  artifact=r["binary"]+("-counts" if r["capture"] else "-timing")
  assert r["binary_sha256"]==records[artifact]["binary_sha256"]
  assert r["scopes"]==100000 and r["working"] in (1,16,64,128,1024)
  key=(r["working"],r["touches"],r["edit"])
  groups.setdefault(key,[]).append(r)
 for key,case in sorted(groups.items()):
  names=sorted(set(r["binary"] for r in case))
  control=statistics.median(r["ns"] for r in case if r["binary"]=="control" and not r["capture"])
  cc=next(r for r in case if r["binary"]=="control" and r["capture"])
  for name in names:
   if name=="control":continue
   timing=[r["ns"] for r in case if r["binary"]==name and not r["capture"]]
   assert len(timing)==5
   count=next(r for r in case if r["binary"]==name and r["capture"])
   assert (count["writes"],count["write_bytes"])==(cc["writes"],cc["write_bytes"])
   print(filename,name,key,round(statistics.median(timing)/control,6),"misses",cc["misses"],count["misses"],"heap calls",cc["allocations"],count["allocations"])
print("PASS:360 rows, artifact hashes, five-pair medians and identical persistent write traffic")
