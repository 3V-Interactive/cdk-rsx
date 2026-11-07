#!/usr/bin/env python3
"""Generic packed geometry and consuming tree-publication resource transitions."""
import native_sdk
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import tempfile
import tomllib
import uuid

import checkpoint_seal
import creusot
import creusot_report
import run_receipt
from provider_resource import complete_item

ROOT=creusot.ROOT
PROOFS=ROOT/'verification/proofs/tree-publication'
PRODUCT=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/map.rs'
PIN=Path(__file__).with_suffix('.toml')
METHODS=('children_at','encoded_size','key_offset','value_offset','empty_encoded','copy_entry','copy_child','truncate_encoded','open_entry','write_encoded','allocate_encoded','place_promotion','split_overflow')
BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'


def require(condition,message):
    creusot.require(condition,'Tree publication: '+message)


def digest(text):return hashlib.sha256(text.encode()).hexdigest()


def pin():return tomllib.loads(PIN.read_text())


def source_items():
    source=PRODUCT.read_text();cfg=pin()
    require(creusot.sha(PRODUCT)==cfg['product_sha256'],'production source changed')
    items={name:complete_item(source,'fn '+name+'(') for name in METHODS}
    items['node']=complete_item(source,'struct EncodedNode {')
    items['promotion']=complete_item(source,'struct Promotion {')
    start=source.index('    const CAPACITY: usize =')
    end=source.index('    const DEGREE:',start)
    items['capacity']=source[start:end]
    start=source.index('    const DEGREE: usize =');end=source.index(';',start)+1
    items['degree']=source[start:end]
    start=source.index('    const NODE_SIZE: usize =');end=source.index(';',start)+1
    items['node_size']=source[start:end]
    items['carrier']=complete_item(source,'pub struct Map<K: HylixValue, V: HylixValue> {')
    start=source.index('        let promoted = promotion.expect("a split above the original root needs a new root");')
    end=source.index('\n    }',start)
    items['publication']=source[start:end]
    require({n:digest(body) for n,body in items.items()}==cfg['fragments'],'selected source changed')
    return items


def normalized(name,body):
    transformed=body.replace('fn '+name+'(','fn '+name+'(&self, ',1)
    if '&mut dyn Storage' in transformed:
        transformed=transformed.replace('&mut dyn Storage','&mut impl Storage')
    transformed=transformed.replace('K::SIZE','self.key_bytes').replace('V::SIZE','self.value_bytes')
    transformed=transformed.replace('Block::SIZE','16usize')
    for old,new in (('CAPACITY','capacity'),('DEGREE','degree'),('NODE_SIZE','node_bytes')):
        transformed=transformed.replace('Self::'+old,'self.'+new)
    for helper in METHODS:transformed=transformed.replace('Self::'+helper+'(','self.'+helper+'(')
    restored=transformed.replace('fn '+name+'(&self, ','fn '+name+'(',1).replace('&mut impl Storage','&mut dyn Storage')
    for helper in METHODS:restored=restored.replace('self.'+helper+'(','Self::'+helper+'(')
    for old,new in reversed((('CAPACITY','capacity'),('DEGREE','degree'),('NODE_SIZE','node_bytes'))):
        restored=restored.replace('self.'+new,'Self::'+old)
    restored=restored.replace('16usize','Block::SIZE').replace('self.value_bytes','V::SIZE').replace('self.key_bytes','K::SIZE')
    require(restored==body,'geometry parameterization not reversible')
    return transformed


def capacity_source():
    original=source_items()['capacity']
    body=original[original.index('{')+1:original.rindex('}')]
    selected=body.replace('K::SIZE','key_bytes').replace('V::SIZE','value_bytes').replace('Block::SIZE','16usize')
    return 'fn capacity_source(key_bytes:usize,value_bytes:usize)->usize {\n'+selected+'}\n'


def publication_source():
    body=source_items()['publication']
    selected=body.replace('Block::SIZE','16usize')
    for helper in METHODS:selected=selected.replace('Self::'+helper+'(','layout.'+helper+'(')
    restored=selected.replace('16usize','Block::SIZE')
    for helper in METHODS:restored=restored.replace('layout.'+helper+'(','Self::'+helper+'(')
    require(restored==body,'root publication projection not reversible')
    return 'fn publish_root(&mut self,storage:&mut impl Storage,layout:&Layout,promotion:Option<Promotion>,len:u64)->Result<Option<()>> {\n'+selected+'\n}\n'


def carrier_source():
    original=source_items()['carrier'];head='pub struct Map<K: HylixValue, V: HylixValue>';marker='    marker: PhantomData<fn() -> (K, V)>,'
    require(original.count(head)==1 and original.count(marker)==1,'map carrier projection changed')
    result=original.replace(head,'struct Tree').replace(marker+'\n','')
    require(result.replace('struct Tree',head).replace('\n}','\n'+marker+'\n}',1)==original,'carrier projection is not reversible')
    return result


def geometry_expression(name):
    original=source_items()[name].split('=',1)[1].rsplit(';',1)[0]
    result=original.replace('Self::CAPACITY','capacity').replace('K::SIZE','key_bytes').replace('V::SIZE','value_bytes').replace('Block::SIZE','16usize')
    require(result.replace('16usize','Block::SIZE').replace('value_bytes','V::SIZE').replace('key_bytes','K::SIZE').replace('capacity','Self::CAPACITY')==original,'geometry expression projection changed')
    return result


def sources(suite='proof'):
    items=source_items()
    spec=tomllib.loads((PROOFS/'contracts.toml').read_text())['methods']
    require(set(spec)==set(METHODS),'method contract scope changed')
    originals={n:normalized(n,items[n]) for n in METHODS}
    constants='\n'.join(line for line in PRODUCT.read_text().splitlines() if line.startswith(('const NODE_HEADER:','const TARGET_NODE:')))
    layout='struct Layout {key_bytes:usize,value_bytes:usize,capacity:usize,degree:usize,node_bytes:usize}\n'
    root='#![allow(dead_code,unused_imports)]\n#![recursion_limit="512"]\n#![feature(allocator_api)]\n#![deny(creusot::contractless_external_function)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\nuse creusot_std::prelude::*;\n'+constants+'\n'+items['node']+'\n'+items['promotion']+'\n'+layout+'\n#[trusted]\n'+capacity_source()+'\nmod storage;use storage::*;\nimpl Layout {\n'
    root+='\n'.join('#[trusted]\n'+body for body in originals.values())+'\n}\n'+carrier_source()+'\nimpl Tree {#[trusted]\n'+publication_source()+'}\nmod laws;mod proof;mod resources;\n'
    proof=(PROOFS/'logic.rs').read_text()+'\n'+'''#[erasure(super::capacity_source)]
#[requires(key_bytes@+value_bytes@+16<=18446744073709551615)]
#[ensures(result@==cap_math(key_bytes@,value_bytes@) && 3<=result@ && result@<=31 && result@%2==1)]
'''+capacity_source().replace('fn capacity_source(','fn capacity_checked(',1)+'\n'+'''#[requires(widths(key_bytes,value_bytes))]
#[ensures(valid(result) && result.key_bytes==key_bytes && result.value_bytes==value_bytes)]
fn layout(key_bytes:usize,value_bytes:usize)->Layout {
    let capacity=capacity_checked(key_bytes,value_bytes);
    let degree=DEGREE_SOURCE;
    let node_bytes=NODE_SIZE_SOURCE;
    Layout{key_bytes,value_bytes,capacity,degree,node_bytes}
}
impl Layout {
'''
    for n,body in originals.items():
        checked=body.replace('fn '+n+'(','fn '+n+'_checked(',1)
        for helper in METHODS:checked=checked.replace('self.'+helper+'(','self.'+helper+'_checked(')
        if n=='copy_entry':
            checked=checked.replace('{\n','{\n    proof_assert!({multiply_order(to@+1,target.count@,self.key_bytes@); (to@+1)*self.key_bytes@<=target.count@*self.key_bytes@});\n',1)
            for width in ('key_bytes','value_bytes'):
                anchor='            .copy_from_slice(&source.bytes[source_at..source_at + self.'+width+']);'
                require(checked.count(anchor)==1,'generic copy slice anchor changed')
                checked=checked.replace(anchor,anchor+'\n        ghost! {copied_slice_points(snapshot!(target.bytes@),snapshot!(source.bytes@),target_at,source_at,self.'+width+');};')
        if n=='place_promotion':
            key_copy='node.bytes[at..at + self.key_bytes].copy_from_slice(&promoted.entry[..self.key_bytes]);'
            val_copy='node.bytes[at..at + self.value_bytes].copy_from_slice(&promoted.entry[self.key_bytes..]);'
            child_copy='promoted.right.encode(&mut node.bytes[at..at + 16usize]);'
            for anchor,src,offset,width in ((key_copy,'promoted.entry@','0usize','self.key_bytes'),(val_copy,'promoted.entry@','self.key_bytes','self.value_bytes'),(child_copy,'promoted.right@','0usize','16usize')):
                require(checked.count(anchor)==1,'promotion copy anchor changed')
                checked=checked.replace(anchor,anchor+'\n    ghost! {copied_slice_points(snapshot!(node.bytes@),snapshot!('+src+'),at,'+offset+','+width+');};')
        if n=='split_overflow':
            checked=checked.replace('{\n','{\n    let before=snapshot!(left);\n',1)
            pieces=(
                ('            &left.bytes[self.key_offset_checked(middle + 1)..self.key_offset_checked(left.count)],\n        );','right.bytes@','left.bytes@','NODE_HEADER','NODE_HEADER+(middle+1)*self.key_bytes','right_count*self.key_bytes'),
                ('            .copy_from_slice(&left.bytes[from..from + right_count * self.value_bytes]);','right.bytes@','left.bytes@','to','from','right_count*self.value_bytes'),
                ('            right.bytes[to..].copy_from_slice(&left.bytes[from..]);','right.bytes@','left.bytes@','to','from','(right_count+1)*16usize'),
                ('        entry[..self.key_bytes].copy_from_slice(&left.bytes[from..from + self.key_bytes]);','entry@','left.bytes@','0usize','from','self.key_bytes'),
                ('        entry[self.key_bytes..].copy_from_slice(&left.bytes[from..from + self.value_bytes]);','entry@','left.bytes@','self.key_bytes','from','self.value_bytes'))
            for anchor,dest,src,a,b,length in pieces:
                require(checked.count(anchor)==1,'split image copy anchor changed')
                checked=checked.replace(anchor,anchor+'\n        ghost! {copied_slice_points(snapshot!('+dest+'),snapshot!('+src+'),'+a+','+b+','+length+');};')
            anchor='        let right = self.allocate_encoded_checked(storage, &right)?;'
            checked=checked.replace(anchor,'        proof_assert!(row_slice(*self,right.bytes@,right_count@,*before,middle@+1));\n        let right_node=snapshot!(right);\n'+anchor+'\n        proof_assert!(block!=right);\n        proof_assert!({prefix_node(*self,*right_node,storage.image().get(right).unwrap_logic());saved_shape(*self,storage.image().get(right).unwrap_logic(),right_count@,right_node.leaf) && row_slice(*self,storage.image().get(right).unwrap_logic(),right_count@,*right_node,0)});\n        proof_assert!({compose_rows(*self,storage.image().get(right).unwrap_logic(),*right_node,*before,middle@+1);row_slice(*self,storage.image().get(right).unwrap_logic(),right_count@,*before,middle@+1)});')
            anchor='        self.truncate_encoded_checked(&mut left, middle);'
            checked=checked.replace(anchor,anchor+'\n        proof_assert!(row_slice(*self,left.bytes@,middle@,*before,0));')
            anchor='        self.write_encoded_checked(storage, block, &left)?;'
            checked=checked.replace(anchor,anchor+'\n        proof_assert!(storage.image().get(block).unwrap_logic().subsequence(0,left.bytes@.len()).ext_eq(left.bytes@));\n        proof_assert!({prefix_node(*self,left,storage.image().get(block).unwrap_logic());saved_shape(*self,storage.image().get(block).unwrap_logic(),left.count@,left.leaf) && row_slice(*self,storage.image().get(block).unwrap_logic(),left.count@,left,0)});\n        proof_assert!({compose_rows(*self,storage.image().get(block).unwrap_logic(),left,*before,0);row_slice(*self,storage.image().get(block).unwrap_logic(),middle@,*before,0)});\n        proof_assert!(saved_shape(*self,storage.image().get(right).unwrap_logic(),right_count@,left.leaf));\n        proof_assert!(row_slice(*self,storage.image().get(block).unwrap_logic(),middle@,*before,0));\n        proof_assert!(row_slice(*self,storage.image().get(right).unwrap_logic(),right_count@,*before,middle@+1));')
        proof+='#[erasure(super::Layout::'+n+')]\n'+spec[n]+checked+'\n'
    proof=proof.replace('DEGREE_SOURCE',geometry_expression('degree')).replace('NODE_SIZE_SOURCE',geometry_expression('node_size'))
    publication=publication_source().replace('fn publish_root(','fn publish_root_checked(',1)
    for helper in METHODS:publication=publication.replace('layout.'+helper+'(','layout.'+helper+'_checked(')
    publication=publication.replace('            .encode(&mut root.bytes[NODE_HEADER..NODE_HEADER + 16usize]);','            .encode(&mut root.bytes[NODE_HEADER..NODE_HEADER + 16usize]);\n        ghost! {copied_slice_points(snapshot!(root.bytes@),snapshot!(self.root@),NODE_HEADER,0usize,16usize);};')
    publication=publication.replace('        self.root = layout.allocate_encoded_checked(storage, &root)?;','        self.root = layout.allocate_encoded_checked(storage, &root)?;\n        proof_assert!({prefix_points(root.bytes@,storage.image().get(self.root).unwrap_logic());true});')
    proof+='}\nimpl Tree {\n#[erasure(super::Tree::publish_root)]\n'+(PROOFS/'publication.rs').read_text()+publication+'}\n#[path="owners.rs"] mod owners;\n#[path="witness.rs"] mod witness;\n'
    owners=(PROOFS/'owners.rs').read_text();witness=(PROOFS/'witness.rs').read_text()
    if suite=='entry-negative':witness=witness.replace('#[ensures(result==(3u8,4u8,4u64))]','#[ensures(result==(3u8,4u8,4u64))]\n#[ensures(result.0==0u8)]')
    elif suite=='root-negative':witness=witness.replace('#[ensures(result==(3u8,4u8,4u64))]','#[ensures(result==(3u8,4u8,4u64))]\n#[ensures(result.2==3u64)]')
    elif suite=='owner-negative':owners=owners.replace('fn reachable_existing_owner_publication()->(','#[ensures((*result.1).1@.contains(11u64))]\nfn reachable_existing_owner_publication()->(',1)
    elif suite=='split-erasure':proof=proof.replace('let middle = self.degree;','let middle = self.degree - 1;',1)
    elif suite=='root-erasure':proof=proof.replace('self.len = len;','self.len = len + 1;',1)
    else:require(suite=='proof','unknown proof suite')
    return {'src/lib.rs':root.encode(),'src/proof.rs':proof.encode(),'src/laws.rs':(PROOFS/'stdlib.rs').read_bytes(),'src/storage.rs':(PROOFS/'storage.rs').read_bytes(),'src/resources.rs':(PROOFS/'resources.rs').read_bytes(),'src/owners.rs':owners.encode(),'src/witness.rs':witness.encode(),
        **{n:(creusot.PROOF_DIR/n).read_bytes() for n in ('Cargo.toml','Cargo.lock','why3find.json')}}


def stage(output,suite='proof'):
    files=sources(suite)
    for n,data in files.items():
        p=output/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
    return {n:creusot.sha(output/n) for n in files}


def environment(output):
    identity=creusot.TOOL.resolve().name
    return {'PATH':str(creusot.TOOL/'bin')+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC',
        'RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1','CARGO_NET_OFFLINE':'true',
        'CARGO_HOME':str(creusot.INSTALL/'cargo-home'),'CARGO_TARGET_DIR':str(creusot.INSTALL/'targets'/identity),
        'XDG_CACHE_HOME':str(creusot.INSTALL/'cache'/identity),'XDG_CONFIG_HOME':str(creusot.INSTALL/'config')}

SCOPE=('native64 little-endian; reversible width-parameterization of actual Hylix packed methods and actual final root-publication tail; '
    'admissible arbitrary key/value widths, including zero; conditional byte Storage/Block codec/std laws; '
    'supplied complete same-origin Excl-map logical owner interpretation and exterior frame; '
    'no physical codec/Arena authority, allocator refinement, arbitrary insertion/removal history, rotations/merge/collapse ownership or IC rollback theorem')
SUITES=('proof','entry-negative','owner-negative','root-negative','split-erasure','root-erasure')
ERASURES={'split-erasure':'proof::<impl Layout>::split_overflow_checked','root-erasure':'proof::<impl Tree>::publish_root_checked'}
NEGATIVES={'entry-negative':('proof/witness/reachable_zero_value_root/proof.json','vc_reachable_zero_value_root'),
    'root-negative':('proof/witness/reachable_zero_value_root/proof.json','vc_reachable_zero_value_root'),
    'owner-negative':('proof/owners/reachable_existing_owner_publication/proof.json','vc_reachable_existing_owner_publication')}
PROFILE={'why3_seconds':5.0,'why3_depth':6,'jobs':4,'process_timeout':None,'safety':'default'}


def inputs():
    helpers=[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]
    sdk=subprocess.check_output(['git','-C',str(ROOT/'cdk-rsx'),'ls-files'],text=True).splitlines()
    return list(dict.fromkeys([PRODUCT,*helpers,*[p for p in PROOFS.rglob('*') if p.is_file()],
        ROOT/'tools/env.sh',*[ROOT/'cdk-rsx'/n for n in sdk],
        *[creusot.PROOF_DIR/n for n in ('Cargo.toml','Cargo.lock','why3find.json')]]))


def snapshot():
    paths=inputs()
    require(all(run_receipt.regular(p) and all(not parent.is_symlink() for parent in p.parents
        if parent==ROOT or ROOT in parent.parents) for p in paths),'nonregular authored source or source parent')
    return {str(p.relative_to(ROOT)):creusot.sha(p) for p in paths}


def audit_proofs():
    files={p.relative_to(PROOFS).as_posix():creusot.sha(p) for p in PROOFS.rglob('*') if p.is_file()}
    require(files==pin()['proof_files'],'proof source changed without pin review')
    settings=json.loads((creusot.PROOF_DIR/'why3find.json').read_text())
    require(settings['time']==5.0 and settings['depth']==6,'normal prover budgets changed')
    for p in PROOFS.glob('*.rs'):
        if p.name=='stdlib.rs':continue
        code='\n'.join(line for line in p.read_text().splitlines() if not line.lstrip().startswith('//'))
        require(not re.search(r'\b(?:trusted|ignore|assume|conjure|external_body|extern_spec|unsafe)\b',code),'unchecked authored proof')


def cargo_configs(output,env):
    # Cargo searches the project, every ancestor, and its private Cargo home.
    names={p/'.cargo'/n for p in (output,*output.parents) for n in ('config','config.toml')}
    names|={Path(env['CARGO_HOME'])/n for n in ('config','config.toml')}
    return sorted(names,key=str)


def physical_stage(output,expected,env):
    require(output.is_dir() and not output.is_symlink(),'nonregular project root')
    for name,data in expected.items():
        path=output/name
        require(run_receipt.regular(path) and path.read_bytes()==data
            and all(not p.is_symlink() for p in path.parents if p==output or output in p.parents),'canonical stage changed')
    authored=set()
    for path in output.rglob('*'):
        relative=path.relative_to(output)
        if relative.parts[0] in ('target','temp','verif','goal-inventory'):continue
        require(not path.is_symlink(),'symlinked project input')
        if path.is_file() and (path.suffix in ('.rs','.toml','.lock') or path.name in ('Cargo.toml','Cargo.lock','rust-toolchain','rust-toolchain.toml')):
            authored.add(relative.as_posix())
    require(authored=={n for n in expected if Path(n).suffix in ('.rs','.toml','.lock')},'unlisted physical Cargo/source input')
    require(not (output/'.cargo').exists(),'unlisted project Cargo config directory')
    require(all(not p.exists() and not p.is_symlink() and all(not parent.is_symlink() for parent in p.parents)
        for p in cargo_configs(output,env)),
        'effective Cargo configuration must remain canonically absent')


def verify_stage(output,suite):physical_stage(output,sources(suite),environment(output))


def directory(label):
    result=creusot.TEMP/('tree-publication-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8])
    result.mkdir();return result


def expected_goals():return pin()['expected']


def inventory(output,*,scratch=None):
    original=output/'verif/page_pool_creusot_rlib';root=original;printed=output/'goal-inventory'
    if scratch is not None:
        root=Path(scratch)/'translation';printed=Path(scratch)/'printed'
        files={p.relative_to(original):p for p in original.rglob('*') if p.is_file() and p.suffix in ('.coma','.why','.mlw')}
        require(files and all(run_receipt.regular(p) for p in files.values()),'raw translation missing or symlinked')
        for relative,path in files.items():
            target=root/relative;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(path.read_bytes())
        require(all((root/n).read_bytes()==p.read_bytes() for n,p in files.items()),'raw translation copy changed')
    result=creusot_report.goal_inventory(root,expected_goals(),creusot.TOOL/'bin/why3',
        load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',
        cwd=output,env=environment(output),output_dir=printed,translation_root=root)
    require({k:sorted(v) for k,v in result.goals.items()}==pin()['complete_goals'],'complete source-known obligation inventory changed')
    return result


def commands():
    binary=creusot.TOOL/'bin/cargo-creusot'
    return ([str(binary),'creusot','--erasure-check=error','--only=coma','--','--locked','--offline'],
        [str(binary),'creusot','--only=prove','-j','4','--','--locked','--offline'])


def declaration(output):
    translate,prove=commands()
    return {'scope':SCOPE,'command':translate,'proof_command':prove,'cwd':str(output),'environment':environment(output),
        'execution_profile':PROFILE,'cargo_configuration_absent':[str(p) for p in cargo_configs(output,environment(output))]}


def verify_declaration(data,output):
    require(all(data.get(k)==v for k,v in declaration(output).items()),'canonical invocation declaration changed')


def process(output,label,argv,env):
    with (output/(label+'.log')).open('w') as log:
        child=subprocess.run(list(map(str,argv)),cwd=output,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=None)
    record={'command':list(map(str,argv)),'cwd':str(output),'environment':dict(env),'timeout':None,'returncode':child.returncode}
    (output/(label+'-process.json')).write_text(json.dumps(record,indent=2)+'\n');return child.returncode


def verify_process(record,label,output):
    declared=declaration(output);key='command' if label=='run' else 'proof_command'
    expected={'command':declared[key],'cwd':str(output),'environment':declared['environment'],'timeout':None,'returncode':record.get('returncode')}
    require(type(expected['returncode']) is int and record==expected,'canonical actual process changed');return record['returncode']


def validate_proof(output,suite,code,obligations):
    log=(output/'prove.log').read_text();root=output/'verif/page_pool_creusot_rlib'
    if suite in NEGATIVES:
        target,goal=NEGATIVES[suite];creusot.require_logical_rejection(log,code,goal)
        return creusot_report.validate_negative_directory(root,obligations,expected_goals(),target)
    creusot.require_no_fatal_diagnostics(log,());require(code==0,'proof did not close')
    return {'status':'CONDITIONAL_GENERIC_BYTE_LOGICAL_RESOURCE_PUBLICATION',**creusot_report.validate_directory(root,obligations,expected_goals())}


def run(suite):
    audit_proofs();identity=run_receipt.checkout(ROOT);before=snapshot();output=directory(suite);staged=stage(output,suite)
    creusot.validate_source();binaries=creusot.validate_binaries();env=environment(output);translate,prove=commands()
    verify_stage(output,suite)
    receipt=run_receipt.write(ROOT,output,{'original':identity,'sources':before,'staged':staged,'binaries':binaries,'suite':suite,**declaration(output)})
    def unchanged():
        receipt.verify();verify_declaration(json.loads((output/'inputs.json').read_text()),output);verify_stage(output,suite)
        require(snapshot()==before and env==environment(output),'source/environment closure changed')
        creusot.validate_source();require(binaries==creusot.validate_binaries(),'tools changed')
    print('Tree publication',suite,output,flush=True);unchanged();code=process(output,'run',translate,env);unchanged()
    if suite in ERASURES:
        creusot.require_erasure_rejection((output/'run.log').read_text(),code,ERASURES[suite]);summary={'status':'EXPECTED_STRICT_ERASURE_REJECTION'}
    else:
        creusot.require_no_fatal_diagnostics((output/'run.log').read_text(),());require(code==0,'translation failed')
        obligations=inventory(output);unchanged();code=process(output,'prove',prove,env);unchanged();obligations.verify()
        summary=validate_proof(output,suite,code,obligations)
    unchanged();seal=checkpoint_seal.capture(output,kind='tree-publication',qualification={'suite':suite,'actual_exit':code,'summary':summary})
    result={'suite':suite,'output':str(output),'seal_sha256':seal,'summary':summary};print(json.dumps(result),flush=True);return result


def body_control():
    audit_proofs();identity=run_receipt.checkout(ROOT);before=snapshot();output=directory('body-binding');staged=stage(output)
    path=output/'src/lib.rs';body=path.read_bytes();old=b'let right_count = left.count - middle - 1;';new=b'let right_count = left.count - middle - 2;'
    require(body.count(old)==1,'body control anchor changed');path.write_bytes(body.replace(old,new,1));staged['src/lib.rs']=creusot.sha(path)
    binaries=creusot.validate_binaries();receipt=run_receipt.write(ROOT,output,{'original':identity,'sources':before,'staged':staged,'binaries':binaries,'suite':'body-binding','scope':SCOPE})
    try:verify_stage(output,'proof')
    except RuntimeError as error:require(str(error)=='Tree publication: canonical stage changed','unrelated body refusal')
    else:raise RuntimeError('modified source body admitted')
    receipt.verify();require(snapshot()==before,'body-control source drift')
    seal=checkpoint_seal.capture(output,kind='tree-publication',qualification={'suite':'body-binding','status':'EXPECTED_CANONICAL_BODY_REJECTION'})
    result={'suite':'body-binding','output':str(output),'seal_sha256':seal};print(json.dumps(result),flush=True);return result


def audit(output,seal):
    output=Path(output);data=json.loads((output/'inputs.json').read_text());suite=data['suite'];identity=run_receipt.checkout(ROOT)
    require(data['original']==identity and data['factory']==identity['factory'] and data['sdk']==identity['sdk'] and data['sources']==snapshot(),'original source identity changed')
    audit_proofs();creusot.validate_source();require(data['binaries']==creusot.validate_binaries(),'tool drift')
    record=checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
    if suite=='body-binding':
        files=sources();files['src/lib.rs']=files['src/lib.rs'].replace(b'let right_count = left.count - middle - 1;',b'let right_count = left.count - middle - 2;',1)
        physical_stage(output,files,environment(output));require(record['qualification']=={'suite':suite,'status':'EXPECTED_CANONICAL_BODY_REJECTION'},'body qualification differs')
    else:
        verify_stage(output,suite);verify_declaration(data,output);child=json.loads((output/'run-process.json').read_text());code=verify_process(child,'run',output)
        if suite in ERASURES:
            creusot.require_erasure_rejection((output/'run.log').read_text(),code,ERASURES[suite]);summary={'status':'EXPECTED_STRICT_ERASURE_REJECTION'}
        else:
            require(code==0,'translation exit changed');creusot.require_no_fatal_diagnostics((output/'run.log').read_text(),())
            final=json.loads((output/'prove-process.json').read_text());code=verify_process(final,'prove',output)
            with tempfile.TemporaryDirectory(dir=creusot.TEMP) as scratch:
                obligations=inventory(output,scratch=Path(scratch));summary=validate_proof(output,suite,code,obligations);obligations.verify()
        require(record['qualification']=={'suite':suite,'actual_exit':code,'summary':summary},'qualification differs')
    require(data['sources']==snapshot() and identity==run_receipt.checkout(ROOT),'audit source closure changed')
    checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
    print('TREE_PUBLICATION_AUDIT_PASS',suite,output,flush=True)


def native_sources():
    native=PROOFS/'native';sdk=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-collections/tests'
    manifest=(native/'Cargo.toml').read_text();old='../../../../../cdk-rsx/'
    require(manifest.count(old)==3,'native dependency anchors changed')
    relocated=manifest.replace(old,str(ROOT/'cdk-rsx')+'/')
    require(relocated.replace(str(ROOT/'cdk-rsx')+'/',old)==manifest,'native manifest relocation differs')
    return {'Cargo.toml':relocated.encode(),'Cargo.lock':(native/'Cargo.lock').read_bytes(),
        'lib.rs':(sdk/'hylix_map_removal.rs').read_bytes()+b'\n'+(native/'owning.rs').read_bytes(),
        'support_hylix/counting.rs':(sdk/'support_hylix/counting.rs').read_bytes()}


def native_tools():
    marker=ROOT/'.git';require(run_receipt.regular(marker) and marker.read_text().startswith('gitdir: '),'native worktree marker differs')
    gitdir=Path(marker.read_text().strip().removeprefix('gitdir: '));common=(gitdir/(gitdir/'commondir').read_text().strip()).resolve()
    factory=common.parent;rustup=(factory/'cdk-rsx/ver1/.rustup').resolve()
    toolchain=tomllib.loads((ROOT/'cdk-rsx/ver1/rust-toolchain.toml').read_text())['toolchain']['channel']
    compiler=(rustup/'toolchains'/(toolchain+'-x86_64-unknown-linux-gnu')/'bin/rustc').resolve()
    paths={n:compiler.parent/n for n in ('rustc','rustdoc','cargo')}
    require(all(run_receipt.regular(p) and creusot.sha(p)==pin()['native_binaries'][n] for n,p in paths.items()),'pinned native binaries changed')
    link=ROOT/'cdk-rsx/ver1/.rustup'
    require(link.is_symlink() and link.resolve()==rustup,'provisioned SDK tool link changed')
    return paths,factory,rustup


def native_environment(output):
    tools,_,rustup=native_tools();compiler=tools['rustc'];home=creusot.TEMP/'product-cargo-home'
    require(home.is_dir() and not home.is_symlink(),'private preprovisioned product Cargo home required')
    toolchain=tomllib.loads((ROOT/'cdk-rsx/ver1/rust-toolchain.toml').read_text())['toolchain']['channel']
    return {'PATH':str(compiler.parent)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC',
        'RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1','CARGO_NET_OFFLINE':'true',
        'RUSTC':str(compiler),'RUSTDOC':str(tools['rustdoc']),'RUSTUP_HOME':str(rustup),
        'CARGO_HOME':str(home),'CARGO_TARGET_DIR':str(output/'target'),'TMPDIR':str(output/'temp'),
        'ICRUSTMEM_TOOLCHAIN':toolchain,'ICRUSTMEM_HOST_TARGET':'x86_64-unknown-linux-gnu','CARGO_BUILD_TARGET':'x86_64-unknown-linux-gnu',
        'CARGO_UNSTABLE_CHECKSUM_FRESHNESS':'true','CARGO_BUILD_FINGERPRINT':'content','RUSTFLAGS':'-Cpanic=unwind'}


def source_sdk(output):
    env=native_environment(output);_,factory,_=native_tools()
    for n in ('tools/env.sh','cdk-rsx/ver1/tools/env.sh'):
        require((factory/n).read_bytes()==(ROOT/n).read_bytes(),'frozen SDK environment differs from provisioned source')
    shell=native_shell()
    args=[str(shell),'--noprofile','--norc','-c','source "$1"; env -0','tree-publication-env',str(factory/'tools/env.sh')]
    child=subprocess.run(args,cwd=ROOT,env=env,capture_output=True,timeout=None)
    (output/'source.stdout').write_bytes(child.stdout);(output/'source.stderr').write_bytes(child.stderr)
    record={'command':args,'cwd':str(ROOT),'environment':env,'timeout':None,'returncode':child.returncode,'shell_sha256':creusot.sha(shell)}
    (output/'source-process.json').write_text(json.dumps(record,indent=2)+'\n')
    require(child.returncode==0 and child.stderr==b'','pinned SDK environment failed')
    sourced=dict(part.split('=',1) for part in child.stdout.decode().split('\0') if part)
    require(all(sourced.get(k)==v for k,v in env.items() if k!='PATH') and sourced['PATH'].split(':')[0]==str(Path(env['RUSTC']).parent),
        'sourced pinned compiler/content freshness differs')
    return record


def native_shell():
    import shutil
    path=shutil.which('bash',path=BASE_PATH)
    require(path is not None,'pinned system Bash unavailable')
    shell=Path(path).resolve()
    require(run_receipt.regular(shell) and creusot.sha(shell)==pin()['native_shell_sha256'],'native source shell changed')
    return shell


def native_declaration(output):
    tools,_,_=native_tools();cargo=str(tools['cargo']);env=native_environment(output)
    return {'scope':SCOPE,'environment':env,'cwd':str(output),
        'execution_profile':{'cargo_jobs':4,'test_threads':1,'panic':'unwind','process_timeout':None,'offline':True},
        'command':[cargo,'metadata','--format-version=1','--locked','--offline'],
        'compile_command':[cargo,'test','--lib','--no-run','--message-format=json','-j','4','--locked','--offline'],
        'cargo_configuration_absent':[str(p) for p in cargo_configs(output,env)]}


def native_validate(output,data):
    import stable_authority
    declared=native_declaration(output)
    require(all(data.get(k)==v for k,v in declared.items()),'native canonical invocation declaration changed')
    physical_stage(output,native_sources(),declared['environment'])
    require(data['binaries']=={n:{'path':str(p),'sha256':creusot.sha(p)} for n,p in native_tools()[0].items()},'native tool closure changed')
    for label,key in (('metadata','command'),('compile','compile_command')):
        record=json.loads((output/(label+'-process.json')).read_text())
        require(record=={'command':declared[key],'cwd':str(output),'environment':declared['environment'],'timeout':None,'returncode':0},'native actual process drift')
    metadata=json.loads((output/'metadata.log').read_text())
    require(native_sdk.dependency_snapshot(metadata,output)==data['dependencies'],'private native dependency sources changed')
    messages=[json.loads(line) for line in (output/'compile.log').read_text().splitlines() if line.startswith('{')]
    artifacts=[m for m in messages if m.get('reason')=='compiler-artifact' and m.get('executable') and m['target']['name']=='tree_publication_native']
    require(len(artifacts)==1,'native test executable inventory differs')
    executable=Path(artifacts[0]['executable']);require(run_receipt.regular(executable) and executable.is_relative_to(output/'target') and creusot.sha(executable)==data['test_binary']['sha256'] and str(executable)==data['test_binary']['path'],'native executable changed')
    names=set(pin()['native_tests'])
    listing=(output/'list.log').read_text();listed={line[:-6] for line in listing.splitlines() if line.endswith(': test')}
    require(listed==names and f'{len(names)} tests, 0 benchmarks' in listing,'native complete test inventory differs')
    runlog=(output/'native.log').read_text()
    require({line[5:-7] for line in runlog.splitlines() if line.startswith('test ') and line.endswith(' ... ok')}==names
        and f'test result: ok. {len(names)} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;' in runlog,'native reachable owning complement failed')
    for label,args in (('list',[str(executable),'--list']),('native',[str(executable),'--test-threads=1'])):
        record=json.loads((output/(label+'-process.json')).read_text())
        require(record=={'command':args,'cwd':str(output),'environment':declared['environment'],'timeout':None,'returncode':0},'native executable process changed')
    source=json.loads((output/'source-process.json').read_text());_,factory,_=native_tools();shell=native_shell()
    expected={'command':[str(shell),'--noprofile','--norc','-c','source "$1"; env -0','tree-publication-env',str(factory/'tools/env.sh')],
        'cwd':str(ROOT),'environment':declared['environment'],'timeout':None,'returncode':0,'shell_sha256':creusot.sha(shell)}
    require(source==expected and (output/'source.stderr').read_bytes()==b'','native SDK source process changed')
    sourced=dict(part.split('=',1) for part in (output/'source.stdout').read_text().split('\0') if part)
    require(all(sourced.get(k)==v for k,v in declared['environment'].items() if k!='PATH'),'native SDK source selection changed')
    return {'status':'FINITE_ACTUAL_OWNING_PUBLICATION_COMPLEMENT','tests':len(names)}


def run_native():
    import stable_authority
    audit_proofs();identity=run_receipt.checkout(ROOT);before=snapshot();output=directory('native')
    files=native_sources()
    for n,contents in files.items():
        p=output/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(contents)
    (output/'temp').mkdir();(output/'target').mkdir();env=native_environment(output)
    staged={n:creusot.sha(output/n) for n in files};physical_stage(output,files,env);source_sdk(output)
    declared=native_declaration(output);code=process(output,'metadata',declared['command'],env);require(code==0,'native metadata failed')
    dependencies=native_sdk.dependency_snapshot(json.loads((output/'metadata.log').read_text()),output)
    binaries={n:{'path':str(p),'sha256':creusot.sha(p)} for n,p in native_tools()[0].items()}
    receipt=run_receipt.write(ROOT,output,{'original':identity,'sources':before,'staged':staged,'binaries':binaries,'suite':'native','dependencies':dependencies,**declared})
    def unchanged():
        receipt.verify();physical_stage(output,files,env);require(snapshot()==before and env==native_environment(output),'native source/environment drift')
        require(native_sdk.dependency_snapshot(json.loads((output/'metadata.log').read_text()),output)==dependencies,'native dependency drift')
    unchanged();code=process(output,'compile',declared['compile_command'],env);unchanged();require(code==0,'native compilation failed')
    messages=[json.loads(line) for line in (output/'compile.log').read_text().splitlines() if line.startswith('{')]
    artifacts=[m for m in messages if m.get('reason')=='compiler-artifact' and m.get('executable') and m['target']['name']=='tree_publication_native'];require(len(artifacts)==1,'native executable inventory differs')
    executable=Path(artifacts[0]['executable']);binary={'path':str(executable),'sha256':creusot.sha(executable)}
    for label,args in (('list',[str(executable),'--list']),('native',[str(executable),'--test-threads=1'])):
        unchanged();code=process(output,label,args,env);unchanged();require(code==0,'native executable failed')
    (output/'native-binary.json').write_text(json.dumps(binary,indent=2)+'\n')
    data=json.loads((output/'inputs.json').read_text());summary=native_validate(output,{**data,'test_binary':binary});unchanged()
    seal=checkpoint_seal.capture(output,kind='tree-publication',qualification={'suite':'native','actual_exit':code,'summary':summary,'test_binary':binary},external=dependencies)
    result={'suite':'native','output':str(output),'seal_sha256':seal,'summary':summary};print(json.dumps(result),flush=True);return result


def audit_native(output,seal):
    output=Path(output);data=json.loads((output/'inputs.json').read_text());identity=run_receipt.checkout(ROOT)
    require(data['suite']=='native' and data['original']==identity and data['sources']==snapshot(),'native original identity changed')
    record=checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
    binary=json.loads((output/'native-binary.json').read_text());summary=native_validate(output,{**data,'test_binary':binary})
    require(record['qualification']=={'suite':'native','actual_exit':0,'summary':summary,'test_binary':binary},'native qualification differs')
    require(data['sources']==snapshot() and identity==run_receipt.checkout(ROOT),'native audit source changed')
    checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
    print('TREE_PUBLICATION_AUDIT_PASS native',output,flush=True)


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('all','audit','body-binding','native',*SUITES),nargs='?',default='all')
    parser.add_argument('--output',type=Path);parser.add_argument('--seal-sha256');args=parser.parse_args()
    with (creusot.TEMP/'.tree-publication.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.action=='audit':
            require(args.output is not None and args.seal_sha256 is not None,'original output/seal required')
            if json.loads((args.output/'inputs.json').read_text())['suite']=='native':audit_native(args.output,args.seal_sha256)
            else:audit(args.output,args.seal_sha256)
        elif args.action=='all':
            results=[run(s) for s in SUITES];results+=[body_control(),run_native()]
            identity=run_receipt.checkout(ROOT);path=directory('cohort')/'map.json';path.write_text(json.dumps({'original':identity,'results':results},indent=2)+'\n')
            print('TREE_PUBLICATION_COHORT',json.dumps({'path':str(path),'sha256':creusot.sha(path),'artifacts':len(results)}),flush=True)
        elif args.action=='native':run_native()
        elif args.action=='body-binding':body_control()
        else:run(args.action)


if __name__=='__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError,ValueError,KeyError,OSError,subprocess.CalledProcessError,BlockingIOError) as error:
        print('Tree publication refused:',error,file=sys.stderr);sys.exit(1)
