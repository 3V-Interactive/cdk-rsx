#!/usr/bin/env python3
"""Prepare compact R3 evidence only after the final run paths are approved.

Example: python3 prepare-evidence.py --output /repo/crypto/research/experiments/2026-10-27-schnorr-radix-r3 \
  --selected distinct=final-distinct --selected ten-shared=final-ten-shared \
  --selected ten-groups=final-ten-groups --control before-distinct=before-distinct \
  --screen-glob 'screen-*' --comparison-glob 'jac-*' \
  --match distinct=before-distinct,distinct --gate host=host-final.log

Selected runs retain compressed results, deduplicated exact inputs and
representative raw calls. Controls retain compact proof commitments and raw
checkpoint calls. Comparisons/screens retain summaries and identity,
oracle and session-closure receipts. No original run, build or server is changed.
"""
from pathlib import Path
import argparse
import base64
import datetime
import gzip
import hashlib
import io
import json
import re
import subprocess
import sys
import tarfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def named(value, campaign):
    label, separator, location = value.partition('=')
    if not separator or not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]*', label):
        raise ValueError('Expected SAFE_LABEL=PATH: ' + value)
    path = Path(location)
    return label, (path if path.is_absolute() else campaign / path).resolve()


class Packet:
    def __init__(self, output):
        self.root = output.resolve()
        self.root.mkdir(parents=True, exist_ok=False)
        self.files, self.inputs, self.artifacts = [], {}, {}

    def write(self, name, data, encoding='generated', origin=None):
        path = self.root / name
        assert path.resolve().is_relative_to(self.root), name
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as stream:
            stream.write(data)
        row = {'path': name, 'bytes': len(data), 'sha256': sha(data), 'encoding': encoding}
        if origin is not None:
            row['origin'] = origin
        self.files.append(row)

    def copy(self, source, name, compress=False):
        before = source.stat()
        data = source.read_bytes()
        after = source.stat()
        assert (before.st_size, before.st_mtime_ns) == (after.st_size, after.st_mtime_ns), source
        self.write(name, gzip.compress(data, compresslevel=9, mtime=0) if compress else data,
                   'gzip' if compress else 'copy', {'path': str(source), 'bytes': len(data), 'sha256': sha(data)})

    def json(self, name, value):
        self.write(name, (json.dumps(value, indent=2, sort_keys=True) + '\n').encode())

    def input(self, source):
        digest = sha(source.read_bytes())
        if digest not in self.inputs:
            path = 'inputs/' + digest + '.json.gz'
            self.copy(source, path, True)
            self.inputs[digest] = path
        return digest, self.inputs[digest]

    def artifact(self, receipt):
        digest = receipt['manifestSha256']
        if digest not in self.artifacts:
            source = Path(receipt['manifestPath'])
            raw = source.read_bytes()
            assert sha(raw) == digest
            manifest = json.loads(raw)
            assert manifest['sourceUnchangedDuringBuild']
            assert manifest['wasmSha256'] == receipt['wasmSha256']
            prefix = 'artifacts/' + digest
            self.json(prefix + '/output-index.json', {'manifestSha256': digest,
                'sourceCommit': manifest['commit'], 'wasmSha256': manifest['wasmSha256'],
                'sourceUnchangedDuringBuild': True, 'outputs': manifest['outputs'],
                'scope': 'Output hashes only. No Wasm, catalog or source/debug archive is copied.'})
            wire = next(row for row in manifest['outputs'] if row['path'].endswith('.wire.json'))
            path = Path(wire['path'])
            assert sha(path.read_bytes()) == wire['sha256'] == receipt['interfaceSha256']
            self.copy(path, prefix + '/interface.json.gz', True)
            self.artifacts[digest] = prefix
        return self.artifacts[digest]


def representative_calls(result, run, all_samples):
    calls, rows = [], result.get('rows', [])
    if any('kind' in row for row in rows):
        for kind in ['base', 'checkpoints']:
            choices = [row for row in rows if row.get('kind') == kind]
            for row in choices if all_samples else choices[-1:]:
                calls.extend(row[part] for part in ['query', 'update'])
    else:
        for stage in ['current-control', 'filter-only', 'selected-best']:
            choices = [row for row in rows if row.get('stage') == stage]
            for row in choices if all_samples else choices[-1:]:
                calls.extend(row[part] for part in ['query', 'update'] if part in row)
                calls.extend(row.get('queries', [])[:1])
    offchain = run / 'offchain-direct-update.json'
    if offchain.exists():
        calls.append(load(offchain)['update'])
    calls.extend(row for row in result.get('diagnostics', [])
                 if row.get('scenario') == 'valid-wrong-checkpoint')
    unique = {call['label']: call for call in calls}
    assert unique and all(re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]*', label) for label in unique)
    assert all('captured' not in label for label in unique)
    return list(unique.values())


def retain_run(packet, label, source, tier, all_samples):
    summary, artifact = load(source / 'summary.json'), load(source / 'artifact.json')
    assert summary['status'] == 'PASS', source
    assert load(source / 'session/shutdown.json')['exitCode'] == 0, source
    assert not (source / 'failure.json').exists(), source
    prefix = tier + '/' + label
    retained = ['summary.json', 'artifact.json', 'proof-oracle.json', 'oracle.json']
    if tier in ['selected', 'controls', 'qualification']:
        retained += ['host-receipt.json', 'installation.json', 'plan.json', 'primer.json', 'offchain-direct-update.json']
    for name in retained:
        if (source / name).exists():
            compress = name == 'offchain-direct-update.json'
            packet.copy(source / name, prefix + '/' + name + ('.gz' if compress else ''), compress)
    for name in ['receipt.json', 'shutdown.json', 'closed-binary-removal.json']:
        packet.copy(source / 'session' / name, prefix + '/session/' + name)
    assert (source / 'oracle.json').exists() or (source / 'proof-oracle.json').exists(), source
    corpus_hash, corpus_path = packet.input(source / 'generated-corpus.json')
    row = {'name': label, 'tier': tier, 'source': str(source), 'summary': prefix + '/summary.json',
           'population': summary['population']['id'], 'transport': summary.get('transport', 'records'),
           'sourceCommit': artifact['factoryCommit'], 'wasmSha256': artifact['wasmSha256'],
           'debugArtifacts': artifact['debugArtifacts'], 'corpusSha256': corpus_hash, 'input': corpus_path,
           'queryParams': summary.get('queryParams'), 'updateParams': summary.get('updateParams'), 'rawCalls': []}
    if 'corpusSha256' in summary:
        assert summary['corpusSha256'] == corpus_hash
    if tier not in ['selected', 'controls', 'qualification']:
        return row
    result = load(source / 'results.json')
    assert result['status'] == 'PASS'
    row['artifactFiles'] = packet.artifact(artifact)
    if tier == 'selected':
        packet.copy(source / 'results.json', prefix + '/results.json.gz', True)
    else:
        proofs = []
        for result_row in result.get('rows', []):
            if 'kind' not in result_row:
                continue
            value = result_row['query']['reply']['proof']
            proof = base64.b64decode(value['base64'], validate=True) if isinstance(value, dict) else bytes(value)
            proofs.append({'kind': result_row['kind'], 'sample': result_row['sample'], 'proofBytes': len(proof),
                           'prefixSha256': sha(proof[:summary['baseProofBytes']]), 'proofSha256': sha(proof)})
        packet.json(prefix + '/proof-checks.json', {'sourceResults': {'path': str(source / 'results.json'),
                    'bytes': (source / 'results.json').stat().st_size, 'sha256': sha((source / 'results.json').read_bytes())},
                    'proofs': proofs, 'scope': 'Derived actual query proof commitments from the original complete control results. '
                    'Representative checkpoint raw calls are retained; full historical results remain in the R2 packet/campaign.'})
    for name in ['query-population.json', 'profiles.json', 'source-query.json', 'source-update.json']:
        if (source / name).exists():
            packet.copy(source / name, prefix + '/' + name + '.gz', True)
    for path in sorted((source / 'inspection').glob('*.json')):
        packet.copy(path, prefix + '/inspection/' + path.name)
    calls = representative_calls(result, source, all_samples)
    if tier in ['controls', 'qualification'] and any('kind' in row for row in result.get('rows', [])):
        calls = [call for call in calls if not call['label'].startswith(('base-', 'reject-'))]
    wire_entries, wire_buffer = [], io.BytesIO()
    wire_archive = tarfile.open(fileobj=wire_buffer, mode='w')
    for call in calls:
        name = call['label']
        call_record = {key: call[key] for key in ['label', 'method', 'instructions', 'requestBytes', 'requestSha256',
            'responseBytes', 'responseSha256', 'executionAccounting'] if key in call}
        call_record['trace'] = prefix + '/traces/' + name
        call_record['wireArchive'] = prefix + '/wire.tar.gz'
        call_record['wireMember'] = name
        row['rawCalls'].append(call_record)
        for suffix in ['trace.json.gz', 'receipt.json', 'cycles-before.json', 'cycles-after.json']:
            compress = suffix == 'receipt.json'
            packet.copy(source / 'traces' / name / suffix, call_record['trace'] + '/' + suffix + ('.gz' if compress else ''), compress)
        for direction in ['request', 'response']:
            original = source / 'wire' / (name + '.' + direction + '.wire')
            raw = original.read_bytes()
            assert len(raw) == call[direction + 'Bytes'] and sha(raw) == call[direction + 'Sha256']
            member_name = name + '.' + direction + '.wire'
            member = tarfile.TarInfo(member_name)
            member.size, member.mtime, member.mode = len(raw), 0, 0o644
            wire_archive.addfile(member, io.BytesIO(raw))
            wire_entries.append({'member': member_name, 'bytes': len(raw), 'sha256': sha(raw), 'originalPath': str(original)})
    wire_archive.close()
    packet.write(prefix + '/wire.tar.gz', gzip.compress(wire_buffer.getvalue(), compresslevel=9, mtime=0), 'generated-tar-gzip')
    packet.json(prefix + '/wire-index.json', wire_entries)
    return row


def retain_profile(packet, label, source):
    prefix = 'profiles/' + label
    summary, artifact = load(source / 'summary.json'), load(source / 'artifact.json')
    assert summary['status'] == 'PASS' and load(source / 'session/shutdown.json')['exitCode'] == 0
    profile_name = 'profile.json' if (source / 'profile.json').exists() else 'profiles.json'
    data = load(source / profile_name)
    rows = data if isinstance(data, list) else [{'profile': data, 'observerInstructionDelta': summary['observerInstructionDelta']}]
    for row in rows:
        detail = row['profile']
        assert int(row['observerInstructionDelta']) == 0
        assert detail['ledger']['reconciled'] and int(detail['ledger']['unexplained_instructions']) == 0
        assert not detail['truncated'] and not detail['pageDetailsTruncated']
    for name in ['summary.json', 'artifact.json', 'host-receipt.json', 'functions.json']:
        if (source / name).exists():
            packet.copy(source / name, prefix + '/' + name)
    packet.copy(source / profile_name, prefix + '/' + profile_name + '.gz', True)
    if (source / 'request.wire').exists():
        packet.copy(source / 'request.wire', prefix + '/request.wire.gz', True)
    for name in ['receipt.json', 'shutdown.json', 'closed-binary-removal.json']:
        packet.copy(source / 'session' / name, prefix + '/session/' + name)
    omitted = []
    for receipt in sorted((source / 'traces').glob('*/receipt.json')):
        metadata = load(receipt)
        if not metadata.get('profile'):
            continue
        raw = receipt.with_name('trace.json.gz')
        with raw.open('rb') as stream:
            digest = hashlib.file_digest(stream, 'sha256').hexdigest()
        assert digest == metadata['gzipSha256']
        target = prefix + '/traces/' + receipt.parent.name + '/receipt.json'
        packet.copy(receipt, target)
        omitted.append({'originalPath': str(raw), 'storedBytes': raw.stat().st_size, 'gzipSha256': digest,
                        'rawSha256': metadata['rawSha256'], 'rawBytes': metadata['rawBytes'], 'retainedReceipt': target})
    assert omitted, source
    packet.json(prefix + '/omitted-raw-profile-traces.json', {'scope': 'Large raw native profile/origin-map captures are omitted. '
                'Exact original compressed/raw hashes are retained; extracted complete ledgers and bounded stack flags remain unchanged.',
                'files': omitted})
    return {'name': label, 'source': str(source), 'path': prefix, 'profile': prefix + '/' + profile_name + '.gz',
            'wasmSha256': artifact['wasmSha256'], 'artifactFiles': packet.artifact(artifact),
            'scope': 'Complete extracted charge/page ledgers and function-name data when present; no DWARF/source-line attribution. '
                     'Bounded stack capture remains partial as recorded.'}


VERIFY = r'''#!/usr/bin/env python3
from pathlib import Path
import base64,gzip,hashlib,json,tarfile
R=Path(__file__).resolve().parent
def sha(b):return hashlib.sha256(b).hexdigest()
def read(n):
 b=(R/n).read_bytes()
 return gzip.decompress(b) if n.endswith('.gz') else b
def load(n):return json.loads(read(n))
def binary(v):return base64.b64decode(v['base64'],validate=True) if isinstance(v,dict) else bytes(v)
wire_cache={}
def wire(root,member):
 if root not in wire_cache:
  with tarfile.open(R/(root+'/wire.tar.gz'),'r:gz') as archive:
   items=archive.getmembers();assert all(x.isfile() and Path(x.name).name==x.name for x in items)
   contents={x.name:archive.extractfile(x).read() for x in items}
   assert len(contents)==len(items)
  entries=load(root+'/wire-index.json');assert set(contents)=={x['member'] for x in entries}
  for x in entries:
   b=contents[x['member']];assert len(b)==x['bytes'] and sha(b)==x['sha256']
  wire_cache[root]=contents
 return wire_cache[root][member]
i=load('index.json')
for row in i['files']:
 p=(R/row['path']).resolve();assert p.is_relative_to(R)
 b=p.read_bytes();assert len(b)==row['bytes'] and sha(b)==row['sha256'],row['path']
 if row['encoding'] in ['copy','gzip']:
  original=gzip.decompress(b) if row['encoding']=='gzip' else b
  assert len(original)==row['origin']['bytes'] and sha(original)==row['origin']['sha256'],row['path']
for line in (R/'SHA256SUMS').read_text().splitlines():
 h,n=line.split('  ',1);assert sha((R/n).read_bytes())==h,n
runs=load('run-index.json')
for run in runs:
 s=load(run['summary']);assert s['status']=='PASS'
 root=str(Path(run['summary']).parent);server=load(root+'/session/receipt.json')['binarySha256']
 assert load(root+'/session/shutdown.json')['exitCode']==0
 assert sha(read(run['input']))==run['corpusSha256']
 if run['tier'] not in ['selected','controls','qualification']:continue
 result=load(root+'/results.json.gz') if run['tier']=='selected' else None
 if result is not None:assert result['status']=='PASS'
 oracle_path=R/(root+'/oracle.json')
 if result is not None and oracle_path.exists() and any('kind' in row for row in result.get('rows',[])):
  oracle=load(root+'/oracle.json');basebytes=s['baseProofBytes']
  for row in result['rows']:
   p=binary(row['query']['reply']['proof']);assert sha(p[:basebytes])==oracle['expectedBaseSha256']
   expected=oracle['expectedBaseSha256'] if row['kind']=='base' else oracle['expectedCheckpointSha256']
   assert sha(p)==expected and len(p)==(basebytes if row['kind']=='base' else s['checkpointProofBytes'])
  assert oracle['oracle']['originalTerms']==201
  for bad in result.get('diagnostics',[]):assert bad['reply']['verified'] is False
 if run['tier'] in ['controls','qualification']:
  oracle=load(root+'/oracle.json');checks=load(root+'/proof-checks.json')
  assert oracle['oracle']['originalTerms']==201 and len(checks['proofs'])==oracle['checkedCompleteProofs']
  for p in checks['proofs']:
   assert p['prefixSha256']==oracle['expectedBaseSha256']
   assert p['proofSha256']==oracle['expectedBaseSha256' if p['kind']=='base' else 'expectedCheckpointSha256']
   assert p['proofBytes']==s['baseProofBytes' if p['kind']=='base' else 'checkpointProofBytes']
 for call in run['rawCalls']:
  for direction in ['request','response']:
   b=wire(root,call['wireMember']+'.'+direction+'.wire')
   assert len(b)==call[direction+'Bytes'] and sha(b)==call[direction+'Sha256']
  receipt=load(call['trace']+'/receipt.json.gz');raw=read(call['trace']+'/trace.json.gz')
  assert receipt['summary']['instructionTotalsComplete'] and sha(raw)==receipt['rawSha256']
  assert sha((R/(call['trace']+'/trace.json.gz')).read_bytes())==receipt['gzipSha256']
  trace=json.loads(raw);assert trace['server_binary_hash']==server
  if 'query' in call['method']:
   assert len(trace['executions'])==1
   execution=trace['executions'][0]
   assert execution['api_type']=='non replicated query' and execution['function']=='canister_query '+call['method']
   assert execution['disposition']['state']=='not_applicable' and not execution['dirty_pages_tracked']
   assert execution['attempt']['memory_details_available'] and not execution['detail_truncated']
  else:
   candidates=[x for x in trace['executions'] if 'update' in x['api_type'].lower() and x['disposition']['state']=='committed']
   assert len(candidates)==1;execution=candidates[0]
   assert call['method'] in execution['function'] and execution['disposition']['logical_execution_id']
  assert execution['attempt']['status']=='completed' and execution['attempt']['instructions_available']
  assert execution['outcome']=='reply' and int(execution['instructions'])==int(call['instructions'])
  assert execution['module_hash']==run['wasmSha256'] and execution['module_hash_kind']=='installed_uncompressed_sha256'
 p=R/(root+'/profiles.json.gz')
 for profile in load(root+'/profiles.json.gz') if p.exists() else []:
  l=profile['profile']['ledger'];assert l['reconciled'] and int(l['unexplained_instructions'])==0
  assert not profile['profile']['truncated'] and not profile['profile']['pageDetailsTruncated']
  assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
  assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])
 p=R/(root+'/offchain-direct-update.json.gz')
 if p.exists():
  o=load(root+'/offchain-direct-update.json.gz');assert o['noPriorQuery'] and o['queryCalls']==o['queryExecutions']==0
  assert len(o['callHistory'])==2 and all(x['mode']=='update' for x in o['callHistory'])
  assert o['callHistory'][0]['method']=='noop' and o['callHistory'][1]['method']==o['update']['method']
  assert o['update']['canisterId']==o['canisterId']
  assert int(o['update']['instructions'])==int(o['summary']['referenceUpdateInstructions'])
  assert int(o['summary']['wholeInstructionDelta'])==0
  ref=o['packetEquivalence']['referenceLabel'];direct=o['update']['label']
  a=wire(root,direct+'.request.wire');b=wire(root,ref+'.request.wire')
  assert a==b and sha(a)==o['packetEquivalence']['requestSha256']
for group in load('matched-inputs.json'):
 members=[r for r in runs if r['name'] in group['runs']]
 assert len(members)==len(group['runs']) and len({r['corpusSha256'] for r in members})==1
for row in load('profile-index.json'):
 root=row['path'];summary=load(root+'/summary.json')
 assert summary['status']=='PASS' and load(root+'/session/shutdown.json')['exitCode']==0
 data=load(row['profile']);profiles=data if isinstance(data,list) else [{'profile':data,'observerInstructionDelta':summary['observerInstructionDelta']}]
 for capture in profiles:
  p=capture['profile'];l=p['ledger']
  assert int(capture['observerInstructionDelta'])==0 and l['reconciled'] and int(l['unexplained_instructions'])==0
  assert not p['truncated'] and not p['pageDetailsTruncated']
  assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
  assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])
 f=R/(root+'/functions.json')
 if f.exists():
  functions=load(root+'/functions.json');assert functions['canonicalWasmSha256']==row['wasmSha256']
  assert sum(int(x['instructions']) for x in functions['functions'])==int(profiles[0]['profile']['ledger']['static_instructions'])+int(profiles[0]['profile']['ledger']['dynamic_instructions'])
print('PASS:',len(i['files']),'indexed files; stored/original hashes, inputs, closures, retained raw calls, oracle commitments and offchain packets. Profile stack completeness remains as recorded.')
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--campaign', type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument('--output', type=Path, required=True)
    for name in ['selected', 'control', 'qualification', 'comparison', 'screen', 'profile', 'gate', 'review', 'extra']:
        parser.add_argument('--' + name, action='append', default=[], metavar='NAME=PATH')
    for name in ['comparison', 'screen']:
        parser.add_argument('--' + name + '-glob', action='append', default=[])
    parser.add_argument('--match', action='append', default=[], metavar='GROUP=LABEL,LABEL')
    parser.add_argument('--raw-samples', choices=['last', 'all'], default='last')
    parser.add_argument('--max-mib', type=float, default=6)
    options = parser.parse_args()
    campaign = options.campaign.resolve()
    assert options.selected and 0 < options.max_mib <= 8
    tasks = []
    for kind, tier in [('control', 'controls'), ('qualification', 'qualification'), ('comparison', 'comparisons'),
                       ('screen', 'screens'), ('selected', 'selected')]:
        tasks.extend((name, path, tier) for name, path in [named(value, campaign) for value in getattr(options, kind)])
        for pattern in getattr(options, kind + '_glob', []):
            tasks.extend((path.name, path.resolve(), tier) for path in sorted(campaign.glob(pattern)) if path.is_dir())
    assert len({name for name, _, _ in tasks}) == len(tasks), 'Run labels must be globally unique'
    assert len({path for _, path, _ in tasks}) == len(tasks), 'A run must have only one retention tier'
    for _, path, _ in tasks:
        assert not options.output.resolve().is_relative_to(path), 'Output cannot be inside a source run'
        assert (path / 'summary.json').is_file(), path
    packet = Packet(options.output)
    runs = [retain_run(packet, name, path, tier, options.raw_samples == 'all') for name, path, tier in tasks]
    profiles = [retain_profile(packet, name, source) for name, source in [named(value, campaign) for value in options.profile]]
    matches = []
    for value in options.match:
        group, separator, labels = value.partition('=')
        assert separator and re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]*', group)
        names = labels.split(',')
        members = [row for row in runs if row['name'] in names]
        assert len(names) >= 2 and len(set(names)) == len(names) and len(members) == len(names)
        assert len({row['corpusSha256'] for row in members}) == 1, 'Unmatched ordered input corpus: ' + group
        matches.append({'group': group, 'runs': names, 'corpusSha256': members[0]['corpusSha256']})
    for kind, directory in [('gate', 'validation'), ('review', 'reviews'), ('extra', 'notes')]:
        for name, source in [named(value, campaign) for value in getattr(options, kind)]:
            assert source.is_file() and source.suffix not in ['.wasm', '.bin'] and 'catalog' not in source.name
            compress = source.suffix in ['.log', '.lock'] or source.stat().st_size >= 32768
            packet.copy(source, directory + '/' + name + source.suffix + ('.gz' if compress else ''), compress)
    explicit_reviews = {path for _, path in [named(value, campaign) for value in options.review]}
    for source in sorted((campaign / 'reviews').glob('*')):
        if source.is_file() and source.resolve() not in explicit_reviews and ('review' in source.stem or source.name == 'runtime-equivalence.json'):
            assert source.suffix in ['.md', '.json', '.txt', '.log']
            compress = source.stat().st_size >= 32768
            packet.copy(source, 'reviews/' + source.name + ('.gz' if compress else ''), compress)
    packet.copy(Path(__file__).resolve(), 'prepare-evidence.py')
    packet.json('run-index.json', runs)
    packet.json('profile-index.json', profiles)
    packet.json('matched-inputs.json', matches)
    comparison_table = [{key: row[key] for key in ['name', 'tier', 'population', 'transport',
        'sourceCommit', 'wasmSha256', 'corpusSha256', 'queryParams', 'updateParams']} | {
        'summary': load(Path(row['source']) / 'summary.json').get('summary', {}),
        'directUpdate': load(Path(row['source']) / 'summary.json').get('directUpdate')}
        for row in runs]
    packet.write('comparison-table.json.gz', gzip.compress((json.dumps(comparison_table, indent=2, sort_keys=True) + '\n').encode(),
                 compresslevel=9, mtime=0), 'generated-gzip')
    lines = ['# Schnorr radix R3 evidence', '',
        'Compact frozen evidence for the variable-width, packed-transport and arithmetic comparisons. '
        'Original evidence is unchanged. This is a selected evidence packet, not a complete build bundle.', '',
        'Selected runs keep compressed complete results for every sample, exact deduplicated input corpora, '
        'oracle/host/module/server/session receipts and ' + ('all sampled' if options.raw_samples == 'all' else 'last-sample representative') +
        ' base/checkpoint raw calls plus the fresh offchain update and one curve-valid wrong-checkpoint rejection. '
        'Controls and detailed independent-seed qualifications retain summaries, all-sample derived proof commitments '
        'and representative checkpoint query/update/direct '
        'calls. Comparison/screen runs keep '
        'summaries and identity/oracle/closure receipts. Retained request/response Wire files are losslessly bundled '
        'in each run\'s wire.tar.gz, with per-member original hashes in wire-index.json.', '',
        '| Run | Population | Transport | Source |', '| --- | --- | --- | --- |']
    for row in runs:
        lines.append(f"| [{row['tier']}/{row['name']}]({row['summary']}) | {row['population']} | {row['transport']} | `{row['sourceCommit']}` |")
    lines += ['', 'Every query receives all105 records; every update receives all100 accepted records and the proof. '
        'The independent oracle retains all201 original ordered weighted terms. Parameter and proof-size metadata '
        'identify intentional b/t/window changes. Packed record validation views never replace the retained raw replies.', '',
        'Independent-seed qualifications and nonpreferred parameter comparisons remain separate from the preferred '
        'main runs. Their actual sample counts and full ordered input hashes are retained. '
        f'The {options.max_mib:g}MiB packet cap includes these extra seed corpora, summaries and representative calls.', '',
        'Whole/body/page/filter/proof counters overlap and are never subtracted. Host elapsed times are local diagnostics. '
        'Profiles retain separate charge, page, origin and bounded stack completeness; nondebug artifacts do not gain '
        'source attribution through packaging. Explicit vector backing is not peak memory. Reviews apply only to their '
        'recorded source identities and scopes.', '',
        'Profile extracts, function-name tables when present, summary/session/host receipts and exact hashes for omitted '
        'large native profile traces are listed in [profile-index.json](profile-index.json). Function names do not provide '
        'DWARF source lines. Every retained profile has zero observer delta and a reconciled complete charge ledger; '
        'bounded physical stacks remain partial.', '',
        'No Wasm binaries, catalog or giant source/debug archive is included. Canonical output hash excerpts and exact '
        'Wire interfaces identify omitted artifacts. Original absolute paths are provenance; local copies are indexed.', '',
        'Verify without the original RAM campaign:', '', '```sh', 'python3 verify.py', 'sha256sum -c SHA256SUMS', '```', '',
        '[run-index.json](run-index.json) maps retained runs; [comparison-table.json.gz](comparison-table.json.gz) keeps actual '
        'summary values and parameters; [matched-inputs.json](matched-inputs.json) records requested exact-input matches. '
        '[index.json](index.json) lists every stored hash and original-copy hash; per-run wire-index.json files '
        'also verify every exact original Wire member. SHA256SUMS covers the index. '
        'Checksums are not signatures.']
    packet.write('README.md', ('\n'.join(lines) + '\n').encode())
    packet.write('verify.py', VERIFY.encode())
    index = {'format': 'schnorr-radix-r3-evidence-v1', 'created': datetime.datetime.now(datetime.timezone.utc).isoformat(),
             'campaign': str(campaign), 'maximumMiB': options.max_mib,
             'scope': 'Selected complete results; compact comparison/screen summaries and independent-seed qualifications; no binaries/catalog.',
             'files': sorted(packet.files, key=lambda row: row['path'])}
    data = (json.dumps(index, indent=2, sort_keys=True) + '\n').encode()
    (packet.root / 'index.json').write_bytes(data)
    hashes = [*packet.files, {'path': 'index.json', 'sha256': sha(data)}]
    (packet.root / 'SHA256SUMS').write_text(''.join(row['sha256'] + '  ' + row['path'] + '\n'
        for row in sorted(hashes, key=lambda row: row['path'])))
    size = sum(path.stat().st_size for path in packet.root.rglob('*') if path.is_file())
    assert size <= options.max_mib * 1048576, f'Packet exceeds{options.max_mib}MiB: {size}B'
    subprocess.run([sys.executable, str(packet.root / 'verify.py')], check=True)
    subprocess.run(['sha256sum', '--check', '--quiet', 'SHA256SUMS'], cwd=packet.root, check=True)
    print(json.dumps({'packet': str(packet.root), 'files': len(packet.files) + 2, 'bytes': size,
                      'MiB': size / 1048576, 'indexSha256': sha(data)}))


if __name__ == '__main__':
    main()
