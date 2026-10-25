#!/usr/bin/env python3
"""Verify portable forum evidence without Wasm, a server, SDK checkout or Cargo caches."""
from __future__ import annotations
import argparse, base64, csv, gzip, hashlib, io, json, math
from collections import defaultdict
from pathlib import Path

HERE=Path(__file__).resolve().parent
PROTECTED='game_of_compute_and_memory.md'
def sha(b):return hashlib.sha256(b).hexdigest()
def read(p):
    p=Path(p);assert PROTECTED not in p.parts;return p.read_bytes()
def load(name):
    p=HERE/name;b=read(p);return json.loads(gzip.decompress(b) if p.suffix=='.gz' else b)
def canonical(v):return json.dumps(v,sort_keys=True,separators=(',',':')).encode()
def close(a,b):return math.isclose(float(a),float(b),rel_tol=1e-12,abs_tol=1e-7)
def objects(name):
    bundle=load(name);out={}
    assert bundle['format']=='content-addressed-source-objects-v1'
    for h,o in bundle['objects'].items():
        b=base64.b64decode(o['base64']);assert len(b)==o['bytes'] and sha(b)==h;out[h]=b
    return out

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--extract-app',metavar='WASM_SHA256')
    ap.add_argument('--destination',type=Path)
    args=ap.parse_args()
    source=load('source-manifest.json');host=load('host-manifest.json');catalog=load('catalog.json')
    assert source['sdkCommit']=='c5c905dc2b3b7da6b9888336bd084d38c244cad3'
    assert source['sdkContentsIncluded'] is False
    app_objects=objects(source['objectBundle']);host_objects=objects(host['objectBundle'])
    for ident,rows in source['sdkInputSets'].items():assert sha(canonical(rows))==ident
    artifacts={a['wasmSha256']:a for a in source['artifacts']}
    for a in artifacts.values():
        raw=app_objects[a['canonicalManifest']['object']];assert sha(raw)==a['canonicalManifest']['sha256']
        m=json.loads(raw);assert m['wasmSha256']==a['wasmSha256'] and m['sourceUnchangedDuringBuild'] is True
        sdk=source['sdkInputSets'][a['sdkSourceContract']['inputSetSha256']]
        assert len(sdk)==a['sdkSourceContract']['inputCount']
        for f in a['applicationSources']+a['otherBundledInputs']:
            assert PROTECTED not in Path(f['path']).parts
            b=app_objects[f['object']];assert len(b)==f['bytes'] and sha(b)==f['sha256']
            assert any(x['sha256']==f['sha256'] and x['bytes']==f['bytes'] for x in m['sources'])
    for run in host['runs']:
        for f in run['sources']:
            b=host_objects[f['object']];assert len(b)==f['bytes'] and sha(b)==f['sha256']
    for f in host['auxiliary']:
        b=host_objects[f['object']];assert len(b)==f['bytes'] and sha(b)==f['sha256']
    original_results=load('results.json.gz')['runs'];runs={r['gate']:r for r in catalog['runs']}
    original_by_gate={r['gate']:r for r in original_results}
    for item in original_results:
        assert item['gate'] in runs
        assert item['result']['wasmSha256']==runs[item['gate']]['wasmSha256']
        assert item['result'].get('status')==runs[item['gate']]['status']
    methods=load('methods.json.gz')['methods'];receipts=load('compact-receipts.json.gz')['receipts']
    trace_receipts={r['id']:r['receipt'] for r in receipts if r['kind']=='execution-summary'}
    executions=0
    for item in receipts:
        r=item['receipt']
        if item['kind']=='session':
            assert r['binarySha256']==catalog['serverSha256'];continue
        s=r['summary'];rows=s.get('rows',[]);executions+=len(rows)
        for kind,g in s['groups'].items():
            selected=[x for x in rows if x['category']==kind and x.get('instructionsAvailable')]
            if g.get('unavailableInstructionCounters',0)==0:
                assert sum(int(x['instructions']) for x in selected)==int(g['instructions']),(item['id'],kind,'instructions')
                assert sum(int(x['pageAccessInstructions']) for x in selected)==int(g['pageAccessInstructions']),(item['id'],kind,'fees')
        for row in rows:
            if row.get('moduleHashKind')=='installed_uncompressed_sha256':
                # Management upgrade rows may identify old/new copies; each is an archived artifact.
                assert row['moduleHash'] in artifacts,(item['id'],row['moduleHash'])
    audited=0;fee_audited=0
    for r in methods:
        if r['mode']=='conformance' or r['semanticStatus']=='skipped':continue
        ref=r.get('traceReference')
        if ref and ref in trace_receipts and r['instructions'] is not None:
            s=trace_receipts[ref]['summary']
            assert s['instructionTotalsComplete'] is True,(ref,'incomplete scored trace')
            assert not s['truncated'] and int(s['droppedExecutions'])==0
            if r['kind']=='mixed' or r['phase']=='mixed-discussion':
                total=int(s['groups']['replicated']['instructions'])+int(s['groups']['query']['instructions'])
                selected=[s['groups'][kind] for kind in ['replicated','query']]
            elif r['kind'] in s['groups']:
                total=int(s['groups'][r['kind']]['instructions']);selected=[s['groups'][r['kind']]]
            else:total=None
            if total is not None:
                assert total==int(r['instructions']),(ref,'method instructions')
                samples=int(r['samples']);calls=int(r['publicCalls'])
                assert close(r['meanInstructions'],total/samples)
                assert close(r['meanInstructionsPerPublicCall'],total/calls)
                fees=sum(int(g['pageAccessInstructions']) for g in selected)
                assert fees==int(r['heapPageInstructionsTotal']),(ref,'heap total')
                assert close(r['meanHeapPageInstructions'],fees/samples),(ref,'heap logical unit')
                assert close(r['meanHeapPageInstructionsPerPublicCall'],fees/calls),(ref,'heap public-call unit')
                assert close(r['publicCallsPerLogicalSample'],calls/samples)
                for key,group_key,mean_key in [('accessedHeapPagesTotal','accessedPages','meanAccessedHeapPages'),('dirtyHeapPagesTotal','dirtyPages','meanDirtyHeapPages')]:
                    count=sum(int(g[group_key]) for g in selected)
                    if group_key=='dirtyPages' and any(int(g.get('executions',0)) for k,g in s['groups'].items() if k=='query'):
                        assert r[key] is None and r[mean_key] is None,(ref,'query dirty must be unavailable')
                        assert int(r['rawExportedDirtyHeapPagesTotal'])==count
                    else:assert count==int(r[key]) and close(r[mean_key],count/samples),(ref,group_key)
                for total_key,mean_key in [('requestBytes','meanRequestBytesPerPublicCall'),('responseBytes','meanResponseBytesPerPublicCall')]:
                    if r[total_key] is not None:assert close(r[mean_key],r[total_key]/calls)
                fee_audited+=1
                audited+=1
        if r['sameWorkBaselineComparable'] and runs[r['gate']]['status']=='PASS':assert r['responseDigestMatched'] is True
        # Pinned unprofiled server does not export separate stable fees.
        if r['meanStablePageInstructions'] is not None:assert r['meanStablePageInstructions']>=0
    digests=load('digest-audits.json')['comparisons'];assert all(x['matched'] for x in digests)
    controls=catalog['canonicalHistoricalControlsCsv']
    assert sha(read(HERE/controls['path']))==controls['sha256']
    control_rows=list(csv.DictReader(io.StringIO(read(HERE/controls['path']).decode())))
    baseline_rows={r['operation']:r for r in control_rows if r['arm']=='rsx'}
    if catalog['publicationState']=='COMPLETE_FINAL64':
        assert {r['gate'] for r in catalog['final64Runs']}==set(catalog['expectedFinalGateIds'])
        selection=load('finalists-64/frozen/selection.json')
        method_by_key={(r['gate'],r['phase']):r for r in methods}
        host_by_gate={r['gate']:r for r in host['runs']}
        for item in catalog['canonicalFinalReports']:
            assert sha(read(HERE/item['path']))==item['sha256']
        for arm in selection['evidence'].values():
            gate=arm['gate'];a=artifacts[arm['wasmSha256']]
            assert runs[gate]['status']=='PASS' and runs[gate]['sourceGuardEqual'] is True
            assert arm['sourceGuardPassed'] is True and arm['rollbackPassed'] is True
            assert arm['postHotPostKeep']['stateUnchanged'] is True
            assert arm['postHotPostKeep']['hotPost']['allRetriesUncounted'] is True
            assert arm['resultSha256']==original_by_gate[gate]['originalSha256']
            assert arm['artifactManifestSha256']==a['canonicalManifest']['sha256']
            assert arm['canonicalSourceArchiveSha256']==a['originalSourceArchiveSha256']
            assert arm['hostSourceArchiveSha256']==host_by_gate[gate]['originalHostArchiveSha256']
        exact_gate=selection['evidence']['exact']['gate']
        for item in selection['exactMethods']:
            r=method_by_key[(exact_gate,item['method'])]
            assert item['exactResponseDigestMatched'] is True and r['responseDigestMatched'] is True
            baseline=baseline_rows['Five-call discussion' if item['method']=='mixed-discussion' else item['method']]
            assert close(item['baselineCompleteMeanInstructions'],baseline['meanInstructions'])
            assert close(item['baselineHeapFeeMeanInstructions'],baseline['meanIncludedHeapPageFee'])
            assert close(item['candidateCompleteMeanInstructions'],r['meanInstructions'])
            assert close(item['candidateHeapFeeMeanInstructions'],r['meanHeapPageInstructions'])
            assert item['publicCalls']==r['publicCalls'] and item['samples']==r['samples']
        for item in selection['countsOnlyMethods']:
            if item['status']=='skipped':continue
            for arm in ['counts4','bloom']:
                r=method_by_key[(selection['evidence'][arm]['gate'],item['method'])]
                assert r['sameWorkBaselineComparable'] is False
                if r['semanticStatus']=='skipped':continue
                assert close(item[arm+'CompleteMeanInstructions'],r['meanInstructions'])
                assert close(item[arm+'HeapFeeMeanInstructions'],r['meanHeapPageInstructions'])
        for name in ['same-api-exact.csv','counts-only-pair.csv']:
            for item in csv.DictReader(io.StringIO(read(HERE/'finalists-64'/name).decode())):
                if item['dirtyPageEvidence'].startswith('query dirty unavailable'):
                    assert all(value=='' for key,value in item.items() if 'DirtyHeapPages' in key),(name,item['method'])
    for attempt in load('qualification-attempts.json.gz')['attempts']:
        for f in attempt['files']:
            b=base64.b64decode(f['base64']);assert len(b)==f['bytes'] and sha(b)==f['sha256']
    if args.extract_app:
        assert args.destination,'--destination is required for extraction'
        a=artifacts[args.extract_app];files=a['applicationSources'];paths=[Path(f['path']) for f in files]
        import os
        common=Path(os.path.commonpath([str(p.parent) for p in paths]))
        out=args.destination.resolve();assert PROTECTED not in out.parts
        for f in files:
            relative=Path(f['path']).relative_to(common);assert '..' not in relative.parts
            dest=out/relative;dest.parent.mkdir(parents=True,exist_ok=True);b=app_objects[f['object']]
            if dest.exists():assert read(dest)==b,('Refusing changed file',dest)
            else:dest.write_bytes(b)
        print(json.dumps({'extractedApp':args.extract_app,'destination':str(out),'files':len(files),'sdkRequired':source['sdkCommit']}))
    checksums=HERE/'SHA256SUMS'
    if checksums.exists():
        for line in checksums.read_text().splitlines():
            h,name=line.split('  ',1);assert sha(read(HERE/name))==h,name
    print(json.dumps({'status':'PASS','artifacts':len(artifacts),'appObjects':len(app_objects),'hostObjects':len(host_objects),'executionRows':executions,'methodReceiptAudits':audited,'normalizedFeeAudits':fee_audited,'exactDigestAudits':len(digests),'publicationState':catalog['publicationState']}))

if __name__=='__main__':main()
