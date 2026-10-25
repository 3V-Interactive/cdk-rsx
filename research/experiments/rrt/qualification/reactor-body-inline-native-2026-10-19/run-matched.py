#!/usr/bin/env python3
from pathlib import Path
import hashlib,json,re,statistics,subprocess,time
out=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round3/body-inline-native')
labels=['model-control8b','model-final256-indirect']
records=[];commands=[]
for round_index in range(7):
 order=labels[round_index%len(labels):]+labels[:round_index%len(labels)]
 for label in order:
  binary=out/f'{label}.test'
  command=[str(binary),'tests::body_inline_allocation_probe','--exact','--nocapture']
  start=time.time();run=subprocess.run(command,capture_output=True,text=True);wall=time.time()-start
  log=out/f'matched-{round_index}-{label}.log';log.write_text(run.stdout+run.stderr)
  assert run.returncode==0,(label,run.stdout,run.stderr)
  rows=[]
  for line in run.stdout.splitlines():
   if not line.startswith('COST '):continue
   fields=re.findall(r'(\w+)=(\[[^\]]*\]|\w+)',line)
   row={k:json.loads(v) for k,v in fields}
   row['whole_ns']=sum(row[k] for k in ['queue_ns','transport_ns','consume_ns','cleanup_ns'])
   row.update(round=round_index,label=label)
   rows.append(row)
  assert len(rows)==20,(label,len(rows))
  records+=rows
  commands.append(dict(round=round_index,label=label,command=command,wall_seconds=wall,binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),log_sha256=hashlib.sha256(log.read_bytes()).hexdigest()))
  print(f'round {round_index+1}/7 {label}: {wall:.3f}s',flush=True)
summary=[]
for bytes in [32,48,198,304,65537]:
 for count in [1,128]:
  for requests in [False,True]:
   data={label:[r for r in records if (r['label'],r['bytes'],r['count'],r['requests'])==(label,bytes,count,requests)] for label in labels}
   item=dict(bytes=bytes,count=count,requests=requests,variants={})
   base=statistics.median(r['whole_ns'] for r in data['model-control8b'])
   for label,rows in data.items():
    item['variants'][label]={k:statistics.median(r[k] for r in rows) for k in ['queue_ns','transport_ns','consume_ns','cleanup_ns','whole_ns','cleanup_units']}
    item['variants'][label]['ratio']=item['variants'][label]['whole_ns']/base
    for k in ['baseline','queued','processed','final']:
     vals=[r[k] for r in rows]
     item['variants'][label][k]=vals[0]
     if any(v!=vals[0] for v in vals):item['variants'][label][k+'_all']=vals
   summary.append(item)
(out/'matched-records.json').write_text(json.dumps(records,indent=2)+'\n')
(out/'matched-receipt.json').write_text(json.dumps(dict(scope='Unoptimized native manual transport model; includes queue, Candid encoding/decoding, receiver processing, ACK/finish, consume and bounded cleanup. No IC scheduling/instruction claim.',commands=commands),indent=2)+'\n')
(out/'matched-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
for item in summary:
 print(item['bytes'],item['count'],item['requests'],{label:round(item['variants'][label]['ratio'],4) for label in labels})
