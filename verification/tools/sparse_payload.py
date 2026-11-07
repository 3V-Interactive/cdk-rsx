#!/usr/bin/env python3
"""Same-image native sparse query → existing payload permission → owner rejoin."""
from pathlib import Path
import argparse, fcntl, json, os, re, subprocess, sys, tempfile, tomllib, uuid
import kani, kani_obligations, native_callbacks, native_witness
import creusot, creusot_report, native_callback_frontend as frontend, provider_resource, run_receipt, trusted_items, vec_bounds

ROOT = creusot.ROOT
PROOFS = ROOT / 'verification/proofs/sparse-payload'
OWNER = PROOFS / 'creusot/owner.rs'
MANIFEST = Path(__file__).with_suffix('.toml')
KANI_PROOF = PROOFS/'kani/query.rs'
KANI_SUITES = {'metadata-prefix-experiment':{'memory::sparse_payload_kani::actual_query_prefix_policy'},
    'metadata-prefix-negative-experiment':{'memory::sparse_payload_kani::negative_query_admits_runtime'}}
KANI_NEGATIVE = 'NEGATIVE_SPARSE_PAYLOAD_RUNTIME_QUERY_ADMITTED'
CORE = creusot.PROOF_DIR
QUERY = vec_bounds.QUERY
MEMORY = provider_resource.MEMORY
POOL = provider_resource.POOL
PREFIX = 'queries/vec_bounds_query/'
EXPECTED = {key: value for key, value in vec_bounds.NEW.items()
            if not key.startswith(('claim/', 'provider/')) and 'installation_owner_frame' not in key}
EXPECTED.update({name + '/proof.json': 'vc_' + name.split('/')[-1] for name in (
    'owner_step_geometry', 'queries/query_geometry', 'queries/range_match_correspondence',
    'bit_queries/chunk_matches', 'bit_queries/first_set_bit',
    'claim/owner/owned_payload', 'claim/owner/write_window', 'claim/owner/join_frame',
    'claim/owner/supplied_image', 'claim/owner/source_words')})
EXPECTED['claim/owner/write_window/proof.json'] = 'vc_write_window_T'
ORIGINAL = vec_bounds.ORIGINAL
SCOPE = ('native64 little-endian supplied fixed five-page initialized Vec; actual non-root Store query '
         'with same-image metadata permission, loan termination, existing payload permission, '
         'live root/neighbor frames and ordinary Ok/Err mutation plus ultimate owner rejoin; '
         'proof-side composition, not full VecMemory callback/as_ptr/constructor/history or Wasm theorem')
CONTROLS = {
    'origin': ('let view = VecBounds { pointer: base as *mut u8, pages };',
               'let view = VecBounds { pointer: payload_start as *mut u8, pages };'),
    'error': ('assert!(bytes[PAGE_BYTES + 7] == value);',
              'assert!(bytes[PAGE_BYTES + 7] == value);\n    assert!(!fail || bytes[PAGE_BYTES + 7] != value);'),
    'success': ('assert!(bytes[PAGE_BYTES + 7] == value);',
                'assert!(bytes[PAGE_BYTES + 7] == value);\n    assert!(fail || bytes[PAGE_BYTES + 7] != value);'),
    'frame': ('assert!(bytes[0] == 0x5au8 && bytes[PAGE_BYTES * 2 + 7] == 0x77u8);',
              'assert!(!fail || bytes[0] != 0x5au8 || bytes[PAGE_BYTES * 2 + 7] != 0x77u8);'),
}
ERASURE_TARGET = 'page_pool::proof::queries::vec_bounds_query::<impl page_pool::VecBounds>::contains_query'


def annotated_item(source, name):
    """Copy a complete existing proof item including its contiguous attributes."""
    match = re.search(r'(?m)^(?:pub(?:\([^\n]*\))? )?fn ' + re.escape(name) + r'\b', source)
    creusot.require(match is not None, 'Missing support item ' + name)
    start = match.start()
    tokens = kani_obligations.tokens(source)
    ends = {}
    for i, token in enumerate(tokens[:-1]):
        if token.text == '#' and tokens[i+1].text == '[':
            end = kani_obligations.closing(tokens, i+1)
            ends[tokens[end].offset+1] = token.offset
    while True:
        previous = [end for end in ends if end <= start and not source[end:start].strip()]
        if not previous: break
        start = ends[max(previous)]
    item = provider_resource.complete_item(source[match.start():], match.group(0))
    return source[start:match.start()] + item


def remove_item(source, name):
    item = annotated_item(source, name)
    creusot.require(source.count(item) == 1, 'Ambiguous removed item ' + name)
    return source.replace(item, '')


def audit_owner(source):
    creusot.require(not re.search(r'#\[[^\]\n]*\b(?:trusted|ignore|external_body)\b', source)
        and 'Ghost::conjure' not in source and 'extern_spec!' not in source
        and not re.search(r'\b(?:assume|admit)\s*!?\(', source), 'Unreviewed owning proof trust')
    creusot.require('#[requires' not in annotated_item(source, 'owned_payload'),
                    'Owning valid client must be unconditional')
    creusot.require('Perm::from_ref(&image[..])' in source
        and 'let pages = image.len() / PAGE_BYTES;' in source, 'Owner/source must supply permissions and extent')
    creusot.require('drop(metadata);' in source and source.index('drop(metadata);') < source.index('image.split_at_mut(PAGE_BYTES)'),
                    'Metadata loan must end before payload access')
    creusot.require(source.index('drop(whole);') < source.index('image.split_at_mut(PAGE_BYTES)'),
                    'Full physical permission rejoin must precede the safe payload borrow')
    creusot.require('Perm::as_mut(' not in source,'Payload access must descend from the rejoined safe Vec owner')
    creusot.require('Vec::as_ptr' not in source and 'ResourceBacking' not in source,
                    'No pointer-origin or provider authority may be invented')


def inputs():
    return list(dict.fromkeys([OWNER, QUERY, MANIFEST, KANI_PROOF, MEMORY, MEMORY.parent / 'memory/region.rs', POOL,
        Path(__file__), *[CORE / name for name in ('control.rs','queries.rs','bit_queries.rs')],
        Path(vec_bounds.__file__), Path(frontend.__file__), Path(provider_resource.__file__),
        Path(trusted_items.__file__), *native_callbacks.sources(), *native_witness.INPUTS,
        PROOFS/'native/main.rs', *creusot.proof_inputs()]))


def snapshot():
    return {str(p.relative_to(ROOT)): creusot.sha(p) for p in inputs()}


def stage(out, control=None):
    (out / 'src').mkdir(parents=True)
    for name in ('Cargo.toml','Cargo.lock','why3find.json'):
        (out / name).write_bytes((CORE / name).read_bytes())
    (out / 'src/lib.rs').write_text('#![feature(const_destruct)]\n#![allow(dead_code,unexpected_cfgs)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\n'
        'compile_error!("sparse payload proof requires native64 little-endian");\nmod page_pool;\n')
    memory = MEMORY.read_text(); item = provider_resource.complete_item
    source = frontend.annotate(POOL.read_text())
    retained = item((MEMORY.parent/'memory/region.rs').read_text(), 'pub unsafe trait RetainedBounds')
    targets = '\n'.join((
        '#[derive(Clone, Copy)]\n' + item(memory, 'struct VecBounds'),
        item(memory, 'unsafe impl page_pool::Backing for VecBounds'),
        item(memory, 'impl VecBounds'),
        item(memory, 'unsafe impl RetainedBounds for VecBounds'),
        item(memory, 'fn native_pool_config()')))
    (out/'src/page_pool.rs').write_text(source + '\nuse crate::page_pool;\n' + frontend.annotate(retained+'\n'+targets)
        + '\n#[path="proof.rs"] mod proof;\n')
    models = ('control_words','decode_word','well_sized','word_at','div32','mod32','owner_bits','owner_step_geometry')
    model_source = (CORE/'control.rs').read_text()
    proof = 'use super::*;\nuse creusot_std::{ghost::Perm,logic::Seq,prelude::*,std::ptr::{SizedPointerExt,PtrAddExt}};\n'
    proof += '\n'.join(annotated_item(model_source, name) for name in models)
    proof += '\n#[path="queries.rs"] mod queries;\n#[path="bit_queries.rs"] mod bit_queries;\n#[path="claim.rs"] mod claim;\n'
    (out/'src/proof.rs').write_text(proof)
    queries = (CORE/'queries.rs').read_text()
    selected = ('committed_model','all_owned','query_geometry','range_match_correspondence')
    (out/'src/queries.rs').write_text('use super::*;\nuse super::bit_queries::{chunk_matches,pair_field};\n'
        + '\n'.join(annotated_item(queries,name) for name in selected)
        + '\n#[path="vec_bounds_query.rs"] pub(super) mod vec_bounds_query;\n')
    bits = (CORE/'bit_queries.rs').read_text()
    (out/'src/bit_queries.rs').write_text('use super::*;\n' + '\n'.join(annotated_item(bits,name)
        for name in ('chunk_mask','pair_field','chunk_matches','first_set_bit')))
    query = QUERY.read_text(); vec_bounds.audit(query)
    query = remove_item(query, 'installation_owner_frame')
    if control == 'erasure':
        old = 'if bytes.end <= page_pool::ROOT_BYTES {\n            return true;'
        creusot.require(query.count(old) == 1, 'Erasure anchor changed')
        query = query.replace(old, old.replace('return true;', 'return false;'))
    (out/'src/vec_bounds_query.rs').write_text(query)
    owner = OWNER.read_text(); audit_owner(owner)
    if control in CONTROLS:
        old,new = CONTROLS[control]; creusot.require(owner.count(old)==1,'Control anchor changed'); owner=owner.replace(old,new)
    (out/'src/owner.rs').write_text(owner)
    (out/'src/claim.rs').write_text('use super::*;\n#[path="owner.rs"] mod owner;\n')
    return {str(p.relative_to(out)): creusot.sha(p) for p in out.rglob('*') if p.is_file()}


def verify_stage(out, control=None):
    with tempfile.TemporaryDirectory() as directory:
        run_receipt.verify_staged(out, stage(Path(directory), control))


def run(control=None, frontend_only=False, translate_only=False):
    checkout = run_receipt.checkout(ROOT); creusot.validate_source(); tools=creusot.validate_binaries(); before=snapshot()
    out=creusot.TEMP/('sparse-payload-'+(control or ('frontend' if frontend_only else 'positive'))+'-'+uuid.uuid4().hex[:8]);out.mkdir()
    staged=stage(out,control)
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'binaries':tools,'scope':SCOPE,
        'control':control,'frontend_only':frontend_only,'command_scope':sorted(EXPECTED)})
    def unchanged():
        receipt.verify();creusot.require(snapshot()==before,'Sparse payload source changed')
        creusot.require(creusot.validate_binaries()==tools,'Sparse payload tool changed');verify_stage(out,control)
    cmd=[creusot.TOOL/'bin/cargo-creusot','creusot','--erasure-check=error','--only=coma','--','--locked','--offline']
    print('SPARSE_PAYLOAD',control or 'positive',out,flush=True)
    with(out/'run.log').open('w') as log:
        result=subprocess.run(list(map(str,cmd)),cwd=out,env=creusot.environment(out),stdout=log,stderr=subprocess.STDOUT)
    translated_exit=result.returncode
    (out/'process.json').write_text(json.dumps({'translation':{'command':list(map(str,cmd)),'actual_exit':translated_exit}},indent=2)+'\n')
    unchanged(); log=(out/'run.log').read_text()
    if control=='erasure':
        creusot.require_erasure_rejection(log,result.returncode,ERASURE_TARGET)
        print('EXPECTED_SPARSE_PAYLOAD_ERASURE_REJECTION',out,flush=True);return out
    creusot.require(result.returncode==0,'Sparse payload translation failed: '+str(out/'run.log'))
    creusot.require_no_fatal_diagnostics(log,())
    if frontend_only: print('SPARSE_PAYLOAD_FRONTEND_ONLY',out,flush=True);return out
    root=out/'verif/page_pool_creusot_rlib/page_pool/proof'
    inventory=creusot_report.goal_inventory(root,EXPECTED,creusot.TOOL/'bin/why3',
        load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',
        cwd=out,env=creusot.environment(out),output_dir=out/'goal-inventory',translation_root=root.parent.parent,
        original_source_goals=ORIGINAL)
    if translate_only: print('SPARSE_PAYLOAD_TRANSLATED',len(inventory.goals),out,flush=True);return out
    cmd=[creusot.TOOL/'bin/cargo-creusot','creusot','--only=prove','-j','4','page_pool/proof','--','--locked','--offline']
    with(out/'run.log').open('a') as handle:
        result=subprocess.run(list(map(str,cmd)),cwd=out,env=creusot.environment(out),stdout=handle,stderr=subprocess.STDOUT)
    unchanged();inventory.verify();log=(out/'run.log').read_text()
    if control:
        designated='claim/owner/owned_payload/proof.json'
        creusot.require_logical_rejection(log,result.returncode,EXPECTED[designated])
        summary=creusot_report.validate_negative_directory(root,inventory.goals,EXPECTED,designated)
    else:
        creusot.require(result.returncode==0,'Sparse payload proof failed: '+str(out/'run.log'))
        creusot.require_no_fatal_diagnostics(log,())
        summary=creusot_report.validate_directory(root,inventory.goals,EXPECTED)
    record={'checkout':checkout,'summary':summary,'actualExit':result.returncode,'translationExit':translated_exit,'proveCommand':list(map(str,cmd)),'scope':SCOPE,
        'unprovedOriginalFiles':len(inventory.original_source_goals),
        'unprovedOriginalGoals':sum(map(len,inventory.original_source_goals.values()))}
    (out/'qualification.json').write_text(json.dumps(record,indent=2)+'\n')
    print('SPARSE_PAYLOAD_PASS' if not control else 'EXPECTED_SPARSE_PAYLOAD_REJECTION',json.dumps(record),out,flush=True)
    return out


def native_fixture():
    """Erase only proof attributes and the specified Creusot Vec macro spelling."""
    source=annotated_item(OWNER.read_text(),'supplied_image')
    tokens=kani_obligations.tokens(source)
    spans=[]
    for i,token in enumerate(tokens[:-1]):
        if token.text=='#' and tokens[i+1].text=='[':
            end=kani_obligations.closing(tokens,i+1)
            attribute=''.join(t.text for t in tokens[i:end+1])
            creusot.require(attribute.startswith(('#[ensures(', '#[invariant(')), 'Unreviewed fixture attribute')
            spans.append((token.offset,tokens[end].offset+1))
    for start,end in reversed(spans): source=source[:start]+source[end:]
    return source.replace('fn supplied_image()', 'pub fn sparse_payload_supplied_image()').replace('creusot_std::vec!', 'vec!')


def native_stage(out):
    native_callbacks.stage(out)
    path=out/'memory/page_pool.rs'
    path.write_text(path.read_text()+'\n'+native_fixture()+'\n')
    (out/'main.rs').write_bytes((PROOFS/'native/main.rs').read_bytes())
    return {str(p.relative_to(out)):creusot.sha(p) for p in out.rglob('*') if p.is_file()}


def native_run():
    checkout=run_receipt.checkout(ROOT);before=snapshot();compiler=native_witness.compiler_identity()
    out=creusot.TEMP/('sparse-payload-native-'+uuid.uuid4().hex[:8]);out.mkdir();staged=native_stage(out)
    cmd=[compiler['path'],'--edition=2024','--target','x86_64-unknown-linux-gnu','-Cpanic=unwind',out/'main.rs','-o',out/'witness']
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'compiler':compiler,
        'scope':'finite exact formal fixed-source/full actual construction equivalence, direct callback and reopen; no formal constructor theorem',
        'command':list(map(str,cmd))})
    sealed={**staged,'inputs.json':creusot.sha(out/'inputs.json')}
    def unchanged():
        receipt.verify();creusot.require(before==snapshot(),'Native source changed')
        creusot.require(compiler==native_witness.compiler_identity(),'Native compiler changed')
        creusot.require(all(run_receipt.regular(out/name) and creusot.sha(out/name)==digest
            for name,digest in sealed.items()),'Native artifact changed')
        if 'witness' in sealed:creusot.require(os.access(out/'witness',os.X_OK),'Native executable permission changed')
        with tempfile.TemporaryDirectory() as directory:
            run_receipt.verify_staged(out,native_stage(Path(directory)))
    env=native_witness.environment(Path(compiler['path']))
    with(out/'compile.log').open('w') as log:
        built=subprocess.run(list(map(str,cmd)),cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=120)
    unchanged();creusot.require(built.returncode==0,'Native compilation failed: '+str(out/'compile.log'))
    creusot.require_no_fatal_diagnostics((out/'compile.log').read_text(),())
    sealed.update({'witness':native_witness.executable_hash(out/'witness'),'compile.log':creusot.sha(out/'compile.log')})
    with(out/'run.stdout').open('w') as stdout,(out/'run.stderr').open('w') as stderr:
        ran=subprocess.run([str(out/'witness')],cwd=out,env=env,stdout=stdout,stderr=stderr,timeout=30)
    unchanged();creusot.require(ran.returncode==0 and (out/'run.stdout').read_text()=='sparse_payload_same_image_native_ok\n',
        'Native execution failed: '+str(out/'run.stderr'))
    sealed.update({name:creusot.sha(out/name) for name in ('run.stdout','run.stderr')});unchanged()
    record={'checkout':checkout,'compiler':compiler,'sources':before,'artifacts':sealed,
        'compile_exit':built.returncode,'run_exit':ran.returncode,'sentinel':'sparse_payload_same_image_native_ok'}
    (out/'native.json').write_text(json.dumps(record,indent=2)+'\n');unchanged()
    print('SPARSE_PAYLOAD_NATIVE_PASS',out,'record_sha256',creusot.sha(out/'native.json'),flush=True)
    return out


def kani_stage(out):
    for source in native_callbacks.COMPONENTS[1:]:
        path=out/'memory'/source.name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(source.read_bytes())
    (out/'main.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\ncompile_error!("query requires native64 little-endian");\nmod memory;fn main(){}\n')
    (out/'memory.rs').write_text(MEMORY.read_text()+'\n#[cfg(kani)] mod sparse_payload_kani { include!('
        +json.dumps(str(KANI_PROOF))+'); }\n')
    return {str(p.relative_to(out)):creusot.sha(p) for p in out.rglob('*') if p.is_file()}


def kani_run(suite):
    key='sparse-payload-'+suite;harnesses=KANI_SUITES[suite]
    kani.EXPECTED_HARNESSES[key]=harnesses
    if suite=='metadata-prefix-negative-experiment':kani.NEGATIVE_CONTROLS[key]=KANI_NEGATIVE
    checkout=run_receipt.checkout(ROOT);manifest=tomllib.loads(MANIFEST.read_text())
    required=kani_obligations.required(key,harnesses,manifest=manifest)
    before=snapshot();tools=kani.kani_install.capture(kani.TEMP)
    out=creusot.TEMP/('sparse-payload-'+suite+'-'+uuid.uuid4().hex[:8]);out.mkdir();staged=kani_stage(out)
    env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'sparse-payload-cargo-home')
    env['RUSTFLAGS']='--edition=2024 -A dead_code --check-cfg=cfg(test)'
    cmd=[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--exact',
         '--harness-timeout','90s','--export-json',out/'result.json']
    for harness in sorted(harnesses):cmd+=['--harness',harness]
    receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':staged,'toolIdentity':tools,'suite':key,
        'scope':'actual query over initialized compact metadata prefix only; no five-page payload owner/callback claim',
        'command':list(map(str,cmd))})
    print('SPARSE_PAYLOAD_KANI',suite,out,flush=True)
    with(out/'run.log').open('w') as log:
        result=subprocess.run(list(map(str,cmd)),cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    receipt.verify();creusot.require(snapshot()==before,'Kani source changed');kani.kani_install.verify(tools,kani.TEMP)
    with tempfile.TemporaryDirectory() as directory:run_receipt.verify_staged(out,kani_stage(Path(directory)))
    creusot.require(all(run_receipt.regular(out/name) for name in ('run.log','result.json')),'Missing Kani reports')
    kani.validate_diagnostics((out/'run.log').read_text())
    report=json.loads((out/'result.json').read_text());summary=kani.validate_report(report,key,result.returncode,manifest=manifest)
    if suite=='metadata-prefix-negative-experiment':
        marker=kani_obligations.normalized(json.dumps(KANI_NEGATIVE))
        designated=[o for group in required.values() for o in group if o.category=='assertion' and o.description==marker]
        failed=[c for r in report['verification_results']['results'] for c in r['checks'] if c['status']=='Failure']
        creusot.require(len(designated)==1 and len(failed)==1 and kani_obligations.check_identity(failed[0])==designated[0],
            'Kani negative failed away from its designated assertion')
    (out/'qualification.json').write_text(json.dumps({'checkout':checkout,'summary':summary,'actualExit':result.returncode,
        'authored':{name:[o.__dict__ for o in obligations] for name,obligations in required.items()}},indent=2)+'\n')
    print('UNQUALIFIED_METADATA_PREFIX_EXPERIMENT_CHECKED',json.dumps(summary),out,flush=True);return out


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action',choices=('positive','origin','error','success','frame','erasure','frontend','translate','native','metadata-prefix-experiment','metadata-prefix-negative-experiment','all'),default='positive',nargs='?')
    args=parser.parse_args()
    with(creusot.TEMP/'.sparse-payload.lock').open('w') as lease:
        fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.action in KANI_SUITES:kani_run(args.action);return
        if args.action in ('native','all'):native_run()
        if args.action=='native':return
        for control in (None,'origin','error','success','frame','erasure') if args.action=='all' else (None if args.action in ('positive','frontend','translate') else args.action,):
            run(control,frontend_only=args.action=='frontend',translate_only=args.action=='translate')

if __name__=='__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError) as error:
        print('Sparse payload refused: '+str(error),file=sys.stderr);sys.exit(1)
