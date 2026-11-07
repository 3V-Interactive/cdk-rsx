#!/usr/bin/env python3
"""Join an actual final slab prefix to the checked physical page-return kernel."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import tomllib
import uuid

import allocator_return as lower
import checkpoint_seal
import creusot
import creusot_report
import kani
import kani_obligations
import native_witness
import run_receipt
import trusted_items
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/final-slab-return'
MANIFEST = Path(__file__).with_suffix('.toml')
EXPECTED = lower.EXPECTED | {
    'release/owned/impl_AllocatorHeap_0/unlink_last_slab_proof/proof.json': 'vc_unlink_last_slab_proof',
    'release/owned/impl_AllocatorHeap_0/release_last_slab_prefix_proof/proof.json': 'vc_release_last_slab_prefix_proof',
    'release/owned/owning_slab_return/proof.json': 'vc_owning_slab_return',
}
SEMANTICS = {
    'wrong-return': 'proof_assert!(source.returned_base != page as *mut u8);',
    'neighbor': 'proof_assert!(neighbor@ != *initial_neighbor);',
}
ERASURES = ('erasure-decrement', 'erasure-unlink')
PREFIX_TARGET = 'proof::release::owned::<impl AllocatorHeap<2, 1>>::release_last_slab_prefix_proof'
SCOPE = ('native64 little-endian ordinary Heap<2,1>; supplied real aligned SlabPageImage owns the '
    'whole page with one typed class0 slab and one live first slot, reserved padding and unissued free '
    'complement; no acquisition-history/global-census theorem; source-exact final live decrement/unlink '
    'prefix composed by an owning caller with the unchanged checked B11 final release_span/unlink/'
    'PageSource collector bodies and complete goal union; sequential same-parent typed/byte loans '
    'preserve initialization and exterior owners, without overlapping live permissions; two native '
    'layout/coherence leaves and fresh fixed-class geometry/mask observations remain explicit TCB; '
    'no general aliasing/provenance, all-class/history, provider construction, Wasm or IC proof')
NATIVE_SENTINEL = b'FINAL_SLAB_NATIVE_OK cases=16 projections=2\n'


def require(ok, message):
    creusot.require(ok, 'Final slab return: ' + message)


def pin():
    return tomllib.loads(MANIFEST.read_text())


def digest(data):
    return hashlib.sha256(data).hexdigest()


def prefix_source(source):
    full = complete_item(source, '    pub unsafe fn release(')
    begin = full.index('            let slab = span_base(')
    dispatch = '                    self.release_span(source, slab.cast(), span_order(class));'
    require(full.count(dispatch) == 1, 'Actual final dispatch changed')
    end = full.index(dispatch)
    selected = full[begin:end]
    require(selected.endswith('                    }\n'), 'Final unlink boundary changed')
    return ('    unsafe fn release_last_slab_prefix(&mut self, pointer:*mut u8,class:usize) {\n'
            + selected + '                }\n            }\n    }\n')


def checked_slab(control=None):
    source = (PROOFS/'creusot/slab_return.rs').read_text()
    if control in SEMANTICS:
        anchor = '    proof_assert!(neighbor@ == *initial_neighbor);'
        require(source.count(anchor) == 1, 'Semantic control anchor changed')
        source = source.replace(anchor, anchor+'\n    '+SEMANTICS[control])
    elif control in ERASURES:
        old, new = {
            'erasure-decrement': (').live -= 1;', ').live -= 2;'),
            'erasure-unlink': ('self.unlink_last_slab_proof(slab, class, ghost!(&mut **own));', '{}'),
        }[control]
        require(source.count(old) == 1, 'Erasure control anchor changed')
        source = source.replace(old, new)
    elif control == 'double-owner':
        anchor = '    let SoleSlab { parent, mut owner } = ticket;'
        require(source.count(anchor) == 1, 'Move control anchor changed')
        source = source.replace(anchor, '    let duplicate = ticket;\n'+anchor)
    else:
        require(control is None, 'Unknown checked source control')
    return source


def audit_source():
    lower.audit_source()
    cfg = pin()
    require(not any(p.is_symlink() for p in (PROOFS,*PROOFS.parents)), 'Symlinked authored source root')
    files = {p.relative_to(PROOFS).as_posix(): p for p in PROOFS.rglob('*') if p.is_file() or p.is_symlink()}
    require(set(files) == set(cfg['files']), 'Complete authored file population changed')
    for name, path in files.items():
        require(run_receipt.regular(path) and creusot.sha(path) == cfg['files'][name], 'Authored input changed: '+name)
    source = lower.PRODUCT.read_text()
    require(digest(prefix_source(source).encode()) == cfg['prefix_sha256'], 'Selected final prefix changed')
    text = (PROOFS/'creusot/slab_projection.rs').read_text()+'\n'+checked_slab()
    require(set(trusted_items.trusted_functions(text)) == set(cfg['trusted']), 'Unreviewed trusted leaf')
    for name, expected in cfg['trusted'].items():
        require(digest(trusted_items.decorated_function(text, name).encode()) == expected,
                'Complete trusted contract/body changed: '+name)
    checked = text
    for name in cfg['trusted']:
        checked = checked.replace(trusted_items.decorated_function(text,name), '')
    checked = re.sub(r'#\[erasure\([^\n]+\)\]', '', checked)
    calls = kani_obligations.tokens(checked)
    unchecked = {'release_span','release_final','release_pages','allocate_pages','unlink_slab',
                 'slots','span_order','span_base','stride','span_bytes','page_base','largest_order'}
    require(not any(t.text in unchecked and i+1<len(calls) and calls[i+1].text=='('
                    for i,t in enumerate(calls)), 'Unchecked original allocator call')
    words = set(kani_obligations.normalized(text))
    require(not words & {'assume','admit','conjure','extern_spec','ignore','external_body'}, 'Unchecked premise/body exclusion')
    for original, imported in (('slots','slots_import'),('span_order','span_order_import'),('span_base','span_base_import')):
        require(kani_obligations.normalized(creusot.function_body(text, imported)) ==
                kani_obligations.normalized(creusot.function_body(source, original)), 'Native import body differs: '+original)
    declared = {name+'::'+fn for name in ('slab_projection.rs','slab_return.rs')
        for fn in re.findall(r'\bfn\s+(\w+)\s*[<(]', (PROOFS/'creusot'/name).read_text())}
    require(declared == set(cfg['authored']), 'Authored helper/function population changed')
    for item, count in cfg['authored'].items():
        filename, name = item.split('::')
        tokens = kani_obligations.function_tokens((PROOFS/'creusot'/filename).read_text(), name)
        found = sum(t.text in ('assert','assert_eq','assert_ne','proof_assert') and i+1<len(tokens)
                    and tokens[i+1].text=='!' for i,t in enumerate(tokens))
        require(found == count, 'Authored semantic assertion population changed: '+item)


def proof_files(control=None):
    files = lower.proof_files()
    source = lower.PRODUCT.read_text()
    constants = re.findall(r'(?m)^const SLAB_HEADER:[^;]+;', source)
    require(len(constants) == 1, 'Slab header constant changed')
    extra = '\n#[trusted]\n#[constant(eval)]\n'+constants[0]+'\n'
    for name in ('stride','span_bytes','span_order','slots','span_base'):
        extra += '#[trusted]\n'+complete_item(source, 'fn '+name+'(')+'\n'
    extra += (PROOFS/'slab_layout.rs').read_text()+'\n'
    unlink = complete_item(source, '    unsafe fn unlink_slab(')
    renamed = unlink.replace('self.partial[','self.partial_heads[')
    require(renamed.replace('self.partial_heads[','self.partial[') == unlink, 'Partial-head alpha rename changed')
    extra += 'impl Heap {\n#[trusted]\n'+renamed+'\n#[trusted]\n'+prefix_source(source)+'\n}\n'
    root = files['src/lib.rs'].decode()
    anchor = '#[path="buddy.rs"] mod proof;'
    require(root.count(anchor) == 1, 'Lower producer module anchor changed')
    files['src/lib.rs'] = root.replace(anchor, extra+'\n'+anchor).encode()
    files['src/return.rs'] += b'\n'+(PROOFS/'creusot/slab_projection.rs').read_bytes()+b'\n'+checked_slab(control).encode()
    return files


def kani_files():
    return {'main.rs': b'extern crate core;\nmod allocation;\nmod transient;\nfn main(){}\n',
        'allocation.rs': (kani.PLATFORM/'allocation.rs').read_bytes(),
        'transient.rs': lower.PRODUCT.read_bytes()+b'\n'+(PROOFS/'slab_layout.rs').read_bytes()
            +b'\nmod proofs {include!('+json.dumps(str(PROOFS/'origin.rs')).encode()+b');}\n'}


def native_files():
    return {'main.rs': b'extern crate core;\nmod allocation;\nmod transient;\nfn main(){transient::slab_native::run();}\n',
        'allocation.rs': (kani.PLATFORM/'allocation.rs').read_bytes(),
        'transient.rs': lower.PRODUCT.read_bytes()+b'\n'+(PROOFS/'slab_layout.rs').read_bytes()
            +b'\npub mod slab_native {\n'+(PROOFS/'native.rs').read_bytes()+b'\n}\n'}


def canonical(suite):
    if suite.startswith('origin'): return kani_files()
    if suite == 'native': return native_files()
    return proof_files(None if suite in ('positive','body-control') else suite)


def stage(output, suite):
    files = canonical(suite)
    for name, data in files.items():
        path=output/name; path.parent.mkdir(parents=True,exist_ok=True); path.write_bytes(data)
    return {name: digest(data) for name,data in files.items()}


def verify_stage(output, suite):
    require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data
                for name,data in canonical(suite).items()), 'Canonical final-slab stage differs')
    if (output/'src').is_dir():
        require({p.relative_to(output).as_posix() for p in (output/'src').rglob('*') if p.is_file() or p.is_symlink()}
                == {name for name in canonical(suite) if name.startswith('src/')}, 'Unexpected staged Rust population')


def inputs():
    return list(dict.fromkeys([*lower.inputs(), MANIFEST, *sorted(PROOFS.rglob('*.rs'))]))


def snapshot():
    return {str(p.relative_to(ROOT)):creusot.sha(p) for p in inputs()}


def directory(label):
    output=kani.TEMP/('final-slab-return-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8])
    output.mkdir(); return output


def kind(suite):
    return 'kani' if suite.startswith('origin') else 'native' if suite=='native' else 'creusot'


def commands(output, suite):
    if suite.startswith('origin'):
        name='origin_negative' if suite=='origin-negative' else 'origin'
        return [list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options',
            '--harness-timeout','90s','--export-json',output/'report.json','--exact','--harness','transient::proofs::'+name,
            '--jobs','1','--output-format','terse']))]
    selected='erasure-count' if suite in ERASURES else 'double-owner' if suite=='double-owner' else None
    return lower.planned_commands(output,kind(suite),selected)


def origin_manifest(suite):
    filename='final-slab-return/origin.rs'; key='final-slab-'+suite
    name='origin_negative' if suite=='origin-negative' else 'origin'
    return key, {'files':{filename:pin()['files']['origin.rs'],
        'final-slab-return/slab_layout.rs':pin()['files']['slab_layout.rs']},
        'suites':{key:{'transient::proofs::'+name:[filename+'::geometry_and_origin',filename+'::'+name]}}}


def validate_origin(output, suite, code):
    key, manifest=origin_manifest(suite); name='origin_negative' if suite=='origin-negative' else 'origin'
    kani.EXPECTED_HARNESSES[key]={'transient::proofs::'+name}
    if suite=='origin-negative': kani.NEGATIVE_CONTROLS[key]='NEGATIVE_CONTROL_LAST_SLAB_ORIGIN'
    return kani.validate_run(output,key,code,manifest=manifest)


def move_rejection(output, code):
    log=creusot.diagnostic_text((output/'translate.log').read_text())
    require(code==1 and re.findall(r'error\[([A-Z][0-9]+)\]',log)==['E0382']
            and 'use of moved value: `ticket.owner`' in log,'Owner duplication rejected for an unrelated reason')
    errors=re.findall(r'^(?:error(?:\[[^]]+\])?:|Error:).*$',log,re.M)
    require(len(errors)==3 and errors[0]=='error[E0382]: use of moved value: `ticket.owner`'
            and creusot.one_error_compiler_summary(errors[1]) and errors[2]=='Error: Compilation failed','Owner diagnostic population differs')
    source=canonical('double-owner')['src/return.rs'].decode();start=source.index('let SoleSlab { parent, mut owner } = ticket;');place=source.index('mut owner',start)
    line=source.count('\n',0,place)+1;column=place-source.rfind('\n',0,place)
    require(re.search(r'error\[E0382\]: use of moved value: `ticket\.owner`\n\s*--> src/return\.rs:'+str(line)+':'+str(column)+r'\n',log) is not None,'Move diagnostic leaves designated capability')
    creusot.require_no_fatal_diagnostics(log,errors)


def dependency_roles(origins):
    require(set(origins)=={'lower-positive','lower-negative','slab-positive','slab-negative'},'Fresh lower and slab origin pairs required')
    for name,ticket in origins.items():
        require(set(ticket)=={'output','seal'},'Origin ticket shape differs')
        output=Path(ticket['output'])
        if name.startswith('lower'):
            value=lower.audit(output,ticket['seal'])
            require(value['kind']=='kani' and bool(value['control'])==name.endswith('negative'),'Lower origin role differs')
        else:
            record=audit(output,ticket['seal'])
            require(record['qualification']['suite']==('origin-negative' if name.endswith('negative') else 'origin'),'Slab origin role differs')


def declaration(output, suite, origins, staged):
    return {**run_receipt.checkout(ROOT),'sources':snapshot(),'staged':staged,'binaries':lower.tools_identity(),
        'scope':SCOPE,'suite':suite,'origins':origins,'commands':commands(output,suite) if suite!='body-control' else [],
        'environment':lower.environment_record(lower.selected_environment(kind(suite),output)),
        'target':kani.PIN['target'],'cwd':str(output),'harness_timeout_seconds':90}


def run(suite, origins=None):
    audit_source(); origins={} if origins is None else origins
    output=directory(suite); staged=stage(output,suite);data=declaration(output,suite,origins,staged)
    receipt=run_receipt.write(ROOT,output,data)
    def unchanged():
        receipt.verify(); audit_source(); verify_stage(output,suite)
        require(data==declaration(output,suite,origins,staged),'Source/tool/profile declaration changed')
    events=[];env=lower.selected_environment(kind(suite),output)
    print('FINAL_SLAB_RUN',suite,output,flush=True);unchanged()
    if suite.startswith('origin'):
        key, manifest=origin_manifest(suite);name='origin_negative' if suite=='origin-negative' else 'origin'
        kani_obligations.required(key,{'transient::proofs::'+name},manifest=manifest)
        events.append(lower.execute(output,data['commands'][0],env,'run',unchanged))
        (output/'result.json').write_bytes((output/'report.json').read_bytes())
        summary=validate_origin(output,suite,events[0]['exit'])
    elif suite=='native':
        compiler=native_witness.compiler_identity()
        events.append(lower.execute(output,data['commands'][0],env,'compile',unchanged));require(events[0]['exit']==0,'Native build failed')
        binary=native_witness.executable_hash(output/'witness')
        events.append(lower.execute(output,data['commands'][1],env,'native',unchanged))
        require(events[1]['exit']==0 and (output/'native.log').read_bytes()==NATIVE_SENTINEL,'Native owning/neighbor/layout witness failed')
        require(compiler==native_witness.compiler_identity() and binary==native_witness.executable_hash(output/'witness'),'Native compiler/artifact drift')
        summary={'status':'FINITE_NATIVE_PASS','cases':16,'projections':2,'compiler':compiler,'binary_sha256':binary}
    else:
        dependency_roles(origins)
        events.append(lower.execute(output,data['commands'][0],env,'translate',unchanged));code=events[0]['exit']
        if suite in ERASURES:
            creusot.require_erasure_rejection((output/'translate.log').read_text(),code,PREFIX_TARGET)
            summary={'status':'EXPECTED_ERASURE_REJECTION'}
        elif suite=='double-owner':
            move_rejection(output,code);summary={'status':'EXPECTED_OWNER_MOVE_REJECTION'}
        else:
            require(code==0,'Strict translation failed');creusot.require_no_fatal_diagnostics((output/'translate.log').read_text(),())
            root=output/'verif/page_pool_creusot_rlib'
            inventory=creusot_report.goal_inventory(root/'proof',EXPECTED,creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],
                config=creusot.TOOL/'creusot_why3.conf',cwd=output,env=env,output_dir=output/'goal-inventory',translation_root=root,original_source_goals=lower.ORIGINALS)
            lower.printed_inventory(output,inventory);unchanged()
            events.append(lower.execute(output,data['commands'][1],env,'prove',unchanged));inventory.verify()
            summary=validate_proof(output,suite,events[1]['exit'],inventory)
    unchanged();qualification={'suite':suite,'summary':summary,'events':events}
    external={str(Path(t['output'])/checkpoint_seal.NAME):t['seal'] for t in origins.values()}
    seal=checkpoint_seal.capture(output,kind='final-slab-return-'+suite,qualification=qualification,external=external)
    audit(output,seal);print('FINAL_SLAB_PASS',suite,output,seal,flush=True)
    return {'output':str(output),'seal':seal}


def validate_proof(output, suite, code, inventory):
    root=output/'verif/page_pool_creusot_rlib/proof';log=(output/'prove.log').read_text()
    if suite in SEMANTICS:
        creusot.require_logical_rejection(log,code,'vc_owning_slab_return')
        return creusot_report.validate_negative_directory(root,inventory,EXPECTED,'release/owned/owning_slab_return/proof.json')
    require(suite=='positive' and code==0,'Unexpected proof failure/control');creusot.require_no_fatal_diagnostics(log,())
    return creusot_report.validate_directory(root,inventory,expected=EXPECTED)


def body_control():
    audit_source();output=directory('body-control');files=canonical('body-control')
    needle=b'(*slab).live -= 1;';require(files['src/lib.rs'].count(needle)==1,'Raw source mutation anchor changed')
    files['src/lib.rs']=files['src/lib.rs'].replace(needle,b'(*slab).live -= 2;')
    for name,data in files.items():p=output/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    staged={name:digest(data) for name,data in files.items()};data=declaration(output,'body-control',{},staged)
    receipt=run_receipt.write(ROOT,output,data)
    try:verify_stage(output,'body-control')
    except RuntimeError as error:require(str(error)=='Final slab return: Canonical final-slab stage differs','Unrelated source rejection')
    else:raise RuntimeError('Changed final-slab decrement admitted')
    receipt.verify();qualification={'suite':'body-control','summary':{'status':'EXPECTED_CANONICAL_SOURCE_REJECTION'},'events':[]}
    seal=checkpoint_seal.capture(output,kind='final-slab-return-body-control',qualification=qualification)
    audit(output,seal);print('FINAL_SLAB_BODY_REJECTED',output,seal,flush=True);return {'output':str(output),'seal':seal}


def audit(output, seal):
    output=Path(output);data=json.loads((output/'inputs.json').read_text())
    if data.get('scope')==lower.SCOPE:return lower.audit(output,seal)
    audit_source();suite=data['suite'];require(suite in ('origin','origin-negative','native','positive',*SEMANTICS,*ERASURES,'double-owner','body-control'),'Unknown sealed suite')
    record=checkpoint_seal.verify(output,seal,factory=data['factory'],sdk=data['sdk'],tools=data['binaries'])
    require(record['kind']=='final-slab-return-'+suite and data==declaration(output,suite,data['origins'],data['staged']),'Source/tool/profile declaration drift')
    require(record['external']=={str(Path(t['output'])/checkpoint_seal.NAME):t['seal'] for t in data['origins'].values()},'Dependency-seal closure drift')
    qualification=record['qualification'];require(qualification['suite']==suite,'Wrong qualification suite')
    events=qualification['events'];require([e['command'] for e in events]==data['commands'],'Recorded command population drift')
    for event in events:
        require(set(event)=={'phase','command','cwd','exit','logSha256'} and event['cwd']==str(output) and type(event['exit']) is int
                and event['logSha256']==creusot.sha(output/(event['phase']+'.log')),'Actual process/log drift')
    if suite=='body-control':
        expected=canonical(suite);expected['src/lib.rs']=expected['src/lib.rs'].replace(b'(*slab).live -= 1;',b'(*slab).live -= 2;')
        require(all(run_receipt.regular(output/n) and (output/n).read_bytes()==b for n,b in expected.items()),'Source-control bytes drift')
        require(data['staged']=={n:digest(b) for n,b in expected.items()},'Source-control complete stage declaration drift')
        summary={'status':'EXPECTED_CANONICAL_SOURCE_REJECTION'}
    else:
        verify_stage(output,suite)
        require(data['staged']=={n:digest(b) for n,b in canonical(suite).items()},'Canonical complete stage declaration drift')
        if suite.startswith('origin'):
            require(len(events)==1 and events[0]['phase']=='run' and (output/'report.json').read_bytes()==(output/'result.json').read_bytes(),'Origin process/report drift')
            summary=validate_origin(output,suite,events[0]['exit'])
        elif suite=='native':
            require([e['phase'] for e in events]==['compile','native'] and all(e['exit']==0 for e in events) and (output/'native.log').read_bytes()==NATIVE_SENTINEL,'Native process/outcome drift')
            summary={'status':'FINITE_NATIVE_PASS','cases':16,'projections':2,'compiler':native_witness.compiler_identity(),'binary_sha256':native_witness.executable_hash(output/'witness')}
        else:
            dependency_roles(data['origins']);require(events[0]['phase']=='translate','Translation event absent')
            if suite in ERASURES:
                require(len(events)==1,'Unexpected erasure process');creusot.require_erasure_rejection((output/'translate.log').read_text(),events[0]['exit'],PREFIX_TARGET);summary={'status':'EXPECTED_ERASURE_REJECTION'}
            elif suite=='double-owner':
                require(len(events)==1,'Unexpected move process');move_rejection(output,events[0]['exit']);summary={'status':'EXPECTED_OWNER_MOVE_REJECTION'}
            else:
                require([e['phase'] for e in events]==['translate','prove'] and events[0]['exit']==0,'Proof process/exit drift')
                summary=validate_proof(output,suite,events[1]['exit'],lower.load_inventory(output,expected=EXPECTED))
    require(qualification=={'suite':suite,'summary':summary,'events':events},'Qualification summary drift')
    require(data==declaration(output,suite,data['origins'],data['staged']),'Audit source/tool drift')
    checkpoint_seal.verify(output,seal,factory=data['factory'],sdk=data['sdk'],tools=data['binaries'])
    print('FINAL_SLAB_AUDIT_PASS',suite,output,flush=True);return record


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('all','origin','origin-negative','native','positive','audit','body-control',*SEMANTICS,*ERASURES,'double-owner'))
    parser.add_argument('--output',type=Path);parser.add_argument('--seal-sha256');args=parser.parse_args()
    with (kani.TEMP/'.final-slab-return.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.action=='audit':
            require(args.output is not None and args.seal_sha256 is not None,'Original output and reviewed seal required');audit(args.output,args.seal_sha256);return
        tickets={}
        if args.action in ('all','origin','origin-negative','positive',*SEMANTICS,*ERASURES,'double-owner'):
            for name,control in (('lower-positive',None),('lower-negative','negative')):tickets[name]=lower.run('kani',control)
            tickets['slab-positive']=run('origin');tickets['slab-negative']=run('origin-negative')
        if args.action in ('all','native'):tickets['native']=run('native')
        origins={name:ticket for name,ticket in tickets.items() if name in ('lower-positive','lower-negative','slab-positive','slab-negative')}
        if args.action=='all':
            for suite in ('positive',*SEMANTICS,*ERASURES,'double-owner'):tickets[suite]=run(suite,origins)
            tickets['body-control']=body_control()
        elif args.action=='body-control':tickets['body-control']=body_control()
        elif args.action not in ('native','origin','origin-negative'):tickets[args.action]=run(args.action,origins)
        output=directory('cohort');path=output/'map.json';path.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':tickets},indent=2)+'\n')
        print('FINAL_SLAB_COHORT',path,creusot.sha(path),flush=True)


if __name__=='__main__':
    try:
        with creusot.cache_lease(): main()
    except (RuntimeError,ValueError,KeyError,OSError,subprocess.CalledProcessError,BlockingIOError) as error:
        print('Final slab return refused:',error,file=sys.stderr);sys.exit(1)
