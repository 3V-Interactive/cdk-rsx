#!/usr/bin/env python3
"""Source-linked Hylix descriptor-map relinking with explicit physical seams."""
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
import tomllib
import uuid
import os
import functools
import signal
import shutil
import tempfile
import creusot
import creusot_report
import allocator_return

import checkpoint_seal
import kani
import native_witness
import run_receipt
from rust_source import complete_item

ROOT = kani.ROOT
SDK = ROOT / 'cdk-rsx/ver1'
ARENA = SDK / 'crates/cdk-rsx-engine-hylix/src/arena.rs'
LIB = ARENA.with_name('lib.rs')
PROOFS = ROOT / 'verification/proofs/hylix-histories'
MANIFEST = Path(__file__).with_suffix('.toml')
MEMORY = [kani.PLATFORM / 'memory.rs', *[kani.PLATFORM / ('memory/' + name + '.rs')
           for name in ('error', 'region', 'page_pool')]]
DECLARATIONS = (
    '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block',
    'impl Block {', 'pub struct Arena<M: Memory>', '#[derive(Clone, Copy)]\nstruct Header',
    '#[derive(Clone, Copy, Default)]\nstruct Slab', 'impl Slab {', 'struct Allocator {',
)
METHODS = (
    'fn persist(&mut self, at: u64, bytes: &[u8])', 'fn cache_slot(at: u64)',
    'fn slab(&self, at: u64)', 'fn flush_slab(&mut self, slot: usize)',
    'fn publish_slabs(&mut self)', 'fn save_slab(&mut self, at: u64, slab: Slab)',
    'fn header_cache_slot(block: Block)', 'fn cached_header(&self, block: Block)',
    'fn cache_header(&self, block: Block, header: Header)',
    'fn invalidate_header(&mut self, block: Block)',
    'fn save_header(&mut self, block: Block, header: Header)', 'fn frame_discard(&self) {',
)
METHODS += ('fn must<T>(&self','fn grow(&mut self','fn take_descriptor(',
            'fn retire_descriptor(','fn link_extent(','fn validate_slab(')
SUITES={
 'graph':('positive.rs',{'arena::proofs::actual_descriptor_issue_relink_retire_and_publish_one_graph'}),
 'edge-negative':('negative.rs',{'arena::proofs::negative_actual_relink_preserves_old_neighbor_key'}),
}
NEGATIVES={'edge-negative':('negative_actual_relink_preserves_old_neighbor_key','NEGATIVE_CONTROL_HYLIX_HISTORY_OLD_NEIGHBOR')}
NATIVE_TESTS=('counter_exhaustion_seals_live_slab_and_replaces_its_identity_on_reuse',
 'cached_tokens_cannot_resurrect_from_imitated_headers_after_empty_slab_coalescing')
SCOPE=('native64 actual selected Arena/Allocator/Slab/Block and16-slot caches; complete descriptor issuance, extent neighbor '
 'relink, exhausted retirement and actual final descriptor publication; one genuine owning initialized8KiB image, protected '
 'descriptor island4096..4608 and three existing512-byte extents4608..6144; fixed coherent admitted graph, one arbitrary '
 'image-byte position/value and caller-held unpublished metadata overlay, never a second physical allocation; '
 'explicit supplied sole Memory/frame/I/O seam, not actual WorkingSet; no full allocator/list/slot/anchor invariant, '
 'arbitrary physical histories, allocation origin, VM/compiler/IC authority or rollback theorem')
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
        kani.EXPECTED_HARNESSES['hylix-histories-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['hylix-histories-' + suite] = marker


def inputs(native=False):
    paths = [ARENA, LIB, *MEMORY, SDK / 'rust-toolchain.toml', MANIFEST,
             *[p for p in (ROOT / 'verification/tools').iterdir()
               if p.is_file() and p.suffix in ('.py', '.toml', '.nix', '.patch')],
             *[p for p in PROOFS.rglob('*') if p.is_file()],
             *[creusot.PROOF_DIR/n for n in ('Cargo.toml','Cargo.lock','why3find.json')]]
    if native:
        paths += [ROOT / 'tools/env.sh', SDK / 'tools/env.sh', SDK / '.cargo/config.toml']
        names = subprocess.check_output(['git', '-C', str(ROOT / 'cdk-rsx'), 'ls-files', 'ver1'], text=True).splitlines()
        paths += [ROOT / 'cdk-rsx' / name for name in names]
    return list(dict.fromkeys(paths))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def regular_parents(path,root):
    kani.require(path.is_relative_to(root) and run_receipt.regular(path)
        and all(not p.is_symlink() and p.is_dir() for p in path.parents if p==root or root in p.parents),
        'Hylix histories nonregular authored input/parent: '+str(path))


def manifest():
    data=tomllib.loads(MANIFEST.read_text())
    physical={p.relative_to(PROOFS).as_posix():p for p in PROOFS.rglob('*') if p.is_file() or p.is_symlink()}
    expected={n.removeprefix('hylix-histories/'):v for n,v in data['files'].items()}
    expected.update(data['deductive_files'])
    kani.require(set(physical)==set(expected),'Hylix histories physical authored proof input inventory changed')
    for name,path in physical.items():
        regular_parents(path,PROOFS)
        kani.require(kani.sha(path)==expected[name],'Hylix histories proof/support pin changed: '+name)
        kani.require(re.search(r'\bkani\s*::\s*(?:assume|stub|stub_verified|requires|ensures|modifies)\b',path.read_text()) is None,
            'Hylix histories unchecked Kani assumption/stub or contract instrumentation')
    std=(PROOFS/'creusot/stdlib.rs').read_text()
    kani.require(std.count('#[trusted]')==3 and set(re.findall(r'fn (map_[a-z]+)',std))=={'map_new','map_get','map_insert'},
        'Unexpected private standard-library TCB')
    for name in ('model.rs','checked.rs','witness.rs'):
        kani.require('#[trusted]' not in (PROOFS/'creusot'/name).read_text(),'Unchecked descriptor algorithm/model')
    return data


def selected_arena():
    source = ARENA.read_text()
    fragments = {marker: complete_item(source, marker) for marker in DECLARATIONS + METHODS}
    start = source.index('const MAGIC:')
    end = source.index('#[derive(Clone, Copy)]\nstruct Header')
    constants = source[start:end]
    kani.require(constants.count('const DESCRIPTOR_CACHE_ENTRIES: usize = 16;') == 1
                 and constants.count('const HEADER_CACHE_ENTRIES: usize = 16;') == 1,
                 'Hylix histories production geometry changed')
    body = ('use crate::{Error, Result};\nuse crate::memory::Memory;\nuse core::cell::{Cell, RefCell};\n'
            + '\n'.join(fragments[marker] for marker in DECLARATIONS) + '\n' + constants
            + '\nimpl<M: Memory> Arena<M> {\n'
            + '\n'.join(fragments[marker] for marker in METHODS) + '\n}\n')
    fragments['constants'] = constants
    return body, {name: hashlib.sha256(text.encode()).hexdigest() for name, text in fragments.items()}


def staged(suite):
    body, fragments = selected_arena()
    proof = PROOFS / 'kani' / SUITES[suite][0]
    tail = '\n#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\n'
    tail += 'include!(' + json.dumps(str(proof)) + '); }\n'
    constant = [line for line in LIB.read_text().splitlines() if line.startswith('pub const HYLIX_FORMAT:')]
    kani.require(len(constant) == 1, 'Hylix format constant changed')
    files = {
        'main.rs': ('#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\n'
                    'pub mod memory;pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
                    'mod working_set;mod arena;\n' + constant[0] + '\nfn main() {}\n').encode(),
        'arena.rs': (body + tail).encode(),
        'working_set.rs': (PROOFS / 'kani/provider.rs').read_bytes(),
        'memory.rs': MEMORY[0].read_bytes(),
    }
    for path in MEMORY[1:]: files['memory/' + path.name] = path.read_bytes()
    return files, fragments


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
                     for name, data in files.items()), 'Hylix histories canonical source changed')


def directory(label):
    output = kani.TEMP / ('hylix-histories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def proof_environment(output):
 base=kani.environment()
 env=dict(BASE_ENVIRONMENT)
 env.update({name:base[name] for name in ('KANI_HOME','RUSTUP_HOME','RUSTUP_AUTO_INSTALL','RUSTC','CARGO','RUSTUP_TOOLCHAIN','PYTHONDONTWRITEBYTECODE')})
 env.update(PATH=str(kani.KANI/'toolchain/bin')+':'+BASE_ENVIRONMENT['PATH'],CARGO_HOME=str(kani.TEMP/'hylix-histories-cargo-home'),
  RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',TMPDIR=str(output/'temp'))
 return env,dict(env)


def proof_command(output, suite):
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]): argv += ['--harness', name]
    return list(map(str, argv))


def validate_proof_declaration(metadata, output, suite):
    _, settings = proof_environment(output)
    kani.require(metadata['command'] == proof_command(output, suite)
                 and metadata['environment'] == settings
                 and metadata['manifest_sha256']==kani.sha(MANIFEST) and metadata['cwd']==str(ROOT)
                 and metadata['scope']==SCOPE and metadata['target']==kani.PIN['target']
                 and metadata['harness_timeout_seconds']==90 and metadata['helper_environment']==BASE_ENVIRONMENT,
                 'Hylix histories proof command/settings differ from canonical declaration')


def validate_report(report, suite, code, manifest):
    key = 'hylix-histories-' + suite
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
                     'Hylix histories negative failed away from designated source assertion')
    return result


def check_sources(paths, before, receipt, suite, output, tools):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Hylix histories source changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)


@controlled_helpers
def run(suite):
    register()
    original=run_receipt.checkout(ROOT)
    paths=inputs()
    before = snapshot(paths)
    inventory = manifest()
    kani.kani_obligations.required('hylix-histories-' + suite, SUITES[suite][1], manifest=inventory)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments=stage(output,suite)
    (output/'temp').mkdir()
    env, settings = proof_environment(output)
    argv = proof_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {**original,'sources':before,'staged':files,'binaries':tools,'cwd':str(ROOT),'helper_environment':dict(BASE_ENVIRONMENT),
        'scope':SCOPE,'target':kani.PIN['target'],'harness_timeout_seconds':90, 'sourceFragments':fragments, 'suite': suite, 'command': list(map(str, argv)),
        'manifest_sha256': kani.sha(MANIFEST), 'environment': settings})
    print('HYLIX_HISTORIES_RUN', suite, output, flush=True)
    code,capped=process(output,'run',argv,env,180,ROOT)
    kani.require(not capped,'Outer Kani process capped')
    check_sources(paths, before, receipt, suite, output, tools)
    summary = kani.validate_run(output, 'hylix-histories-' + suite, code, manifest=inventory)
    validate_report(json.loads((output / 'result.json').read_text()), suite, code, inventory)
    seal = checkpoint_seal.capture(output, kind='hylix-histories-kani', qualification={'suite': suite, 'summary': summary})
    print('HYLIX_HISTORIES_PASS', suite, output, seal, flush=True)
    return output, seal


@controlled_helpers
def body_control():
 original=run_receipt.checkout(ROOT);manifest();paths=inputs();before=snapshot(paths);output=directory('body-control')
 files=deductive_files()
 for name,data in files.items():
  path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
 path=output/'src/lib.rs';source=path.read_text();anchor='after.before = at;'
 kani.require(source.count(anchor)==1,'extent neighbor control anchor changed')
 path.write_text(source.replace(anchor,'after.before = slab.before;'))
 staged={n:kani.sha(output/n) for n in files}
 receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':staged,'binaries':{},
  'helper_environment':dict(BASE_ENVIRONMENT),'control':'resealed wrong successor before key','cwd':str(output)})
 try:verify_deductive_stage(output,None)
 except RuntimeError as error:
  kani.require(str(error)=='Canonical deductive source changed','unrelated graph body rejection')
  receipt.verify();kani.require(snapshot(paths)==before,'graph control inputs changed')
  seal=checkpoint_seal.capture(output,kind='hylix-histories-body-control',qualification={'status':'EXPECTED_REJECTION'})
  print('HYLIX_HISTORIES_BODY_REJECTED',output,seal,flush=True);return output,seal
 raise RuntimeError('altered extent successor admitted')


NATIVE_CASES=(
 ('lib','arena::allocator_tests::counter_exhaustion_seals_live_slab_and_replaces_its_identity_on_reuse'),
 ('lib','arena::allocator_tests::cached_tokens_cannot_resurrect_from_imitated_headers_after_empty_slab_coalescing'),
 ('arena','mixed_reuse_resize_and_reopen_preserves_all_live_blocks'),
 ('slab_reuse','coalesces_both_neighbors_then_splits_without_growing_or_touching_live_bytes'),
 ('slab_reuse','metadata_islands_remain_protected_and_descriptor_slots_reuse_after_churn'),
 ('slab_reuse','every_coalescing_io_failure_after_mutation_aborts_and_host_snapshot_restores'))
NATIVE_SCOPE=('six finite complete-SDK actual Arena tests: exhausted generation identity, stale-token refusal, '
 'split/coalesce live-byte frames, protected metadata islands and descriptor reuse, resize/reopen, '
 'and post-mutation I/O abort with independent host-snapshot restoration; no universal physical history, '
 'map-to-cache refinement, allocation-origin authority or IC rollback theorem')


def process_record(output,label,command,env,cap,cwd=None,expected=0):
 cwd=output if cwd is None else cwd
 data=json.loads((output/(label+'.process.json')).read_text())
 kani.require(data=={'command':command,'cwd':str(cwd),'environment':dict(env),'returncode':expected,
  'capped':False,'timeout_seconds':cap} and type(data['returncode']) is int
  and type(data['timeout_seconds']) is int and type(data['capped']) is bool
  and (output/(label+'.exit')).read_text()==str(expected)+'\n',
  'Hylix histories actual process differs from canonical declaration: '+label)
 kani.require((output/(label+'.log')).read_text()==(output/(label+'.stdout')).read_text()
  +(output/(label+'.stderr')).read_text(),'Hylix histories process log differs: '+label)


def native_case(stdout,stderr,code,name):
 kani.require(type(code) is int and code==0 and not stderr and '\nrunning 1 test\n' in stdout
  and ('test '+name+' ... ok\n') in stdout and re.search(r'^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; '
  r'\d+ filtered out; finished in [0-9.]+s$',stdout,re.M),'Exact full-SDK case did not execute once: '+name)


def native_artifacts(output,rows):
 artifacts={}
 manifest=SDK/'crates/cdk-rsx-engine-hylix/Cargo.toml'
 for target,src,kind,name in (('lib',LIB,'lib','cdk_rsx_engine_hylix'),
   ('arena',ARENA.parents[1]/'tests/arena.rs','test','arena'),
   ('slab_reuse',ARENA.parents[1]/'tests/slab_reuse.rs','test','slab_reuse')):
  found=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable')
   and r.get('manifest_path')==str(manifest) and r['target']['name']==name and r['target']['src_path']==str(src)
   and r['target']['kind']==[kind] and r['profile']['test'] is True]
  kani.require(len(found)==1,'Missing exact full-SDK native artifact: '+target)
  artifact=Path(found[0]['executable']);prefix=output/'target'/kani.PIN['target']/'debug/build/cdk-rsx-engine-hylix'
  kani.require(artifact.is_relative_to(prefix),'Native artifact leaves owned content target')
  relative=artifact.relative_to(prefix).as_posix()
  kani.require(re.fullmatch(r'([0-9a-f]{16})/out/'+name+r'-\1',relative) is not None,
   'Unexpected content-Cargo native artifact layout: '+relative)
  artifacts[target]=artifact
 return artifacts


def native_commands(cargo):
 metadata=[str(cargo),'metadata','--manifest-path',str(SDK/'Cargo.toml'),'--locked','--offline','--format-version','1']
 build=[str(cargo),'test','--manifest-path',str(SDK/'Cargo.toml'),'--locked','--offline','--target',kani.PIN['target'],
  '-p','cdk-rsx-engine-hylix','--lib','--test','arena','--test','slab_reuse','--no-run','--message-format=json']
 return metadata,build


def validate_native_declaration(metadata,data,cargo,env,sources,output):
 commands=native_commands(cargo)
 kani.require(data['metadata_command']==commands[0] and data['build_command']==commands[1]
  and metadata['commands']==list(commands) and metadata['environment']==env and metadata['environmentSources']==sources
  and metadata['cwd']==str(SDK) and metadata['target']==kani.PIN['target'] and metadata['scope']==NATIVE_SCOPE
  and metadata['budgets']=={'metadata':120,'build':180,'case':30} and metadata['helper_environment']==BASE_ENVIRONMENT
  and metadata['tests']==[list(c) for c in NATIVE_CASES]
  and metadata['staged']=={'native-tests.json':kani.sha(output/'native-tests.json')}
  and metadata['provisioned']==physical_sdk()
  and json.loads((output/'native-tests.json').read_text())==[list(c) for c in NATIVE_CASES],
  'Hylix histories native canonical declaration differs')


@controlled_helpers
def native():
 original=run_receipt.checkout(ROOT);manifest();physical_sdk();paths=inputs(native=True);before=snapshot(paths)
 compiler=native_witness.compiler_identity();cargo=(Path(compiler['path']).parent/'cargo').resolve()
 binaries={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}}
 output=directory('native');(output/'temp').mkdir()
 env,sources=native_sdk.native_environment(output,Path(compiler['path']))
 commands=native_commands(cargo);declared=output/'native-tests.json';declared.write_text(json.dumps(NATIVE_CASES,indent=2)+'\n')
 receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':{'native-tests.json':kani.sha(declared)},
  'binaries':binaries,'commands':list(commands),'environment':dict(env),'environmentSources':sources,'scope':NATIVE_SCOPE,
  'cwd':str(SDK),'target':kani.PIN['target'],'helper_environment':dict(BASE_ENVIRONMENT),
  'budgets':{'metadata':120,'build':180,'case':30},'tests':[list(c) for c in NATIVE_CASES],'provisioned':physical_sdk()})
 print('HYLIX_HISTORIES_NATIVE',output,flush=True)
 external={**sources,compiler['path']:compiler['sha256'],str(cargo):binaries['cargo']['sha256']}
 def unchanged():
  receipt.verify();manifest();physical_sdk();physical_stage(output,{'native-tests.json':b''});kani.require(snapshot(paths)==before,'Full native source changed')
  kani.require(native_witness.compiler_identity()==compiler,'Native compiler changed')
  kani.require(all(run_receipt.regular(Path(k)) and kani.sha(Path(k))==v for k,v in external.items()),'Native external input changed')
 code,capped=process(output,'metadata',commands[0],env,120,SDK);unchanged()
 kani.require(not capped and code==0,'Native metadata failed')
 graph=json.loads((output/'metadata.stdout').read_text());deps=native_sdk.dependency_snapshot(graph,SDK,package='cdk-rsx-engine-hylix');external.update(deps)
 code,capped=process(output,'build',commands[1],env,180,SDK);unchanged()
 kani.require(not capped and code==0,'Native build failed: '+str(output))
 artifacts=native_artifacts(output,[json.loads(x) for x in (output/'build.stdout').read_text().splitlines()])
 artifacts_record={k:{'path':str(v.relative_to(output)),'sha256':native_witness.executable_hash(v)} for k,v in artifacts.items()}
 for index,(target,name) in enumerate(NATIVE_CASES):
  label='case-'+str(index);command=[str(artifacts[target]),'--exact',name]
  code,capped=process(output,label,command,env,30,SDK);unchanged();kani.require(not capped,'Native case capped')
  native_case((output/(label+'.stdout')).read_text(),(output/(label+'.stderr')).read_text(),code,name)
 data={'metadata_command':commands[0],'build_command':commands[1],'artifacts':artifacts_record,'dependencies':deps}
 (output/'native.json').write_text(json.dumps(data,indent=2)+'\n')
 validate_native_declaration(json.loads((output/'inputs.json').read_text()),data,cargo,env,sources,output)
 validate_native_execution(output,data,env)
 seal=checkpoint_seal.capture(output,kind='hylix-histories-native',qualification={'cases':len(NATIVE_CASES)},external=external)
 print('HYLIX_HISTORIES_NATIVE_PASS',output,seal,flush=True);return output,seal


def validate_native_execution(output,data,env):
 for label,command,cap in (('metadata',data['metadata_command'],120),('build',data['build_command'],180)):
  process_record(output,label,command,env,cap,SDK)
 artifacts=native_artifacts(output,[json.loads(x) for x in (output/'build.stdout').read_text().splitlines()])
 kani.require(data['artifacts']=={k:{'path':str(v.relative_to(output)),'sha256':native_witness.executable_hash(v)}
  for k,v in artifacts.items()},'Native artifacts changed')
 for index,(target,name) in enumerate(NATIVE_CASES):
  label='case-'+str(index);process_record(output,label,[str(artifacts[target]),'--exact',name],env,30,SDK)
  native_case((output/(label+'.stdout')).read_text(),(output/(label+'.stderr')).read_text(),0,name)


def audit_native(output,metadata,seal):
 current=run_receipt.checkout(ROOT);manifest();physical_sdk();physical_stage(output,{'native-tests.json':b''})
 record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=metadata['binaries'])
 kani.require(record['kind']=='hylix-histories-native' and record['qualification']=={'cases':len(NATIVE_CASES)}
  and metadata['sources']==snapshot(inputs(native=True)), 'Native source closure changed')
 compiler=native_witness.compiler_identity();cargo=(Path(compiler['path']).parent/'cargo').resolve()
 kani.require(metadata['binaries']=={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}},'Native tools changed')
 env,sources=native_sdk.native_environment(output,Path(compiler['path']));data=json.loads((output/'native.json').read_text())
 validate_native_declaration(metadata,data,cargo,env,sources,output);validate_native_execution(output,data,env)
 deps=native_sdk.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),SDK)
 kani.require(data['dependencies']==deps and record['external']=={**deps,**sources,compiler['path']:compiler['sha256'],str(cargo):metadata['binaries']['cargo']['sha256']},'Native external closure changed')


@controlled_helpers
def audit(output,seal):
    register()
    output = Path(output).resolve()
    metadata = json.loads((output / 'inputs.json').read_text())
    current = run_receipt.checkout(ROOT)
    if 'expected' in metadata:
        audit_deductive(output,metadata,seal)
        print('HYLIX_HISTORIES_AUDIT_PASS',output,seal,flush=True);return
    if 'tests' in metadata:
        audit_native(output, metadata, seal)
        print('HYLIX_HISTORIES_AUDIT_PASS', output, seal, flush=True)
        return
    kind = 'hylix-histories-kani' if 'suite' in metadata else 'hylix-histories-body-control'
    record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=metadata['binaries'])
    kani.require(record['kind'] == kind, 'Wrong cache artifact kind')
    paths = inputs()
    kani.require(metadata['sources'] == snapshot(paths), 'Hylix histories audit input closure changed')
    if kind == 'hylix-histories-kani':
        suite = metadata['suite']
        validate_proof_declaration(metadata, output, suite)
        verify_stage(output, suite)
        _, fragments = staged(suite)
        kani.require(metadata['sourceFragments'] == fragments and metadata['scope'] == SCOPE,
                     'Hylix histories source fragments/scope changed')
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = int((output / 'run.exit').read_text())
        inventory = manifest()
        kani.validate_run(output, 'hylix-histories-' + suite, code, manifest=inventory)
        validate_report(json.loads((output / 'result.json').read_text()), suite, code, inventory)
    else:
        validate_body_control(output,metadata,record)
    print('HYLIX_HISTORIES_AUDIT_PASS', output, seal, flush=True)


def validate_body_control(output,metadata,record):
    kani.require(metadata['helper_environment']==BASE_ENVIRONMENT and metadata['cwd']==str(output)
        and metadata['control']=='resealed wrong successor before key' and metadata['binaries']=={},'Body control declaration changed')
    files=deductive_files()
    files['src/lib.rs']=files['src/lib.rs'].replace(b'after.before = at;',b'after.before = slab.before;')
    physical_stage(output,files)
    kani.require(metadata['staged']=={n:hashlib.sha256(v).hexdigest() for n,v in files.items()}
        and record['qualification']=={'status':'EXPECTED_REJECTION'},'Body-control full stage/result declaration differs')
    kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data
        for name,data in files.items()),'Body-control exact mutation changed')
    try:verify_deductive_stage(output,None)
    except RuntimeError as error:
        kani.require(str(error)=='Canonical deductive source changed','Unrelated body-control audit rejection')
        return
    raise RuntimeError('Body-control canonical source guard admitted mutation')



DEDUCTIVE_SCOPE=('arbitrary finite descriptor-map metadata replacement; exact source link_extent body with reversible '
 'receiver-type specialization to exclusive Graph and checked HashMap read/write/must seam; same origin field is framed '
 'and protected metadata-island sequence, bounded ordered nonoverlap and reciprocal-link premises are explicit; '
 'checked final metadata client clears old descriptor fields while retaining its counter and consumes caller-held pending metadata without '
 'creating a second physical allocation; no actual cache/WorkingSet correspondence, provider permission, '
 'allocator-bin/slot/header invariant, arbitrary physical history or I/O-error/IC rollback theorem')



def cargo_configuration(cwd,home,allowed=()):
    allowed=set(map(str,allowed));found=set()
    for base in (cwd,*cwd.parents):
        for name in ('config','config.toml'):
            path=base/'.cargo'/name
            if path.exists() or path.is_symlink():found.add(str(path))
    for name in ('config','config.toml'):
        path=home/name
        if path.exists() or path.is_symlink():found.add(str(path))
    kani.require(found==allowed,'Unlisted Cargo configuration or missing canonical config')
    for name in found:
        path=Path(name);kani.require(run_receipt.regular(path) and not path.parent.is_symlink(),'Nonregular Cargo configuration')


def physical_stage(output,files):
    authored={n for n in files}
    allowed_dirs={'temp','target','verif','goal-inventory','.why3find'}
    generated={'inputs.json','inventory.json','checkpoint-seal.json','native.json','native-tests.json','result.json','run.exit','run.log'}
    for label in ('translate','prove','metadata','build',*[f'case-{i}' for i in range(len(NATIVE_CASES))]):
        generated.update(label+'.'+suffix for suffix in ('stdout','stderr','exit','log','process.json'))
    for path in output.rglob('*'):
        relative=path.relative_to(output).as_posix();top=relative.split('/')[0]
        if top in allowed_dirs:
            kani.require(not (output/top).is_symlink(),'Symlinked generated output root: '+top)
            continue
        if path.is_dir():
            kani.require(not path.is_symlink() and any(n.startswith(relative+'/') for n in authored),
                'Unlisted authored source directory: '+relative)
        else:
            kani.require(relative in authored or relative in generated,'Unlisted authored source/build/config input: '+relative)
            regular_parents(path,output)
    for name in files:regular_parents(output/name,output)


def physical_sdk():
    names=subprocess.check_output(['git','-C',str(ROOT/'cdk-rsx'),'ls-files','ver1'],text=True).splitlines()
    expected={name.removeprefix('ver1/') for name in names}
    bridge=SDK/'.rustup'
    common=Path(kani.git(ROOT,'rev-parse','--git-common-dir'))
    if not common.is_absolute():common=ROOT/common
    destination=common.resolve().parent/'cdk-rsx/ver1/.rustup'
    kani.require(bridge.is_symlink() and bridge.resolve(strict=True)==destination.resolve(strict=True),
        'Unexpected preprovisioned product Rustup link')
    physical={p.relative_to(SDK).as_posix() for p in SDK.rglob('*') if (p.is_file() or p.is_symlink()) and p!=bridge}
    kani.require(physical==expected,'Native physical SDK authored-input population changed')
    for name in expected:regular_parents(SDK/name,SDK)
    cargo_configuration(SDK,kani.TEMP/'product-cargo-home',(SDK/'.cargo/config.toml',))
    return {'product_rustup':{'path':str(bridge),'target':str(destination.resolve(strict=True))}}


def deductive_files(control=None):
 kani.require(control in (None,'semantic','erasure'),'Unknown deductive control')
 source=ARENA.read_text()
 slab=complete_item(source,'#[derive(Clone, Copy, Default)]\nstruct Slab')
 link=complete_item(source,'fn link_extent(')
 body=(PROOFS/'creusot/checked.rs').read_text()
 kani.require(re.sub(r'\s+','',creusot.function_body(body,'link_extent_proof'))==re.sub(r'\s+','',creusot.function_body(link,'link_extent')),
  'Checked descriptor relink body differs from exact source specialization')
 witness=(PROOFS/'creusot/witness.rs').read_text()
 if control=='semantic':witness=witness.replace('// SEMANTIC_CONTROL','proof_assert!(graph.rows@[4224].before==4160u64);')
 if control=='erasure':body=body.replace('after.before = at;','after.before = slab.before;')
 root=('#![feature(allocator_api)]\n#![allow(dead_code)]\n'
  '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little endian only");\n'
  'use creusot_std::prelude::*;\nuse creusot_std::prelude::{Clone,Default};\nuse std::collections::HashMap;\n'
  +slab+'\n'
  +'struct Graph {rows:HashMap<u64,Slab>,origin:u64}\n'
  +'impl Graph {#[trusted]\n'+link+'\n}\n'
  +'include!("stdlib.rs");\ninclude!("model.rs");\n#[path="checked.rs"]mod checked;\n'
  +'use checked::*;\n#[path="witness.rs"]mod witness;\n')
 result={'src/lib.rs':root.encode(),'src/checked.rs':body.encode(),'src/witness.rs':witness.encode()}
 for name in ('model.rs','stdlib.rs'):result['src/'+name]=(PROOFS/'creusot'/name).read_bytes()
 for name in ('Cargo.toml','Cargo.lock','why3find.json'):result[name]=(creusot.PROOF_DIR/name).read_bytes()
 return result


def deductive_environment(output):
 env=dict(BASE_ENVIRONMENT);tool=creusot.TOOL.resolve().name
 env.update(PATH=str(creusot.TOOL/'bin')+':'+BASE_ENVIRONMENT['PATH'],CARGO_HOME=str(creusot.INSTALL/'cargo-home'),
  CARGO_TARGET_DIR=str(creusot.INSTALL/'targets'/tool),XDG_CACHE_HOME=str(creusot.INSTALL/'cache'/tool),
  XDG_CONFIG_HOME=str(creusot.INSTALL/'config'),TMPDIR=str(output/'temp'))
 return env


def process(output,label,command,env,cap,cwd=None):
 cwd=output if cwd is None else cwd
 with (output/(label+'.stdout')).open('w') as out,(output/(label+'.stderr')).open('w') as err:
  child=subprocess.Popen(command,cwd=cwd,env=dict(env),stdout=out,stderr=err,start_new_session=True)
  capped=False
  try:code=child.wait(cap)
  except subprocess.TimeoutExpired:
   capped=True;os.killpg(child.pid,signal.SIGTERM)
   try:code=child.wait(5)
   except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL);code=child.wait()
 record={'command':command,'cwd':str(cwd),'environment':dict(env),'returncode':code,'capped':capped,'timeout_seconds':cap}
 (output/(label+'.process.json')).write_text(json.dumps(record,indent=2)+'\n')
 (output/(label+'.exit')).write_text(str(code)+'\n')
 (output/(label+'.log')).write_text((output/(label+'.stdout')).read_text()+(output/(label+'.stderr')).read_text())
 return code,capped


DEDUCTIVE_EXPECTED={**{'checked/impl_Graph/'+n+'/proof.json':'vc_'+n for n in ('link_extent_proof','must','slab','save_slab')},
 'checked/publish_replacement/proof.json':'vc_publish_replacement','impl_Clone_for_Slab/clone/proof.json':'vc_clone_Slab',
 'impl_Default_for_Slab/default/proof.json':'vc_default_Slab','replacement_law/proof.json':'vc_replacement_law',
 'witness/witness/proof.json':'vc_witness','geometry_transport/proof.json':'vc_geometry_transport'}
ERASURE_TARGET='checked::<impl Graph>::link_extent_proof'


def deductive_commands(output,control):
 base=list(map(str,[creusot.TOOL/'bin/cargo-creusot','creusot']))
 tail=['--','--locked','--offline','--target',kani.PIN['target']]
 result=[base+['--erasure-check=error','--only=coma']+tail]
 if control!='erasure':result.append(base+['--only=prove','-j','4']+tail)
 return result


def verify_deductive_stage(output,control):
 manifest();files=deductive_files(control);physical_stage(output,files)
 cargo_configuration(output,creusot.INSTALL/'cargo-home')
 kani.require({p.relative_to(output).as_posix() for p in (output/'src').rglob('*') if p.is_file()}=={n for n in files if n.startswith('src/')}
  and all(run_receipt.regular(output/n) and (output/n).read_bytes()==v for n,v in files.items()),'Canonical deductive source changed')


def deductive_identity():
 creusot.validate_source()
 return {'creusot':creusot.validate_binaries(),'imports':allocator_return.tool_source_closure()}


def validate_deductive_declaration(metadata,output,control):
 kani.require(metadata['control']==control and metadata['scope']==DEDUCTIVE_SCOPE and metadata['cwd']==str(output)
  and metadata['target']==kani.PIN['target'] and metadata['environment']==deductive_environment(output)
  and metadata['commands']==deductive_commands(output,control) and metadata['helper_environment']==BASE_ENVIRONMENT
  and metadata['budgets']=={'translate':180,'prove':240,'why3_seconds':5,'why3_depth':6}
  and metadata['expected']==DEDUCTIVE_EXPECTED and metadata['sourceFragments']==selected_arena()[1]
  and metadata['staged']=={n:hashlib.sha256(v).hexdigest() for n,v in deductive_files(control).items()},
  'Hylix histories deductive declaration differs from canonical scope/environment/commands/stage')


def inventory_record(output,inventory):
 (output/'inventory.json').write_text(json.dumps({'goals':{k:sorted(v) for k,v in inventory.goals.items()},'hashes':inventory.hashes},indent=2)+'\n')


def enumerate_goals(output,root,printed):
 return creusot_report.goal_inventory(root,DEDUCTIVE_EXPECTED,creusot.TOOL/'bin/why3',
  load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',
  cwd=output,env=deductive_environment(output),output_dir=printed,translation_root=root)


def validate_deductive_result(output,control,inventory):
 env=deductive_environment(output);commands=deductive_commands(output,control)
 if control=='erasure':
  process_record(output,'translate',commands[0],env,180,expected=1)
  creusot.require_erasure_rejection((output/'translate.log').read_text(),1,ERASURE_TARGET)
  kani.require(not (output/'prove.process.json').exists() and not (output/'inventory.json').exists(),'Erasure failure exported proof evidence')
  return {'status':'EXPECTED_ERASURE_REJECTION'}
 process_record(output,'translate',commands[0],env,180)
 creusot.require_no_fatal_diagnostics((output/'translate.log').read_text(),[])
 process_record(output,'prove',commands[1],env,240,expected=1 if control=='semantic' else 0)
 if control=='semantic':
  creusot.require_logical_rejection((output/'prove.log').read_text(),1,'vc_witness')
  return creusot_report.validate_negative_directory(output/'verif/page_pool_creusot_rlib',inventory,DEDUCTIVE_EXPECTED,'witness/witness/proof.json')
 creusot.require_no_fatal_diagnostics((output/'prove.log').read_text(),[])
 return creusot_report.validate_directory(output/'verif/page_pool_creusot_rlib',inventory,DEDUCTIVE_EXPECTED)


@controlled_helpers
def deductive(control=None):
 original=run_receipt.checkout(ROOT);manifest();paths=inputs();before=snapshot(paths);tools=deductive_identity()
 output=directory('deductive-'+str(control));(output/'temp').mkdir()
 files=deductive_files(control)
 for name,data in files.items():
  path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
 metadata={**original,'sources':before,'staged':{n:kani.sha(output/n) for n in files},'binaries':tools,
  'scope':DEDUCTIVE_SCOPE,'control':control,'cwd':str(output),'target':kani.PIN['target'],'environment':deductive_environment(output),
  'helper_environment':dict(BASE_ENVIRONMENT),'commands':deductive_commands(output,control),
  'budgets':{'translate':180,'prove':240,'why3_seconds':5,'why3_depth':6},'expected':DEDUCTIVE_EXPECTED,
  'sourceFragments':selected_arena()[1]}
 receipt=run_receipt.write(ROOT,output,metadata)
 print('HYLIX_HISTORIES_DEDUCTIVE',control,output,flush=True)
 def unchanged():
  receipt.verify();kani.require(snapshot(paths)==before,'Deductive source closure changed')
  verify_deductive_stage(output,control);kani.require(deductive_identity()==tools,'Deductive tool/import closure changed')
 verify_deductive_stage(output,control)
 commands=metadata['commands'];env=metadata['environment'];process(output,'translate',commands[0],env,180);unchanged()
 inventory=None
 if control!='erasure':
  process_record(output,'translate',commands[0],env,180)
  inventory=enumerate_goals(output,output/'verif/page_pool_creusot_rlib',output/'goal-inventory');inventory_record(output,inventory)
  print('HYLIX_HISTORIES_GOAL_INVENTORY',json.dumps({k:sorted(v) for k,v in inventory.goals.items()}),flush=True)
  process(output,'prove',commands[1],env,240);unchanged();inventory.verify()
 summary=validate_deductive_result(output,control,inventory);validate_deductive_declaration(metadata,output,control)
 seal=checkpoint_seal.capture(output,kind='hylix-histories-deductive',qualification={'control':control,'summary':summary},
  external={} if inventory is None else inventory.hashes)
 print('HYLIX_HISTORIES_DEDUCTIVE_PASS',control,output,seal,summary,flush=True);return output,seal


def fresh_inventory(output):
 root=output/'verif/page_pool_creusot_rlib';record=json.loads((output/'inventory.json').read_text())
 inventory=creusot_report.GoalInventory({k:frozenset(v) for k,v in record['goals'].items()},
  (root,creusot.TOOL/'share/why3find/packages/creusot'),(creusot.TOOL/'bin/why3',creusot.TOOL/'creusot_why3.conf'),record['hashes'])
 inventory.verify()
 with tempfile.TemporaryDirectory(prefix='hylix-histories-audit-',dir=kani.TEMP) as temporary:
  copy=Path(temporary)/'translation'
  for source in root.rglob('*'):
   if source.is_file() and source.suffix in ('.coma','.why','.mlw'):
    kani.require(run_receipt.regular(source),'Symlinked raw translation')
    dest=copy/source.relative_to(root);dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(source,dest)
  fresh=enumerate_goals(output,copy,Path(temporary)/'inventory')
  kani.require(fresh.goals==inventory.goals,'Fresh independent raw Coma scope differs');fresh.verify()
 return inventory


def audit_deductive(output,metadata,seal):
 current=run_receipt.checkout(ROOT);record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=metadata['binaries'])
 kani.require(record['kind']=='hylix-histories-deductive' and metadata['sources']==snapshot(inputs())
  and metadata['binaries']==deductive_identity(),'Deductive source/tool closure changed')
 control=metadata['control'];validate_deductive_declaration(metadata,output,control);verify_deductive_stage(output,control)
 inventory=None if control=='erasure' else fresh_inventory(output)
 kani.require(record['external']==({} if inventory is None else inventory.hashes),'Deductive external inventory differs')
 summary=validate_deductive_result(output,control,inventory)
 kani.require(record['qualification']=={'control':control,'summary':summary},'Deductive result declaration changed')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'body-control', 'audit', 'deductive', 'semantic', 'erasure', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.hylix-histories.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Audit needs output and original seal SHA256')
            audit(args.output, args.seal_sha256)
            return
        artifacts = []
        if args.suite in ('all','deductive'):artifacts.append(deductive())
        if args.suite in ('all','semantic'):artifacts.append(deductive('semantic'))
        if args.suite in ('all','erasure'):artifacts.append(deductive('erasure'))
        if args.suite in ('all', 'native'): artifacts.append(native())
        if args.suite in ('all', 'body-control'): artifacts.append(body_control())
        for suite in ((args.suite,) if args.suite in SUITES else ()):
            artifacts.append(run(suite))
        for output, seal in artifacts: audit(output, seal)
        print('HYLIX_HISTORIES_COHORT', json.dumps({str(output): seal for output, seal in artifacts}), flush=True)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(1)
