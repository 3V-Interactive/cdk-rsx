#!/usr/bin/env python3
"""Actual Hylix loans and emitted named-owner field transfer witnesses."""
from pathlib import Path
import argparse
import fcntl
import hashlib
import json
import os
import re
import stat
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt
import native_witness
import stable_authority
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/generated-owners'
MANIFEST = Path(__file__).with_suffix('.toml')
SDK=ROOT/'cdk-rsx/ver1/crates'
OWNERSHIP=SDK/'cdk-rsx-collections/src/hylix/ownership.rs'
DERIVE=SDK/'cdk-rsx-collections-derive/src/lib.rs'
SUITES={'loan':('loan.rs','actual_pending_owner_loan_survives_transfer_callback'),
    'emitted-original':('emitted.rs','actual_emitted_split_rebuild_retires_each_fresh_edge'),
    'emitted':('emitted.rs','actual_emitted_split_rebuild_retires_each_fresh_edge'),
    'partial':('partial.rs','actual_emitted_partial_drop_retains_neighbor'),
    'empty':('empty.rs','actual_emitted_empty_brand_keeps_pending_and_source_loans'),
    'raw-negative':('negative.rs','negative_ordinary_raw_drop_retires_neighbor')}
NEGATIVES={'raw-negative':'NEGATIVE_CONTROL_RAW_CARRIER_DROP_RETIRES_RESOURCE'}
SCOPES={'loan':('Native64 exact Hylix using/enter/Reset/WorkingFrame and ContextLoan plus selected unchanged '
    'Owners scope/pending/produce/__produce and Owned transfer/__transfer/Drop over one resource-free Plain byte; '
    'actual native TLS and caller-owned lawful zero-capacity Storage, no fabricated loan; actual count accessor '
    'observes control only and grants no resource permission; Global/std/compiler/verifier leaves; '
    'no emitted owning-record expansion, arbitrary fold, FieldwiseValue/physical storage refinement, Store '
    'frame/provider composition, panic/quarantine or IC rollback theorem; unwind4.')}
EMITTED_LOWER=(' Exact authenticated product-compiler emitted items; unchanged actual Owners/Owned '
    'and full Hylix using/ContextLoan/TLS/Reset; actual loans, affine Rust moves and ordinary memory '
    'checks, no loan-count-to-memory-permission inference. For resource suites, fresh unique owning '
    'Edge descriptors are constructed only inside actual pending __produce over caller-owned lawful '
    'two independent Box-byte Storage; native actual Arena complement is separate. Unreachable '
    'Block/scalar Codec policy constants supplied as lower identity leaves; std/compiler/verifier '
    'laws. No arbitrary-arity/physical Arena refinement/Store/provider/IC rollback theorem; unwind4.')
SCOPES['emitted-original']=('Native64 uninstrumented exact emitted PairFields, Pair split/rebuild, '
    'derived HylixValue retirement and FieldwiseValue certificate; two arbitrary initialized bytes, '
    'fresh descriptors, roundtrip identity and natural two-Box/brand/frame/TLS cleanup; no phase '
    'observation or empty-record exercise.'+EMITTED_LOWER)
SCOPES['emitted']=('Native64 same finite owning Pair roundtrip/retirement as emitted-original, plus '
    'six canonical reversible read-only observations at every two-field split/rebuild callback phase; '
    'literal observer-call erasure byte-recovers authenticated emitted methods; no compiler-erasure '
    'or empty-record theorem.'+EMITTED_LOWER)
SCOPES['partial']=('Native64 emitted owning Pair construction/split and six reversible read-only '
    'phase observations; selective field retirement retains other fresh descriptor/byte/token, then '
    'natural remaining field/brand/frame/TLS cleanup; exactly two Boxes.'+EMITTED_LOWER)
SCOPES['raw-negative']=('Native64 partial suite plus deliberate false claim that ordinary Drop of '
    'one nonowning raw descriptor snapshot retires its still-owned neighbor allocation; only that '
    'designated assertion fails, all other partial/phase obligations and cover pass.'+EMITTED_LOWER)
SCOPES['empty']=('Native64 exact emitted Empty/EmptyFields lifetime brand/default and owner methods, '
    'derived retirement/FieldwiseValue certificate; two reversible pure observations of actual '
    'source/pending loans, real lexical cleanup and natural frame/TLS reset over caller-owned '
    'resource-free zero-capacity Provider; no owning Edge allocation, nested record, arbitrary arity '
    'or compiler-erasure theorem.'+EMITTED_LOWER)


def scope_for(suite):return SCOPES[suite]


def require(ok, message):
    kani.require(ok, 'Generated owners: ' + message)


def register():
    for suite, (_, name) in SUITES.items():
        kani.EXPECTED_HARNESSES['generated-owners-' + suite] = {'proofs::' + name}
    for suite, marker in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['generated-owners-' + suite] = marker


def replace_once(source, old, new):
    require(source.count(old) == 1, 'source anchor changed: ' + old)
    return source.replace(old, new)


def context():
    arena=(SDK/'cdk-rsx-engine-hylix/src/arena.rs').read_text()
    codec=(SDK/'cdk-rsx-engine-hylix/src/codec.rs').read_text()
    engine_context=(SDK/'cdk-rsx-engine-hylix/src/context.rs').read_text()
    error=(SDK/'cdk-rsx-platform/src/memory/error.rs').read_text()
    owned=OWNERSHIP.read_text();fragments=[]
    def take(text,anchor):
        item=complete_item(text,anchor);fragments.append(item);return item
    declarations=[take(error,'#[derive(Debug, Clone, PartialEq, Eq)]\npub enum MemoryError'),
        'pub use MemoryError as Error;pub type Result<T>=std::result::Result<T,Error>;',
        take(arena,'#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block'),
        take(arena,'impl Block {'),take(arena,'pub trait Storage {'),
        take(codec,'pub trait Codec: Sized'),take(codec,"pub unsafe trait HylixValue: Codec + 'static"),
        take(codec,'pub unsafe trait FieldwiseValue: HylixValue')]
    copy=take((SDK/'cdk-rsx-engine-hylix/src/working_set.rs').read_text(),'pub(crate) fn copy_chunks(')
    declarations+=['mod working_set {use super::*;'+copy+'}']
    # Actual native provider TLS and loan lifetime; no supplied ContextLoan.
    declarations+=['mod context { '+engine_context+'\npub(crate) fn fixture_loans()->usize {LOANS.get()}\n}\npub use context::*;']
    fragments.append(engine_context)
    pieces=[take(owned,'pub struct Owners {'),take(owned,"pub struct Owned<'s, T: HylixValue> {"),
        take(owned,'pub fn scope<R>'),take(owned,'impl Drop for Owners {'),
        "struct Disposal<'a>(&'a mut Option<ContextLoan>);",take(owned,"impl Drop for Disposal<'_> {"),
        take(owned,"impl<T: HylixValue> Deref for Owned<'_, T> {"),
        take(owned,"impl<T: HylixValue> Drop for Owned<'_, T> {")]
    declaration="struct Disposal<'a>(&'a mut Option<ContextLoan>);"
    require(owned.count(declaration)==1,"Disposal declaration source changed")
    fragments.append(declaration)
    imp=complete_item(owned,"impl<'s, T: HylixValue> Owned<'s, T>")
    pieces += ["impl<'s,T:HylixValue> Owned<'s,T>{"+''.join(take(imp,a) for a in ('fn check(','pub(super) fn transfer<','pub unsafe fn __transfer<'))+'}']
    imp=complete_item(owned,'impl Owners {')
    pieces += ['impl Owners {'+''.join(take(imp,a) for a in ('fn check(','pub(super) fn owned<','pub(super) fn produce<','pub unsafe fn __produce<','fn pending<'))+'}']
    must=take((SDK/'cdk-rsx-collections/src/hylix/mod.rs').read_text(),'fn must<T>')
    declarations += [must,'pub(crate) mod ownership {use super::*;use core::ops::Deref;use std::thread::panicking as unwinding;'+ '\n'.join(pieces)+'}']
    return '#![allow(dead_code,unexpected_cfgs)]\n'+ '\n'.join(declarations),fragments


def sources():
    helpers=[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]
    product=[OWNERSHIP,DERIVE,SDK/'cdk-rsx-engine-hylix-derive/src/lib.rs',*[SDK/'cdk-rsx-engine-hylix/src'/name for name in ('arena.rs','codec.rs','context.rs','working_set.rs')],
        SDK/'cdk-rsx-platform/src/memory/error.rs',SDK/'cdk-rsx-collections/src/hylix/mod.rs',
        ROOT/'cdk-rsx/ver1/rust-toolchain.toml',ROOT/'tools/env.sh',ROOT/'cdk-rsx/ver1/tools/env.sh']
    product += [ROOT/'cdk-rsx'/name for name in kani.git(ROOT/'cdk-rsx','ls-files','ver1').splitlines() if (ROOT/'cdk-rsx'/name).is_file()]
    paths=list(dict.fromkeys([*helpers,*product,*sorted(p for p in PROOFS.rglob('*') if p.is_file())]))
    for path in paths:strict_file(path)
    return paths


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def emitted_items(ticket):
    require(ticket is not None,'emitted suite needs an authenticated native expansion')
    reconsume(Path(ticket['output']),ticket['seal_sha256'])
    text=(Path(ticket['output'])/'expand.stdout').read_text()
    anchors=('struct Edge {','impl ::cdk_rsx_engine_hylix::Codec for Edge where',
        'unsafe impl HylixValue for Edge {','fn fresh<','fn byte(',
        'struct Pair {','impl ::cdk_rsx_engine_hylix::Codec for Pair where',
        'unsafe impl ::cdk_rsx_engine_hylix::HylixValue for Pair where',
        'unsafe impl ::cdk_rsx_engine_hylix::FieldwiseValue for Pair where',
        "struct PairFields<'__cdk_rsx_owned>",
        'impl Pair where Edge: ::cdk_rsx_engine_hylix::HylixValue,',
        'struct Empty {','impl ::cdk_rsx_engine_hylix::Codec for Empty {',
        'unsafe impl ::cdk_rsx_engine_hylix::HylixValue for Empty {',
        'unsafe impl ::cdk_rsx_engine_hylix::FieldwiseValue for Empty {}',
        "struct EmptyFields<'__cdk_rsx_owned>",
        "impl<'__cdk_rsx_owned> ::core::default::Default for",
        'impl Empty where Empty: ::cdk_rsx_engine_hylix::FieldwiseValue {')
    items=[complete_item(text,anchor) for anchor in anchors]
    # The native expansion is authenticated, but is not allowed to enlarge the
    # target: these exact inventory anchors exclude Field projection/layout and
    # all unrelated expanded code. No selected ownership body is rewritten.
    return items


def observe_emitted(items):
    result=list(items)
    # Each edit has an exact inverse. The source token movement, nested calls,
    # declaration order, zero-field brand and callback return remain original.
    changes=(
      ('let Self { a: __cdk_rsx_field_0','observe_split_source();let Self { a: __cdk_rsx_field_0'),
      ('a: __cdk_rsx_owners.__produce(|| __cdk_rsx_field_0)','a: __cdk_rsx_owners.__produce(|| {observe_split_first();__cdk_rsx_field_0})'),
      ('b: __cdk_rsx_owners.__produce(|| __cdk_rsx_field_1)','b: __cdk_rsx_owners.__produce(|| {observe_split_second();__cdk_rsx_field_1})'),
      ('let PairFields {','observe_rebuild_pending();let PairFields {'),
      ('__cdk_rsx_field_1.__transfer(','{observe_rebuild_first();__cdk_rsx_field_1}.__transfer('),
      ('Self { a: __cdk_rsx_field_0, b: __cdk_rsx_field_1 }))','{observe_rebuild_second();Self { a: __cdk_rsx_field_0, b: __cdk_rsx_field_1 }}))'))
    original=result[10]
    for old,new in changes:result[10]=replace_once(result[10],old,new)
    erased=result[10]
    for old,new in reversed(changes):erased=replace_once(erased,new,old)
    require(erased==original,'Pair observation erasure changed emitted bytes')
    original=result[-1]
    changes=(('let Self {} = __cdk_rsx_value;','observe_empty_split();let Self {} = __cdk_rsx_value;'),
        ('let EmptyFields {','observe_empty_pending();let EmptyFields {'))
    for old,new in changes:result[-1]=replace_once(result[-1],old,new)
    erased=result[-1]
    for old,new in reversed(changes):erased=replace_once(erased,new,old)
    require(erased==original,'empty observation erasure changed emitted bytes')
    return result


def observer_inventory():
    source=(PROOFS/'kani/observations.rs').read_text()
    expected={'split_source':2,'split_first':3,'split_second':4,'rebuild_pending':4,
        'rebuild_first':4,'rebuild_second':4,'empty_split':2,'empty_pending':2}
    reconstructed=''
    lexer=kani.kani_obligations
    for suffix,count in expected.items():
        name='observe_'+suffix
        body=lexer.function_tokens(source,name)
        require(len(body)>3 and body[0].text=='assert' and body[1].text=='!' and body[2].text=='(',
            'observer must contain only one read-only assertion')
        end=lexer.closing(body,2);args=lexer.arguments(body[3:end])
        require(len(args)==2 and len(args[1])==1 and args[1][0].text.startswith('"'), 'observer assertion message changed')
        literal=args[1][0].text
        canonical='assert!(context::fixture_loans()=='+str(count)+'&&check_no_loans().is_err(),'+literal+');'
        require(tuple(t.text for t in body)==lexer.normalized(canonical),'observer adds mutation or replaces a pure read')
        reconstructed+='fn '+name+'(){'+canonical+'}'
    require(lexer.normalized(source)==lexer.normalized(reconstructed),'unlisted observer item or callback substitution')
    return expected


def staged(suite,ticket=None):
    source,fragments=context()
    if suite!='loan':
        items=emitted_items(ticket);fragments+=items
        observer_inventory()
        annotated=items if suite=='emitted-original' else observe_emitted(items)
        codec=(SDK/'cdk-rsx-engine-hylix/src/codec.rs').read_text()
        scalar=complete_item(codec,'macro_rules! scalars {')
        block=complete_item((SDK/'cdk-rsx-engine-hylix/src/arena.rs').read_text(),'impl Codec for Block {')
        block=replace_once(block,'cdk_rsx_source_policy::source_policy!("arena.rs")','[0;32]')
        fragments+=[scalar,block]
        source=source.replace('#![allow(dead_code,unexpected_cfgs)]','#![allow(dead_code,unexpected_cfgs,internal_features)]\n#![feature(panic_internals)]')
        source+='\nextern crate self as cdk_rsx_collections;extern crate self as cdk_rsx_engine_hylix;\nmod hylix {pub(crate) use crate::ownership;}\nconst CODEC_POLICY:[u8;32]=[0;32];\n'
        source+=scalar+'\nscalars!(u64);\n'+block+'\n'+'\n'.join(annotated)+'\n'
        source+='include!('+json.dumps(str(PROOFS/'kani/observations.rs'))+');\n'
        source+='include!('+json.dumps(str(PROOFS/'kani/resources.rs'))+');\n'
    source+='\ninclude!('+json.dumps(str(PROOFS/'kani/support.rs'))+');\n'
    source+='#[cfg(kani)] mod proofs {use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
    return {'main.rs':source.encode()},fragments


def stage(output, suite,ticket=None):
    files, fragments = staged(suite,ticket)
    for name, contents in files.items():
        (output / name).write_bytes(contents)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite,ticket=None):
    files, _ = staged(suite,ticket)
    require({path.name for path in output.glob('*.rs')} == set(files)
        and all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
        for name, contents in files.items()), 'exact selected source changed')


def body_files():
    files, _ = staged('loan')
    files['main.rs'] = replace_once(files['main.rs'].decode(),
        'pending.value = Some(create());', 'pending.value = None; drop(create());').encode()
    return files


BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'


def selected_environment(output):
    kani.environment()  # Readiness only; no ambient values are passed.
    tool=kani.KANI/'toolchain/bin'
    return {'PATH':str(tool)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC',
        'RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1',
        'RUSTUP_HOME':str(kani.TEMP/'rustup'),'RUSTUP_TOOLCHAIN':kani.PIN['rust_toolchain'],
        'KANI_HOME':str(kani.TEMP/kani.PIN['home_dir']),'RUSTC':str(tool/'rustc'),'CARGO':str(tool/'cargo'),
        'CARGO_HOME':str(kani.TEMP/'generated-owners-kani-cargo-home'),'CARGO_TARGET_DIR':str(output/'target'),
        'TMPDIR':str(output/'temp'),'CARGO_NET_OFFLINE':'true','CARGO_BUILD_JOBS':'1',
        'RUSTFLAGS':'--edition=2024 -A dead_code --check-cfg=cfg(test)'}


def expected_command(output,suite):
    return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target',
        '-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json',
        '--harness','proofs::'+SUITES[suite][1]]))


def execution_profile(suite):return {'target':kani.PIN['target'],'harness_timeout':'90s','global_unwind':4}


def validate_report(report, suite, code, manifest):
    key = 'generated-owners-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
        designated = [item for rows in required.values() for item in rows
            if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks']
            if check['status'] == 'Failure']
        require(len(designated) == len(failed) == 1 and
            kani.kani_obligations.check_identity(failed[0]) == designated[0], 'negative failed away from designated assertion')
    return summary


def directory(label):
    output = kani.TEMP / ('generated-owners-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def seal(output, record):
    require(not (output / 'completed.json').exists(), 'completion already exists')
    artifacts = {str(path.relative_to(output)): kani.sha(path) for path in output.iterdir() if path.is_file()}
    (output / 'completed.json').write_text(json.dumps({**record, 'artifacts': artifacts}, indent=2) + '\n')
    return kani.sha(output / 'completed.json')


def run(suite,ticket=None):
    register()
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    manifest = tomllib.loads(MANIFEST.read_text())
    key = 'generated-owners-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed during authentication')
    output = directory(suite)
    files, fragments = stage(output, suite,ticket)
    (output/'temp').mkdir()
    env = selected_environment(output)
    command = expected_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before, 'staged': files, 'toolIdentity': tools,
        'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments], 'scope': scope_for(suite),
        'suite':suite,'native_expansion':ticket,'command':command,'manifest_sha256': kani.sha(MANIFEST),
        'environment':env.copy(),'execution_profile':execution_profile(suite),'cwd':str(ROOT)})
    print('Generated owners', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'process.json').write_text(json.dumps({'command':command,'cwd':str(ROOT),'child_exit_code':result.returncode}, indent=2) + '\n')
    receipt.verify()
    require(snapshot(paths) == before, 'input changed')
    verify_stage(output, suite,ticket)
    kani.kani_install.verify(tools, kani.TEMP)
    require(all(run_receipt.regular(output / name) for name in ('result.json', 'run.log')), 'missing formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    digest = seal(output, {'kind': 'kani', 'child_exit_code': result.returncode, 'summary': summary,
        'status': kani.result_status(key)})
    print(json.dumps({'suite': suite, 'output': str(output), 'completion_sha256': digest,
        'child_exit_code': result.returncode, 'summary': summary, 'status': kani.result_status(key)}), flush=True)
    return output, digest


def body_control():
    checkout = run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory('pending-body')
    files = body_files()
    for name, contents in files.items(): (output / name).write_bytes(contents)
    files = {name: kani.sha(output / name) for name in files}
    require(run_receipt.checkout(ROOT) == checkout, 'checkout changed before body admission')
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before, 'staged': files, 'control': 'resealed pending construction mutation'})
    try:
        verify_stage(output, 'loan')
    except RuntimeError as error:
        require(str(error) == 'Generated owners: exact selected source changed', 'unrelated body rejection')
        receipt.verify()
        require(snapshot(paths) == before, 'body input changed')
        digest = seal(output, {'kind': 'body', 'suite':'loan', 'status': 'EXPECTED_SOURCE_REJECTION'})
        print('GENERATED_OWNERS_BODY_REJECTION', output, digest, flush=True)
        return output, digest
    raise RuntimeError('changed destruction body admitted')


def emitted_control(ticket,mode):
    checkout=run_receipt.checkout(ROOT);before=snapshot(sources());output=directory(mode)
    files,_=staged('emitted',ticket)
    old,new=('observe_rebuild_pending();','') if mode=='erasure' else (
        'observe_rebuild_first();__cdk_rsx_field_1', 'observe_rebuild_first();__cdk_rsx_field_0')
    files['main.rs']=replace_once(files['main.rs'].decode(),old,new).encode()
    for name,data in files.items():(output/name).write_bytes(data)
    receipt=run_receipt.write(ROOT,output,{**checkout,'sources':before,'staged':{n:kani.sha(output/n) for n in files},
        'native_expansion':ticket,'control':mode,'scope':'Canonical emitted-source admission control; no compiler-erasure theorem.'})
    try:verify_stage(output,'emitted',ticket)
    except RuntimeError as error:
        require(str(error)=='Generated owners: exact selected source changed','unrelated emitted source rejection')
        receipt.verify();require(snapshot(sources())==before,'emitted control source changed')
        digest=seal(output,{'kind':'emitted-control','mode':mode,'status':'EXPECTED_SOURCE_REJECTION'})
        return output,digest
    raise RuntimeError('changed emitted body admitted')


NATIVE_TESTS=('emitted_pair_roundtrip_retains_bytes_and_retires_once',
    'emitted_partial_drop_preserves_live_neighbor','emitted_nested_and_empty_brand_cleanup',
    'forgotten_generated_field_refuses_normal_completion',
    'caught_partial_rebuild_panic_remains_quarantined','retirement_error_cannot_complete_or_reenter')
NATIVE_SCOPE=('Actual SDK derive expansion and original ownership/ContextLoan/TLS/Reset against actual '
    'Arena<VecMemory>; two-field/nested/zero-field witnesses, block/byte retention and unique retirement; '
    'forgotten field, interrupted raw transfer and retirement error refuse normal completion/native reentry; '
    'six finite native tests, no arbitrary-arity/whole Store/IC rollback theorem; no image restoration performed.')


def strict_file(path):
    path=Path(path)
    require(path.is_absolute() and stat.S_ISREG(path.lstat().st_mode)
        and all(not parent.is_symlink() for parent in path.parents),'nonregular/symlink input: '+str(path))


def physical_inputs(output,lock_hash=None):
    """Reconstruct the physical Cargo-authored population, independently of receipts.

    Output logs, target, temp and verification reports cannot become authored
    Rust/Cargo inputs. No Cargo auto-target, build script or parent config is
    admitted just because it was omitted from a recorded stage dictionary.
    """
    expected={'Cargo.toml','Cargo.lock','src/lib.rs'}
    actual=set()
    def walk(base,allowed=None):
        for current,dirs,files in os.walk(base,followlinks=False):
            for name in dirs:
                require(not (Path(current)/name).is_symlink(),'symlink source parent')
            for name in files:
                path=Path(current)/name;strict_file(path)
                relative=str(path.relative_to(base))
                if allowed is not None:require(relative in allowed,'unlisted Cargo/source input: '+relative)
                yield path
    require(output.is_dir() and all(not p.is_symlink() for p in (output,*output.parents)), 'symlink project parent')
    for path in output.iterdir():
        require(not path.is_symlink(),'symlink project member')
        name=path.name
        if name in ('target','temp'):continue
        if path.is_dir():
            require(name=='src','unlisted Cargo/source directory: '+name)
            actual.update(str(p.relative_to(output)) for p in walk(path,{'lib.rs'}))
        elif name in expected:strict_file(path);actual.add(name)
        else:
            require(not name.endswith(('.rs','.toml','.lock','.json5')) and name not in ('build','rust-toolchain'),
                'unlisted Cargo/source input: '+name)
    require(actual==expected,'physical Cargo source population changed')
    canonical=native_staged()
    require(all((output/name).read_bytes()==data for name,data in canonical.items() if name!='Cargo.lock'),
        'native authored stage changed')
    if lock_hash is not None:require(kani.sha(output/'Cargo.lock')==lock_hash,'native lock changed')
    # Cargo searches ancestor .cargo/config and rust-toolchain inputs. The
    # fixed compiler bypasses rustup selection, but unexpected files still fail.
    effective_configuration(output)
    # Path dependencies are reconstructed from Git's authored set, followed by
    # a physical walk: ignored/untracked .rs/build/config inputs cannot hide.
    tracked=set(kani.git(ROOT/'cdk-rsx','ls-files','ver1/crates').splitlines())
    for path in walk(SDK):
        require(str(path.relative_to(ROOT/'cdk-rsx')) in tracked,'unlisted SDK Cargo/source input: '+str(path))
    return {name:kani.sha(output/name) for name in sorted(expected)}


def effective_configuration(output):
    paths=[base/rel for base in (output,*output.parents) for rel in ('.cargo/config','.cargo/config.toml')]
    paths += [kani.TEMP/'product-cargo-home'/name for name in ('config','config.toml')]
    result={}
    for path in paths:
        require(all(not parent.is_symlink() for parent in path.parents),'symlink Cargo configuration parent')
        require(not path.exists() and not path.is_symlink(),'unlisted Cargo configuration: '+str(path))
        result[str(path)]=None
    return result


def native_dependencies(graph,output):
    for package in graph['packages']:
        strict_file(Path(package['manifest_path']))
    leaves=stable_authority.dependency_snapshot(graph,output)
    for path in leaves:strict_file(Path(path))
    return leaves


def native_staged():
    manifest='[package]\nname="generated-owners-native"\nversion="0.0.0"\nedition="2024"\n[workspace]\n[dependencies]\n'
    for name in ('cdk-rsx-collections','cdk-rsx-engine-hylix','cdk-rsx-platform','cdk-rsx-source-policy'):
        manifest+=name+'={path='+json.dumps(str(SDK/name))+'}\n'
    return {'Cargo.toml':manifest.encode(),'Cargo.lock':(ROOT/'cdk-rsx/ver1/Cargo.lock').read_bytes(),
        'src/lib.rs':(PROOFS/'native/client.rs').read_bytes()}


def native_environment(output,compiler):
    _,imports=stable_authority.native_environment(output,compiler) # supplied readiness/import check only
    root=compiler.parent.parent
    env={'PATH':str(compiler.parent)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC',
        'RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1',
        'RUSTUP_HOME':str((ROOT/'cdk-rsx/ver1/.rustup').resolve()),'RUSTC':str(compiler),
        'CARGO_HOME':str(kani.TEMP/'product-cargo-home'),'CARGO_TARGET_DIR':str(output/'target'),
        'TMPDIR':str(output/'temp'),'CARGO_NET_OFFLINE':'true','CARGO_BUILD_JOBS':'1',
        'RUSTFLAGS':'-Cpanic=unwind','CARGO_BUILD_TARGET':'x86_64-unknown-linux-gnu',
        'CARGO_UNSTABLE_CHECKSUM_FRESHNESS':'true','CARGO_BUILD_FINGERPRINT':'content'}
    leaves={str(p):kani.sha(p) for p in sorted((root/'lib').rglob('*')) if p.is_file()}
    require(leaves,'missing native sysroot')
    return env,imports,leaves


def native_commands(output,cargo):
    base=[str(cargo),'--manifest-path',str(output/'Cargo.toml')]
    return {
      'version':[str(cargo),'--version'],
      'resolve':[base[0],'metadata',*base[1:],'--offline','--format-version=1'],
      'metadata':[base[0],'metadata',*base[1:],'--locked','--offline','--format-version=1'],
      'build':[base[0],'test',*base[1:],'--locked','--offline','--no-run','--message-format=json','--jobs','1'],
      'expand':[base[0],'rustc',*base[1:],'--locked','--offline','--lib','--','-Zunpretty=expanded']}


def native_timeout(label):
    if label=='version':return 30
    if label=='build':return 300
    require(label in ('resolve','metadata','expand','list') or label in {'test-'+str(i) for i in range(len(NATIVE_TESTS))},'unknown native stage')
    return 90


def native_execution_profile():
    labels=('version','resolve','metadata','build','expand','list',*('test-'+str(i) for i in range(len(NATIVE_TESTS))))
    return {'target':'x86_64-unknown-linux-gnu','edition':2024,'panic':'unwind','offline':True,
        'checksum_freshness':True,'fingerprint':'content','timeouts_seconds':{label:native_timeout(label) for label in labels}}


def native_child(output,label,command,env,timeout=90):
    require(timeout==native_timeout(label),'native stage budget changed')
    with (output/(label+'.stdout')).open('w') as stdout,(output/(label+'.stderr')).open('w') as stderr:
        result=subprocess.run(command,cwd=output,env=env,stdout=stdout,stderr=stderr,timeout=timeout)
    row={'command':command,'cwd':str(output),'returncode':result.returncode,'environment':env,'timeout_seconds':timeout}
    (output/(label+'.process.json')).write_text(json.dumps(row,indent=2)+'\n')
    require(result.returncode==0,'native '+label+' failed')
    return row


def native():
    checkout=run_receipt.checkout(ROOT);paths=sources();before=snapshot(paths)
    compiler=native_witness.compiler_identity();output=directory('native')
    (output/'temp').mkdir()
    for name,data in native_staged().items():
        path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    env,imports,sysroot=native_environment(output,Path(compiler['path']))
    cargo=Path(compiler['path']).with_name('cargo');cargo_hash=native_witness.executable_hash(cargo)
    commands=native_commands(output,cargo)
    def unchanged(lock=None):
        require(run_receipt.checkout(ROOT)==checkout and snapshot(paths)==before,'native producer changed')
        physical_inputs(output,lock)
        require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==h for p,h in (imports|sysroot).items()),'native imports changed')
        native_witness.executable_hash(cargo,cargo_hash)
    unchanged(kani.sha(output/'Cargo.lock'))
    print('Generated owners native',output,flush=True)
    native_child(output,'version',commands['version'],env,30);unchanged(kani.sha(output/'Cargo.lock'))
    native_child(output,'resolve',commands['resolve'],env)
    unchanged()
    graph=json.loads((output/'resolve.stdout').read_text())
    dependencies=native_dependencies(graph,output)
    files=physical_inputs(output);lock=files['Cargo.lock']
    receipt=run_receipt.write(ROOT,output,{**checkout,'sources':before,'staged':files,'scope':NATIVE_SCOPE,
        'compiler':compiler,'cargo':{'path':str(cargo),'sha256':cargo_hash},'imports':imports,'sysroot':sysroot,
        'environment':env,'commands':commands,'cwd':str(output),'tests':NATIVE_TESTS,'dependencies':dependencies,
        'effective_configuration':effective_configuration(output),'execution_profile':native_execution_profile()})
    def checked():
        receipt.verify();unchanged(lock)
        require(native_dependencies(graph,output)==dependencies,'native dependency changed')
    for label in ('metadata','build','expand'):
        checked();native_child(output,label,commands[label],env,300 if label=='build' else 90);checked()
    require(json.loads((output/'metadata.stdout').read_text())==graph,'native locked closure changed')
    rows=[json.loads(line) for line in (output/'build.stdout').read_text().splitlines() if line.startswith('{')]
    binaries=[Path(row['executable']) for row in rows if row.get('reason')=='compiler-artifact' and row.get('executable')
        and row.get('target',{}).get('name')=='generated_owners_native']
    require(len(binaries)==1,'native binary population changed');binary=binaries[0];strict_file(binary)
    native_child(output,'list',[str(binary),'--list','--format=terse'],env)
    require({line.removesuffix(': test') for line in (output/'list.stdout').read_text().splitlines() if line.endswith(': test')}==set(NATIVE_TESTS),'native test inventory changed')
    for i,name in enumerate(NATIVE_TESTS):
        checked();native_child(output,'test-'+str(i),[str(binary),'--exact',name,'--test-threads=1','--format=terse'],env)
        require('1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out' in (output/('test-'+str(i)+'.stdout')).read_text(),'native test did not execute')
    checked()
    digest=seal(output,{'kind':'native','status':'FINITE_NATIVE_PASS','binary':str(binary),'binary_sha256':kani.sha(binary)})
    audit_native(output,json.loads((output/'completed.json').read_text()))
    return output,digest


def audit_native(output,record):
    data=json.loads((output/'inputs.json').read_text())
    require(record['status']=='FINITE_NATIVE_PASS' and data['scope']==NATIVE_SCOPE and data['tests']==list(NATIVE_TESTS) and data['execution_profile']==native_execution_profile(),'native scope/profile changed')
    require(run_receipt.checkout(ROOT)=={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')}
        and snapshot(sources())==data['sources'],'native source identity changed')
    require(data['compiler']==native_witness.compiler_identity(),'native compiler changed')
    compiler=Path(data['compiler']['path']);cargo=compiler.with_name('cargo')
    env,imports,sysroot=native_environment(output,compiler)
    require(data['environment']==env and data['imports']==imports and data['sysroot']==sysroot,'native full environment/tool imports changed')
    require(data['cargo']=={'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}
        and data['commands']==native_commands(output,cargo) and data['cwd']==str(output),'native commands changed')
    require(physical_inputs(output,data['staged']['Cargo.lock'])==data['staged'],'native physical source set changed')
    require(data['effective_configuration']==effective_configuration(output),'native effective Cargo configuration inventory changed')
    require(all(run_receipt.regular(output/name) and kani.sha(output/name)==h for name,h in record['artifacts'].items()),'native sealed artifact changed')
    required={'Cargo.toml','Cargo.lock','inputs.json','src/lib.rs'}
    labels=('version','resolve','metadata','build','expand','list',*('test-'+str(i) for i in range(len(NATIVE_TESTS))))
    required|={label+suffix for label in labels for suffix in ('.stdout','.stderr','.process.json')}
    # seal() records top-level artifacts; authored nested source is separately
    # reconstructed and bound by the staged inventory above.
    require(set(record['artifacts'])==required-{'src/lib.rs'},'native artifact inventory changed')
    binary=Path(record['binary']);strict_file(binary)
    require(binary.is_relative_to(output/'target') and kani.sha(binary)==record['binary_sha256'],'native binary changed')
    rows=[json.loads(line) for line in (output/'build.stdout').read_text().splitlines() if line.startswith('{')]
    binaries=[row['executable'] for row in rows if row.get('reason')=='compiler-artifact' and row.get('executable')
        and row.get('target',{}).get('name')=='generated_owners_native']
    base=output/'target/x86_64-unknown-linux-gnu/debug/build/generated-owners-native'
    require(binaries==[str(binary)] and binary.is_relative_to(base),'native build executable/target changed')
    parts=binary.relative_to(base).parts
    require(len(parts)==3 and re.fullmatch('[0-9a-f]{16}',parts[0]) and parts[1]=='out'
        and parts[2]=='generated_owners_native-'+parts[0],'native content-fingerprint executable layout changed')
    graph=json.loads((output/'resolve.stdout').read_text())
    version=subprocess.run(data['commands']['version'],cwd=output,env=env,capture_output=True,text=True,timeout=30)
    require(version.returncode==0 and version.stdout==(output/'version.stdout').read_text() and version.stderr==(output/'version.stderr').read_text(),'native Cargo version changed')
    require(json.loads((output/'metadata.stdout').read_text())==graph
        and native_dependencies(graph,output)==data['dependencies'],'native dependency closure changed')
    for label in labels:
        command=data['commands'].get(label)
        if label=='list':command=[str(binary),'--list','--format=terse']
        if label.startswith('test-'):command=[str(binary),'--exact',NATIVE_TESTS[int(label[5:])],'--test-threads=1','--format=terse']
        process=json.loads((output/(label+'.process.json')).read_text())
        require(type(process['returncode']) is int and process=={'command':command,'cwd':str(output),'returncode':0,'environment':env,'timeout_seconds':native_timeout(label)},'native actual process changed')
    require({line.removesuffix(': test') for line in (output/'list.stdout').read_text().splitlines() if line.endswith(': test')}==set(NATIVE_TESTS),'native independent test population changed')
    for i in range(len(NATIVE_TESTS)):
        require('1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out' in (output/('test-'+str(i)+'.stdout')).read_text(),'native executed-test summary changed')
    return {'status':record['status'],'tests':len(NATIVE_TESTS)}


def reconsume(output, expected_seal):
    output = Path(output)
    require(run_receipt.regular(output / 'completed.json') and kani.sha(output / 'completed.json') == expected_seal,
        'completion seal changed')
    record = json.loads((output / 'completed.json').read_text())
    if record['kind']=='native':return audit_native(output,record)
    expected_artifacts = {'main.rs', 'inputs.json'} if record['kind'] in ('body','emitted-control') else {
        'main.rs', 'inputs.json', 'run.log', 'result.json', 'process.json'}
    require(set(record['artifacts']) == expected_artifacts, 'artifact inventory changed')
    require(all(run_receipt.regular(output / name) and kani.sha(output / name) == value
        for name, value in record['artifacts'].items()), 'sealed artifact changed')
    inputs = json.loads((output / 'inputs.json').read_text())
    require(run_receipt.checkout(ROOT) == {key: inputs[key] for key in ('factory', 'sdk', 'factory_status', 'sdk_status')},
        'checkout changed')
    require(snapshot(sources()) == inputs['sources'], 'source changed')
    run_receipt.verify_staged(output, inputs['staged'])
    if record['kind']=='emitted-control':
        require(record['status']=='EXPECTED_SOURCE_REJECTION' and record['mode']==inputs['control']
            and record['mode'] in ('erasure','emitted-body')
            and inputs['scope']=='Canonical emitted-source admission control; no compiler-erasure theorem.', 'emitted control metadata changed')
        files,_=staged('emitted',inputs['native_expansion'])
        old,new=('observe_rebuild_pending();','') if record['mode']=='erasure' else (
            'observe_rebuild_first();__cdk_rsx_field_1','observe_rebuild_first();__cdk_rsx_field_0')
        expected=replace_once(files['main.rs'].decode(),old,new).encode()
        require((output/'main.rs').read_bytes()==expected,'emitted control mutation changed')
        try:verify_stage(output,'emitted',inputs['native_expansion'])
        except RuntimeError as error:
            require(str(error)=='Generated owners: exact selected source changed','wrong emitted control rejection')
            return record
        raise RuntimeError('emitted source control admitted')
    if record['kind'] == 'body':
        require(record['suite']=='loan' and record['status'] == 'EXPECTED_SOURCE_REJECTION'
            and inputs['control'] == 'resealed pending construction mutation', 'body metadata changed')
        require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == contents
            for name, contents in body_files().items()), 'body is not exact designated pending mutation')
        try:
            verify_stage(output, record['suite'])
        except RuntimeError as error:
            require(str(error) == 'Generated owners: exact selected source changed', 'wrong body rejection')
            return record
        raise RuntimeError('body control was admitted')
    require(record['kind'] == 'kani', 'unknown completion kind')
    register()
    key = 'generated-owners-' + inputs['suite']
    require(record['status'] == kani.result_status(key), 'result scope/status changed')
    ticket=inputs['native_expansion']
    require((ticket is None)==(inputs['suite']=='loan'),'native import cohort changed')
    _, fragments = staged(inputs['suite'],ticket)
    require(inputs['scope'] == scope_for(inputs['suite']) and inputs['manifest_sha256'] == kani.sha(MANIFEST)
        and inputs['sourceFragments'] == [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
        'scope/fragment/manifest binding changed')
    require(inputs['command']==expected_command(output,inputs['suite']) and inputs['cwd']==str(ROOT)
        and inputs['execution_profile']==execution_profile(inputs['suite']),
        'recorded command/profile changed')
    require(inputs['environment'] == selected_environment(output), 'recorded environment/profile changed')
    verify_stage(output, inputs['suite'],ticket)
    kani.kani_install.verify(inputs['toolIdentity'], kani.TEMP)
    kani.validate_diagnostics((output / 'run.log').read_text())
    process = json.loads((output / 'process.json').read_text())
    require(process['cwd']==str(ROOT) and process['command'] == inputs['command'] and process['child_exit_code'] == record['child_exit_code'],
        'actual process differs')
    summary = validate_report(json.loads((output / 'result.json').read_text()), inputs['suite'],
        record['child_exit_code'], tomllib.loads(MANIFEST.read_text()))
    require(summary == record['summary'], 'recorded summary differs from original report')
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'body', 'audit','native','erasure','emitted-body', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    parser.add_argument('--native-output',type=Path)
    parser.add_argument('--native-seal')
    args = parser.parse_args()
    with (kani.TEMP / '.generated-owners.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            require(args.output is not None and args.seal_sha256 is not None, 'audit needs output and seal')
            print('GENERATED_OWNERS_AUDIT_PASS', reconsume(args.output, args.seal_sha256))
            return
        outputs = []
        ticket=None
        if args.native_output is not None:
            require(args.native_seal is not None,'native seal required')
            ticket={'output':str(args.native_output),'seal_sha256':args.native_seal}
        elif args.suite in ('all','native','erasure','emitted-body',*tuple(s for s in SUITES if s!='loan')):
            item=native();outputs.append(item);ticket={'output':str(item[0]),'seal_sha256':item[1]}
        if args.suite in ('all', 'body'): outputs.append(body_control())
        for mode in ('erasure','emitted-body'):
            if args.suite in ('all',mode):outputs.append(emitted_control(ticket,mode))
        selected = [suite for suite in SUITES if not suite.endswith('-research')]
        for suite in selected if args.suite == 'all' else ((args.suite,) if args.suite in SUITES else ()):
            outputs.append(run(suite,ticket if suite!='loan' else None))
        print(json.dumps([{'output': str(path), 'seal_sha256': value} for path, value in outputs], indent=2))


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, subprocess.TimeoutExpired, BlockingIOError, ValueError, KeyError) as error:
        print('Generated owners refused:', error, file=sys.stderr)
        sys.exit(1)
