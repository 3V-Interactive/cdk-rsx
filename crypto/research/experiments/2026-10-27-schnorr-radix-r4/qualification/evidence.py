#!/usr/bin/env python3
"""R4 aggregation and compact evidence tooling; no builds or IC calls.

aggregate: compare complete, closed replay campaigns using exact archived bytes.
package: publish only after final selection/gates and explicit author-final
review hashes. R3 controls remain references to the committed sibling packet.
"""
from pathlib import Path
import argparse
import base64
import csv
import datetime
from fractions import Fraction
import gzip
import hashlib
import io
import json
import re
import subprocess
import sys
import tarfile

CAMPAIGN = Path(__file__).resolve().parent
R3_NAME = '2026-10-27-schnorr-radix-r3'
DEFAULT_R3 = Path('/srv/shared/code/newstack/crypto/research/experiments') / R3_NAME


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    raw = path.read_bytes()
    return gzip.decompress(raw) if path.name.endswith('.gz') else raw


def load(path):
    return json.loads(read(path))


def json_bytes(value):
    return (json.dumps(value, indent=2, sort_keys=True) + '\n').encode()


def named(value, root=CAMPAIGN):
    label, sep, location = value.partition('=')
    assert sep and re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]*', label), value
    path = Path(location)
    return label, (path if path.is_absolute() else root / path).resolve()


def closed(path, status_name='summary.json'):
    assert load(path / status_name)['status'] == 'PASS', path
    assert load(path / 'session/shutdown.json')['exitCode'] == 0, path
    assert (path / 'session/closed-binary-removal.json').is_file(), path
    assert not (path / 'failure.json').exists(), path


def archive_member(path, name):
    assert Path(name).name == name
    with tarfile.open(path, 'r:gz') as archive:
        entry = archive.getmember(name)
        assert entry.isfile()
        return archive.extractfile(entry).read()


def prior_references(plan_path, prior):
    """Bind every replay to an existing committed R3 summary and Wire member."""
    index_raw = (prior / 'index.json').read_bytes()
    entries = {row['path']: row for row in json.loads(index_raw)['files']}
    runs = load(prior / 'run-index.json')
    references, servers = [], set()
    for item in load(plan_path):
        choices = [run for run in runs if Path(run['source']) == Path(item['sourceResult']).parent]
        assert len(choices) == 1, item['id']
        run = choices[0]
        summary_path = run['summary']
        assert sha((prior / summary_path).read_bytes()) == entries[summary_path]['sha256']
        summary = load(prior / summary_path)
        assert summary['status'] == 'PASS'
        assert int(summary['summary']['checkpoints']['update']['whole']['median']) == item['expected']
        session_path = str(Path(summary_path).parent / 'session/receipt.json')
        assert sha((prior / session_path).read_bytes()) == entries[session_path]['sha256']
        servers.add(load(prior / session_path)['binarySha256'])
        member = Path(item['request']).name
        call = next(call for call in run['rawCalls'] if member == call['wireMember'] + '.request.wire')
        archive = call['wireArchive']
        assert sha((prior / archive).read_bytes()) == entries[archive]['sha256']
        data = archive_member(prior / archive, member)
        assert sha(data) == call['requestSha256'] == sha(Path(item['request']).read_bytes())
        references.append({'id': item['id'], 'method': item['method'], 'expectedR3': item['expected'],
            'summary': summary_path, 'summarySha256': entries[summary_path]['sha256'],
            'wireArchive': archive, 'wireArchiveSha256': entries[archive]['sha256'], 'requestMember': member,
            'requestBytes': len(data), 'requestSha256': sha(data), 'corpus': run['input'],
            'corpusSha256': run['corpusSha256'], 'updateParams': run['updateParams'],
            'sourceWasmSha256': run['wasmSha256']})
    assert len(references) == 13 and len({row['id'] for row in references}) == 13
    assert len(servers) == 1
    return {'packet': R3_NAME, 'indexSha256': sha(index_raw), 'serverBinarySha256': next(iter(servers)), 'cases': references,
            'scope': 'Committed sibling packet references; no original RAM campaign is needed for verification.'}


def replay_rows(path, references):
    closed(path)
    summary, artifact = load(path / 'summary.json'), load(path / 'artifact.json')
    assert load(path / 'session/receipt.json')['binarySha256'] == references['serverBinarySha256']
    expected = {row['id']: row for row in references['cases']}
    assert len(summary['rows']) == len(expected)
    assert {row['id'] for row in summary['rows']} == set(expected)
    assert len({row['canisterId'] for row in summary['rows']}) == len(expected), 'Fresh canister per request'
    for row in summary['rows']:
        ref = expected[row['id']]
        assert row['requestSha256'] == ref['requestSha256']
        assert sha((path / (row['id'] + '.request.wire')).read_bytes()) == ref['requestSha256']
        assert sha((path / (row['id'] + '.response.wire')).read_bytes()) == row['responseSha256']
        assert row['method'] == ref['method'] and row['priorQueries'] == 0
        assert row['reply']['ok'] and row['reply']['verified'] and row['reply']['logical_operations'] == 100
        assert row['reply']['certificate_attempts'] == 1
        assert row['expected'] == ref['expectedR3']
        assert int(row['instructions']) - ref['expectedR3'] == row['deltaFromR3']
    return summary['rows'], artifact


def comparison(variants, references):
    assert len({name for name, _ in variants}) == len(variants), 'Duplicate variant labels'
    variants = dict(variants)
    assert variants
    data = {name: replay_rows(path, references) for name, path in variants.items()}
    rows = []
    for ref in references['cases']:
        row = {'id': ref['id'], 'requestSha256': ref['requestSha256'], 'R3': ref['expectedR3'], 'variants': {}}
        for name, (items, artifact) in data.items():
            item = next(item for item in items if item['id'] == ref['id'])
            whole = int(item['instructions'])
            row['variants'][name] = {'whole': whole, 'deltaFromR3': whole - row['R3'],
                'savingFromR3': row['R3'] - whole, 'percentSavingFromR3': 100 * (row['R3'] - whole) / row['R3'],
                'body': int(item['reply']['body_instructions']), 'pages': int(item['pages']),
                'wasmSha256': artifact['wasmSha256'], 'sourceCommit': artifact['factoryCommit']}
        rows.append(row)
    seed_means = []
    for population in ['distinct', 'ten-shared', 'ten-groups']:
        group = [row for row in rows if re.fullmatch(r'seed[123]-' + population, row['id'])]
        assert len(group) == 3
        before = Fraction(sum(row['R3'] for row in group), 3)
        seed_means.append({'population': population, 'samples': 3, 'R3MeanExact': str(before),
            'variants': {name: {'wholeMeanExact': str(Fraction(sum(row['variants'][name]['whole'] for row in group), 3)),
                'savingMeanExact': str(before - Fraction(sum(row['variants'][name]['whole'] for row in group), 3))}
                for name in variants}})
    return {'scope': 'Screening only:13 exact archived N100 requests, fresh canister/excluded noop per row. '
            'One call per cell; final query/error/proof and three-sample qualification are separate. '
            'Whole/body/page views overlap; only whole costs are compared between variants.',
            'variantOrder': list(variants), 'rows': rows, 'independentSeedMeans': seed_means}


def table_markdown(value):
    labels = value['variantOrder']
    lines = ['# R4 archived-request screening', '', value['scope'], '',
             '| Input | R3 whole | ' + ' | '.join(name + ' whole / delta' for name in labels) + ' |',
             '| --- | ---: | ' + ' | '.join('---:' for _ in labels) + ' |']
    for row in value['rows']:
        cells = [f"{row['variants'][name]['whole']:,} / {row['variants'][name]['deltaFromR3']:+,}" for name in labels]
        lines.append(f"| {row['id']} | {row['R3']:,} | " + ' | '.join(cells) + ' |')
    lines += ['', 'Negative deltas save whole-call instructions. Request hashes, exact three-seed means, '
              'module/source identities and raw body/page views are in comparison.json.']
    return '\n'.join(lines) + '\n'


class Packet:
    def __init__(self, root):
        self.root = root.resolve()
        self.root.mkdir(parents=True, exist_ok=False)
        self.files, self.artifacts, self.requests, self.control_inputs = [], {}, {}, {}

    def write(self, name, data, encoding='generated', origin=None):
        path = self.root / name
        assert path.resolve().is_relative_to(self.root)
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as stream:
            stream.write(data)
        row = {'path': name, 'bytes': len(data), 'sha256': sha(data), 'encoding': encoding}
        if origin is not None:
            row['origin'] = origin
        self.files.append(row)

    def json(self, name, value, compress=False):
        raw = json_bytes(value)
        self.write(name, gzip.compress(raw, compresslevel=9, mtime=0) if compress else raw,
                   'generated-gzip' if compress else 'generated')

    def copy(self, source, name, compress=False):
        before = source.stat(); raw = source.read_bytes(); after = source.stat()
        assert (before.st_size, before.st_mtime_ns) == (after.st_size, after.st_mtime_ns), source
        self.write(name, gzip.compress(raw, compresslevel=9, mtime=0) if compress else raw,
                   'gzip' if compress else 'copy', {'path': str(source), 'bytes': len(raw), 'sha256': sha(raw)})

    def receipts(self, source, prefix):
        for name in ['artifact.json', 'host-receipt.json', 'summary.json']:
            self.copy(source / name, prefix + '/' + name)
        for name in ['receipt.json', 'shutdown.json', 'closed-binary-removal.json']:
            self.copy(source / 'session' / name, prefix + '/session/' + name)

    def artifact(self, receipt):
        digest = receipt['manifestSha256']
        if digest not in self.artifacts:
            raw = Path(receipt['manifestPath']).read_bytes()
            assert sha(raw) == digest
            manifest = json.loads(raw)
            assert manifest['sourceUnchangedDuringBuild'] and manifest['wasmSha256'] == receipt['wasmSha256']
            prefix = 'artifacts/' + digest
            self.json(prefix + '/output-index.json', {'manifestSha256': digest, 'sourceCommit': manifest['commit'],
                'wasmSha256': manifest['wasmSha256'], 'sourceUnchangedDuringBuild': True, 'outputs': manifest['outputs'],
                'scope': 'Canonical output hashes only; no Wasm/catalog/large source or debug archive.'})
            wire = next(row for row in manifest['outputs'] if row['path'].endswith('.wire.json'))
            source = Path(wire['path'])
            assert sha(source.read_bytes()) == wire['sha256'] == receipt['interfaceSha256']
            self.copy(source, prefix + '/interface.json.gz', True)
            self.artifacts[digest] = prefix
        return self.artifacts[digest]

    def request(self, source, expected):
        assert sha(source.read_bytes()) == expected
        if expected not in self.requests:
            target = 'requests/' + expected + '.wire.gz'
            self.copy(source, target, True)
            self.requests[expected] = target
        return self.requests[expected]


def retain_trace(packet, source, prefix):
    for suffix in ['trace.json.gz', 'receipt.json', 'cycles-before.json', 'cycles-after.json']:
        compress = suffix == 'receipt.json'
        packet.copy(source / suffix, prefix + '/' + suffix + ('.gz' if compress else ''), compress)


def retain_replay(packet, label, source, references, full):
    rows, artifact = replay_rows(source, references)
    prefix = 'replays/' + label
    packet.receipts(source, prefix)
    for row in rows:
        packet.request(source / (row['id'] + '.request.wire'), row['requestSha256'])
        packet.copy(source / (row['id'] + '.response.wire'), prefix + '/responses/' + row['id'] + '.wire')
    retained = rows if full else [row for row in rows if row['id'] in ['distinct', 'ten-shared', 'ten-groups']]
    for row in retained:
        retain_trace(packet, Path(row['tracePath']).parent, prefix + '/traces/' + row['id'])
    return {'name': label, 'path': prefix, 'source': str(source), 'retainedRows': [row['id'] for row in retained],
            'wasmSha256': artifact['wasmSha256'], 'artifactFiles': packet.artifact(artifact),
            'scope': 'Requests referenced from committed R3; exact current replies/native captures retained for listed rows.'}


def wire_bundle(packet, source, prefix, calls):
    buffer, index = io.BytesIO(), []
    with tarfile.open(fileobj=buffer, mode='w') as archive:
        for call in calls:
            for direction in ['request', 'response']:
                name = call['label'] + '.' + direction + '.wire'
                raw = (source / 'wire' / name).read_bytes()
                assert sha(raw) == call[direction + 'Sha256']
                info = tarfile.TarInfo(name); info.size = len(raw); info.mtime = 0; info.mode = 0o644
                archive.addfile(info, io.BytesIO(raw))
                index.append({'member': name, 'bytes': len(raw), 'sha256': sha(raw)})
    packet.write(prefix + '/wire.tar.gz', gzip.compress(buffer.getvalue(), compresslevel=9, mtime=0), 'generated-tar-gzip')
    packet.json(prefix + '/wire-index.json', index)


def retain_final(packet, label, source, references):
    closed(source)
    prefix = 'final/' + label
    packet.receipts(source, prefix)
    result, summary = load(source / 'results.json'), load(source / 'summary.json')
    ref = next(row for row in references['cases'] if row['id'] == label)
    assert sha((source / 'generated-corpus.json').read_bytes()) == ref['corpusSha256']
    packet.copy(source / 'results.json', prefix + '/results.json.gz', True)
    for name in ['oracle.json', 'primer.json', 'installation.json', 'offchain-direct-update.json']:
        packet.copy(source / name, prefix + '/' + name + '.gz', True)
    choices = [row for row in result['rows'] if row['kind'] == 'checkpoints']
    assert len(choices) == 3
    assert all(row['update']['requestSha256'] == ref['requestSha256'] for row in choices)
    offchain = load(source / 'offchain-direct-update.json')
    calls = [choices[-1]['query'], choices[-1]['update'], offchain['update']]
    if label == 'distinct':
        calls.append(next(row for row in result['diagnostics'] if row['scenario'] == 'valid-wrong-checkpoint'))
    for call in calls:
        retain_trace(packet, source / 'traces' / call['label'], prefix + '/traces/' + call['label'])
    wire_bundle(packet, source, prefix, calls)
    brief = [{key: call[key] for key in ['label', 'method', 'instructions', 'requestSha256', 'responseSha256']} for call in calls]
    return {'name': label, 'path': prefix, 'source': str(source), 'corpusReference': ref['corpus'],
            'corpusSha256': ref['corpusSha256'], 'calls': brief, 'baseProofBytes': summary['baseProofBytes'],
            'artifactFiles': packet.artifact(load(source / 'artifact.json')),
            'checkpointProofBytes': summary['checkpointProofBytes']}


def retain_profile(packet, label, source):
    closed(source)
    prefix = 'profiles/' + label
    packet.receipts(source, prefix)
    name = 'profile.json' if (source / 'profile.json').exists() else 'profiles.json'
    packet.copy(source / name, prefix + '/' + name + '.gz', True)
    if (source / 'functions.json').exists():
        packet.copy(source / 'functions.json', prefix + '/functions.json')
    omitted = []
    for path in sorted((source / 'traces').glob('*/receipt.json')):
        receipt = load(path)
        if not receipt.get('profile'):
            continue
        packet.copy(path, prefix + '/traces/' + path.parent.name + '/receipt.json')
        raw = path.with_name('trace.json.gz')
        with raw.open('rb') as stream:
            digest = hashlib.file_digest(stream, 'sha256').hexdigest()
        assert digest == receipt['gzipSha256']
        omitted.append({'originalPath': str(raw), 'bytes': raw.stat().st_size, 'gzipSha256': digest,
                        'rawSha256': receipt['rawSha256'], 'rawBytes': receipt['rawBytes']})
    packet.json(prefix + '/omitted-raw-traces.json', {'files': omitted,
        'scope': 'Large native profile/origin-map captures omitted. Exact hashes retained; extracted charge/page/stack completeness remains unchanged.'})
    return {'name': label, 'path': prefix, 'profile': prefix + '/' + name + '.gz'}


def retain_control(packet, label, source):
    closed(source, 'results.json')
    prefix = 'controls/' + label
    for name in ['artifact.json', 'host-receipt.json']:
        packet.copy(source / name, prefix + '/' + name)
    for name in ['receipt.json', 'shutdown.json', 'closed-binary-removal.json']:
        packet.copy(source / 'session' / name, prefix + '/session/' + name)
    for name in ['results.json', 'summary.json', 'profiles.json']:
        if (source / name).exists():
            packet.copy(source / name, prefix + '/' + name + '.gz', True)
    corpus = source / 'generated-corpus.json'; digest = sha(corpus.read_bytes())
    if digest not in packet.control_inputs:
        target = 'controls/inputs/' + digest + '.json.gz'
        packet.copy(corpus, target, True); packet.control_inputs[digest] = target
    return {'name': label, 'path': prefix, 'source': str(source), 'report': prefix + '/results.json.gz',
            'input': packet.control_inputs[digest], 'corpusSha256': digest,
            'scope': 'Additional crypto control report and closure; its original runner/review defines operation coverage.'}


VERIFY = r'''#!/usr/bin/env python3
from pathlib import Path
import argparse,base64,gzip,hashlib,json,tarfile
P=Path(__file__).resolve().parent
a=argparse.ArgumentParser();a.add_argument('--prior-r3',type=Path,default=P.parent.parent/'2026-10-27-schnorr-radix-r3');o=a.parse_args();R=o.prior_r3
def sha(b):return hashlib.sha256(b).hexdigest()
def read(path):
 b=path.read_bytes();return gzip.decompress(b) if path.name.endswith('.gz') else b
def load(path):return json.loads(read(path))
def member(path,name):
 with tarfile.open(path,'r:gz') as t:
  m=t.getmember(name);assert m.isfile() and Path(m.name).name==m.name;return t.extractfile(m).read()
def binary(v):return base64.b64decode(v['base64'],validate=True) if isinstance(v,dict) else bytes(v)
i=load(P/'index.json')
for row in i['files']:
 path=(P/row['path']).resolve();assert path.is_relative_to(P)
 b=path.read_bytes();assert len(b)==row['bytes'] and sha(b)==row['sha256'],row['path']
 if row['encoding'] in ['copy','gzip']:
  raw=gzip.decompress(b) if row['encoding']=='gzip' else b
  assert len(raw)==row['origin']['bytes'] and sha(raw)==row['origin']['sha256']
for line in (P/'SHA256SUMS').read_text().splitlines():
 h,n=line.split('  ',1);assert sha((P/n).read_bytes())==h,n
freezes=load(P/'review-freezes.json');assert freezes['status']=='FINAL'
for row in freezes['files']:assert sha(read(P/row['retainedPath']))==row['sha256']
refs=load(P/'prior-r3-references.json');assert sha((R/'index.json').read_bytes())==refs['indexSha256']
cases={r['id']:r for r in refs['cases']}
requests=load(P/'request-index.json')
for r in cases.values():
 assert sha((R/r['summary']).read_bytes())==r['summarySha256']
 assert sha((R/r['wireArchive']).read_bytes())==r['wireArchiveSha256']
 b=member(R/r['wireArchive'],r['requestMember']);assert len(b)==r['requestBytes'] and sha(b)==r['requestSha256']
 assert read(P/requests[r['requestSha256']])==b
 assert sha(read(R/r['corpus']))==r['corpusSha256']
def closure(root):assert load(root/'session/shutdown.json')['exitCode']==0
def trace(root,method,whole,module):
 meta=load(root/'receipt.json.gz');raw=read(root/'trace.json.gz');assert sha(raw)==meta['rawSha256']
 assert sha((root/'trace.json.gz').read_bytes())==meta['gzipSha256'] and meta['summary']['instructionTotalsComplete']
 t=json.loads(raw)
 assert t['server_binary_hash']==refs['serverBinarySha256']
 if 'query' in method:
  assert len(t['executions'])==1;e=t['executions'][0]
  assert e['api_type']=='non replicated query' and e['disposition']['state']=='not_applicable' and not e['dirty_pages_tracked']
 else:
  x=[e for e in t['executions'] if e['disposition']['state']=='committed'];assert len(x)==1;e=x[0]
 assert method in e['function'] and e['attempt']['status']=='completed' and e['attempt']['instructions_available']
 assert e['attempt']['memory_details_available'] and not e['detail_truncated']
 assert e['module_hash']==module and e['module_hash_kind']=='installed_uncompressed_sha256'
 assert int(e['instructions'])==int(whole) and e['outcome']=='reply'
for v in load(P/'replay-index.json'):
 root=P/v['path'];closure(root);s=load(root/'summary.json');assert s['status']=='PASS' and len(s['rows'])==13
 for row in s['rows']:
  ref=cases[row['id']];assert row['requestSha256']==ref['requestSha256'] and row['priorQueries']==0
  assert row['reply']['ok'] and row['reply']['verified'] and row['reply']['logical_operations']==100
  assert int(row['instructions'])-ref['expectedR3']==row['deltaFromR3']
  assert sha((root/'responses'/(row['id']+'.wire')).read_bytes())==row['responseSha256']
  if row['id'] in v['retainedRows']:
   assert sha((root/'responses'/(row['id']+'.wire')).read_bytes())==row['responseSha256']
   trace(root/'traces'/row['id'],row['method'],row['instructions'],v['wasmSha256'])
for v in load(P/'final-index.json'):
 root=P/v['path'];closure(root);a=load(root/'artifact.json');r=load(root/'results.json.gz');oracle=load(root/'oracle.json.gz')
 assert r['status']=='PASS' and oracle['oracle']['originalTerms']==201
 for row in r['rows']:
  assert row['query']['reply']['logical_operations']==105 and row['query']['reply']['individual_checks']==105
  assert row['query']['reply']['rejected_indices']==[100,101,102,103,104]
  assert row['update']['reply']['logical_operations']==100 and row['update']['reply']['verified']
  p=binary(row['query']['reply']['proof']);assert sha(p[:v['baseProofBytes']])==oracle['expectedBaseSha256']
  assert sha(p)==oracle['expectedBaseSha256' if row['kind']=='base' else 'expectedCheckpointSha256']
 for row in r['diagnostics']:assert row['reply']['verified'] is False
 for x in load(root/'wire-index.json'):
  b=member(root/'wire.tar.gz',x['member']);assert len(b)==x['bytes'] and sha(b)==x['sha256']
 for c in v['calls']:
  trace(root/'traces'/c['label'],c['method'],c['instructions'],a['wasmSha256'])
  for d in ['request','response']:assert sha(member(root/'wire.tar.gz',c['label']+'.'+d+'.wire'))==c[d+'Sha256']
 off=load(root/'offchain-direct-update.json.gz');assert off['noPriorQuery'] and off['queryCalls']==off['queryExecutions']==0
 assert len(off['callHistory'])==2 and all(c['mode']=='update' for c in off['callHistory'])
 direct=off['update']['label'];ref=off['packetEquivalence']['referenceLabel']
 assert member(root/'wire.tar.gz',direct+'.request.wire')==member(root/'wire.tar.gz',ref+'.request.wire')
 assert int(off['summary']['wholeInstructionDelta'])==0
for v in load(P/'profile-index.json'):
 root=P/v['path'];closure(root);data=load(P/v['profile']);summary=load(root/'summary.json')
 rows=data if isinstance(data,list) else [{'profile':data,'observerInstructionDelta':summary['observerInstructionDelta']}]
 for row in rows:
  p=row['profile'];l=p['ledger'];assert int(row['observerInstructionDelta'])==0
  assert l['reconciled'] and int(l['unexplained_instructions'])==0 and not p['truncated'] and not p['pageDetailsTruncated']
  assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
  assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])
for v in load(P/'control-index.json'):
 root=P/v['path'];closure(root);assert load(P/v['report'])['status']=='PASS'
 assert sha(read(P/v['input']))==v['corpusSha256']
print('PASS',len(i['files']),'indexed files; committed R3 requests, exact wire hashes, native costs, oracle proofs, closures and charge ledgers verified. Bounded stacks remain as recorded.')
'''


def package(options):
    references = prior_references(options.plan, options.prior_r3)
    variants = [named(value) for value in options.replay]
    sources = [path for _, path in variants]
    sources += [named(value)[1] for value in [*options.final, *options.profile, *options.control]]
    assert not options.output.resolve().is_relative_to(options.prior_r3.resolve())
    for path in sources:
        assert not options.output.resolve().is_relative_to(path), 'Output cannot be inside original evidence'
    value = comparison(variants, references)
    freezes = load(options.frozen_reviews)
    assert freezes['status'] == 'FINAL' and freezes['files'], 'Explicit author-FINAL hashes are required; PASS alone is insufficient'
    for row in freezes['files']:
        assert re.fullmatch(r'[0-9a-f]{64}', row['sha256'])
        path = Path(row['path']); path = path if path.is_absolute() else CAMPAIGN / path
        assert sha(path.read_bytes()) == row['sha256'], row['path']
    packet = Packet(options.output)
    packet.json('prior-r3-references.json', references)
    packet.json('comparison.json', value)
    packet.write('comparison.md', table_markdown(value).encode())
    replays = [retain_replay(packet, label, path, references, label == options.selected_replay) for label, path in variants]
    finals = [retain_final(packet, label, path, references) for label, path in [named(v) for v in options.final]]
    profiles = [retain_profile(packet, label, path) for label, path in [named(v) for v in options.profile]]
    controls = [retain_control(packet, label, path) for label, path in [named(v) for v in options.control]]
    for kind, folder in [('gate', 'validation'), ('note', 'notes')]:
        for label, source in [named(v) for v in getattr(options, kind)]:
            assert source.suffix not in ['.wasm', '.bin'] and 'catalog' not in source.name
            compress = source.suffix in ['.log', '.lock'] or source.stat().st_size >= 32768
            packet.copy(source, folder + '/' + label + source.suffix + ('.gz' if compress else ''), compress)
    for row in freezes['files']:
        source = Path(row['path']); source = source if source.is_absolute() else CAMPAIGN / source
        assert sha(source.read_bytes()) == row['sha256'], source
        compress = source.stat().st_size >= 16384
        target = 'reviews/' + row['name'] + source.suffix + ('.gz' if compress else '')
        packet.copy(source, target, compress)
        assert packet.files[-1]['origin']['sha256'] == row['sha256'], source
        row['retainedPath'] = target
    packet.copy(options.frozen_reviews, 'review-freeze-source.json')
    packet.json('review-freezes.json', freezes)
    packet.json('replay-index.json', replays); packet.json('final-index.json', finals); packet.json('profile-index.json', profiles)
    packet.json('control-index.json', controls)
    packet.json('request-index.json', packet.requests)
    packet.copy(Path(__file__).resolve(), 'evidence.py')
    packet.write('verify.py', VERIFY.encode())
    packet.write('README.md', ('# Schnorr radix R4 evidence\n\n'
        'Compact selected evidence. The committed sibling R3 packet owns the original13 requests, proof/corpus qualification '
        'and prior controls. No raw RAM campaign is needed. R4 replay screens use fresh canisters with an excluded noop '
        'and zero prior queries; final query105/update100 qualification is separate.\n\n'
        '[comparison.md](comparison.md) and [comparison.json](comparison.json) label every measured variant/source/module. '
        'Rejected candidates remain comparisons. Whole/body/page views overlap; no field timer or page fee is subtracted. '
        'Host elapsed times remain local diagnostics. Explicit vector backing is not peak memory.\n\n'
        '[replay-index.json](replay-index.json) identifies retained native captures; [final-index.json](final-index.json) '
        'identifies complete final result sets and checkpoint Q/U/direct calls plus one representative rejection. Wire tar bundles '
        'are lossless and have per-member hashes. Review files are accepted only at explicit author-final hashes in '
        '[review-freezes.json](review-freezes.json); a provisional PASS is insufficient.\n\n'
        'Extracted profiles retain complete charge/page ledgers and separate bounded stack completeness. Function names '
        'do not provide DWARF source lines. Large raw profile/origin-map captures, Wasm binaries and catalogs are omitted '
        'with recorded hashes. Source and review scope remain as recorded.\n\n'
        'Verify from this qualification directory, with the committed R3 experiment as a sibling of the R4 experiment:\n\n```sh\npython3 verify.py\nsha256sum -c SHA256SUMS\n```\n\n'
        'An alternative R3 location can be passed as `python3 verify.py --prior-r3 /path/to/2026-10-27-schnorr-radix-r3`. '
        '[index.json](index.json) records stored/original hashes. Checksums are not signatures. '
        'Root must force-add ignored `wire.tar.gz` files when staging, then verify the complete Git-index export.\n').encode())
    index = {'format': 'schnorr-radix-r4-evidence-v1', 'created': datetime.datetime.now(datetime.timezone.utc).isoformat(),
             'files': sorted(packet.files, key=lambda row: row['path'])}
    index_raw = json_bytes(index); (packet.root / 'index.json').write_bytes(index_raw)
    hashes = [*packet.files, {'path': 'index.json', 'sha256': sha(index_raw)}]
    (packet.root / 'SHA256SUMS').write_text(''.join(row['sha256'] + '  ' + row['path'] + '\n' for row in sorted(hashes, key=lambda row: row['path'])))
    size = sum(path.stat().st_size for path in packet.root.rglob('*') if path.is_file())
    assert size <= options.max_mib * 1048576, f'Packet exceeds{options.max_mib}MiB: {size}B; curate before publishing'
    subprocess.run([sys.executable, str(packet.root / 'verify.py'), '--prior-r3', str(options.prior_r3)], check=True)
    subprocess.run(['sha256sum', '--check', '--quiet', 'SHA256SUMS'], cwd=packet.root, check=True)
    print(json.dumps({'status': 'PASS', 'bytes': size, 'MiB': size / 1048576, 'files': len(packet.files) + 2,
                      'indexSha256': sha(index_raw), 'ignoredWireArchives': len(finals)}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    for name in ['aggregate', 'package']:
        sub = commands.add_parser(name)
        sub.add_argument('--plan', type=Path, default=CAMPAIGN / 'replay-plan.json')
        sub.add_argument('--prior-r3', type=Path, default=DEFAULT_R3)
        sub.add_argument('--replay', action='append', required=True, metavar='VARIANT=PATH')
        sub.add_argument('--output', type=Path, required=True)
    sub.add_argument('--selected-replay', required=True)
    for name in ['final', 'profile', 'control', 'gate', 'note']:
        sub.add_argument('--' + name, action='append', default=[], metavar='NAME=PATH')
    sub.add_argument('--frozen-reviews', type=Path, required=True)
    sub.add_argument('--max-mib', type=float, default=4)
    options = parser.parse_args()
    if options.command == 'package':
        assert options.final and options.selected_replay in {named(v)[0] for v in options.replay}
        package(options)
    else:
        references = prior_references(options.plan, options.prior_r3)
        value = comparison([named(v) for v in options.replay], references)
        options.output.mkdir(parents=True, exist_ok=False)
        (options.output / 'comparison.json').write_bytes(json_bytes(value))
        (options.output / 'comparison.md').write_text(table_markdown(value))
        stream = io.StringIO(); writer = csv.writer(stream); writer.writerow(['input', 'variant', 'R3_whole', 'whole', 'delta', 'body', 'pages', 'request_sha256'])
        for row in value['rows']:
            for label, v in row['variants'].items():
                writer.writerow([row['id'], label, row['R3'], v['whole'], v['deltaFromR3'], v['body'], v['pages'], row['requestSha256']])
        (options.output / 'comparison.csv').write_text(stream.getvalue())
        print('PASS exact replay aggregation:', len(value['rows']), 'inputs;', len(value['variantOrder']), 'variants')


if __name__ == '__main__':
    main()
