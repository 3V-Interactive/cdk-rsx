#!/usr/bin/env python3
"""Actual mixed Minima bulk issuance under an explicit single-image point law."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import subprocess
import sys
import tomllib
import uuid

import checkpoint_seal
import creusot
import kani
import minima_mapping as byte_lower
import minima_publication as lower
import recorded_process
import run_receipt
from rust_source import complete_item

ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/minima-bulk'
MANIFEST=Path(__file__).with_suffix('.toml')
PREFIX='minima-bulk-'
SUITES={
    'linear':'actual_bulk_linear_reuse_growth_keeps_physical_partition',
    'directory':'actual_bulk_directory_reuse_growth_keeps_physical_partition',
    'preflight':'actual_bulk_capacity_refusal_keeps_resources',
    'negative':'negative_bulk_reused_page_overlaps_fresh_page',
}
NEGATIVE='NEGATIVE_CONTROL_MINIMA_BULK_OVERLAP'
SCOPE=('native64; unchanged complete actual claim_pages/clear and actual PageDirectory/RetainedVec PageSink bodies; '
    'Global for Nyxus metadata origin; one exclusive supplied initialized five-page image, one existing linear page, '
    'one exterior live page, one free page plus one fresh growth reservation; actual 65536-byte physical geometry; '
    'source-bound point-query Memory projection consumes the freshly checked whole-image write/byte-loop law; '
    'zero fresh suffix and same-origin growth capacity are explicit physical lower laws, not a checked allocator; '
    'derived finite map injection and real split-slice resources from that one owner; no full Memory/provider '
    'implementation, mutable Root/Rc/RefCell dispatch, retained metadata origin, arbitrary histories or Wasm/IC theorem')

def require(value,message):kani.require(value,'Minima bulk: '+message)

def pin():return tomllib.loads(MANIFEST.read_text())

def manifest():
    data=pin();physical={str(p.relative_to(ROOT/'verification/proofs')):p for p in PROOFS.rglob('*.rs')}
    require(set(data['files'])==set(physical),'proof population differs')
    for name,path in physical.items():require(run_receipt.regular(path) and kani.sha(path)==data['files'][name],'authored proof pin differs')
    for name,digest in data['products'].items():require(run_receipt.regular(ROOT/name) and kani.sha(ROOT/name)==digest,'production source pin differs')
    kani.kani_obligations.manifest_obligations(data)
    return data

def files(suite):
    require(suite in SUITES,'unknown suite');manifest()
    source,fragments=lower.context()
    source+='\n#[cfg(kani)] mod proofs { use super::*;\n'
    for name in ('resources.rs','support.rs','negative.rs' if suite=='negative' else 'positive.rs'):
        source+='include!('+json.dumps(str(PROOFS/'kani'/name))+');\n'
    return {'main.rs':(source+'}\nfn main() {}\n').encode(),'error.rs':(kani.PLATFORM/'memory/error.rs').read_bytes()}

def inputs():
    return list(dict.fromkeys([*lower.inputs(),*byte_lower.inputs(),MANIFEST,
        *sorted(p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')),
        *sorted(PROOFS.rglob('*.rs'))]))

def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}

def register():
    for suite,name in SUITES.items():kani.EXPECTED_HARNESSES[PREFIX+suite]={'proofs::'+name}
    kani.NEGATIVE_CONTROLS[PREFIX+'negative']=NEGATIVE

def directory(label):
    p=kani.TEMP/(PREFIX+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);p.mkdir();(p/'temp').mkdir();return p

def environment(output):
    env=byte_lower.minima_wrappers.proof_environment(output)[0];env['CARGO_HOME']=str(kani.TEMP/'minima-bulk-kani-cargo-home');return env

def command(output,suite):
    return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json','--harness','proofs::'+SUITES[suite]]))

def verify_stage(output,suite):
    require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data for name,data in files(suite).items()),'canonical stage differs')

def validate_report(report,suite,code):
    register();summary=kani.validate_report(report,PREFIX+suite,code,manifest=manifest())
    if suite=='negative':
        inventory=kani.kani_obligations.required(PREFIX+suite,{'proofs::'+SUITES[suite]},manifest=manifest())
        expected=[o for rows in inventory.values() for o in rows if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVE))]
        failed=[c for row in report['verification_results']['results'] for c in row['checks'] if c['status']=='Failure']
        require(len(expected)==len(failed)==1 and kani.kani_obligations.check_identity(failed[0])==expected[0],'negative failed outside designated assertion')
    return summary

def law_run():
    with creusot.cache_lease():
        guard=byte_lower.guard_run('guard');proof=byte_lower.run('positive',guard)
    return {'guard':{'output':str(guard[0]),'seal':guard[1]},'proof':{'output':str(proof[0]),'seal':proof[1]}}

def law_audit(law):
    require(set(law)=={'guard','proof'},'lower producer roles differ')
    with creusot.cache_lease():
        for role in ('guard','proof'):
            require(set(law[role])=={'output','seal'},'lower producer identity differs')
            byte_lower.audit(Path(law[role]['output']),law[role]['seal'])
    data=json.loads((Path(law['proof']['output'])/'inputs.json').read_text())
    require(data['suite']=='positive' and data['guardProducer']['output']==law['guard']['output'] and data['guardProducer']['seal']==law['guard']['seal'],'lower byte law does not consume the exact positive guard')
    return law

def law_files(law):
    result={}
    for role in ('guard','proof'):
        p=Path(law[role]['output']);record=json.loads((p/checkpoint_seal.NAME).read_text())
        result[str(p/checkpoint_seal.NAME)]=law[role]['seal']
        result.update({str(p/n):h for n,h in record['files'].items()})
    return result

def declaration(output,suite,identity,tools,staged,law,control=False):
    inventory=kani.kani_obligations.required(PREFIX+suite,{'proofs::'+SUITES[suite]},manifest=manifest())
    return {**identity,'sources':snapshot(),'staged':{n:hashlib.sha256(v).hexdigest() for n,v in staged.items()},'suite':suite,'scope':SCOPE,'binaries':tools,
        'source_fragments':[hashlib.sha256(v.encode()).hexdigest() for v in lower.context()[1]],'command':command(output,suite),'cwd':str(output),'environment':environment(output),
        'harness_timeout_seconds':90,'outer_timeout_seconds':180,'manifest_sha256':kani.sha(MANIFEST),'byte_law':law,'control':control,
        'inventory':{h:[o.check() for o in rows] for h,rows in inventory.items()}}

def run(suite,law):
    register();law_audit(law);identity=run_receipt.checkout(ROOT);manifest();before=snapshot();tools=kani.kani_install.capture(kani.TEMP)
    out=directory(suite);staged=files(suite)
    for name,data in staged.items():(out/name).write_bytes(data)
    metadata=declaration(out,suite,identity,tools,staged,law);receipt=run_receipt.write(ROOT,out,metadata)
    print('MINIMA_BULK_RUN',suite,out,flush=True)
    code=recorded_process.run(out,'run',metadata['command'],metadata['environment'],180,description='Minima bulk')
    receipt.verify();require(snapshot()==before,'source changed');verify_stage(out,suite);kani.kani_install.verify(tools,kani.TEMP)
    kani.validate_diagnostics((out/'run.log').read_text());summary=validate_report(json.loads((out/'result.json').read_text()),suite,code);law_audit(law)
    seal=checkpoint_seal.capture(out,kind=PREFIX+'kani',qualification={'suite':suite,'exit':code,'summary':summary},external=law_files(law))
    print('MINIMA_BULK_PASS',suite,out,seal,flush=True);return out,seal

def control_files():
    values=files('linear');text=values['main.rs'].decode();old='let physical = slots.len() as u64 + 1;'
    require(text.count(old)==1,'fresh physical allocation source changed')
    values['main.rs']=text.replace(old,'let physical = slots.len() as u64;').encode();return values

def body_control():
    identity=run_receipt.checkout(ROOT);before=snapshot();tools=kani.kani_install.capture(kani.TEMP);out=directory('body');staged=control_files()
    for name,data in staged.items():(out/name).write_bytes(data)
    data=declaration(out,'linear',identity,tools,staged,None,True);receipt=run_receipt.write(ROOT,out,data)
    try:verify_stage(out,'linear')
    except RuntimeError as e:require(str(e)=='Minima bulk: canonical stage differs','unrelated source rejection')
    else:raise RuntimeError('changed fresh physical allocation admitted')
    receipt.verify();require(snapshot()==before,'control source changed')
    seal=checkpoint_seal.capture(out,kind=PREFIX+'body',qualification={'status':'EXPECTED_SOURCE_REJECTION'})
    print('MINIMA_BULK_BODY_REJECTED',out,seal,flush=True);return out,seal

def audit(output,seal):
    out=Path(output);metadata=json.loads((out/'inputs.json').read_text())
    if metadata.get('native') or 'guard' in metadata or 'guardProducer' in metadata:
        with creusot.cache_lease():return byte_lower.audit(out,seal)
    register();identity=run_receipt.checkout(ROOT);tools=kani.kani_install.capture(kani.TEMP);record=checkpoint_seal.verify(out,seal,factory=identity['factory'],sdk=identity['sdk'],tools=tools)
    suite=metadata['suite'];control=metadata['control'];staged=control_files() if control else files(suite);law=metadata['byte_law']
    require(metadata==declaration(out,suite,identity,tools,staged,law,control),'audited declaration differs')
    require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==v for n,v in staged.items()),'audited stage differs')
    if control:
        require(record['kind']==PREFIX+'body' and record['qualification']=={'status':'EXPECTED_SOURCE_REJECTION'} and record['external']=={},'body qualification differs')
        try:verify_stage(out,'linear')
        except RuntimeError as e:require(str(e)=='Minima bulk: canonical stage differs','wrong body rejection')
        else:raise RuntimeError('changed fresh allocator admitted')
    else:
        law_audit(law);verify_stage(out,suite);code=recorded_process.verify(out,'run',command(out,suite),180,environment(out),description='Minima bulk')
        kani.validate_diagnostics((out/'run.log').read_text());summary=validate_report(json.loads((out/'result.json').read_text()),suite,code)
        require(record['kind']==PREFIX+'kani' and record['qualification']=={'suite':suite,'exit':code,'summary':summary} and record['external']==law_files(law),'formal qualification/dependency differs')
    require(run_receipt.checkout(ROOT)==identity,'audited source changed');checkpoint_seal.verify(out,seal,factory=identity['factory'],sdk=identity['sdk'],tools=tools)
    print('MINIMA_BULK_AUDIT_PASS',suite,control,out,flush=True)

def main():
    os.environ.clear();os.environ.update(byte_lower.minima_wrappers.BASE_ENVIRONMENT)
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('action',choices=('all','audit','body','native',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
    with (kani.TEMP/'.minima-bulk.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if a.action=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs original output and seal');audit(a.output,a.seal_sha256);return
        if a.action=='body':body_control();return
        if a.action=='native':byte_lower.native();return
        law=law_run();outputs=[(Path(v['output']),v['seal']) for v in law.values()]
        outputs.extend(run(s,law) for s in SUITES if a.action=='all' or s==a.action)
        if a.action=='all':outputs.extend([body_control(),byte_lower.native()])
        out=directory('cohort')/'map.json';out.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':[{'output':str(p),'seal_sha256':s} for p,s in outputs]},indent=2)+'\n')
        print('MINIMA_BULK_COHORT',out,kani.sha(out),flush=True)

if __name__=='__main__':
    try:
        with creusot.cache_lease():main()
    except (RuntimeError,ValueError,KeyError,BlockingIOError,subprocess.CalledProcessError) as e:print('Minima bulk refused:',e,file=sys.stderr);sys.exit(1)
