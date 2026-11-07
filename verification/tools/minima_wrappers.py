#!/usr/bin/env python3
"""Actual Minima shared wrappers, mutable backend loans and natural provider teardown."""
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
import os
import contextlib
import functools
import tempfile
import signal

import checkpoint_seal
import creusot
import creusot_report
import engine_copy
import kani
import run_receipt
import minima_owner
import native_witness
import stable_authority
from provider_resource import complete_item

ROOT = kani.ROOT
SDK = ROOT / 'cdk-rsx/ver1'
SOURCE = SDK / 'crates/cdk-rsx-engine-minima/src/storage.rs'
LIB = SOURCE.with_name('lib.rs')
PROOFS = ROOT / 'verification/proofs/minima-wrappers'
MANIFEST = Path(__file__).with_suffix('.toml')
MEMORY = [kani.PLATFORM / 'memory.rs', *[kani.PLATFORM / ('memory/' + name + '.rs')
           for name in ('error', 'region', 'page_pool')]]
SUITES = {
    'phase-owner-research': ('positive.rs', {'storage::proofs::actual_no_growth_wrapper_rejoins_backend_after_live_mutable_loan'}),
    'release-research': ('positive.rs', {'storage::proofs::actual_last_shared_wrapper_drops_provider_exactly_once'}),
    'release-owner-negative': ('negative.rs', {'storage::proofs::negative_hylix_pin_destroys_provider_early'}),
}
NEGATIVES = {'release-owner-negative': ('negative_hylix_pin_destroys_provider_early', 'NEGATIVE_CONTROL_MINIMA_WRAPPER_EARLY_RELEASE')}
SUITES.update({'phase':('phase.rs',{'storage::proofs::actual_live_provider_mutable_loan_and_natural_view_drop'}),
               'release-negative':('phase.rs',{'storage::proofs::negative_live_view_drop_releases_provider'})})
NEGATIVES['release-negative']=('negative_live_view_drop_releases_provider','NEGATIVE_CONTROL_MINIMA_VIEW_DROP_RELEASES_PROVIDER')
SCOPE = ('native64 source-selected unchanged Shared/Arena/HylixMemory/ProviderLease methods and actual Rc/RefCell/Cell/natural Drop; '
         'Global represents Nyxus allocator origin only; one actual initialized two-page exclusive slice, exact supplied header/domain7, '
         'one LIVE physical-slot11/linear mapping, empty owner table and longer-lived retained Root fixture; relating provider teardown to surviving Root, not final Root destruction; no-growth public wrapper under a real mutable backend loan, '
         'live borrowed Arena phase with natural Hylix view Drop; no final Shared/provider/Root destruction theorem; supplied installed-state/resource origin, '
         'no arbitrary directory/physical allocation history, retained Nyxus origin, Wasm/IC or complete Minima theorem')


BASE_ENVIRONMENT={'PATH':'/run/current-system/sw/bin:/usr/bin:/bin','LANG':'C.UTF-8','LC_ALL':'C.UTF-8',
                  'TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null'}


def controlled_helpers(function):
    @functools.wraps(function)
    def call(*args,**kwargs):
        previous=dict(os.environ)
        try:
            os.environ.clear();os.environ.update(BASE_ENVIRONMENT)
            return function(*args,**kwargs)
        finally:
            os.environ.clear();os.environ.update(previous)
    return call


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['minima-wrappers-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['minima-wrappers-' + suite] = marker


def inputs(native=False):
    paths=[SOURCE,LIB,*MEMORY,SDK/'rust-toolchain.toml',MANIFEST,
        *[creusot.PROOF_DIR/name for name in ('Cargo.toml','Cargo.lock','why3find.json')],
        *[p for p in (ROOT/'verification/tools').iterdir()
          if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')],
        *[p for p in PROOFS.rglob('*') if p.is_file()]]
    if native:
        paths += [ROOT/'tools/env.sh',SDK/'tools/env.sh',SDK/'.cargo/config.toml']
        names=subprocess.check_output(['git','-C',str(ROOT/'cdk-rsx'),'ls-files','ver1'],text=True,env=dict(BASE_ENVIRONMENT)).splitlines()
        paths += [ROOT/'cdk-rsx'/name for name in names if name.endswith(('.rs','.toml','.lock'))]
    return list(dict.fromkeys(paths))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def manifest():
    data = tomllib.loads(MANIFEST.read_text())
    files = {str(path.relative_to(ROOT / 'verification/proofs')): path
             for path in (PROOFS / 'kani').glob('*.rs')}
    kani.require(set(data['files']) == set(files), 'Minima wrappers proof input inventory changed')
    for name, path in files.items():
        kani.require(kani.sha(path) == data['files'][name], 'Minima wrappers proof/support pin changed: ' + name)
        text=path.read_text()
        if path.name=='support.rs':
            shape='kani::assume(bytes.len() == 2 * BLOCK_BYTES as usize);'
            kani.require(text.count(shape)==1,'Minima byte resource shape changed')
            text=text.replace(shape,'')
        kani.require(re.search(r'\bkani\s*::\s*(?:assume|stub|stub_verified|requires|ensures|modifies)\b',
                              text) is None, 'Minima wrappers unchecked assumption/stub or contract instrumentation')
    others={str(p.relative_to(ROOT/'verification/proofs')) for p in PROOFS.rglob('*') if p.is_file() and p.parent.name!='kani'}
    kani.require(set(data.get('other_files',{}))==others,'Minima other proof inventory changed')
    for name,digest in data.get('other_files',{}).items():
        kani.require(kani.sha(ROOT/'verification/proofs'/name)==digest,'Minima proof/support pin changed')
    return data


def selected_storage():
    source,library=SOURCE.read_text(),LIB.read_text()
    items={}
    for marker in ('struct Owner {','struct Slot {','struct Page {','pub struct Root {'):
        items[marker]=minima_owner.declaration(source,marker)
    for marker in ('impl Page {','struct Authority {','struct RootInner {','struct Shared<M: Memory>',
                   'impl Drop for ProviderLease', 'pub struct Arena<M: Memory>',
                   'pub struct HylixMemory<M: Memory>', 'impl<M: Memory> Drop for HylixMemory<M>',
                   'unsafe impl<M: Memory> Memory for HylixMemory<M>', 'trait PageSink {',
                   'impl PageSink for RetainedVec<Page>'):
        items[marker]=complete_item(source,marker)
    lease='struct ProviderLease(Root);'
    kani.require(source.count(lease)==1,'Provider lease declaration changed')
    items['ProviderLease declaration']=lease
    arena=complete_item(source,'impl<M: Memory> Arena<M>')
    shared=complete_item(source,'impl<M: Memory> Shared<M>')
    arena_methods={marker:complete_item(arena,marker) for marker in (
        'pub fn root(&self)', 'pub fn hylix_memory(&self)', 'pub fn with_memory<T>', 'pub fn into_memory(self)')}
    shared_methods={marker:complete_item(shared,marker) for marker in (
        'fn clear(memory:', 'fn grow_linear(&self', 'fn claim_pages(')}
    constants=[line for text in (source,library) for line in text.splitlines()
               if line.startswith(('const LIVE:', 'pub const NODE_BYTES:', 'pub const BLOCK_BYTES:', 'pub const NODES_PER_BLOCK:'))]
    kani.require(len(constants)==4,'Minima wrapper constants changed')
    prefix=('use crate::{Error,Result};use crate::memory::Memory;\n'
            'use std::{rc::Rc,alloc::Global as Nyxus};use core::cell::{Cell,RefCell};\n'
            'type RetainedVec<T>=std::vec::Vec<T,Nyxus>;\n')
    body=(prefix+'\n'.join(constants+list(items.values()))+'\nimpl<M:Memory>Arena<M>{\n'
          +'\n'.join(arena_methods.values())+'\n}\nimpl<M:Memory>Shared<M>{\n'
          +'\n'.join(shared_methods.values())+'\n}\n')
    fragments={**items,**arena_methods,**shared_methods,'constants':'\n'.join(constants)}
    return body,{name:hashlib.sha256(value.encode()).hexdigest() for name,value in fragments.items()}


def staged(suite):
    body,fragments=selected_storage()
    tail=('\n#[cfg(kani)] mod proofs {use super::*;include!('
          +json.dumps(str(PROOFS/'kani/support.rs'))+');\ninclude!('
          +json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\n')
    files={'main.rs':('#![feature(allocator_api)]\n#![allow(dead_code,unexpected_cfgs)]\n'
        'extern crate self as cdk_rsx_platform;pub mod memory;\n'
        'pub use memory::{MemoryError as Error,MemoryResult as Result};mod storage;fn main(){}\n').encode(),
        'storage.rs':(body+tail).encode(),'memory.rs':MEMORY[0].read_bytes()}
    for path in MEMORY[1:]:files['memory/'+path.name]=path.read_bytes()
    return files,fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                     for name, data in files.items()), 'Minima wrappers canonical source changed')


def directory(label):
    output = kani.TEMP / ('minima-wrappers-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def proof_environment(output):
    base=kani.environment() # Read-only provision check; inherited values are not passed on.
    env=dict(BASE_ENVIRONMENT)
    env.update({name:base[name] for name in ('KANI_HOME','RUSTUP_HOME','RUSTUP_AUTO_INSTALL',
        'RUSTC','CARGO','RUSTUP_TOOLCHAIN','PYTHONDONTWRITEBYTECODE')})
    env.update(PATH=str(kani.KANI/'toolchain/bin')+':/run/current-system/sw/bin:/usr/bin:/bin',
        CARGO_HOME=str(kani.TEMP/'minima-wrappers-kani-cargo-home'),
        RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',
        TMPDIR=str(output/'temp'),LANG='C.UTF-8',LC_ALL='C.UTF-8',TZ='UTC')
    return env,dict(env)


def proof_command(output, suite):
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]): argv += ['--harness', name]
    return list(map(str, argv))


def validate_proof_declaration(metadata, output, suite):
    _, settings = proof_environment(output)
    kani.require(metadata['command'] == proof_command(output,suite) and metadata['cwd']==str(ROOT)
                 and metadata['environment'] == settings
                 and metadata['manifest_sha256']==kani.sha(MANIFEST) and metadata['helper_environment']==BASE_ENVIRONMENT,
                 'Minima wrappers proof command/settings differ from canonical declaration')


def validate_report(report, suite, code, manifest):
    key = 'minima-wrappers-' + suite
    result = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        rows = kani.kani_obligations.required(key, SUITES[suite][1], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
        expected = [item for values in rows.values() for item in values
                    if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks']
                  if check['status'] == 'Failure']
        kani.require(len(expected) == len(failed) == 1
                     and kani.kani_obligations.check_identity(failed[0]) == expected[0],
                     'Minima wrappers negative failed away from designated source assertion')
    return result


def check_sources(paths, before, receipt, suite, output, tools):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Minima wrappers source changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)


@controlled_helpers
def run(suite):
    register()
    original=run_receipt.checkout(ROOT)
    paths=inputs()
    before = snapshot(paths)
    inventory = manifest()
    kani.kani_obligations.required('minima-wrappers-' + suite, SUITES[suite][1], manifest=inventory)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output,suite)
    (output/'temp').mkdir()
    env, settings = proof_environment(output)
    argv = proof_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {**original,'sources':before,'staged':files,'binaries':tools,'cwd':str(ROOT),
        'scope':SCOPE,'helper_environment':dict(BASE_ENVIRONMENT), 'sourceFragments': fragments, 'suite': suite, 'command': list(map(str, argv)),
        'manifest_sha256': kani.sha(MANIFEST), 'environment': settings})
    print('MINIMA_WRAPPERS_RUN', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'run.exit').write_text(str(result.returncode) + '\n')
    check_sources(paths, before, receipt, suite, output, tools)
    summary = kani.validate_run(output, 'minima-wrappers-' + suite, result.returncode, manifest=inventory)
    validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, inventory)
    seal = checkpoint_seal.capture(output, kind='minima-wrappers-kani', qualification={'suite': suite, 'summary': summary})
    print('MINIMA_WRAPPERS_PASS', suite, output, seal, flush=True)
    return output, seal


DIRECTORY_METHODS=('new','get','push','truncate')
DIRECTORY_EXPECTED={'impl_PageDirectory/'+name+'/proof.json':'vc_'+name for name in DIRECTORY_METHODS}
DIRECTORY_EXPECTED['clients/inline_and_spill_witness/proof.json']='vc_inline_and_spill_witness'
DIRECTORY_EXPECTED['initializer/empty_inline/proof.json']='vc_empty_inline'
DIRECTORY_EXPECTED['impl_Clone_for_Page/clone/proof.json']='vc_clone_Page'


def directory_staged(suite):
    source=SOURCE.read_text()
    page=minima_owner.declaration(source,'struct Page {').replace('#[derive(Clone, Copy)]','#[derive(std::clone::Clone, Copy)]')
    page_impl=complete_item(source,'impl Page {')
    declaration=complete_item(source,'#[repr(C)]\nstruct PageDirectory')
    directory=complete_item(source,'impl PageDirectory {')
    constants=[line for line in source.splitlines() if line.startswith('const INLINE_PAGES:')]
    kani.require(len(constants)==1,'directory inline geometry changed')
    methods=[]
    for name in DIRECTORY_METHODS:
        original=complete_item(directory,'fn '+name+'(')
        normalized=original
        if name=='new':
            repeat='[Page::EMPTY; INLINE_PAGES]'
            kani.require(original.count(repeat)==1,'constructor array initializer changed')
            normalized=original.replace(repeat,'empty_inline()')
            kani.require(normalized.replace('empty_inline()',repeat)==original,'initializer normalization not reversible')
            initializer=(PROOFS/'creusot/initializer.rs').read_text()
            kani.require(initializer.count(repeat)==1,'initializer helper expression differs')
        raw=normalized.replace('fn '+name+'(', 'fn '+name+'_source(',1)
        checked=normalized
        if name=='truncate':
            anchor='            self.len = len;'
            cuts='\n            proof_assert!(self.rest@.len() == if self.len@ < INLINE_PAGES@ {0} else {self.len@-INLINE_PAGES@});\n            proof_assert!(forall<i> self.len@ <= i && i < INLINE_PAGES@ ==> self.inline@[i] == Page::EMPTY);\n'
            kani.require(checked.count(anchor)==1,'truncate proof cut anchor changed')
            checked=checked.replace(anchor,anchor+cuts)
        if suite=='erasure' and name=='push':checked=checked.replace('self.len += 1;','self.len += 2;')
        attrs=(PROOFS/'creusot'/(name+'.attrs')).read_text()
        if suite=='sequence-negative' and name=='get':attrs+='#[ensures(index == 0usize && self.len == 1usize ==> result == None)]\n'
        methods+=['#[trusted]\n'+raw,attrs+checked]
    body=('#![feature(allocator_api)]\n#![allow(dead_code,unused_imports)]\n#![deny(creusot::contractless_external_function)]\n'
          '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian scope");\n'
          'use creusot_std::{prelude::*,logic::Seq};use std::alloc::Global as Nyxus;\n'
          'type RetainedVec<T>=Vec<T,Nyxus>;\n'+page+'\n'+page_impl+'\n'+constants[0]+'\n'+declaration
          +'\nmod model;mod stdlib;mod clients;mod initializer;use initializer::empty_inline;\nimpl PageDirectory {\n'+'\n'.join(methods)+'\n}\n')
    files={'src/lib.rs':body.encode(),**{'src/'+name:(PROOFS/'creusot'/name).read_bytes() for name in ('model.rs','stdlib.rs','clients.rs','initializer.rs')}}
    files.update({name:(creusot.PROOF_DIR/name).read_bytes() for name in ('Cargo.toml','Cargo.lock','why3find.json')})
    return files


def directory_environment(output):
    identity=creusot.TOOL.resolve().name
    env=dict(BASE_ENVIRONMENT)
    env.update(PATH=str(creusot.TOOL/'bin')+':'+BASE_ENVIRONMENT['PATH'],CARGO_HOME=str(creusot.INSTALL/'cargo-home'),
        CARGO_TARGET_DIR=str(creusot.INSTALL/'targets'/identity),XDG_CACHE_HOME=str(creusot.INSTALL/'cache'/identity),
        XDG_CONFIG_HOME=str(creusot.INSTALL/'config'),TMPDIR=str(output/'temp'))
    return env


def directory_commands():
    return [[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','--only=coma','--','--locked','--offline','--target',kani.PIN['target']],
            [str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--only=prove','-j','4','--','--locked','--offline','--target',kani.PIN['target']]]


DIRECTORY_SCOPE=('native64 arbitrary inline/spilled PageDirectory metadata sequence and vacant-inline representation invariant; '
    'actual source new/get/push/truncate with exact Copy-repeat constructor helper and strict normalized-body erasure; '
    'Global allocator origin and explicit private Page Copy/Vec/slice standard leaves; '
    'no page ownership permission, Collection retirement, physical authority or Rc/RefCell refinement theorem')


def directory_inventory(output,scratch=None):
    root=output/'verif/page_pool_creusot_rlib';printed=output/'goal-inventory'
    if scratch is not None:
        original=root;root=Path(scratch)/'translation';printed=Path(scratch)/'printed'
        for source in original.rglob('*'):
            if source.is_file() and source.suffix in ('.coma','.why','.mlw'):
                kani.require(run_receipt.regular(source),'nonregular directory translation')
                target=root/source.relative_to(original);target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(source.read_bytes())
    return creusot_report.goal_inventory(root,DIRECTORY_EXPECTED,creusot.TOOL/'bin/why3',
        load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',
        cwd=output,env=directory_environment(output),output_dir=printed,translation_root=root)


def directory_validate(output,suite,code,inventory):
    root=output/'verif/page_pool_creusot_rlib';log=(output/'prove.log').read_text()
    if suite=='directory':
        creusot.require_no_fatal_diagnostics(log,());kani.require(code==0,'directory proof failed')
        return creusot_report.validate_directory(root,inventory,DIRECTORY_EXPECTED)
    creusot.require_logical_rejection(log,code,'vc_get')
    return creusot_report.validate_negative_directory(root,inventory,DIRECTORY_EXPECTED,'impl_PageDirectory/get/proof.json')


def verify_directory_stage(output,suite):
    kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data
        for name,data in directory_staged(suite).items()),'Minima directory canonical source changed')


def process(output,label,command,environment,cap):
    with (output/(label+'.stdout')).open('wb') as stdout,(output/(label+'.stderr')).open('wb') as stderr:
        child=subprocess.Popen(command,cwd=output,env=dict(environment),stdout=stdout,stderr=stderr,start_new_session=True)
        capped=False
        try:code=child.wait(timeout=cap)
        except subprocess.TimeoutExpired:
            capped=True
            for sig in (signal.SIGTERM,signal.SIGKILL):
                try:os.killpg(child.pid,sig)
                except ProcessLookupError:pass
                if sig==signal.SIGTERM:
                    try:child.wait(timeout=5)
                    except subprocess.TimeoutExpired:pass
            code=child.wait()
    record={'command':command,'cwd':str(output),'environment':dict(environment),'returncode':code,
            'capped':capped,'timeout_seconds':cap}
    (output/(label+'-process.json')).write_text(json.dumps(record,indent=2)+'\n')
    (output/(label+'.log')).write_bytes((output/(label+'.stdout')).read_bytes()+(output/(label+'.stderr')).read_bytes())
    kani.require(not capped,'Minima '+label+' exceeded its cap; unqualified output retained')
    return code


def process_record(output,label,command,cap,environment):
    record=json.loads((output/(label+'-process.json')).read_text())
    kani.require(type(record.get('returncode')) is int and record=={'command':command,'returncode':record['returncode'],
        'capped':False,'timeout_seconds':cap,'cwd':str(output),'environment':environment},'Minima process command/exit/settings changed')
    return record['returncode']


def validate_directory_declaration(metadata,output):
    kani.require(metadata['scope']==DIRECTORY_SCOPE and metadata['target']==kani.PIN['target']
        and metadata['helper_environment']==BASE_ENVIRONMENT and metadata['cwd']==str(output)
        and metadata['commands']==directory_commands() and metadata['environment']==directory_environment(output),
        'Minima directory full declaration drift')


@controlled_helpers
def directory_run(suite):
    original=run_receipt.checkout(ROOT)
    paths=inputs();before=snapshot(paths);manifest()
    creusot.validate_source();tools=creusot.validate_binaries()
    output=directory('directory-'+suite);files=directory_staged(suite)
    for name,data in files.items():
        path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    (output/'temp').mkdir()
    env=directory_environment(output);commands=directory_commands()
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{name:kani.sha(output/name) for name in files},
        'binaries':tools,'directory':suite,'commands':commands,'environment':env,'helper_environment':dict(BASE_ENVIRONMENT),
        'cwd':str(output),'target':kani.PIN['target'],
        'scope':DIRECTORY_SCOPE})
    print('MINIMA_DIRECTORY_RUN',suite,output,flush=True)
    code=process(output,'translate',commands[0],env,180)
    receipt.verify();kani.require(snapshot(paths)==before,'directory input drift')
    verify_directory_stage(output,suite)
    kani.require(process_record(output,'translate',commands[0],180,env)==code,'translation exit changed')
    if suite=='erasure':
        creusot.require_erasure_rejection((output/'translate.log').read_text(),code,'PageDirectory::push')
        summary={'status':'EXPECTED_STRICT_ERASURE_REJECTION','actual_exit':code}
    else:
        creusot.require_no_fatal_diagnostics((output/'translate.log').read_text(),())
        kani.require(code==0,'directory translation failed')
        inventory=directory_inventory(output)
        code=process(output,'prove',commands[1],env,240)
        receipt.verify();kani.require(snapshot(paths)==before,'directory input drift')
        verify_directory_stage(output,suite);inventory.verify()
        kani.require(process_record(output,'prove',commands[1],240,env)==code,'proof exit changed')
        summary=directory_validate(output,suite,code,inventory)
    kani.require(creusot.validate_binaries()==tools,'directory tools changed')
    seal=checkpoint_seal.capture(output,kind='minima-wrappers-directory',qualification={'suite':suite,'actual_exit':code,'summary':summary})
    print('MINIMA_DIRECTORY_PASS',output,seal,json.dumps(summary),flush=True)
    return output,seal


@controlled_helpers
def body_control():
    original=run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);output=directory('body-control')
    files=directory_staged('directory')
    for name,data in files.items():
        path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    path=output/'src/lib.rs';source=path.read_text();anchor='self.rest.push(page);'
    kani.require(source.count(anchor)==2,'directory spill push control anchor changed')
    path.write_text(source.replace(anchor,'let _ = page;',1))
    files={name:kani.sha(output/name) for name in files}
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':files,'binaries':{},
        'control':'resealed omitted source spill push','helper_environment':dict(BASE_ENVIRONMENT),'cwd':str(ROOT)})
    try:verify_directory_stage(output,'directory')
    except RuntimeError as error:
        kani.require(str(error)=='Minima directory canonical source changed','unrelated directory body rejection')
        receipt.verify();kani.require(snapshot(paths)==before,'body source drift')
        seal=checkpoint_seal.capture(output,kind='minima-wrappers-body-control',qualification={'status':'EXPECTED_REJECTION'})
        print('MINIMA_WRAPPERS_BODY_REJECTED',output,seal,flush=True);return output,seal
    raise RuntimeError('Altered directory spill push admitted')


NATIVE=PROOFS/'native'
SDK_CASES=('linear_no_growth_never_borrows_the_physical_provider',
           'dense_directory_keeps_one_root_reference_and_releases_every_owned_page')
NATIVE_CASES=(*SDK_CASES,'positive','duplicate-view')
NATIVE_SCOPE=('finite complete-SDK native actual Nyxus-backed format/grow/borrowed-provider and37-page directory tests; '
    'one actual owning VecMemory wrapper returned/reopened with same Root and retained Hylix bytes, refused live extraction, '
    'natural last-wrapper provider destruction exactly once and duplicate-view rejection; no formal alias/provider/physical ownership theorem')


def native_staged():return stable_authority.native_sources(NATIVE)


def native_commands(output,cargo):
    return [[str(cargo),'metadata','--manifest-path',str(output/'project/Cargo.toml'),'--locked','--offline','--format-version','1'],
        [str(cargo),'build','--manifest-path',str(output/'project/Cargo.toml'),'--locked','--offline','--target',kani.PIN['target'],
            '--bin','minima-wrappers-witness','--message-format=json'],
        [str(cargo),'test','--manifest-path',str(SDK/'Cargo.toml'),'--locked','--offline','--target',kani.PIN['target'],
            '-p','cdk-rsx-engine-minima','--lib','--no-run','--message-format=json']]


def native_artifacts(output):
    rows=[json.loads(line) for line in (output/'build.stdout').read_text().splitlines()]
    cases=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable')
        and r.get('manifest_path')==str(output/'project/Cargo.toml') and r['target']['name']=='minima-wrappers-witness'
        and r['target']['src_path']==str(output/'project/main.rs') and r['target']['kind']==['bin'] and r['profile']['test'] is False]
    kani.require(len(cases)==1,'native wrapper artifact population drift')
    witness=Path(cases[0]['executable']);prefix=output/'target'/kani.PIN['target']/'debug'
    kani.require(witness==prefix/'minima-wrappers-witness','native wrapper artifact leaves owned target')
    rows=[json.loads(line) for line in (output/'sdk-build.stdout').read_text().splitlines()]
    cases=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable')
        and r.get('manifest_path')==str(SDK/'crates/cdk-rsx-engine-minima/Cargo.toml')
        and r['target']['name']=='cdk_rsx_engine_minima' and r['target']['src_path']==str(LIB)
        and r['target']['kind']==['lib'] and r['profile']['test'] is True]
    kani.require(len(cases)==1,'SDK test artifact population drift')
    binary=Path(cases[0]['executable']);prefix=prefix/'build/cdk-rsx-engine-minima'
    kani.require(binary.is_relative_to(prefix) and re.fullmatch(r'([0-9a-f]{16})/out/cdk_rsx_engine_minima-\1',
        binary.relative_to(prefix).as_posix()),'SDK test artifact differs from pinned content-Cargo layout')
    return witness,binary


def native_case_command(name,witness,binary):
    return ([str(binary),'--exact','storage::tests::'+name] if name in SDK_CASES else
            [str(witness)]+([] if name=='positive' else ['duplicate-view']))


def native_case(output,index,name,code):
    stdout=(output/('case-'+str(index)+'.stdout')).read_text();stderr=(output/('case-'+str(index)+'.stderr')).read_text()
    if name in SDK_CASES:
        kani.require(code==0 and not stderr and '\nrunning 1 test\n' in stdout
            and 'test storage::tests::'+name+' ... ok\n' in stdout
            and re.search(r'^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; \d+ filtered out; finished in [0-9.]+s$',stdout,re.M),
            'native SDK case did not execute exact nonempty population')
    elif name=='positive':kani.require(code==0 and stdout=='MINIMA_WRAPPERS_NATIVE_PROVIDER_OK\n' and not stderr,'native provider history failed')
    else:kani.require(code==101 and not stdout and stderr.count('panicked at')==1
        and stderr.count('Hylix virtual memory already leased')==1 and 'unreachable' not in stderr,'duplicate-view control failed away from designated assertion')


def verify_native_stage(output):
    kani.require(all(run_receipt.regular(output/'project'/name) and (output/'project'/name).read_bytes()==data
        for name,data in native_staged().items()),'native Minima source relocation changed')


def validate_native_declaration(metadata,output,cargo,environment,sources):
    kani.require(metadata['commands']==native_commands(output,cargo) and metadata['environment']==environment
        and metadata['helper_environment']==BASE_ENVIRONMENT and metadata['environmentSources']==sources
        and metadata['cwd']==str(output) and metadata['target']==kani.PIN['target']
        and metadata['scope']==NATIVE_SCOPE and metadata['cases']==list(NATIVE_CASES),'native full declaration drift')


@controlled_helpers
def native():
    original=run_receipt.checkout(ROOT);paths=inputs(native=True);before=snapshot(paths);manifest()
    compiler=native_witness.compiler_identity();cargo=(Path(compiler['path']).parent/'cargo').resolve()
    tools={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}}
    output=directory('native');files=native_staged()
    for name,data in files.items():
        path=output/'project'/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    env,env_sources=stable_authority.native_environment(output,Path(compiler['path']))
    commands=native_commands(output,cargo)
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{'project/'+name:kani.sha(output/'project'/name) for name in files},
        'binaries':tools,'native':True,'commands':commands,'environment':dict(env),'helper_environment':dict(BASE_ENVIRONMENT),
        'environmentSources':env_sources,'scope':NATIVE_SCOPE,'cwd':str(output),'target':kani.PIN['target'],'cases':list(NATIVE_CASES)})
    print('MINIMA_WRAPPERS_NATIVE_RUN',output,flush=True)
    dependencies=None;graph=None
    for label,command in zip(('metadata','build','sdk-build'),commands):
        code=process(output,label,command,env,180)
        receipt.verify();kani.require(snapshot(paths)==before,'native source drift');verify_native_stage(output)
        kani.require(code==0,'native '+label+' failed: '+str(output))
        if label=='metadata':
            graph=json.loads((output/'metadata.stdout').read_text());dependencies=stable_authority.dependency_snapshot(graph,output/'project')
    witness,binary=native_artifacts(output)
    for index,name in enumerate(NATIVE_CASES):
        command=native_case_command(name,witness,binary)
        code=process(output,'case-'+str(index),command,env,30)
        receipt.verify();kani.require(snapshot(paths)==before,'native source drift')
        native_case(output,index,name,code)
    kani.require(native_witness.compiler_identity()==compiler,'native compiler drift')
    kani.require(stable_authority.dependency_snapshot(graph,output/'project')==dependencies,'native dependency drift')
    (output/'dependencies.json').write_text(json.dumps(dependencies,indent=2)+'\n')
    external={**dependencies,**env_sources,compiler['path']:compiler['sha256'],str(cargo):tools['cargo']['sha256']}
    seal=checkpoint_seal.capture(output,kind='minima-wrappers-native',qualification={'cases':list(NATIVE_CASES),'metadata_build_sdk_build_exits':[0,0,0],
        'case_exits':[0,0,0,101]},external=external)
    print('MINIMA_WRAPPERS_NATIVE_PASS',output,seal,flush=True);return output,seal


@controlled_helpers
def audit(output,seal):
    register()
    output = Path(output).resolve()
    metadata = json.loads((output / 'inputs.json').read_text())
    current = run_receipt.checkout(ROOT)
    if metadata.get('native'):
        compiler=native_witness.compiler_identity();cargo=(Path(compiler['path']).parent/'cargo').resolve()
        tools={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}}
        record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools)
        env,sources=stable_authority.native_environment(output,Path(compiler['path']))
        kani.require(record['kind']=='minima-wrappers-native' and metadata['sources']==snapshot(inputs(native=True)), 'native source drift')
        validate_native_declaration(metadata,output,cargo,env,sources)
        verify_native_stage(output)
        for label,command in zip(('metadata','build','sdk-build'),native_commands(output,cargo)):
            kani.require(process_record(output,label,command,180,env)==0,'native build exit drift')
        graph=json.loads((output/'metadata.stdout').read_text());deps=stable_authority.dependency_snapshot(graph,output/'project')
        kani.require(json.loads((output/'dependencies.json').read_text())==deps
            and record['external']=={**deps,**sources,compiler['path']:compiler['sha256'],str(cargo):tools['cargo']['sha256']},'native dependency closure drift')
        witness,binary=native_artifacts(output)
        for index,name in enumerate(NATIVE_CASES):
            command=native_case_command(name,witness,binary);code=process_record(output,'case-'+str(index),command,30,env)
            native_case(output,index,name,code)
        print('MINIMA_WRAPPERS_AUDIT_PASS',output,seal,flush=True);return
    if 'directory' in metadata:
        suite=metadata['directory'];tools=creusot.validate_binaries()
        record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools)
        kani.require(record['kind']=='minima-wrappers-directory' and metadata['sources']==snapshot(inputs()),'directory source drift')
        validate_directory_declaration(metadata,output)
        verify_directory_stage(output,suite)
        code=process_record(output,'translate',directory_commands()[0],180,directory_environment(output))
        if suite=='erasure':creusot.require_erasure_rejection((output/'translate.log').read_text(),code,'PageDirectory::push')
        else:
            kani.require(code==0,'directory translation exit drift')
            with tempfile.TemporaryDirectory(dir=kani.TEMP,prefix='minima-directory-audit-') as name:
                inventory=directory_inventory(output,Path(name))
                code=process_record(output,'prove',directory_commands()[1],240,directory_environment(output))
                directory_validate(output,suite,code,inventory)
        print('MINIMA_WRAPPERS_AUDIT_PASS',output,seal,flush=True)
        return
    kind = 'minima-wrappers-kani' if 'suite' in metadata else 'minima-wrappers-body-control'
    record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=metadata['binaries'])
    kani.require(record['kind'] == kind, 'Wrong cache artifact kind')
    paths = inputs()
    kani.require(metadata['sources'] == snapshot(paths), 'Minima wrappers audit input closure changed')
    if kind == 'minima-wrappers-kani':
        suite = metadata['suite']
        validate_proof_declaration(metadata, output, suite)
        verify_stage(output, suite)
        _, fragments = staged(suite)
        kani.require(metadata['sourceFragments'] == fragments and metadata['scope'] == SCOPE,
                     'Minima wrappers source fragments/scope changed')
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = int((output / 'run.exit').read_text())
        inventory = manifest()
        kani.validate_run(output, 'minima-wrappers-' + suite, code, manifest=inventory)
        validate_report(json.loads((output / 'result.json').read_text()), suite, code, inventory)
    else:
        files=directory_staged('directory')
        files['src/lib.rs']=files['src/lib.rs'].replace(b'self.rest.push(page);',b'let _ = page;',1)
        kani.require(metadata['control']=='resealed omitted source spill push' and metadata['helper_environment']==BASE_ENVIRONMENT
            and metadata['cwd']==str(ROOT),'body control declaration changed')
        kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                         for name, data in files.items()), 'Body-control exact mutation changed')
    print('MINIMA_WRAPPERS_AUDIT_PASS', output, seal, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all','native','directory','sequence-negative','erasure','body-control','audit',*SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.minima-wrappers.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Audit needs output and original seal SHA256')
            audit(args.output, args.seal_sha256)
            return
        if args.suite in ('directory','sequence-negative','erasure'):
            output,seal=directory_run(args.suite)
            audit(output,seal)
            return
        artifacts=[]
        if args.suite in ('all','native'):artifacts.append(native())
        if args.suite in ('all', 'body-control'): artifacts.append(body_control())
        for suite in (() if args.suite in ('all','native','body-control') else (args.suite,)):
            artifacts.append(run(suite))
        if args.suite=='all':
            for suite in ('directory','sequence-negative','erasure'):artifacts.append(directory_run(suite))
        for output,seal in artifacts:audit(output,seal)
        print('MINIMA_WRAPPERS_COHORT', json.dumps({str(output): seal for output, seal in artifacts}), flush=True)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(1)
