#!/usr/bin/env python3
import json,pathlib,statistics,sys
root=pathlib.Path(sys.argv[1]);assert not (root/'report.md').exists(), 'Refusing to overwrite an existing report'
data=json.loads((root/'results.json').read_text());assert data['status']=='passed'
lines=['# Native retained collection benchmark','',data['metrics'],'',data['comparability'],'',data['limits'],'',
       f"Target {data['provenance']['target']}; PocketIC {data['provenance']['pocketic_version']}; V1 Wasm {data['provenance']['v1_wasm_bytes']:,} bytes; V2 {data['provenance']['v2_wasm_bytes']:,} bytes.",'',
       '## Committed population memory','', '| Collection | Entries | Population body instructions | Main bytes | Stable bytes | Store allocated block bytes |', '|---|---:|---:|---:|---:|---:|']
for c in data['cohorts']:
    m=c['populated_memory'];stats=dict(m['state']['counters'])
    lines.append(f"| {c['kind']} | {c['size']:,} | {c['population']['body']:,} | {m['main_bytes']:,} | {m['stable_bytes']:,} | {stats['allocated_block_bytes']:,} |")
lines+=['','## Instruction samples','','Hot averages divide total hot instructions by operations; cold point operations are one per independently restored execution. Each body column remains a complete scoped interval.','',
        '| Collection | Entries | Operation | Avg body instructions | Avg hot instructions/op | Avg warmup instructions | Trial body min–max | Avg observed cycle debit |','|---|---:|---|---:|---:|---:|---:|---:|']
for c in data['cohorts']:
    for case in sorted({x['case'] for x in c['samples']}):
        ss=[x['sample'] for x in c['samples'] if x['case']==case];body=[x['body'] for x in ss]
        hot=statistics.mean(x['hot']/max(1,x['outcome']['operations']) for x in ss)
        warmup=statistics.mean(x['warmup'] for x in ss)
        debit=statistics.mean(int(x['observed_cycle_debit']) for x in c['samples'] if x['case']==case)
        lines.append(f"| {c['kind']} | {c['size']:,} | {case} | {statistics.mean(body):,.0f} | {hot:,.2f} | {warmup:,.0f} | {min(body):,}–{max(body):,} | {debit:,.0f} |")
lines+=['','## Consecutive actor calls','','Each sequence restores once, then performs 32 separate update calls. No canister query, status, snapshot, start or stop occurs between these calls. The repeated-key request is encoded once on the client; every reply is decoded and verified. The primary means include all 32 calls. Calls 2–32 averages are a secondary breakdown excluding call 1. Instruction columns are endpoint body/hot intervals, not whole-call instructions. Cycle columns are observed canister cycle-balance debits via non-executing PocketIC host inspection, covering full update charging and any other charged debits. No cycle-to-instruction conversion is applied.','',
        '| Collection | Entries | Sequence | All 32 avg body | All 32 avg cycles | Call 1 body | Calls 2–32 avg body | Calls 2–32 body min–max | Call 1 hot | Calls 2–32 avg hot | Call 1 cycles | Calls 2–32 avg cycles |',
        '|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|']
for c in data['cohorts']:
    for case in sorted({x['case'] for x in c['consecutive_samples']}):
        sequences=[x for x in c['consecutive_samples'] if x['case']==case]
        all_calls=[call for x in sequences for call in x['calls']]
        first=[x['calls'][0] for x in sequences]
        later=[call for x in sequences for call in x['calls'][1:]]
        body=[x['sample']['body'] for x in later]
        avg=lambda rows,key:statistics.mean(x['sample'][key] for x in rows)
        cycles=lambda rows:statistics.mean(int(x['observed_cycle_debit']) for x in rows)
        lines.append(f"| {c['kind']} | {c['size']:,} | {case} | {avg(all_calls,'body'):,.0f} | {cycles(all_calls):,.0f} | {avg(first,'body'):,.0f} | {avg(later,'body'):,.0f} | {min(body):,}–{max(body):,} | {avg(first,'hot'):,.0f} | {avg(later,'hot'):,.0f} | {cycles(first):,.0f} | {cycles(later):,.0f} |")
lines+=['','## Lifecycle qualification','','All populated entries were checked individually through actual queries. Mutations followed by a trap restored contents and Store allocation counters, including native growth. Privileged query mutations were discarded and later updates remained usable. The opaque child lifetime fixture verified creation before attachment, a stable alias surviving primary detach, final retirement of native segments through bounded maintenance messages, and rejection of the stale transient handle. KEEP converted root V1 to V2 while preserving child handles, reset ordinary runtime heap controls, and accepted fresh writes. Reordering native Entity fields without migration was rejected as SchemaMismatch with old code/state preserved. A subsequent explicit child V1-to-V2 conversion changed all 256 native Entity values and retained the stable history map.','',
        'Artifacts, exact source hashes, counters before/after each sample and population steps are retained beside this report in `results.json` and the source manifests.','']
(root/'report.md').write_text('\n'.join(lines))
