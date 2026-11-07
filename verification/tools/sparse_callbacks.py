#!/usr/bin/env python3
"""Actual native sparse direct-byte callback bodies and owning clients."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, os, re, subprocess, sys, tomllib, uuid
import kani, native_callbacks, native_witness, run_receipt, creusot, creusot_report, native_callback_frontend as frontend, trusted_items

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/sparse-callbacks'
MANIFEST = Path(__file__).with_suffix('.toml')
DIRECT_NATIVE = ROOT / 'verification/proofs/provider/native/direct_bytes.rs'
STDLIB_SHA256 = 'e637d43aaf9f86babfdfece49b30f78e7ee0bafe545025103d490514a2b505b7'
SUITES = {'constructed-read': ('direct.rs', {'memory::proofs::actual_sparse_direct_read_owner'}),
          'supplied-read': ('direct.rs', {'memory::proofs::supplied_sparse_direct_read_owner'}),
          'leaves': ('leaves.rs', {'memory::proofs::'+n for n in (
              'actual_native64_conversion_and_map_error',
              'actual_direct_dense_reads_full_native_range_arithmetic',
              'actual_direct_dense_mutation_returns_error_and_rejoins_owner')}),
          'origin-negative': ('leaves.rs', {'memory::proofs::negative_direct_callback_uses_wrong_origin'}),
          'error-negative': ('leaves.rs', {'memory::proofs::negative_direct_error_discards_callback_write'}),
          'invocation-negative': ('leaves.rs', {'memory::proofs::negative_rejected_direct_callback_was_invoked'})}
NEGATIVES={'origin-negative':'NEGATIVE_CONTROL_DIRECT_CALLBACK_WRONG_ORIGIN',
           'error-negative':'NEGATIVE_CONTROL_DIRECT_ERR_DISCARDS_WRITE',
           'invocation-negative':'NEGATIVE_CONTROL_REJECTED_DIRECT_CALLBACK_INVOKED'}
SCOPE = ('native64 little-endian; complete actual VecMemory/VecBounds/Pool source; '
         'five real preallocated pages; supplied reviewed saved-image format unless constructed-read; '
         'fixed-image direct-byte callbacks; no growth/release/reentry, Wasm, arbitrary histories '
         'or general Rust provenance theorem')

def register():
    for name, (_, harnesses) in SUITES.items():
        kani.EXPECTED_HARNESSES['sparse-callbacks-' + name] = harnesses
    for name,message in NEGATIVES.items():kani.NEGATIVE_CONTROLS['sparse-callbacks-'+name]=message

def inputs():
    return list(dict.fromkeys([*native_callbacks.sources(), Path(__file__), MANIFEST, DIRECT_NATIVE,
        *[p for p in PROOFS.rglob('*') if p.is_file()]]))

def snapshot(paths):
    return {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}

def stage(output, suite):
    files = {}
    for source in native_callbacks.COMPONENTS[1:]:
        files['memory/' + source.name] = source.read_bytes()
    files['main.rs'] = b'#![allow(dead_code,unexpected_cfgs)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\ncompile_error!("direct callbacks require native64 little-endian");\nmod memory;fn main() {}\n'
    tail = ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(native_callbacks.SUPPORT))
        + '); include!(' + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); }\n')
    files['memory.rs'] = native_callbacks.MEMORY.read_bytes() + tail.encode()
    for name, data in files.items():
        path = output / name; path.parent.mkdir(parents=True, exist_ok=True); path.write_bytes(data)
    return {name: kani.sha(output / name) for name in files}

def verify_stage(output, suite):
    # Reconstruct exact expected source bytes independently of the staged receipt.
    import tempfile
    with tempfile.TemporaryDirectory() as directory:
        expected = stage(Path(directory), suite)
        run_receipt.verify_staged(output,expected)

def run(suite):
    register(); run_receipt.checkout(ROOT)
    manifest_bytes = MANIFEST.read_bytes(); manifest = tomllib.loads(manifest_bytes.decode())
    key = 'sparse-callbacks-' + suite
    kani.kani_obligations.required(key, SUITES[suite][1], manifest=manifest)
    paths = inputs(); before = snapshot(paths)
    kani.require(hashlib.sha256(manifest_bytes).hexdigest() == before[str(MANIFEST.relative_to(ROOT))],
                 'Sparse callback manifest changed')
    tools = kani.kani_install.capture(kani.TEMP)
    output = kani.TEMP / ('sparse-callbacks-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                          + '-' + suite + '-' + uuid.uuid4().hex[:8]); output.mkdir()
    files = stage(output, suite)
    env = kani.environment(); env['CARGO_HOME'] = str(kani.TEMP / 'sparse-callbacks-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--exact', '--harness-timeout', '90s', '--export-json', output / 'result.json']
    for harness in sorted(SUITES[suite][1]): command += ['--harness', harness]
    command += ['--cbmc-args', '--unwindset', native_callbacks.INITIALIZE_LOOP + ':50,' + native_callbacks.FIXTURE_LOOP + ':50']
    scope = SCOPE if suite in ('constructed-read','supplied-read') else 'native64 complete actual direct dense callback methods; arbitrary32-byte initialized owner, full-width native range arithmetic, exact ordinary Ok/Err effects and owner rejoin; scalar std witnesses; no sparse Store or metadata handoff'
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files,
        'toolIdentity': tools, 'scope': scope, 'suite': key, 'command': list(map(str, command))})
    print('Sparse callbacks', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify(); kani.require(snapshot(paths) == before, 'Sparse callback inputs changed')
    kani.kani_install.verify(tools, kani.TEMP); verify_stage(output, suite)
    kani.require(all(run_receipt.regular(output / name) for name in ('run.log', 'result.json')), 'Missing sparse reports')
    kani.validate_diagnostics((output / 'run.log').read_text())
    report=json.loads((output/'result.json').read_text())
    summary = kani.validate_report(report, key, result.returncode, manifest=manifest)
    if suite in NEGATIVES:
        required=kani.kani_obligations.required(key,SUITES[suite][1],manifest=manifest)
        marker=kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
        designated=[o for group in required.values() for o in group if o.category=='assertion' and o.description==marker]
        failures=[c for r in report['verification_results']['results'] for c in r['checks'] if c['status']=='Failure']
        kani.require(len(designated)==1 and len(failures)==1 and kani.kani_obligations.check_identity(failures[0])==designated[0],
            'Sparse callback negative failed away from designated assertion')
    print(json.dumps({'suite': key, 'summary': summary, 'output': str(output)}), flush=True)
    return output

ROOT_EXPECTED={
    'impl_VecBounds/contains_root/proof.json':'vc_contains_root',
    **{'impl_VecMemory/'+name+'/proof.json':'vc_'+name+suffix for name,suffix in
       (('from_bytes_root',''),('into_bytes_root',''),('bounds_root',''),('check_range_root',''),('read_root','_T'),('write_root','_T'))},
    **{name+'/proof.json':'vc_'+name for name in ('root_range_cases','root_read_client','root_write_client','constructed_root_owner')},
}
ROOT_CONTROLS={
    'semantic':('assert!(bytes[7] == value);','assert!(bytes[7] == value);\n    assert!(!fail || bytes[7] != value);'),
    'success-semantic':('assert!(bytes[7] == value);','assert!(bytes[7] == value);\n    assert!(fail || bytes[7] != value);'),
    'erasure':('start.checked_add(len)','start.checked_add(0)'),
    'nonroot':('#[requires(bytes.end <= page_pool::ROOT_BYTES)]',
        '#[requires(self.pages == 2usize && bytes.start == page_pool::PAGE_BYTES && bytes.end == page_pool::PAGE_BYTES + 1usize)]'),
}
ROOT_ERASURE_TARGET='memory::sparse_root::<impl memory::VecMemory>::check_range_root'
ROOT_SCOPE=('native64 little-endian normal-return actual root/extent guard and direct byte callback source; '
    'Vec length between one page and MAX_PAGES pages; requests end inside ROOT_BYTES or fail extent/arithmetic; '
    'no provider metadata reads, Store-page admission, saved-format constructor, physical origin from as_ptr, '
    'growth/release/reentry, general aliasing, Wasm or IC theorem; explicit native TryFrom/map_err/as_ptr std leaves')

def guarded_pool():
    source=frontend.annotate(native_callbacks.COMPONENTS[-1].read_text())
    anchor='    pub fn committed_pages(&self) -> usize {'
    kani.require(source.count(anchor)==1,'Original committed-pages target changed')
    return source.replace(anchor,'    #[creusot_std::prelude::requires(false)]\n'+anchor)

def audit_root_target(out):
    expected=trusted_items.decorated_function(guarded_pool(),'committed_pages')
    actual=trusted_items.decorated_function((out/'src/memory/page_pool.rs').read_text(),'committed_pages')
    kani.require(actual==expected and expected.count('#[creusot_std::prelude::requires(false)]')==1,
        'Original metadata target must retain exact unconditional false precondition')

def audit_root_coma(source,*,source_path=None):
    creusot_report.audit_checked_coma(source,source_path=source_path)
    programs=set(re.findall(r"^[ \t]*let[ \t]+([A-Za-z_][A-Za-z0-9_']*)",source,re.M))
    leaked={name for name in programs if re.match(r'(?:clone|eq|ne|fmt|assert_fields_are_eq)_MemoryError(?:_|$)',name)}
    leaked.update(name for name in re.findall(r"\bdyn_(?:Debug|PartialEq|Eq|Clone)_[A-Za-z_0-9']+",source) if 'MemoryError' in name)
    kani.require(not leaked,'Unchecked MemoryError-derived helper in root Coma: '+str(sorted(leaked)))


def audit_stdlib(source):
    kani.require(hashlib.sha256(source).hexdigest()==STDLIB_SHA256,'Unreviewed root standard-library declarations')


def root_stage(out,control=None):
    (out/'src/memory').mkdir(parents=True)
    (out/'src/lib.rs').write_text('#![feature(const_destruct,allocator_api)]\n#![allow(dead_code,unexpected_cfgs)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\ncompile_error!("root callback proof requires native64 little-endian");\nmod stdlib;mod memory;\n')
    stdlib=(PROOFS/'creusot/stdlib.rs').read_bytes()
    audit_stdlib(stdlib)
    (out/'src/stdlib.rs').write_bytes(stdlib)
    import provider_resource
    item=provider_resource.complete_item; memory=native_callbacks.MEMORY.read_text()
    trait=item(memory,'pub unsafe trait Memory')
    implementation=item(memory,'unsafe impl Memory for VecMemory')
    names=('with_retained_bytes','with_retained_bytes_mut')
    narrowed_trait='pub unsafe trait Memory {\n'+'\n'.join(item(trait,'fn '+n+'<T>') for n in names)+'\n}'
    narrowed_impl='unsafe impl Memory for VecMemory {\n'+'\n'.join(item(implementation,'fn '+n+'<T>') for n in names)+'\n}'
    helpers='impl VecMemory {\n'+'\n'.join(item(memory,anchor) for anchor in ('pub fn from_bytes(bytes:','pub fn into_bytes(self)','fn bounds(&self)','fn check_range(&self,'))+'\n}'
    declarations=item(memory,'pub struct VecMemory')+'\n#[derive(Clone, Copy)]\n'+item(memory,'struct VecBounds')
    bounds='\n'.join(item(memory,anchor) for anchor in ('unsafe impl page_pool::Backing for VecBounds','impl VecBounds {','unsafe impl RetainedBounds for VecBounds','fn native_pool_config()'))
    retained=item((native_callbacks.MEMORY.parent/'memory/region.rs').read_text(),'pub unsafe trait RetainedBounds')
    prefix='mod error;pub mod page_pool;use error::{MemoryError as Error,MemoryResult as Result};use core::ops::Range;\n'
    (out/'src/memory.rs').write_text(prefix+declarations+'\n'+frontend.annotate(retained+'\n'+narrowed_trait+'\n'+narrowed_impl+'\n'+helpers+'\n'+bounds)+'\n#[path="root.rs"] mod sparse_root;\n')
    proof=(PROOFS/'creusot/root.rs').read_text()
    kani.require(not __import__('re').search(r'#\[[^\]\n]*\b(?:trusted|ignore|assume|external_body)\b',proof)
        and 'Ghost::conjure' not in proof and 'extern_spec!' not in proof,'Unreviewed root proof assumptions')
    if control:
        old,new=ROOT_CONTROLS[control];kani.require(proof.count(old)==1,'Root control anchor changed');proof=proof.replace(old,new)
    (out/'src/root.rs').write_text(proof)
    for source in native_callbacks.COMPONENTS[1:]:
        if source.name!='region.rs':(out/'src/memory'/source.name).write_text(guarded_pool() if source.name=='page_pool.rs' else frontend.annotate(source.read_text()))
    for name in ('Cargo.toml','Cargo.lock','why3find.json'):(out/name).write_bytes((creusot.PROOF_DIR/name).read_bytes())
    audit_root_target(out)
    return {str(p.relative_to(out)):kani.sha(p) for p in out.rglob('*') if p.is_file()}

def verify_root_stage(out,control=None):
    import tempfile
    with tempfile.TemporaryDirectory() as directory:
        expected=root_stage(Path(directory),control)
        run_receipt.verify_staged(out,expected)
    audit_root_target(out)

def root_originals():
    originals={ 'memory/'+name:goals for name,goals in creusot.ORIGINAL_SOURCE_GOALS.items() }
    originals.update({
        'memory/impl_Clone_for_VecBounds/clone.coma':frozenset(('vc_clone_VecBounds',)),
        'memory/error/impl_Clone_for_MemoryError/clone.coma':frozenset(('vc_clone_MemoryError','vc_clone_ref_str','vc_elim_Corrupt','vc_elim_InvalidInput')),
        'memory/error/impl_Debug_for_MemoryError/fmt.coma':frozenset(('vc_debug_tuple_field1_finish','vc_write_str','vc_fmt_MemoryError','vc_elim_Corrupt','vc_elim_InvalidInput')),
        'memory/error/impl_Eq_for_MemoryError/assert_fields_are_eq.coma':frozenset(('vc_assert_fields_are_eq_MemoryError',)),
        'memory/error/impl_PartialEq_for_MemoryError/eq.coma':frozenset(('vc_eq_MemoryError',)),
        'memory/error/impl_PartialEq_for_MemoryError/eq__refines.coma':frozenset(('refines',)),
        **{'memory/impl_Memory_for_VecMemory/'+name+'__refines.coma':frozenset(('refines',))
           for name in ('with_retained_bytes','with_retained_bytes_mut')},
    })
    return originals

def root_run(control=None,frontend_only=False):
    run_receipt.checkout(ROOT);creusot.validate_source();tools=creusot.validate_binaries()
    paths=list(dict.fromkeys([*inputs(),Path(frontend.__file__),*creusot.proof_inputs()]))
    before=snapshot(paths)
    out=kani.TEMP/('sparse-root-'+(control or ('frontend' if frontend_only else 'positive'))+'-'+uuid.uuid4().hex[:8]);out.mkdir()
    staged=root_stage(out,control)
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'binaries':tools,'scope':ROOT_SCOPE,
        'control':control,'frontend_only':frontend_only})
    def unchanged():
        receipt.verify();kani.require(snapshot(paths)==before,'Root callback inputs changed')
        kani.require(creusot.validate_binaries()==tools,'Root callback tools changed');verify_root_stage(out,control)
    command=[creusot.TOOL/'bin/cargo-creusot','creusot','--erasure-check=error','--only=coma','memory/sparse_root','--','--locked','--offline']
    print('ROOT_CALLBACK',control or 'positive',out,flush=True)
    with(out/'run.log').open('w') as log:
        result=subprocess.run(list(map(str,command)),cwd=out,env=creusot.environment(out),stdout=log,stderr=subprocess.STDOUT)
    unchanged();log=(out/'run.log').read_text()
    if control=='erasure':
        creusot.require_erasure_rejection(log,result.returncode,ROOT_ERASURE_TARGET)
        print('EXPECTED_ROOT_ERASURE_REJECTION',out,flush=True);return out
    kani.require(result.returncode==0,'Root callback translation boundary: '+str(out/'run.log'))
    creusot.require_no_fatal_diagnostics(log,())
    if frontend_only:print('ROOT_FRONTEND_ONLY_PASS',out,flush=True);return out
    root=out/'verif/page_pool_creusot_rlib/memory/sparse_root'
    for coma in root.rglob('*.coma'):audit_root_coma(coma.read_text(),source_path=coma)
    inventory=creusot_report.goal_inventory(root,ROOT_EXPECTED,creusot.TOOL/'bin/why3',
        translation_root=out/'verif/page_pool_creusot_rlib',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],
        config=creusot.TOOL/'creusot_why3.conf',cwd=out,env=creusot.environment(out),output_dir=out/'goal-inventory',
        original_source_goals=root_originals())
    selected='memory/sparse_root/impl_VecBounds/contains_root' if control=='nonroot' else 'memory/sparse_root'
    command=[creusot.TOOL/'bin/cargo-creusot','creusot','--only=prove','-j','4',selected,'--','--locked','--offline']
    with(out/'run.log').open('a') as handle:
        result=subprocess.run(list(map(str,command)),cwd=out,env=creusot.environment(out),stdout=handle,stderr=subprocess.STDOUT)
    unchanged();inventory.verify();log=(out/'run.log').read_text()
    if control:
        designated='impl_VecBounds/contains_root/proof.json' if control=='nonroot' else 'constructed_root_owner/proof.json'
        expected={designated:ROOT_EXPECTED[designated]} if control=='nonroot' else ROOT_EXPECTED
        goals={name:inventory.goals[name] for name in expected}
        creusot.require_logical_rejection(log,result.returncode,expected[designated])
        summary=creusot_report.validate_negative_directory(root,goals,expected,designated)
    else:
        kani.require(result.returncode==0,'Root callback proof failed: '+str(out/'run.log'))
        creusot.require_no_fatal_diagnostics(log,())
        summary=creusot_report.validate_directory(root,inventory.goals,ROOT_EXPECTED)
    print('ROOT_CALLBACK_PASS' if not control else 'EXPECTED_ROOT_LOGICAL_REJECTION',json.dumps(summary),out,flush=True)
    return out


def native_stage(out):
    native_callbacks.stage(out)
    (out/'main.rs').write_bytes(DIRECT_NATIVE.read_bytes())
    return {str(p.relative_to(out)):kani.sha(p) for p in out.rglob('*') if p.is_file()}

def verify_native_artifacts(out,sealed):
    kani.require(all(run_receipt.regular(out/name) and kani.sha(out/name)==digest for name,digest in sealed.items()),
        'Native direct callback artifact changed')
    if 'witness' in sealed:
        kani.require(os.access(out/'witness',os.X_OK),'Native direct callback witness is not executable')

def native_run():
    checkout=run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);compiler=native_witness.compiler_identity()
    out=kani.TEMP/('sparse-callbacks-native-'+uuid.uuid4().hex[:8]);out.mkdir();files=native_stage(out)
    command=[compiler['path'],'--edition=2024','--target',kani.PIN['target'],'-Cpanic=unwind',out/'main.rs','-o',out/'witness']
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,'compiler':compiler,
        'scope':'complete actual native constructor/claims/direct-byte callbacks/reopen; finite execution only; no formal sparse ownership theorem',
        'command':list(map(str,command))})
    sealed={**files,'inputs.json':kani.sha(out/'inputs.json')}
    def unchanged():
        receipt.verify();kani.require(snapshot(paths)==before,'Native callback source changed')
        kani.require(native_witness.compiler_identity()==compiler,'Native callback compiler changed')
        verify_native_artifacts(out,sealed)
    env=native_witness.environment(Path(compiler['path']))
    with(out/'compile.log').open('w') as log:
        built=subprocess.run(list(map(str,command)),cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=120)
    unchanged();kani.require(built.returncode==0,'Native direct callback compilation failed')
    creusot.require_no_fatal_diagnostics((out/'compile.log').read_text(),())
    sealed.update({'witness':native_witness.executable_hash(out/'witness'),'compile.log':kani.sha(out/'compile.log')})
    unchanged()
    with(out/'run.stdout').open('w') as stdout,(out/'run.stderr').open('w') as stderr:
        ran=subprocess.run([str(out/'witness')],cwd=out,env=env,stdout=stdout,stderr=stderr,timeout=30)
    unchanged();kani.require(ran.returncode==0 and (out/'run.stdout').read_text()=='actual_direct_byte_callbacks_ok\n',
        'Native direct callback execution failed')
    sealed.update({name:kani.sha(out/name) for name in ('run.stdout','run.stderr')})
    unchanged()
    record={'checkout':checkout,'compiler':compiler,'sources':before,'artifacts':sealed,
        'compile_exit':built.returncode,'run_exit':ran.returncode,'sentinel':'actual_direct_byte_callbacks_ok',
        'scope':'finite complete actual native construction/claim/direct callback/reopen complement; not formal sparse resource admission'}
    (out/'native.json').write_text(json.dumps(record,indent=2)+'\n');unchanged()
    print('NATIVE_DIRECT_CALLBACK_PASS',json.dumps({'output':str(out),'record_sha256':kani.sha(out/'native.json')}),flush=True)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES,'root-frontend','root-positive','root-semantic','root-success-semantic','root-erasure','root-nonroot','native','all'), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.sparse-callbacks.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all','native'):native_run()
        if args.suite=='root-frontend':root_run(frontend_only=True)
        elif args.suite in ('all','root-positive','root-semantic','root-success-semantic','root-erasure','root-nonroot'):
            for control in (None,'semantic','success-semantic','erasure','nonroot') if args.suite=='all' else (None if args.suite=='root-positive' else args.suite.removeprefix('root-'),):root_run(control)
        if args.suite=='all':
            for suite in ('leaves',*NEGATIVES):run(suite)
        elif args.suite in SUITES:run(args.suite)

if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Sparse callbacks refused:', error, file=sys.stderr); sys.exit(1)
