#!/usr/bin/env python3
"""Read-only audit of the archived 53dd SDK old-catalog lineage and raw runs."""
import argparse
from collections import Counter, defaultdict
import csv
import gzip
import hashlib
import json
from pathlib import Path
import re
import sys
import tarfile

sys.dont_write_bytecode = True
parser = argparse.ArgumentParser()
parser.add_argument('--root', type=Path, default=Path('/srv/shared/code/icrustmem'))
args = parser.parse_args()
ROOT = args.root
SDK = '53ddf74fc172661a194002faec58abf423ea2a161273e4f61aaec06cbfa09e4f'
INPUTS = {}


def blob(path):
    path = Path(path)
    if path.exists():
        raw = path.read_bytes()
    else:
        archive = ROOT / 'research/experiments/2026-10-17-bulk-migration/map/evidence/canonical-003642'
        receipt = json.loads((archive / 'shard-archive.json').read_bytes())
        name = str(path.relative_to(ROOT / receipt['run']))
        row, = (r for r in receipt['files'] if r['raw_output'] == name)
        packed_path = archive / row['archive_path']
        packed = packed_path.read_bytes()
        assert hashlib.sha256(packed).hexdigest() == row['compressed_sha256']
        INPUTS[str(packed_path.relative_to(ROOT))] = row['compressed_sha256']
        raw = gzip.decompress(packed)
        assert len(raw) == row['raw_bytes'] and hashlib.sha256(raw).hexdigest() == row['raw_sha256']
    INPUTS[str(path.relative_to(ROOT))] = hashlib.sha256(raw).hexdigest()
    return raw


def read(path):
    raw = blob(path)
    return json.loads(gzip.decompress(raw) if str(path).endswith('.gz') else raw)


def digest(path):
    return hashlib.sha256(blob(path)).hexdigest()


def lineage():
    final = ROOT / 'research/artifacts/2026-10-18-bulk-migration/final-old-catalog-build-serial'
    row = read(final / 'lineage.json')
    assert row['status'] == 'passed' and row['sdk_inventory_sha256'] == SDK and row['sdk_files'] == 361
    before, after = read(final / 'source-before.json'), read(final / 'source-manifest.json')
    assert before == after and row['source_before_after_equal']
    assert digest(final / 'source-manifest.json') == row['source_manifest_sha256']
    with tarfile.open(final / 'source-inputs.tar.gz') as archive:
        expected = {'inputs/' + k.replace('../', '_parent/'): v for k,v in after.items()}
        assert set(archive.getnames()) == set(expected)
        for name, want in expected.items():
            assert hashlib.sha256(archive.extractfile(name).read()).hexdigest() == want, name
    digest(final / 'source-inputs.tar.gz')
    audit = read(final / 'compiler-input-audit.json')
    assert not audit['missing'] and len(audit['dependencies']) == 26
    for name, info in audit['dependencies'].items():
        assert digest(final / 'dep-info' / (name + '.d')) == info['dep_info_sha256']
        assert set(info['inputs']) <= set(after)
    # The complete SDK guard is separate from the subset actually compiled by
    # these fixtures. Compare every archived SDK input with its full guard pin.
    sdk_manifest = ROOT / 'research/experiments/2026-10-17-bulk-migration/allocator/evidence/main-final-sdk.sha256'
    assert digest(sdk_manifest) == SDK
    sdk_files = dict(line.split('  ', 1)[::-1] for line in blob(sdk_manifest).decode().splitlines())
    assert len(sdk_files) == 361
    subset = {k.removeprefix('../ver1/'): v for k,v in after.items() if k.startswith('../ver1/')}
    assert all(sdk_files[k] == v for k,v in subset.items() if k in sdk_files)
    # Build provenance is additionally frozen by the benchmark but is outside
    # the SDK source-manifest tool's Rust/manifests/scripts input set.
    extras={k:v for k,v in subset.items() if k not in sdk_files}
    assert set(extras)=={'crates/cdk-rsx/UPSTREAM.json'}
    assert all(digest(ROOT/'ver1'/k)==v for k,v in extras.items())
    prior = ROOT / 'research/experiments/2026-10-17-bulk-migration/map/evidence/canonical-003642'
    receipt = read(prior / 'artifact-archive.json')
    assert digest(prior / 'artifact-archive.json') == row['prior_archive_sha256']
    original_prior=prior
    if not (prior/'artifacts').exists():
        # Record this temporary evidence dependency explicitly. The parent must
        # preserve the originals before removing that worktree.
        prior=ROOT/'tmp/2026-10-17-bulk-migration/worktrees/map/research/experiments/2026-10-17-bulk-migration/map/evidence/canonical-003642'
        assert digest(prior/'artifact-archive.json') == row['prior_archive_sha256']
    assert len(receipt['files']) == receipt['artifact_count'] == 105
    old_wasms = {}
    for item in receipt['files']:
        path = prior / item['archive_path']
        assert path.stat().st_size == item['bytes'] and digest(path) == item['sha256']
        if path.suffix == '.wasm':
            old_wasms[path.name] = path
    assert len(old_wasms) == receipt['wasm_count'] == len(row['wasms']) == 26
    assert len({r['path'] for r in row['wasms']}) == 26
    for item in row['wasms']:
        name = Path(item['path']).name
        path = final / 'artifacts' / name
        assert path.stat().st_size == item['bytes']
        assert digest(path) == digest(old_wasms[name]) == item['old_sha256'] == item['final_sha256']
        assert path.read_bytes() == old_wasms[name].read_bytes() and item['equal']
    old_manifest = read(ROOT / 'bench/results/2026-10-18-003642/source-manifest.json')
    assert {k:v for k,v in old_manifest.items() if not k.startswith('../')} == {
           k:v for k,v in after.items() if not k.startswith('../')}
    return {'sdk_inventory': SDK, 'wasms_byte_identical': 26, 'prior_artifact_files_verified': 105,
            'prior_archive_location':str(prior.relative_to(ROOT)),
            'prior_archive_in_disposable_worktree':prior!=original_prior,
            'source_archive_inputs_verified': len(after), 'compiled_sdk_subset_matches_full_pin': len(subset)-len(extras),
            'additional_compiler_frozen_provenance_inputs': extras,
            'compiler_dep_info_cases': 26, 'scope': '53dd old-catalog fixtures only; excludes two new methods; '
            'does not qualify a future changed SDK without another lineage proof'}


def flat(snapshot):
    result = {k:snapshot[k] for k in ('wasm_capacity_bytes','stable_capacity_bytes','total_capacity_bytes')}
    counters = snapshot['state']['counters']
    assert len(counters) == len(dict(counters))
    result.update({'counter.'+k:v for k,v in counters})
    result['entries'] = snapshot['state']['entries']
    return result


def old_catalog():
    reporting = ROOT / 'research/experiments/2026-10-17-round8/reporting'
    sys.path.insert(0, str(reporting))
    from matched import request_contract
    baseline = read(ROOT / 'bench/results/2026-10-17-225442/merged/api.json.gz')
    run = ROOT / 'bench/results/2026-10-18-003642'
    execution, plan = read(run/'execution.json'), read(run/'parallel-plan.json')
    assert execution['status']=='complete' and not execution['errors']
    assert digest(run/'parallel-plan.json') == execution['plan_sha256']
    assert digest(run/'launcher.py') == execution['launcher_sha256']
    assert len(execution['workers']) == 78
    key = lambda s:tuple(s[k] for k in ('kind','placement','size','operation','trial'))
    old = {key(s):s for s in baseline['samples']}
    assert len(old)==len(baseline['samples'])==8820
    new, cohorts, expected, artifacts, journals = {}, set(), {}, {}, []
    server_states=Counter()
    controls = ('runner_sha256','pocketic_sha256','pocketic_version','toolchain')
    archive = read(ROOT/'research/experiments/2026-10-17-bulk-migration/map/evidence/canonical-003642/artifact-archive.json')
    hashes = {Path(r['source_path']).stem:r['sha256'] for r in archive['files'] if r['source_path'].endswith('.wasm')}
    for worker in execution['workers']:
        path=run/worker['output']
        assert path.resolve().is_relative_to((run/'workers').resolve()) and not path.is_symlink()
        assert worker['status']=='complete' and worker['exit_code']==0 and digest(path)==worker['sha256']
        assert worker['driver_cleanup']['reaped'] and worker['driver_cleanup']['exit_code']==0
        assert worker['temporary_removed'] and not Path(worker['temporary_directory']).exists()
        assert all(r['stopped'] and r['final_state'] in ('gone','zombie','reaped') for r in worker['server_cleanup'])
        server_states.update(r['final_state'] for r in worker['server_cleanup'])
        if path.with_suffix('.jsonl').exists():
            # Publication failed, so preserve/recount recovery journals rather
            # than applying a completed canonical-publication cleanup claim.
            journal=path.with_suffix('.jsonl')
            journals.append({'path':str(journal.relative_to(ROOT)),
                             'bytes':journal.stat().st_size,'sha256':digest(journal)})
        raw=read(path)
        assert raw['status']=='complete' and len(raw['samples'])==worker['samples']
        for field in ('metric','memory_metric','fixture','workload'):
            assert raw[field]==baseline[field]
        for field in controls:
            assert raw['provenance'][field]==baseline['provenance'][field]
        for name,a in raw['artifacts'].items():
            assert a['target']=='wasm64' and a['sha256']==hashes[name]
            assert name not in artifacts or artifacts[name]==a['sha256']
            artifacts[name]=a['sha256']
        for case in raw['expected_cases']:
            k=tuple(case[k] for k in ('kind','placement','size','operation'))
            assert k not in expected
            expected[k]=case
        for s in raw['samples']:
            k=key(s);assert k not in new and s['verified'] and all(v['verified'] for v in s['steps'])
            assert s['messages']==len(s['steps'])
            new[k]=s;cohorts.add(k[:3])
    assert len(new)==8820 and set(new)==set(old) and len(expected)==2940 and len(artifacts)==26
    kinds={'map','set','deque','history-ring','append-log','node-store','rtree','cell','blob','radix-map','hash-map','hash-set','bloom-filter'}
    assert cohorts=={(k,p,n) for k in kinds for p in ('retained','stable') for n in (100,10000,100000)}
    assert sorted(expected.values(),key=lambda c:tuple(c[k] for k in ('kind','placement','size','operation')))==sorted(
        baseline['expected_cases'],key=lambda c:tuple(c[k] for k in ('kind','placement','size','operation')))
    totals, steps, memory, step_memory = Counter(), Counter(), Counter(), Counter()
    positive, positive_steps = {}, {}
    def memory_equal(a,b,counter):
        assert a==b
        av,bv=flat(a),flat(b);assert av.keys()==bv.keys()
        for k in av:
            assert av[k]==bv[k]
            counter['unavailable' if av[k] is None else 'unchanged']+=1
    for k,s in new.items():
        before=old[k]
        assert request_contract(before)==request_contract(s),k
        assert len(before['steps'])==len(s['steps'])
        for metric in ('instructions','loop_instructions'):
            assert s[metric]==sum(v[metric] for v in s['steps'])
        if k[-1]!=1:
            first=(*k[:-1],1)
            for side in (old,new):
                for field in ('instructions','loop_instructions','memory_before','memory_after','steps'):
                    assert side[k][field]==side[first][field],(k,field)
            continue
        row={}
        for metric in ('instructions','loop_instructions'):
            a,b=before[metric],s[metric];delta=b-a
            totals[f'{metric}:'+('higher' if delta>0 else 'lower' if delta<0 else 'equal')]+=1
            row[metric]=(a,b,delta,100*delta/a)
        if any(v[2]>0 for v in row.values()):positive[k[:-1]]=row
        for phase in ('memory_before','memory_after'):memory_equal(before[phase],s[phase],memory)
        for i,(a,b) in enumerate(zip(before['steps'],s['steps'])):
            row={}
            for metric in ('instructions','loop_instructions'):
                x,y=a[metric],b[metric];delta=y-x
                steps[f'{metric}:'+('higher' if delta>0 else 'lower' if delta<0 else 'equal')]+=1
                row[metric]=(x,y,delta,100*delta/x)
            if any(v[2]>0 for v in row.values()):positive_steps[(*k[:-1],i)]=row
            for phase in ('memory_before','memory_after'):memory_equal(a[phase],b[phase],step_memory)
    comparison=ROOT/'research/experiments/2026-10-17-bulk-migration/map/evidence/canonical-003642/comparison'
    summary=read(comparison/'summary.json')
    assert dict(totals)==summary['counts'] and dict(steps)==summary['step_counts']
    assert dict(memory)==summary['memory'] and dict(step_memory)==summary['step_memory']
    for name, rows in [('increases.csv',positive),('step-increases.csv',positive_steps)]:
        raw=blob(comparison/name);assert hashlib.sha256(raw).hexdigest()==summary['tables'][name]['sha256']
        public=list(csv.DictReader(raw.decode().splitlines()));assert len(public)==len(rows)
        seen=set()
        for r in public:
            k=(r['kind'],r['placement'],int(r['size']),r['operation'])
            if 'step' in r:k+= (int(r['step']),)
            assert k not in seen;seen.add(k)
            for metric,v in rows[k].items():
                assert (int(r['old_'+metric]),int(r['new_'+metric]),int(r['delta_'+metric]))==v[:3]
                assert abs(float(r['percent_'+metric])-v[3])<1e-12
        assert seen==set(rows)
    maxima=lambda rows:{m:{'absolute_increase':max(v[m][2] for v in rows.values()),
        'percent_increase':max(v[m][3] for v in rows.values())} for m in ('instructions','loop_instructions')}
    return {'cases':2940,'samples':8820,'cohorts':78,'families':13,'placements':2,'sizes':[100,10000,100000],
        'trials':3,'exact_repetition':True,'requests_match_baseline_after_documented_NodeStore_ID_normalization':True,
        'all_worker_drivers_reaped_and_temporary_directories_removed':True,
        'all_owned_servers_stopped':True,'server_receipt_final_states':dict(server_states),
        'counts':dict(totals),'step_counts':dict(steps),
        'failed_publication_retains_recovery_journals':journals,
        'memory':dict(memory),'step_memory':dict(step_memory),'operation_increase_maxima':maxima(positive),
        'step_increase_maxima':maxima(positive_steps),'all_positive_operation_and_step_rows_verified':True,
        'scope':'research-only old catalog; original canonical publication remains rejected; new two methods excluded'}


def qualification():
    folder=ROOT/'research/artifacts/2026-10-18-bulk-migration/final-qualification'
    phases={}
    for phase in ('native','memory','raw','collections'):
        receipt=read(folder/(phase+'.json'))
        assert receipt['exit_code']==0 and receipt['source_unchanged'] and receipt['source_files']==361
        assert receipt['source_inventory_sha256']==SDK
        assert digest(folder/(phase+'-source-before.sha256'))==digest(folder/(phase+'-source-after.sha256'))==SDK
        assert digest(folder/(phase+'.sh'))==receipt['script_sha256']
        assert digest(folder/(phase+'.log'))==receipt['log_sha256']
        process=read(folder/(phase+'-processes.json'))
        assert process['returncode']==0 and not process['remaining_owned_descendants']
        phases[phase]={'exit_code':0,'sdk_inventory':SDK,'all_owned_descendants_reaped':True}
        if phase=='native':
            results=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',blob(folder/'native.log').decode())
            assert len(results)==receipt['rust_suites']==262
            assert sum(int(r[0]) for r in results)==receipt['rust_test_executions']==1388
            assert sum(int(r[1]) for r in results)==0 and sum(int(r[2]) for r in results)==3
            phases[phase].update(rust_executions=1388,suites=262,ignored=3)
    initial=read(ROOT/'research/artifacts/2026-10-18-bulk-migration/qualification/native.json')
    assert initial['exit_code']==101 and initial['rust_test_executions']==0
    return {'phases':phases,'superseded_initial_native_failure_preserved':True,
            'scope':'53dd SDK phases only; applications/final packet and any later SDK need separate qualification'}


result={'sdk_inventory':SDK,'lineage':lineage(),'old_catalog':old_catalog(),'qualification':qualification(),
        'input_sha256':INPUTS,'subsequent_sdk_note':'Hash peer later proposed fallback1c4f90a; this audit does not automatically transfer to that changed SDK.'}
print(json.dumps(result,indent=2))
