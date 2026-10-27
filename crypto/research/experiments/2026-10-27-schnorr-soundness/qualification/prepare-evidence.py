#!/usr/bin/env python3
"""Freeze soundness test evidence after root confirms the corrected live PASS.
No source, build, Cargo, server or cryptographic execution is performed.
"""
from pathlib import Path
import argparse
import datetime
import gzip
import hashlib
import io
import json
import lzma
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parent
WASM = 'a89924270e454e0ce252ef5a7361610b3f9d444ac4d859b647cffc937128b698'
SERVER = '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
sha = lambda data: hashlib.sha256(data).hexdigest()
encoded = lambda value: (json.dumps(value, indent=2, sort_keys=True) + '\n').encode()


class Packet:
    def __init__(self, root):
        self.root = root.resolve(); self.root.mkdir(parents=True, exist_ok=False); self.files = []

    def write(self, name, data, encoding='generated', origin=None):
        path = self.root / name; assert path.resolve().is_relative_to(self.root)
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as stream: stream.write(data)
        row = {'path': name, 'bytes': len(data), 'sha256': sha(data), 'encoding': encoding}
        if origin is not None: row['origin'] = origin
        self.files.append(row)

    def json(self, name, value, compress=False):
        raw = encoded(value)
        self.write(name, gzip.compress(raw, compresslevel=9, mtime=0) if compress else raw,
                   'generated-gzip' if compress else 'generated')

    def copy(self, source, name, compress=False):
        before = source.stat(); raw = source.read_bytes(); after = source.stat()
        assert (before.st_size, before.st_mtime_ns) == (after.st_size, after.st_mtime_ns), source
        self.write(name, gzip.compress(raw, compresslevel=9, mtime=0) if compress else raw,
                   'gzip' if compress else 'copy', {'path': str(source), 'bytes': len(raw), 'sha256': sha(raw)})


VERIFY = r'''#!/usr/bin/env python3
from pathlib import Path
from collections import Counter
import base64,gzip,hashlib,io,json,tarfile
P=Path(__file__).resolve().parent
WASM='a89924270e454e0ce252ef5a7361610b3f9d444ac4d859b647cffc937128b698'
SERVER='6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6'
TRAPS={'wire-truncate-envelope','wire-extra-envelope-byte'}
LINE="Canister called `ic0.trap` with message: 'invalid or excessive Wire arguments'"
sha=lambda b:hashlib.sha256(b).hexdigest()
def read(path):
 b=path.read_bytes();return gzip.decompress(b) if path.name.endswith('.gz') else b
def load(path):return json.loads(read(path))
i=load(P/'index.json')
for row in i['files']:
 path=(P/row['path']).resolve();assert path.is_relative_to(P)
 b=path.read_bytes();assert len(b)==row['bytes'] and sha(b)==row['sha256'],row['path']
 if row['encoding'] in ['copy','gzip']:
  raw=gzip.decompress(b) if row['encoding']=='gzip' else b
  assert len(raw)==row['origin']['bytes'] and sha(raw)==row['origin']['sha256']
for line in (P/'SHA256SUMS').read_text().splitlines():
 h,n=line.split('  ',1);assert sha((P/n).read_bytes())==h,n
with tarfile.open(P/'live-evidence.tar.xz','r:xz') as archive:
 entries=archive.getmembers();assert all(e.isfile() and not Path(e.name).is_absolute() and '..' not in Path(e.name).parts for e in entries)
 files={e.name:archive.extractfile(e).read() for e in entries};assert len(files)==len(entries)
members=load(P/'live-members.json.gz');assert set(files)=={e['member'] for e in members}
for e in members:
 b=files[e['member']];assert len(b)==e['bytes'] and sha(b)==e['sha256'],e['member']
def get(run,name):return files[run+'/'+name]
def js(run,name):return json.loads(get(run,name))
def actual_trace(run,row):
 label=row['label'];prefix='traces/'+label+'/'
 compressed=get(run,prefix+'trace.json.gz');raw=gzip.decompress(compressed);receipt=js(run,prefix+'receipt.json')
 assert sha(compressed)==receipt['gzipSha256'] and sha(raw)==receipt['rawSha256']
 s=receipt['summary'];assert s['instructionTotalsComplete'] and s['memoryDetailsComplete']
 assert s['groups']['query']['executions']==0 and s['observedExecutions']==1
 assert s['droppedExecutions']=='0' and s['droppedInstructions']=='0' and not s['truncated']
 assert not s['runtimeCostsTruncated'] and not s['subnetRuntimeCostsTruncated']
 assert not s['runtimeCostTotalsIncomplete'] and not s['subnetRuntimeCostTotalsIncomplete']
 assert not s['droppedInstructionsIncomplete'] and s['missingExecutionRows']==0 and not s['cacheOrNoWasmExecution']
 t=json.loads(raw);assert t['server_binary_hash']==SERVER and len(t['executions'])==1
 e=t['executions'][0]
 assert e['api_type']=='update' and e['function']=='canister_update '+row['method']
 assert e['module_hash']==WASM and e['module_hash_kind']=='installed_uncompressed_sha256'
 assert e['attempt']['status']=='completed' and e['attempt']['instructions_available'] and e['attempt']['memory_details_available']
 assert not e['attempt']['slice_details_truncated'] and not e['detail_truncated']
 assert e['instructions']==row['executions'][0]['instructions']
 return e
def sdk_trap(row,e):
 terminal=row['terminal'];assert set(terminal)=={'Err'}
 r=terminal['Err'];assert r['reject_code']=='CanisterError' and r['error_code']=='CanisterCalledTrap' and r['certified'] is True
 first=r['reject_message'].split('\n')[0]
 assert first.startswith('Error from Canister ') and first.split(': ',1)[1]==LINE
 assert e['outcome']=='error' and e['disposition']['state']=='discarded' and e['message'].split('\n')[0]==LINE
 assert row['method']=='fresh_schnorr_radix_packed_verify'
checked={}
for run in ['live-r4','live-r4-fixed']:
 closure=js(run,'session/shutdown.json');assert closure['exitCode']==0
 assert js(run,'session/receipt.json')['binarySha256']==SERVER
 assert js(run,'session/closed-binary-removal.json')['sha256']==SERVER
 assert js(run,'artifact.json')['wasmSha256']==WASM
 host=js(run,'host-receipt.json');assert host['queryCalls']==0 and host['priorCallKeyPreparation'] is False
 plan=js(run,'plan.json');allowed={x['id'] for x in plan['rejects'] if x['allowSdkTrap']}
 assert allowed==TRAPS
 d=js(run,'results.json' if run=='live-r4-fixed' else 'failure.json');rows=d['rows']
 assert len({r['label'] for r in rows})==len(rows)
 case={x['id']:x for x in plan['valid']+plan['rejects']}
 for row in rows:
  assert row['mode']=='update' and row['queryCalls']==0 and 'query' not in row['method']
  e=actual_trace(run,row);prefix='wire/'+row['label']+'/'
  assert js(run,prefix+'result.json')==row
  request=get(run,prefix+'request.wire');assert len(request)==row['requestBytes'] and sha(request)==row['requestSha256']
  terminal=js(run,prefix+'terminal.response.json');assert terminal==row['terminal']
  submit=js(run,prefix+'submit.request.json');assert base64.b64decode(submit['payload'],validate=True)==request
  if 'Ok' in terminal:
   response=get(run,prefix+'response.wire');assert base64.b64decode(terminal['Ok'],validate=True)==response
   assert len(response)==row['responseBytes'] and sha(response)==row['responseSha256']
   assert e['outcome']=='reply' and e['disposition']['state']=='committed' and row['callError'] is None
   if row['status']=='excluded-noop':assert row['reply'] is None and row['method']=='noop' and row['excludedNoop']
   elif row['status']=='accepted':assert row['reply']['ok'] and row['reply']['verified'] and row['expectation']=='accept'
   else:assert row['status']=='rejected' and row['reply']['verified'] is False and row['expectation']=='reject'
  else:
   assert row['label'] in TRAPS and case[row['label']]['allowSdkTrap']
   sdk_trap(row,e)
   assert row['status']==('sdk-trap' if run=='live-r4-fixed' else 'unexpected-error')
 checked[run]=len(rows)
 if run=='live-r4':
  assert d['status']=='FAIL' and len(rows)==98 and rows[-1]['label']=='wire-truncate-envelope'
  assert 'Unexpected call error wire-truncate-envelope' in d['error']
  continue
 assert d['status']=='PASS' and len(rows)==101 and d['applicationCalls']==101
 assert Counter(r['status'] for r in rows)=={'excluded-noop':13,'accepted':19,'rejected':67,'sdk-trap':2}
 assert d['queryCalls']==d['queryExecutions']==0 and len(d['installations'])==13
 assert len({r['canisterId'] for r in d['installations']})==13
 assert len(plan['valid'])==13 and len(plan['rejects'])==69 and len(plan['recoveryAfter'])==6
 assert {r['label'] for r in rows if r['status']=='sdk-trap'}==TRAPS
 history=d['callHistory'];assert len(history)==101 and all(r['mode']=='update' for r in history)
 for installed in d['installations']:
  calls=[r for r in history if r['canisterId']==installed['canisterId']]
  assert [r['label'] for r in calls[:2]]==[installed['case']+'-excluded-noop',installed['case']]
  assert installed['noPriorQuery'] and installed['firstVerificationAfterExcludedNoop']
 full=next(x['canisterId'] for x in d['installations'] if x['case']=='valid-n100-b16-t128')
 recoveries=[r for r in rows if r['recovery']];assert len(recoveries)==6
 for r in recoveries:
  assert r['status']=='accepted' and r['canisterId']==full
  index=rows.index(r);assert rows[index-1]['label'] in plan['recoveryAfter'] and r['label']=='recovery-after-'+rows[index-1]['label']
 for r in rows:
  if r['status']=='rejected':assert r['label'] in case and not case[r['label']]['allowSdkTrap']
 strong=case['untrusted-cancellation-old-transcript-original-proof'];e=strong['evidence']
 assert strong['proofSha256']==case['valid-n3-b16-t128']['proofSha256']
 assert e['originalProofUnchanged'] and e['oldPreparedTermsUnchanged'] and e['everyCheckpointRecurrence'] and e['terminalIdentity']
 assert e['currentColumnRelationIdentity'] is False
 assert next(r for r in rows if r['label']==strong['id'])['status']=='rejected'
production=load(P/'reviews/production-equivalence.json');assert production['status']=='PASS'
assert not production['manifestsAndLocksChanged'] and not production['sdkChanged']
mutants=load(P/'reviews/mutation-test-receipt.json');assert mutants['status']=='PASS' and mutants['restoredWorktreeClean']
assert len(mutants['mutations'])==2 and all(x['status']=='KILLED_BY_ASSERTION' and x['exitCode']==101 for x in mutants['mutations'])
for x in mutants['mutations']:assert sha(read(P/('logs/'+Path(x['log']).name+'.gz')))==x['logSha256']
portability=load(P/'reviews/math-portability-validation.json')
for name,h in portability['frozen_sha256_unchanged'].items():assert sha((P/name).read_bytes())==h,name
assert sha((P/'models/radix-soundness-model.py').read_bytes())==portability['portable_script_sha256']
print('PASS',len(i['files']),'indexed files;',len(members),'byte-exact archived live files;',checked,'actual traces;101-call outcomes/trap classes/recoveries, original failure, pins, models/mutants and0-runtime-change receipt verified. Conditional mathematics is not a cryptographic audit.')
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__); parser.add_argument('--output', type=Path, required=True)
    opt = parser.parse_args(); fixed = ROOT / 'live-r4-fixed'
    summary = json.loads((fixed / 'summary.json').read_bytes())
    assert summary['status'] == 'PASS' and summary['applicationCalls'] == 101
    assert json.loads((fixed / 'session/shutdown.json').read_bytes())['exitCode'] == 0
    packet = Packet(opt.output); members, omitted, buffer = [], [], io.BytesIO()
    with tarfile.open(fileobj=buffer, mode='w') as archive:
        for run in ['live-r4', 'live-r4-fixed']:
            for source in sorted((ROOT / run).rglob('*')):
                if not source.is_file(): continue
                before = source.stat(); raw = source.read_bytes(); after = source.stat()
                assert (before.st_size, before.st_mtime_ns) == (after.st_size, after.st_mtime_ns)
                name = run + '/' + source.relative_to(ROOT / run).as_posix()
                row = {'member': name, 'bytes': len(raw), 'sha256': sha(raw), 'originalPath': str(source)}
                if source.name in ['computation-catalog.json', 'pocket-ic']:
                    omitted.append(row); continue
                entry = tarfile.TarInfo(name); entry.size = len(raw); entry.mtime = 0; entry.mode = 0o644
                archive.addfile(entry, io.BytesIO(raw)); members.append(row)
    packet.write('live-evidence.tar.xz', lzma.compress(buffer.getvalue(), preset=6), 'generated-tar-xz')
    packet.json('live-members.json.gz', members, True); packet.json('omitted-files.json', omitted)
    for source in sorted((ROOT / 'reviews').iterdir()):
        if source.is_file(): packet.copy(source, 'reviews/' + source.name)
    packet.copy(ROOT / 'temp/math-toy-proof.py', 'temp/math-toy-proof.py')
    packet.copy(ROOT / 'integration/crypto/bench/radix-soundness-model.py', 'models/radix-soundness-model.py')
    for source in sorted((ROOT / 'logs').iterdir()):
        if source.is_file(): packet.copy(source, 'logs/' + source.name + '.gz', True)
    for source in sorted((ROOT / 'integration/crypto/tmp/schnorr-soundness').glob('*.log')):
        packet.copy(source, 'validation/' + source.name + '.gz', True)
    recipes = {'scope': 'Intentional illustrative isolated mutations; never production changes. Exact source/log hashes and target tests remain in mutation-test-receipt.json. Both sources were restored clean.',
        'mutations': [{'name': 'skip_checkpoint_horner', 'file': 'crypto/algo/batch/src/radix_certificate/checkpoints.rs',
            'replaceOnce': 'if !reconstruct(', 'with': 'if false && !reconstruct('},
            {'name': 'skip_grouped_relation', 'file': 'crypto/algo/batch/src/radix_certificate/grouping.rs',
             'function': 'relation_grouped', 'insertAtBodyStart': 'return Ok(true);'}]}
    packet.json('mutation-recipes.json', recipes)
    source_paths = ['crypto/bench/radix-security.mjs', 'crypto/bench/radix-security.test.mjs', 'crypto/bench/radix-soundness-model.py']
    packet.json('source-references.json', {'scope': 'Maintained source is in Git; original per-run host receipts pin each exact loaded source. No source tree or Wasm is duplicated.',
        'files': [{'path': name, 'sha256': sha((ROOT / 'integration' / name).read_bytes())} for name in source_paths]})
    artifact = json.loads((fixed / 'artifact.json').read_bytes()); manifest_raw = Path(artifact['manifestPath']).read_bytes()
    assert sha(manifest_raw) == artifact['manifestSha256']; manifest = json.loads(manifest_raw)
    assert manifest['wasmSha256'] == WASM and manifest['sourceUnchangedDuringBuild']
    packet.json('artifact-output-index.json', {'manifestSha256': artifact['manifestSha256'], 'sourceCommit': manifest['commit'],
        'canonicalWasmSha256': WASM, 'outputs': manifest['outputs'], 'scope': 'Hash excerpt only; original canonical binaries/source artifacts remain outside this compact packet.'})
    wire = next(row for row in manifest['outputs'] if row['path'].endswith('.wire.json'))
    assert sha(Path(wire['path']).read_bytes()) == wire['sha256'] == artifact['interfaceSha256']
    packet.copy(Path(wire['path']), 'interface.json.gz', True)
    packet.copy(Path(__file__).resolve(), 'prepare-evidence.py')
    packet.write('verify.py', VERIFY.encode())
    packet.write('README.md', ('# Schnorr adversarial/soundness qualification\n\n'
        'Complete implementation-test evidence, not a cryptographic audit or production-readiness proof. '
        'The mathematical argument is conditional on fixed commitments and fresh independent challenges with2^t<n; '
        'deterministic Fiat-Shamir/adaptive-input security requires additional assumptions. Original reviews and scripts '
        'are copied byte-for-byte with their original source/path scope. No runtime function, manifest, lock or SDK changed.\n\n'
        'The corrected live run has101 actual update captures:13 fresh valid controls,67 typed malicious rejections, '
        '2 narrowly expected malformed-Wire SDK traps,6 subsequent valid recoveries and13 excluded noops. '
        'There are no prior queries or prepared-key/verdict caches. Typed cases may not trap. '
        'The original98-capture run remains a labelled FAIL: its host classifier did not recognize the actual SDK enum/error outcome. '
        'Both runs use canonical Wasm a8992427… and server6a9a75ad…, not a new build or performance comparison.\n\n'
        'The original-proof/stale-weight scalar forgery retains every checkpoint recurrence and the terminal identity, '
        'but fails the freshly recomputed current-statement column relation. Its actual typed rejection is required by verify.py. '
        'Two isolated guard-bypass mutants were killed by targeted assertions and restored clean; these are test-sensitivity evidence.\n\n'
        '[live-evidence.tar.xz](live-evidence.tar.xz) retains every original live trace.gz, terminal/submit/result JSON, '
        'Wire request/response, pin and inspection byte from both runs. [live-members.json.gz](live-members.json.gz) '
        'records each original hash. XZ compression shares repeated data without normalizing or rewriting the originals. '
        'Only computation catalogs are omitted with hashes in [omitted-files.json](omitted-files.json). '
        'Native/mutation/model/host gates are preserved separately, including failed classifier and mutant logs.\n\n'
        'The original mathematical review remains at [reviews/math-review.md](reviews/math-review.md), and its relative '
        'script link still resolves to [temp/math-toy-proof.py](temp/math-toy-proof.py). The maintained portable model '
        'and root repeat receipts preserve their separate source identities. All stored/original file hashes are indexed; '
        'checksums are not signatures.\n\n```sh\npython3 verify.py\nsha256sum -c SHA256SUMS\n```\n\n'
        'Root must force-add any globally ignored archive, then verify the complete Git-index export before committing.\n').encode())
    index = {'format': 'schnorr-soundness-evidence-v1', 'created': datetime.datetime.now(datetime.timezone.utc).isoformat(),
             'files': sorted(packet.files, key=lambda row: row['path'])}
    raw = encoded(index); (packet.root / 'index.json').write_bytes(raw)
    rows = [*packet.files, {'path': 'index.json', 'sha256': sha(raw)}]
    (packet.root / 'SHA256SUMS').write_text(''.join(row['sha256'] + '  ' + row['path'] + '\n' for row in sorted(rows, key=lambda row: row['path'])))
    subprocess.run([sys.executable, str(packet.root / 'verify.py')], check=True)
    subprocess.run(['sha256sum', '--check', '--quiet', 'SHA256SUMS'], cwd=packet.root, check=True)
    size = sum(path.stat().st_size for path in packet.root.rglob('*') if path.is_file())
    print(json.dumps({'packet': str(packet.root), 'files': len(packet.files) + 2, 'bytes': size, 'MiB': size / 1048576,
                      'indexSha256': sha(raw), 'SHA256SUMSsha256': sha((packet.root / 'SHA256SUMS').read_bytes())}))


if __name__ == '__main__': main()
