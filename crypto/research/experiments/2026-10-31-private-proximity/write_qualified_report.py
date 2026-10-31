#!/usr/bin/env python3
"""Publish only newly qualified report prose and finalize the new evidence index."""
import gzip
import hashlib
import json
from decimal import Decimal
from pathlib import Path

BASE=Path('/srv/shared/code/newstack')
RAW=BASE/'playground/private-proximity-20261031'
DEST=BASE/'crypto/research/experiments/2026-10-31-private-proximity'
REPORT=BASE/'crypto/research/benchmarks/2026-10-31-private-proximity.md'
summary=json.loads((DEST/'cost-summary.json').read_text())
audit=json.loads((DEST/'review/actual-audit.json').read_text())
assert audit['status']=='PASS'
rows={(r['program'],r['stage'],r['actual_n']):r for r in summary['costs']}
programs=('proximity1','proximity2','proximity4','equality8')
references=('los4','los16','los64','selector256')
stages=('randomness','garble','evaluate','serialize','parse')
labels={'proximity1':'R1','proximity2':'R2','proximity4':'R4','equality8':'Generic Equality8',
        'los4':'LOS 4','los16':'LOS 16','los64':'LOS 64','selector256':'Synthetic selector'}
E='../experiments/2026-10-31-private-proximity/'

def fmt(v):return f'{Decimal(v):,.2f}'.rstrip('0').rstrip('.')
def table(headers,data):return '\n'.join(['| '+' | '.join(headers)+' |','| '+' | '.join('---' for _ in headers)+' |',*('| '+' | '.join(map(str,r))+' |' for r in data)])
def write_new(path,text):
    path.parent.mkdir(parents=True,exist_ok=True)
    with path.open('x') as f:f.write(text.rstrip()+'\n')

compiled=table(['Program','AND / XOR','AND depth','Live Alice/Bob bits','Request payload + frame B','Reply payload + frame B','Logical OT/query'],
 [[labels[p],f"{c['and_count']} / {c['xor_count']}",c['and_depth'],f"{c['live_alice_bits']}/{c['live_bob_bits']}",
   f"{c['request_payload_bytes']} + {c['request_framing_bytes']}",f"{c['reply_payload_bytes']} + {c['reply_framing_bytes']}",c['live_bob_bits']]
  for p in programs for c in summary['catalog'] if c['name']==p])
body=table(['Program','Actual N','Alice randomness/query','Alice garble/query','Bob evaluate/query','Local serialize/query','Local parse/query'],
 [[labels[p],n,*[fmt(rows[p,s,n]['raw_cost_per_query']) for s in stages]] for p in programs for n in (1,100)])
whole=table(['Program','Actual N','Garble checked update','Garble included pages','Evaluate checked update','Evaluate included pages'],
 [[labels[p],n,*[fmt(rows[p,s,n][f]) for s in ('garble','evaluate') for f in ('whole_message_cost','page_fee_cost')]]
  for p in programs for n in (1,100)])
frozen=table(['Frozen reference','Actual N','Alice randomness/query','Alice garble/query','Bob evaluate/query','Local serialize/query','Local parse/query'],
 [[labels[p],n,*[fmt(rows[p,s,n]['raw_cost_per_query']) for s in stages]] for p in references for n in (1,100)])
ref_structure=table(['Frozen reference','AND / XOR','Request payload + frame B','Reply payload + frame B'],
 [[labels[p],f"{c['and_count']} / {c['xor_count']}",f"{c['request_payload_bytes']} + {c['request_framing_bytes']}",f"{c['reply_payload_bytes']} + {c['reply_framing_bytes']}"]
  for p in references for c in summary['reference_catalog'] if c['name']==p])
primary=summary['primary_artifact'];counter=summary['counter_artifact']
host=summary['primary_host_source']
text=f'''# Private 2D proximity circuit stages — 31 October 2026

The compiled `private_proximity_2d` predicates use **17 ANDs** for each public
radius R1/R2/R4, with 32/32/28 XORs. Each constructed request is **756 bytes**
and the output frame is **100 bytes**, including both 84-byte headers.
These are circuit-function measurements; actual IC OT and a full private
protocol remain blocked.

`abs(ax-bx) <= R && abs(ay-by) <= R` uses integer coordinates 0–15, with x in
the low nibble and y in the high nibble of each private byte, without wrapping.
The [benchmark guide](../../bench/private-proximity/README.md) and
[API/compiler guide](../../algo/private-los/README.md) describe the stage and
encoding contracts. Principal data are the committed
[cost summary]({E}cost-summary.json), [CSV]({E}costs.csv.gz),
[complete primary results]({E}selected-results/results.json.gz) and
[independent audit]({E}review/actual-audit.json).

## Circuits and constructed bytes

{compiled}

Each proximity query therefore constructs 856 framed bytes in total. These
are encoded circuit frames, not measured network traffic. Eight logical OTs
per query describe Bob's live input bits; actual OT cost, generated/check/base
OT counts, rounds and sent/received transport bytes are `null`.

## Actual N1 and N100 body costs

Two successful samples contribute to each of 40 populations. Values below are
the recorded integer median body counter divided by actual N. N100/query is
bulk amortization, not an N1 estimate. Alice randomness fills staged private
PRG buffers; garbling uses that staged randomness; Bob evaluation uses locally
selected fixture labels, which are not OT. Serialization and parsing each
cover both frames locally, without a measured per-party split.

{body}

Inputs, buffers, AES/session owners and reusable workspaces are staged before
the body counter. Loops, barriers, writes and page faults within the interval
remain included. No empty-harness or page subtraction is applied, and these
separate stage intervals are never added into a claimed measured composition.

## Complete checked updates and page charges

The following are actual whole-update totals for garbling and evaluation.
Whole updates include wrappers, in-endpoint preparation, prelude, postchecks
and reply serialization. Page charges are included already. Earlier setup
updates remain separate. The [full ledger]({E}cost-summary.json) and
[CSV]({E}costs.csv.gz) retain all five stages, prelude/postcheck counters,
per-query quotients and actual benchmark endpoint Wire lengths.

{whole}

Proximity R4 randomness at N100 has a 45-instruction whole-update sample
variation when the fixture-ID Wire varint grows from two to three request
bytes. Its body, prelude, postcheck and page counts are identical. Raw samples
retain both totals; the table machinery uses the runner's integer median.

## Separate-function references

Generic Equality8 above uses the same image, generic runtime and stage
boundaries as proximity. The older specialized Equality8 garbling scope also
included per-query randomness and is outside this comparison.

The frozen LOS 4/16/64 and synthetic selector below use a **different artifact
and different functions**. They are reference costs, not matched before/after
proximity speedups. The synthetic selector's arbitrary 256-bit Alice input is
staged; it does not construct a visibility mask. Mask preprocessing is
unmeasured. All four references have eight live Bob input bits.

{ref_structure}

{frozen}

These values come from the unchanged committed
[LOS results](../experiments/2026-10-31-private-los/selected-results/results.json.gz)
(uncompressed SHA-256 `8c6da624a7babed84da3b345d9cfe83e1daf0ba361caab0eb90d1258c68f4eca`).
The [LOS report](2026-10-31-private-los.md) retains its own qualification and scope.

## Qualification and provenance

Native checks passed 19 algorithm tests, three fixture tests and 14 host tests.
Independent evaluation of the exact emitted gate tables checked all 65,536
position pairs per radius with zero mismatches. The
[native byte audit]({E}review/native-byte-audit.json) independently reconstructed
all 96 frame pairs (984,448 bytes) and 11,264 chosen-label bytes. Both installed
images reproduced those bytes. The separate instrumented image checked compiled
AND/XOR counts and four Alice/two Bob hashes per AND; it supplies no cost rows.
The [final review]({E}review/final-review.txt) and
[actual audit]({E}review/actual-audit.json) pass 418 primary and 96 structural
complete traces, 4,040 native checksum items and all 160 run endpoint Wire
request/reply lengths. Both owned sessions shut down cleanly.

- Primary prepared Wasm SHA-256: `{primary['wasmSha256']}` (535,992 bytes).
- Structural prepared Wasm SHA-256: `{counter['wasmSha256']}`.
- Primary manifest SHA-256: `{primary['manifestSha256']}`.
- Structural manifest SHA-256: `{counter['manifestSha256']}`.
- Build-reported factory HEAD: `{host['factory_commit']}`; SDK: `{host['sdk_commit']}`.
- Qualified PocketIC SHA-256: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Exact archived file hashes identify measured source; build-reported HEAD alone
is not a clean-tree assertion. Complete guest/page/cycle/scheduler ledgers are
retained; dynamic instruction profiles were not captured. Host durations are
diagnostic, and wall-time median/p95 and peak live heap remain unmeasured.

The [evidence index]({E}README.md) preserves full compressed results, probe
proofs, prepared images, manifests, fresh native binary and selected source.
It is a partial repository snapshot: the full SDK/debug/source closure and most
traces stay at recorded local raw paths, with complete hash indexes. The
[maintained report tool](../../bench/private-proximity/report.py) replays the
complete raw inputs into fresh outputs; its run is report generation, not a
new measurement. Current navigation and the standard-table generator header were
updated after capture; measured host/source copies retain their original bytes.
Older evidence archives remain unchanged.
'''
write_new(REPORT,text)
readme='''# Private 2D proximity evidence — 31 October 2026

[Qualified tables and scope](../../benchmarks/2026-10-31-private-proximity.md).
The [independent audit](review/actual-audit.json) and [final review](review/final-review.txt)
pass 40 primary stage populations, 96 probes per image and all 514 complete traces.
Actual IC OT and full-protocol costs remain blocked.

- [Cost summary](cost-summary.json), [CSV](costs.csv.gz), [primary raw results](selected-results/results.json.gz) and [raw rows](selected-results/rows.jsonl.gz).
- Full-frame and chosen-label proofs: [primary](selected-results/correctness.json.gz), [structural](counter-checks/correctness.json.gz), [native reference](native-reference.json.gz).
- Image receipts: [primary](selected-results/artifact.json), [structural](counter-checks/artifact.json); prepared Wasm and complete manifests are under `artifacts/`.
- [Native receipt](native-reference-receipt.json), [preserved binary](native/reference-binary.gz) and [binary mapping](native/binary-mapping.json).
- [Generated programs](source/generated/programs.rs), measured algorithm/fixture source under `source/measured/`, and exact host sources under `source/host/`.
- [All source hashes](all-source-hashes.json.gz), [all artifact hashes](all-artifact-hashes.json), [all trace-file hashes](all-trace-hashes.json.gz) and [stored-file index](file-index.json).

This is a **partial repository snapshot**. Full compressed results/CSV, all
probe bytes, receipts and review scripts are preserved. Representative captures
are included; most original traces, complete SDK/dependency source archives and
debug closure remain under `/srv/shared/code/newstack/playground/private-proximity-20261031/`.
Their exact paths and hashes are retained. Original absolute-path receipts are
unchanged; these copies do not claim that their original paths moved. Frozen
[LOS reference data](../2026-10-31-private-los/selected-results/results.json.gz)
remain separate and byte-identical. The report tool needs the complete original
raw directories; this compact snapshot alone is not an end-to-end replay kit.
'''
write_new(DEST/'README.md',readme)
# Add review items finalized after the initial curation copy, plus read-only helpers.
extra={RAW/'review/final-review.txt':DEST/'review/final-review.txt',Path(__file__):DEST/'write_qualified_report.py'}
for helper in audit['helpers']:
    source=Path(helper['path'])
    assert hashlib.sha256(source.read_bytes()).hexdigest()==helper['sha256']
    extra[source]=DEST/'review/helpers'/source.name
for source,target in extra.items():
    target.parent.mkdir(parents=True,exist_ok=True)
    with target.open('xb') as out:out.write(source.read_bytes())
# Retain original source mappings; append only newly introduced frozen files.
index_path=DEST/'file-index.json'
index=json.loads(index_path.read_text())
known={r['stored']:r for r in index['files']}
for path in sorted(DEST.rglob('*')):
    if not path.is_file() or path==index_path:continue
    name=str(path.relative_to(DEST));data=path.read_bytes();sha=hashlib.sha256(data).hexdigest()
    if name in known:
        assert known[name]['sha256']==sha and known[name]['bytes']==len(data),name
    else:
        source=next((str(s) for s,t in extra.items() if t==path),None)
        index['files'].append({'stored':name,'bytes':len(data),'sha256':sha,'uncompressed_bytes':len(data),
            'uncompressed_sha256':sha,'source':source,'encoding':'identity'})
index_path.write_text(json.dumps(index,indent=2)+'\n')
print(json.dumps({'status':'PASS','report':str(REPORT),'indexed_files':len(index['files'])}))
