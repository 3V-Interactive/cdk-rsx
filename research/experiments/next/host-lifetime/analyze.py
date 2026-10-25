#!/usr/bin/env python3
import json, statistics
from pathlib import Path
root=Path(__file__).resolve().parent
report=json.loads((root/'artifacts/results.json').read_text())
assert report['status']=='complete'
assert len(report['rows'])==216 and len(report['qualification'])==6
by={}
for row in report['rows']:
 key=tuple(row[k] for k in ['operation','backing','repetitions','scopes'])
 by.setdefault(key,{False:[],True:[]})[row['cached']].append(row)
lines=['# Exact paired results','', 'All instruction deltas are medians of three trials; all three trials match exactly for every recorded numeric measure. First and second passes occur within one update. Each row below is one pair of separate canisters differing only in host lifetime.','', '| Operation | Backing | Operations / scope | Scopes / pass | First reopen | First cached | Change | Second reopen | Second cached | Endpoint interval reopen | Endpoint interval cached |', '|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
for (op,backing,reps,scopes),modes in sorted(by.items()):
 for rows in modes.values():
  assert len(rows)==3
  for k in ['first_body','first_inner','second_body','second_inner','endpoint_interval','checksum']:
   assert len({r[k] for r in rows})==1,(op,backing,reps,scopes,k)
 a=modes[False][0]; b=modes[True][0]
 lines.append(f'| {report["operations"][str(op)]} | {("retained","stable")[backing]} | {reps} | {scopes} | {a["first_body"]:,} | {b["first_body"]:,} | {(b["first_body"]/a["first_body"]-1)*100:+.2f}% | {a["second_body"]:,} | {b["second_body"]:,} | {a["endpoint_interval"]:,} | {b["endpoint_interval"]:,} |')
(root/'artifacts/tables.md').write_text('\n'.join(lines)+'\n')
print('Verified 216 rows, 6 qualification sets, exact agreement in all 3 trials')
