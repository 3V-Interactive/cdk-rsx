#!/usr/bin/env python3
import csv, hashlib, json, statistics, sys
from pathlib import Path
BASE=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else Path(__file__).resolve().parent
CODECS=['lz4','gzip-1','gzip-6']
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
rows=[]; files=[]
for batch,dirname in [(1,'results-single-002'),(32,'results-batch32-002')]:
    p=BASE/dirname/'results.json';data=json.loads(p.read_text())
    assert data['status']=='PASS' and data['measuredRows']==108
    files.append({'path':str(p),'sha256':digest(p)})
    for result in data['results']:
        r=result['row']; samples=result['samples']; assert result['status']=='measured' and r['batch']==batch
        assert len(samples)==2 and r['buffer']=='cohort'
        assert all(s['ok'] and s['reply']['ok'] and s['reply']['verified_outputs']==batch and s['reply']['full_cohort_checked'] for s in samples)
        assert len({(s['output']['bytes'],s['output']['sha256']) for s in samples})==1
        out=samples[0]['output']; row={'name':r['name'],'raw_bytes':r['length'],'codec':r['codec'],'direction':r['direction'],'batch':batch,'samples':2,'output_bytes':out['bytes'],'output_sha256':out['sha256']}
        for field,section,key in [('body_i','reply','body_instructions'),('whole_i','endpoint','instructions'),('whole_page_i','endpoint','pageAccessInstructions')]:
            values=[int(s[section][key]) for s in samples]
            row[field+'_per_operation']=statistics.mean(values)/batch
            row[field+'_per_update_samples']=values
        row['body_i_per_raw_byte']=row['body_i_per_operation']/r['length']
        if r['direction']=='decompress':
            ref=result['encodedInput']; assert ref['origin'].startswith('independently verified Wasm')
            row['encoded_input']=ref
        rows.append(row)
lookup={(r['batch'],r['name'],r['codec'],r['direction']):r for r in rows}
corpus=json.loads((BASE/'corpus/manifest.json').read_text())
for item in corpus:
    n=item['name']
    for codec in CODECS:
        c=lookup[(1,n,codec,'compress')]
        for batch in [1,32]:
            comp=lookup[(batch,n,codec,'compress')]; dec=lookup[(batch,n,codec,'decompress')]
            assert c['output_sha256']==comp['output_sha256']
            assert dec['encoded_input']['sha256']==comp['output_sha256']
            assert dec['encoded_input']['bytes']==comp['output_bytes']
            assert dec['output_bytes']==comp['raw_bytes']
summary={'status':'PASS','source':'bc686ed40c83fbdbe7037f6d85cb88c78d68a57f','sdk':'d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b','performance_image_sha256':digest(BASE/'artifact-001/compression-bench.wasm'),'performance_image_bytes':(BASE/'artifact-001/compression-bench.wasm').stat().st_size,'corpus_sha256':digest(BASE/'corpus/manifest.json'),'inputs':len(corpus),'measured_rows':len(rows),'measured_updates':sum(r['samples'] for r in rows),'measured_codec_operations':sum(r['samples']*r['batch'] for r in rows),'source_results':files,'method':'Raw Counter0 body/op and full validated physical-update/op are separate; both retain applicable instruction/page costs. No control/page subtraction. Batch32 repeats one exact input into32 retained output slots; two measured updates after a distinct warmup.','rows':rows}
(BASE/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
fields=['name','raw_bytes','codec','direction','batch','samples','output_bytes','body_i_per_operation','whole_i_per_operation','whole_page_i_per_operation','body_i_per_raw_byte']
with (BASE/'summary.csv').open('w') as f:
    w=csv.DictWriter(f,fieldnames=fields,extrasaction='ignore');w.writeheader();w.writerows(rows)
lines=['# Generic LZ4 and gzip on IC Wasm64, 30 October 2026','','Actual Wasm64 measurements of the selected SIMD LZ4 encoder and checked upstream decoder, versus `flate2 1.1.10` with its pure Rust `miniz_oxide 0.9.1` backend at gzip levels1 and6. Both codecs run in one freshly built396,111-byte benchmark canister. LZ4 library, SDK and RRT algorithms are unchanged.','','The corpus has18 inputs: four byte sizes each of public Markdown/documentation, valid synthetic forum JSON, deterministic pseudorandom bytes and intentionally repetitive logs, plus two complete actual Wasm modules. The modules retain their name sections; they are not stripped code-only samples. Compression sizes below are actual canister outputs: raw LZ4 blocks versus complete gzip streams including framing and CRC.','','Each cost is the mean of two measured updates after a separate warmup. Allocation and initialization of source/destination cohorts occurs in separate setup updates. Fresh gzip stream construction, internal allocation, finish, CRC and teardown are inside its measured codec interval. LZ4 uses borrowed input and caller-owned output. Every logical output is checked. Paired decompression reads exactly the independently verified bytes produced by that encoder.','','There are216 measured rows and432 measured physical updates (7,128 codec operations), across batches1 and32. A batch repeats one payload into separate retained output buffers; it is not32 independently arriving requests. Page tracking resets each message, including after warmup. All instructions include their applicable page fees. Counter0 body costs include loop/probe/output work; whole validated updates additionally include SDK/Wire, reporting and post-clock validation. Compression validation also decompresses every output; complete endpoint totals therefore describe this checked fixture.','','## Compressed sizes','','| Input | Raw bytes | LZ4 bytes (% of raw) | gzip1 bytes (% of raw) | gzip6 bytes (% of raw) |','| --- | ---: | ---: | ---: | ---: |']
for item in corpus:
    n=item['name'];raw=lookup[(1,n,'lz4','compress')]['raw_bytes']
    cells=[]
    for codec in CODECS:
        size=lookup[(1,n,codec,'compress')]['output_bytes'];cells.append(f'{size:,} ({size/raw*100:.1f}%)')
    lines.append('| '+n+' | '+f'{raw:,}'+' | '+' | '.join(cells)+' |')
for batch in [1,32]:
    lines += ['',f'## Codec instructions per payload, batch{batch}','','Each cell is **compression / decompression, millions of IC instructions**. Setup and post-clock checking are excluded from this interval; page fees incurred within it remain included.','','| Input | LZ4 | gzip1 | gzip6 |','| --- | ---: | ---: | ---: |']
    for item in corpus:
        n=item['name'];cells=[]
        for codec in CODECS:
            c=lookup[(batch,n,codec,'compress')]['body_i_per_operation']/1e6;d=lookup[(batch,n,codec,'decompress')]['body_i_per_operation']/1e6
            cells.append(f'{c:.3f} / {d:.3f}')
        lines.append('| '+n+' | '+' | '.join(cells)+' |')
lines += ['','## Whole checked-call example:64 KiB documentation, batch1','','Page fees are already included in the whole instruction total. These are complete validated benchmark calls, not the codec interval.','','| Codec | Compress whole I | Decompress whole I | Compress page I | Decompress page I |','| --- | ---: | ---: | ---: | ---: |']
for codec in CODECS:
    c=lookup[(1,'docs-65536',codec,'compress')];d=lookup[(1,'docs-65536',codec,'decompress')]
    cells=[f'{r[key]:,.0f}' for r,key in [(c,'whole_i_per_operation'),(d,'whole_i_per_operation'),(c,'whole_page_i_per_operation'),(d,'whole_page_i_per_operation')]]
    lines.append('| '+codec+' | '+' | '.join(cells)+' |')
lines += ['','LZ4 favors instruction cost and quick decompression; gzip can produce smaller outputs on varied text, JSON and Wasm. The repetitive stress corpus is a counterexample to any universal size ranking. Pseudorandom input expands with all three encoders. These results do not establish wall-clock/mainnet throughput or another gzip implementation’s performance.','','[Machine-readable rows](summary.json) retain both body and whole costs, whole-call page fees, per-byte normalization, exact sizes and sample values. Raw traces, exact corpus inputs, build manifests and independently decoded outputs remain under the recorded local result paths.']
(BASE/'report.md').write_text('\n'.join(lines)+'\n')
print(json.dumps({k:summary[k] for k in ['status','inputs','measured_rows','measured_updates','measured_codec_operations','performance_image_bytes']}))
for item in corpus:
    n=item['name']
    if n not in ['docs-2048','docs-65536','docs-1048576','forum-json-2048','forum-json-65536','forum-json-1048576','random-1048576','repetitive-log-1048576','wasm-compression-bench','wasm-callback-probe']:continue
    print(n,' | '.join(f'{codec}:{lookup[(32,n,codec,"compress")]["output_bytes"]}B C{lookup[(32,n,codec,"compress")]["body_i_per_operation"]/1e6:.3f}/D{lookup[(32,n,codec,"decompress")]["body_i_per_operation"]/1e6:.3f}M' for codec in CODECS))
