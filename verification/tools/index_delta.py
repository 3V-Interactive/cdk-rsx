#!/usr/bin/env python3
"""Strict-erasure actual index delta, under explicit key/storage laws."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, re, subprocess, sys, tomllib, uuid
import creusot, creusot_report, run_receipt
from rust_source import complete_item
ROOT = creusot.ROOT
PROOFS = ROOT / 'verification/proofs/index-delta/creusot'
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/index.rs'
BACKEND = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/backend/mod.rs'
EXPECTED = {
    'impl_Change_K/changed_checked/proof.json': 'vc_changed_checked_K',
    'apply_checked/proof.json': 'vc_apply_checked_K',
    'owning_lifecycle/proof.json': 'vc_owning_lifecycle_S',
    'unchanged_key/proof.json': 'vc_unchanged_key_S',
    'constructed_lifecycle/proof.json': 'vc_constructed_lifecycle',
    'impl_OrderedStorage_for_Fixture/insert/proof.json': 'vc_insert_Fixture',
    'impl_OrderedStorage_for_Fixture/remove/proof.json': 'vc_remove_Fixture',
    'impl_OrderedStorage_for_Fixture/insert__refines/proof.json': 'refines',
    'impl_OrderedStorage_for_Fixture/remove__refines/proof.json': 'refines',
}
ORIGINAL = {
    'impl_Clone_for_Change_K/clone.coma': ('vc_clone_K','vc_clone_Option_K','vc_clone_Change_K'),
    'impl_Clone_for_Change_K/clone__refines.coma': ('refines',),
}
TRUST_PINS = {'storage.rs': '5b9321b6cdce241a8e6a1e7dce65f0cecee235f9620579df0e20f3a586e5f07c', 'stdlib.rs': '3a802d7e63f874d1a4f6977e092a8f9c28f92ce8d6a488d4970c1cbb355f3e0e'}
SCOPE = ('native64; exact complete Change::changed/apply executable bodies under projected lawful key/OrderedStorage context; '
         'explicit exact set insert/remove and erased invocation-counter laws; '
         'no Btree/backend/engine ownership, arbitrary key codec/projection, uniqueness/batch/FK theorem')


def inputs():
    return [PRODUCT, BACKEND, ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/key.rs', Path(__file__),
            Path(creusot.__file__), Path(creusot_report.__file__), *run_receipt.INPUTS,
            ROOT / 'verification/tools/provider_resource.py', ROOT / 'verification/tools/platform_providers.py',
            Path(creusot.__file__).with_suffix('.toml'), *creusot.FRONTEND_PATCHES,
            *sorted(PROOFS.glob('*')), *[creusot.PROOF_DIR / name for name in ('Cargo.toml','Cargo.lock','why3find.json')]]


def audit_imports():
    for name, digest in TRUST_PINS.items():
        creusot.require(creusot.sha(PROOFS / name) == digest, 'Unreviewed index storage/library laws: ' + name)


def audit_helpers(source):
    programs = re.findall(r"(?m)^let\s+([A-Za-z_][A-Za-z0-9_']*)", source)
    creusot.require(not any(re.search(r'(?:^|_)Change(?:_|$)', name) or re.match(r'changed_(?!checked)', name) for name in programs)
        and not re.search(r'\bdyn_Clone_[A-Za-z0-9_]*Change', source), 'Unchecked Change helper imported')


def source_items():
    source = PRODUCT.read_text()
    change = complete_item(source, '#[derive(Clone, Copy)]\npub struct Change<K>')
    changed = complete_item(source, 'impl<K: Copy + Eq> Change<K>')
    apply = complete_item(source, '#[inline(always)]\nfn apply<')
    storage = complete_item(BACKEND.read_text(), 'pub trait OrderedStorage<')
    for signature in ('fn insert(&mut self, key: K, id: I);', 'fn remove(&mut self, key: K, id: I);'):
        creusot.require(storage.count(signature) == 1, 'OrderedStorage operation signature changed')
    return change, changed, apply


def stage(output, control=None):
    (output / 'src').mkdir()
    audit_imports()
    change, changed, apply = source_items()
    targets = changed.replace('    fn changed(', '    #[trusted]\n    fn changed(') + '\n#[trusted]\n' + apply
    creusot.require(targets.replace('    #[trusted]\n','').replace('#[trusted]\n','') == changed + '\n' + apply,
                    'Index erasure target differs from complete source')
    (output / 'src/lib.rs').write_text('#![allow(dead_code, unused_imports)]\n#![feature(allocator_api)]\nuse creusot_std::prelude::{trusted, DeepModel, OrdLogic};\n'
        'mod storage; use storage::*;\n' + change + '\n' + targets + '\nmod proof;\n')
    (output / 'src/storage.rs').write_bytes((PROOFS / 'storage.rs').read_bytes())
    method = complete_item(changed, 'fn changed(').replace('fn changed(', 'fn changed_checked(', 1)
    if control == 'changed-erasure': method = method.replace('self.old != self.new', 'self.old == self.new')
    method = (PROOFS / 'changed.attrs').read_text() + method
    implementation = 'impl<K: Key> Change<K> {\n' + method + '\n}\n'
    checked = apply.replace('#[inline(always)]\n','').replace('fn apply<','fn apply_checked<',1).replace('delta.changed()', 'delta.changed_checked()')
    if control == 'erasure': checked = checked.replace('storage.remove(key, id);','storage.remove(key, id); storage.remove(key, id);')
    attrs = (PROOFS / 'apply.attrs').read_text()
    if control == 'semantic': attrs += '#[ensures(delta.old.deep_model() == None && delta.new.deep_model() != None ==> (^storage).contents() == (*storage).contents())]\n'
    if control == 'remove-semantic': attrs += '#[ensures(delta.old.deep_model() != None && delta.new.deep_model() == None ==> (^storage).contents() == (*storage).contents())]\n'
    if control == 'replace-semantic': attrs += '#[ensures(delta.old.deep_model() != None && delta.new.deep_model() != None && delta.old.deep_model() != delta.new.deep_model() ==> (^storage).contents() == (*storage).contents())]\n'
    client = (PROOFS / 'client.rs').read_text()
    if control == 'zero-call': client = client.replace('pub fn unchanged_key<', '#[ensures((^storage).additions() == (*storage).additions() + 1)]\npub fn unchanged_key<')
    proof = 'use super::*;\nuse creusot_std::prelude::*;\nuse creusot_std::logic::FSet;\n#[path="stdlib.rs"] mod stdlib;\n' + implementation + attrs + checked + '\n' + client + '\n' + (PROOFS / 'fixture.rs').read_text()
    creusot.require(not re.search(r'\b(?:trusted|ignore|assume|conjure|external_body)\b', proof), 'Unchecked index proof assumption')
    (output / 'src/proof.rs').write_text(proof)
    (output / 'src/stdlib.rs').write_bytes((PROOFS / 'stdlib.rs').read_bytes())
    for name in ('Cargo.toml','Cargo.lock','why3find.json'):(output/name).write_bytes((creusot.PROOF_DIR/name).read_bytes())
    return {str(p.relative_to(output)):creusot.sha(p) for p in output.rglob('*') if p.is_file()}


def run(control=None, translate_only=False):
    run_receipt.checkout(ROOT); creusot.validate_source(); binaries = creusot.validate_binaries()
    paths = inputs(); before = {str(p.relative_to(ROOT)):creusot.sha(p) for p in paths}
    output = creusot.TEMP / ('index-delta-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + (control or 'positive') + '-' + uuid.uuid4().hex[:8]); output.mkdir()
    staged = stage(output,control)
    receipt = run_receipt.write(ROOT,output,{'sources':before,'staged':staged,'binaries':binaries,'control':control,'scope':SCOPE})
    env = creusot.environment(output); env['CARGO_TARGET_DIR'] = str(creusot.INSTALL / 'targets/index-delta'); env['XDG_CACHE_HOME'] = str(output / 'cache')
    print('Index delta',control or 'positive',output,flush=True)
    def unchanged():
        receipt.verify(); creusot.validate_source()
        creusot.require(before == {str(p.relative_to(ROOT)):creusot.sha(p) for p in paths},'Index proof source changed')
        creusot.require(creusot.validate_binaries() == binaries,'Index proof tools changed')
    with (output/'run.log').open('w') as log:
        result = subprocess.run([str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','proof','--only=coma','--','--locked','--offline'],cwd=output,env=env,stdout=log,stderr=subprocess.STDOUT)
    unchanged(); log = (output/'run.log').read_text()
    if control in ('erasure','changed-erasure'):
        target = 'proof::apply_checked' if control == 'erasure' else 'proof::<impl Change<K>>::changed_checked'
        creusot.require_erasure_rejection(log,result.returncode,target); print('EXPECTED_INDEX_ERASURE_REJECTION',output,flush=True);return output
    creusot.require(result.returncode == 0,'Index translation failed: ' + str(output/'run.log'))
    creusot.require_no_fatal_diagnostics(log,[])
    if translate_only:
        print('FRONTEND_ONLY_NOT_QUALIFIED',output,flush=True);return output
    translation = output/'verif/page_pool_creusot_rlib'; root = translation/'proof'
    for path in root.rglob('*.coma'):audit_helpers(path.read_text())
    inventory = creusot_report.goal_inventory(root,EXPECTED,creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',cwd=output,env=env,output_dir=output/'goal-inventory',translation_root=translation,original_source_goals=ORIGINAL)
    unchanged()
    with (output/'run.log').open('a') as log:
        result = subprocess.run([str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--only=prove','-j','4','proof','--','--locked','--offline'],cwd=output,env=env,stdout=log,stderr=subprocess.STDOUT)
    unchanged();inventory.verify();log=(output/'run.log').read_text()
    if control:
        name='unchanged_key/proof.json' if control=='zero-call' else 'apply_checked/proof.json'
        creusot.require_logical_rejection(log,result.returncode,EXPECTED[name]); summary=creusot_report.validate_negative_directory(root,inventory,EXPECTED,name)
    else:
        creusot.require(result.returncode==0,'Index proof failed: '+str(output/'run.log'));creusot.require_no_fatal_diagnostics(log,[])
        summary=creusot_report.validate_directory(root,inventory,EXPECTED)
    print(json.dumps({'summary':summary,'output':str(output),'control':control}),flush=True);return output


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('action',choices=('positive','semantic','remove-semantic','replace-semantic','zero-call','erasure','changed-erasure','all'),nargs='?',default='positive');parser.add_argument('--translate-only',action='store_true');args=parser.parse_args()
    try:
        with creusot.cache_lease():
            with (creusot.TEMP/'.index-delta.lock').open('w') as lease:
                fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
                for control in (None,'semantic','remove-semantic','replace-semantic','zero-call','erasure','changed-erasure') if args.action=='all' else (None if args.action=='positive' else args.action,):run(control,args.translate_only)
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as error:print('Index delta refused:',error,file=sys.stderr);sys.exit(1)
