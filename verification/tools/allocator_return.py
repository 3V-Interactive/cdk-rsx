#!/usr/bin/env python3
"""Actual last-page return with linear physical resources and explicit native leaves."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import shutil
import tempfile
import subprocess
import sys
import tomllib
import uuid

import allocator_refinement as allocator
import buddy_owner
import checkpoint_seal
import creusot
import creusot_report
import kani
import kani_obligations
import native_witness
import run_receipt
import trusted_items
from rust_source import complete_item

ROOT = creusot.ROOT
PROOFS = ROOT / 'verification/proofs/allocator-return'
PRODUCT = allocator.PRODUCT
MANIFEST = Path(__file__).with_suffix('.toml')
EXPECTED = {
    'largest_order_proof/proof.json': 'vc_largest_order_proof',
    'release/owned/owning_return/proof.json': 'vc_owning_return',
    'release/owned/impl_AllocatorHeap/release_final_proof/proof.json': 'vc_release_final_proof',
    'release/owned/impl_AllocatorHeap/unlink_page_proof/proof.json': 'vc_unlink_page_proof',
    'release/owned/impl_ReturnSource/release_pages_proof/proof.json': 'vc_release_pages_proof',
}
ORIGINALS = {f'impl_PageSource_for_ReturnSource/{name}__refines.coma': frozenset(('refines',))
             for name in ('allocate_pages', 'release_pages')}
ERASURE_TARGET = 'proof::release::owned::<impl AllocatorHeap<2, 1>>::release_final_proof'
SEMANTICS = {
    'wrong-origin': 'proof_assert!(!low || source.returned_base != page as *mut u8);',
    'duplicate': 'proof_assert!(!low || source.releases == 2u8);',
    'padding': 'proof_assert!(!low || image.padding@ != *initial_padding);',
    'neighbor': 'proof_assert!(!low || neighbor@ != *initial_neighbor);',
}
ERASURES = ('erasure-count', 'erasure-unlink', 'erasure-return')
SCOPE = ('native64 little-endian ordinary Heap<2,1>; one supplied aligned PageImage and one sole '
         'order0/7 capability; two valid fixed post-acquisition forests, singleton bin7/6, no constructor-history '
         'claim; exact selected final release_span prefix, nonfinal coalescing excluded; actual source '
         'unlink and source-exact checked PageSource collector; complete 88-byte header plus 424-byte '
         'padding and 65024-byte MaybeUninit payload permissions move together and rejoin original owner; '
         'arbitrary payload/padding states and independent neighbor slice frame; native layout/parent '
         'projection and raw-add leaves plus two-offset page_base import remain explicit TCB; fresh '
         'actual-source Kani origin checks do not create a shared proof kernel or universal Rust provenance '
         'theorem; no general PageSource construction, allocator histories, Wasm or IC proof')


def require(condition, message):
    creusot.require(condition, 'Allocator return: ' + message)


def pin():
    return tomllib.loads(MANIFEST.read_text())


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


def final_source(source):
    full = complete_item(source, '    unsafe fn release_span(')
    begin = full.index('        let page = page_base(block);')
    end = full.index('            let mut offset = block.addr() - page.addr();')
    prefix = full[begin:end]
    require(prefix.endswith('            }\n'), 'Final branch boundary changed')
    return ('    unsafe fn release_final(&mut self, source: &mut ReturnSource, block:*mut u8, mut order:usize) {\n'
            + prefix + '        }\n    }\n')


def checked_source(control=None):
    code = (PROOFS / 'creusot/return.rs').read_text()
    if control in SEMANTICS:
        anchor = '    proof_assert!(neighbor@ == *initial_neighbor);'
        require(code.count(anchor) == 1, 'Semantic control anchor changed')
        return code.replace(anchor, anchor + '\n    ' + SEMANTICS[control])
    if control in ERASURES:
        old, new = {
            'erasure-count': (').live_spans -= 1;', ').live_spans -= 2;'),
            'erasure-unlink': ('self.unlink_page_proof(page, previous_bin, ghost!(&mut **own));', '{}'),
            'erasure-return': ('NonNull::new_unchecked(page.cast()), 1, ghost!(&mut **caps)',
                               'NonNull::new_unchecked(page.cast()), 2, ghost!(&mut **caps)'),
        }[control]
        require(code.count(old) == 1, 'Erasure control anchor changed')
        return code.replace(old, new)
    if control == 'double-owner':
        anchor = '    let SoleSpan { block, mut caps } = ticket;'
        require(code.count(anchor) == 1, 'Move control anchor changed')
        return code.replace(anchor, '    let duplicate = ticket;\n' + anchor)
    require(control is None, 'Unknown proof control')
    return code


def audit_source():
    cfg = pin()
    found = {path.relative_to(PROOFS).as_posix() for path in PROOFS.rglob('*.rs')}
    require(found == set(cfg['files']), 'Authored source file inventory changed')
    for name, expected in cfg['files'].items():
        path = PROOFS / name
        require(run_receipt.regular(path) and creusot.sha(path) == expected, 'Authored source changed: ' + name)
    require(creusot.sha(PRODUCT) == cfg['product_sha256'], 'Production source changed')
    code = (PROOFS / 'creusot/projection.rs').read_text() + '\n' + checked_source()
    code += '\n' + trusted_items.decorated_function(buddy_owner.PROOF.read_text(), 'page_add')
    require(set(trusted_items.trusted_functions(code)) == set(cfg['trusted']), 'Unreviewed trusted item')
    for name, expected in cfg['trusted'].items():
        require(digest(trusted_items.decorated_function(code, name)) == expected,
                'Trusted complete contract/body changed: ' + name)
    tokens = kani_obligations.normalized(code)
    require(not ({'assume', 'admit', 'conjure', 'extern_spec', 'ignore', 'external_body'} & set(tokens)),
            'Unchecked proof assumption or body exclusion')
    for name in ('projection.rs', 'return.rs'):
        source = (PROOFS / 'creusot' / name).read_text()
        ordinary = re.sub(r'#\[erasure\([^\n]+\)\]', '', source)
        require(not re.search(r'\b(?:release_span|release_final|release_pages|unlink_page|page_base|largest_order)\s*\(', ordinary),
                'Unchecked original algorithm called from proof')
    page_body = creusot.function_body(code, 'page_base_import')
    require(kani_obligations.normalized(page_body) == kani_obligations.normalized(creusot.function_body(PRODUCT.read_text(), 'page_base')),
            'Page-base import body differs from actual producer')
    declared = {name + '::' + function for name in ('projection.rs', 'return.rs')
                for function in re.findall(r'\bfn\s+(\w+)\s*\(', (PROOFS / 'creusot' / name).read_text())}
    require(declared == set(cfg['authored']), 'Incomplete authored function inventory')
    for selector, count in cfg['authored'].items():
        filename, name = selector.split('::')
        body = kani_obligations.function_tokens((PROOFS / 'creusot' / filename).read_text(), name)
        macros = sum(token.text in ('assert', 'proof_assert') and i + 1 < len(body) and body[i+1].text == '!'
                     for i, token in enumerate(body))
        require(macros == count, 'Authored assertion inventory changed: ' + selector)


def proof_files(control=None):
    source = PRODUCT.read_text()
    constants = []
    for name in ('PAGE', 'MIN_BLOCK', 'ORDERS', 'CELLS', 'TREE_BITS', 'TREE_WORDS', 'CLASSES', 'SLAB_RESERVED'):
        found = re.findall(r'(?m)^(?:pub )?const ' + name + r':[^;]+;', source)
        require(len(found) == 1, 'Allocator context constant changed: ' + name)
        constants.append('#[trusted]\n#[constant(eval)]\n' + found[0])
    heap = complete_item(source, 'pub struct AllocatorHeap<')
    require(heap.count('    partial:') == 1, 'Heap field alpha anchor changed')
    renamed = heap.replace('    partial:', '    partial_heads:')
    require(renamed.replace('    partial_heads:', '    partial:') == heap, 'Heap representation changed')
    fixture = buddy_owner.FIXTURE.read_text()
    fixture = fixture.replace(complete_item(fixture, 'fn page_parts('), '')
    projection = (PROOFS / 'creusot/projection.rs').read_text() + '\n'
    projection += trusted_items.decorated_function(buddy_owner.PROOF.read_text(), 'page_add') + '\n'
    callback = (PROOFS / 'source.rs').read_text()
    for name in ('allocate_pages', 'release_pages'):
        callback = callback.replace('    unsafe fn ' + name + '(', '    #[trusted]\n    unsafe fn ' + name + '(')
    root = ('#![allow(dead_code)]\n#![recursion_limit="512"]\n'
            '#[cfg(not(all(target_pointer_width="64", target_endian="little")))]\n'
            'compile_error!("allocator return is native64 little-endian");\n'
            'use creusot_std::prelude::*;\nuse core::ptr::{self,NonNull};\n'
            + '\n'.join(constants) + '\n#[repr(C)]\n' + complete_item(source, 'struct PageHeader {') + '\n'
            + complete_item(source, '#[repr(C, align(16))]\nstruct Slab') + '\n' + renamed + '\ntype Heap=AllocatorHeap<2,1>;\n'
            + '#[trusted]\n' + complete_item(source, 'fn largest_order(') + '\n'
            + '#[trusted]\n' + complete_item(source, 'fn page_base(') + '\n'
            + complete_item(source, 'pub unsafe trait PageSource {') + '\n' + callback + '\n'
            + 'impl Heap {\n    #[trusted]\n' + complete_item(source, '    unsafe fn unlink_page(')
            + '\n    #[trusted]\n' + final_source(source) + '\n}\n' + fixture + '\n#[path="buddy.rs"] mod proof;\n')
    result = {'src/lib.rs': root.encode(),
              'src/buddy.rs': ('use super::*;\nuse creusot_std::ghost::Perm;\n'
                  + buddy_owner.decorated_item(allocator.PROOF.read_text(), 'largest_order_proof')
                  + '\n#[path="release.rs"]mod release;\n').encode(),
              'src/release.rs': b'use super::*;\n#[path="return.rs"]mod owned;\n',
              'src/return.rs': (projection + checked_source(control)).encode()}
    result.update({name: (creusot.PROOF_DIR / name).read_bytes() for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')})
    return result


def kani_files():
    return {'main.rs': ('extern crate core;\n#[path=' + json.dumps(str(kani.PLATFORM/'allocation.rs'))
                       + '] mod allocation;\nmod transient;\nfn main() {}\n').encode(),
            'transient.rs': PRODUCT.read_bytes() + ('\nmod proofs {include!('
                + json.dumps(str(PROOFS/'kani/origin.rs')) + ');}\n').encode()}


def native_files():
    fixture = buddy_owner.FIXTURE.read_text()
    fixture = fixture.replace(complete_item(fixture, 'fn page_parts('), '')
    return {'main.rs': b'extern crate core;\nmod allocation;\nmod transient;\nfn main(){transient::native::run();}\n',
            'allocation.rs': (kani.PLATFORM / 'allocation.rs').read_bytes(),
            'transient.rs': PRODUCT.read_bytes() + fixture.encode()
                + b'\npub mod native {\n' + (PROOFS/'native.rs').read_bytes() + b'\n}\n'}


def canonical(kind, control):
    return kani_files() if kind == 'kani' else native_files() if kind == 'native' else proof_files(control)


def stage(output, kind, control):
    files = canonical(kind, control)
    for name, data in files.items():
        path = output/name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    return {name: creusot.sha(output/name) for name in files}


def verify_stage(output, kind, control):
    files = canonical(kind, control)
    run_receipt.verify_staged(output, {name: hashlib.sha256(data).hexdigest() for name, data in files.items()})
    if kind == 'creusot':
        require(not any(path.is_symlink() for path in (output/'src').rglob('*')), 'Symlinked proof source tree')
        require({p.relative_to(output).as_posix() for p in (output/'src').rglob('*') if p.is_file()}
                == {n for n in files if n.startswith('src/')}, 'Unexpected staged proof source')


def inputs():
    return list(dict.fromkeys([PRODUCT, kani.PLATFORM/'allocation.rs', buddy_owner.PROOF,
        buddy_owner.FIXTURE, allocator.PROOF, MANIFEST, *sorted(PROOFS.rglob('*.rs')),
        *sorted((ROOT/'verification/tools').glob('*.py')), *sorted((ROOT/'verification/tools').glob('*.toml')),
        *sorted((ROOT/'tests/verification').glob('*.py')),
        *creusot.FRONTEND_PATCHES, creusot.NIX_EXPRESSION,
        *[creusot.PROOF_DIR/n for n in ('Cargo.toml','Cargo.lock','why3find.json')],
        ROOT/'cdk-rsx/ver1/rust-toolchain.toml']))


def snapshot():
    return {str(path.relative_to(ROOT)): creusot.sha(path) for path in inputs()}


def tool_source_closure():
    # Complete fixed imported roots, including mutable proof Cargo sources and
    # Why3 plugins/default theories. No receipt chooses a narrower population.
    roots = {relative: creusot.TOOL/relative for relative in (
        'share/creusot-std', 'share/creusot-std-proc', 'share/pearlite-syn',
        'share/why3', 'share/why3find/packages/creusot', 'share/why3find/resources', 'lib/why3')}
    roots['proofCargoSources'] = creusot.INSTALL/'cargo-home/registry/src'
    result = {}
    for name, selected in roots.items():
        base = selected.resolve(strict=True)
        require(base.is_dir(), 'Missing imported tool source root: '+name)
        paths = sorted(base.rglob('*'))
        require(not any(p.is_symlink() and p.is_dir() for p in paths), 'Unreviewed nested import directory link')
        result[name] = {'root': str(base), 'files': {
            str(path.relative_to(base)): {'path': str(path.resolve(strict=True)), 'sha256': creusot.sha(path)}
            for path in paths if path.is_file()}}
        require(result[name]['files'], 'Empty imported tool source root: '+name)
    result['workspace'] = {name: {'path': str((creusot.TOOL/'share'/name).resolve(strict=True)),
        'sha256': creusot.sha(creusot.TOOL/'share'/name)} for name in ('Cargo.toml','Cargo.lock')}
    return result


def tools_identity():
    creusot.validate_source()
    return {'creusot': creusot.validate_binaries(), 'kani': kani.kani_install.capture(kani.TEMP),
            'importedSources': tool_source_closure()}


def output_dir(label):
    out = kani.TEMP / ('allocator-return-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                       + '-' + label + '-' + uuid.uuid4().hex[:8])
    out.mkdir()
    return out


def origin_manifest(control):
    filename = 'allocator-return/kani/origin.rs'
    name = 'origin_negative' if control else 'origin'
    key = 'allocator-return-origin-negative' if control else 'allocator-return-origin'
    return key, {'files': {filename: pin()['files']['kani/origin.rs']},
        'suites': {key: {'transient::proofs::'+name: [filename+'::actual_origin', filename+'::'+name]}}}


def validate_origin(output, control, code):
    key, manifest = origin_manifest(control)
    kani.EXPECTED_HARNESSES[key] = {'transient::proofs::'+('origin_negative' if control else 'origin')}
    if control:
        kani.NEGATIVE_CONTROLS[key] = 'NEGATIVE_CONTROL_ALLOCATOR_RETURN_PAGE_ORIGIN'
    return kani.validate_run(output, key, code, manifest=manifest)


def selected_environment(kind, output):
    if kind == 'kani':
        env = kani.environment()
        env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
        return env
    if kind == 'native':
        return native_witness.environment(Path(native_witness.compiler_identity()['path']))
    env = creusot.environment(output)
    env['RUSTUP_AUTO_INSTALL'] = '0'
    env['CARGO_NET_OFFLINE'] = 'true'
    return env


def environment_record(env):
    names = ('CARGO_HOME', 'CARGO_TARGET_DIR', 'CARGO_NET_OFFLINE', 'RUSTFLAGS', 'RUSTC', 'CARGO',
             'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN', 'RUSTUP_AUTO_INSTALL', 'XDG_CACHE_HOME', 'XDG_CONFIG_HOME',
             'PATH', 'TMPDIR', 'LD_LIBRARY_PATH', 'LD_PRELOAD', 'LD_AUDIT', 'RUSTC_WRAPPER',
             'RUSTC_WORKSPACE_WRAPPER', 'CARGO_ENCODED_RUSTFLAGS', 'CARGO_BUILD_TARGET',
             'CREUSOT_DATA_HOME', 'WHY3CONFIG', 'WHY3_CONFIG', 'WHY3FIND_CONFIG', 'WHY3LIB', 'WHY3DATA', 'WHY3LOADPATH')
    return {name: env.get(name) for name in names}


def planned_commands(output, kind, control):
    if kind == 'kani':
        name = 'origin_negative' if control else 'origin'
        commands = [[kani.LAUNCHER/'kani', output/'main.rs', '--target-dir', output/'target', '-Z', 'unstable-options',
            '--harness-timeout', '90s', '--export-json', output/'report.json', '--exact', '--harness',
            'transient::proofs::'+name, '--jobs', '1', '--output-format', 'terse']]
    elif kind == 'native':
        commands = [[Path(native_witness.compiler_identity()['path']), '--edition=2024', '--target', kani.PIN['target'],
            '-Cpanic=unwind', '-Adead_code', output/'main.rs', '-o', output/'witness'], [output/'witness']]
    else:
        commands = [[creusot.TOOL/'bin/cargo-creusot', 'creusot', '--erasure-check=error', 'proof', '--only=coma',
                     '-j', '4', '--', '--locked', '--offline']]
        if control not in (*ERASURES, 'double-owner'):
            commands.append([creusot.TOOL/'bin/cargo-creusot', 'creusot', '--only=prove', '-j', '4', 'proof', '--', '--locked', '--offline'])
    return [list(map(str, command)) for command in commands]


def execute(output, argv, env, label, verify):
    with (output/(label+'.log')).open('w') as log:
        result = subprocess.run(list(map(str, argv)), cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    return {'phase': label, 'command': list(map(str, argv)), 'cwd': str(output), 'exit': result.returncode,
            'logSha256': creusot.sha(output/(label+'.log'))}


def printed_inventory(output, inventory):
    record = {'goals': {k: sorted(v) for k,v in inventory.goals.items()},
              'originals': {k: sorted(v) for k,v in inventory.original_source_goals.items()},
              'hashes': inventory.hashes}
    (output/'inventory.json').write_text(json.dumps(record, indent=2)+'\n')


def load_inventory(output, *, expected=None):
    # A composing caller can include the checked producer and additional goals.
    # Default callers retain the original exact producer population.
    expected = EXPECTED if expected is None else expected
    root = output/'verif/page_pool_creusot_rlib'
    recorded = json.loads((output/'inventory.json').read_text())
    raw = {path.relative_to(root).as_posix() for path in root.rglob('*.coma')}
    require(raw == {'proof/'+name.removesuffix('/proof.json')+'.coma' for name in expected}.union(ORIGINALS),
            'Unexpected complete translation population')
    goals, originals = {}, {}
    for path in root.rglob('*.coma'):
        relative = path.relative_to(root)
        printed = output/'goal-inventory'/relative.with_suffix('.why')
        require(run_receipt.regular(printed), 'Missing original printed theory')
        checked = relative.parts[0] == 'proof'
        found = creusot_report.theory_goals(printed.read_text(), extra_names=() if checked else ('refines',))
        if checked:
            creusot_report.audit_checked_coma(path.read_text(), source_path=path)
            goals[(relative.relative_to('proof').with_suffix('')/'proof.json').as_posix()] = found
        else:
            originals[relative.as_posix()] = found
    require(set(goals) == set(expected) and originals == ORIGINALS, 'Incomplete original/checked goal scope')
    require({k: sorted(v) for k,v in goals.items()} == recorded['goals']
            and {k: sorted(v) for k,v in originals.items()} == recorded['originals'], 'Goal record differs from independent original prints')
    inventory = creusot_report.GoalInventory(goals, (root, creusot.TOOL/'share/why3find/packages/creusot'),
        (creusot.TOOL/'bin/why3', creusot.TOOL/'creusot_why3.conf'), recorded['hashes'], originals)
    inventory.verify()
    # Re-enumerate from exact raw Coma in a fresh tree: the immutable original
    # already contains proof.json and cannot satisfy pre-proof admission.
    with tempfile.TemporaryDirectory(prefix='allocator-return-audit-', dir=kani.TEMP) as temporary:
        copy = Path(temporary)/'translation'
        for source in root.rglob('*.coma'):
            destination = copy/source.relative_to(root)
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, destination)
            require(creusot.sha(destination) == creusot.sha(source), 'Raw Coma audit copy differs')
        fresh = creusot_report.goal_inventory(copy/'proof', expected, creusot.TOOL/'bin/why3',
            translation_root=copy, original_source_goals=ORIGINALS,
            load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],
            config=creusot.TOOL/'creusot_why3.conf', cwd=output, env=selected_environment('creusot', output),
            output_dir=Path(temporary)/'printed')
        require(fresh.goals == inventory.goals and fresh.original_source_goals == inventory.original_source_goals,
                'Fresh independent raw-Coma goal enumeration differs')
        fresh.verify()
    inventory.verify()
    return inventory


def compile_negative(log, code):
    plain = creusot.diagnostic_text(log)
    require(code == 1 and re.findall(r'error\[([A-Z][0-9]+)\]', plain) == ['E0382']
            and 'use of moved value: `ticket.caps`' in plain, 'Duplicate owner must fail only its Rust move')
    errors = re.findall(r'^(?:error(?:\[[^]]+\])?:|Error:).*$', plain, re.M)
    require(len(errors) == 3 and errors[0] == 'error[E0382]: use of moved value: `ticket.caps`'
            and creusot.one_error_compiler_summary(errors[1]) and errors[2] == 'Error: Compilation failed',
            'Unrelated duplicate-owner diagnostic')
    source = proof_files('double-owner')['src/return.rs'].decode()
    marker = source.index('let SoleSpan { block, mut caps } = ticket;')
    field = source.index('mut caps', marker)
    line, column = source.count('\n', 0, field)+1, field-source.rfind('\n', 0, field)
    require(re.search(r'error\[E0382\]: use of moved value: `ticket\.caps`\n\s*--> src/return\.rs:'
                      +str(line)+':'+str(column)+r'\n', plain) is not None,
            'Move rejection is not at the designated linear capability field')
    creusot.require_no_fatal_diagnostics(plain, errors)


def run(kind='creusot', control=None, origins=None):
    audit_source(); run_receipt.checkout(ROOT)
    before, binaries = snapshot(), tools_identity()
    output = output_dir(control or kind)
    staged = stage(output, kind, control)
    env = selected_environment(kind, output)
    commands = planned_commands(output, kind, control)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': binaries,
        'scope': SCOPE, 'kind': kind, 'control': control, 'origins': origins or {},
        'commands': commands, 'environment': environment_record(env)})
    def verify():
        receipt.verify(); verify_stage(output, kind, control)
        require(snapshot() == before and tools_identity() == binaries, 'Sources or tools changed')
        for ticket in (origins or {}).values(): audit(Path(ticket['output']), ticket['seal'])
    verify()
    events = []
    print('Allocator return', kind, control or 'positive', output, flush=True)
    if kind == 'kani':
        name = 'origin_negative' if control else 'origin'
        key, manifest = origin_manifest(control)
        kani_obligations.required(key, {'transient::proofs::'+name}, manifest=manifest)
        argv = commands[0]
        event = execute(output, argv, env, 'run', verify); events.append(event)
        # The common gate owns the exact names result.json and run.log.
        (output/'result.json').write_bytes((output/'report.json').read_bytes())
        summary = validate_origin(output, control, event['exit'])
    elif kind == 'native':
        compiler = native_witness.compiler_identity()
        argv = commands[0]
        event = execute(output, argv, env, 'compile', verify); events.append(event)
        require(event['exit'] == 0, 'Native compilation failed')
        artifact = native_witness.executable_hash(output/'witness')
        event = execute(output, commands[1], env, 'native', verify); events.append(event)
        require(event['exit'] == 0 and (output/'native.log').read_bytes() == b'ALLOCATOR_RETURN_NATIVE_OK cases=24\n',
                'Native witness outcome differs')
        require(native_witness.compiler_identity() == compiler and native_witness.executable_hash(output/'witness') == artifact,
                'Native compiler/artifact changed')
        summary = {'status': 'FINITE_NATIVE_PASS', 'compiler': compiler, 'witnessSha256': artifact, 'cases': 24}
    else:
        require(set(origins or {}) == {'positive','negative'}, 'Fresh checked origin producers required')
        first = commands[0]
        event = execute(output, first, env, 'translate', verify); events.append(event)
        log = (output/'translate.log').read_text()
        if control in ERASURES:
            creusot.require_erasure_rejection(log, event['exit'], ERASURE_TARGET)
            summary = {'status': 'EXPECTED_ERASURE_REJECTION'}
        elif control == 'double-owner':
            compile_negative(log, event['exit']); summary = {'status': 'EXPECTED_E0382_OWNER_REJECTION'}
        else:
            creusot.require_no_fatal_diagnostics(log, ())
            require(event['exit'] == 0, 'Strict translation failed')
            translation = output/'verif/page_pool_creusot_rlib'; proof = translation/'proof'
            inventory = creusot_report.goal_inventory(proof, EXPECTED, creusot.TOOL/'bin/why3',
                translation_root=translation, original_source_goals=ORIGINALS,
                load_paths=[creusot.TOOL/'share/why3find/packages/creusot'], config=creusot.TOOL/'creusot_why3.conf',
                cwd=output, env=env, output_dir=output/'goal-inventory')
            printed_inventory(output, inventory); verify()
            second = commands[1]
            event = execute(output, second, env, 'prove', verify); events.append(event)
            inventory.verify(); log = (output/'prove.log').read_text()
            if control in SEMANTICS:
                creusot.require_logical_rejection(log, event['exit'], 'vc_owning_return')
                summary = creusot_report.validate_negative_directory(proof, inventory, EXPECTED, 'release/owned/owning_return/proof.json')
            else:
                creusot.require_no_fatal_diagnostics(log, ())
                require(event['exit'] == 0, 'Proof search did not succeed')
                summary = creusot_report.validate_directory(proof, inventory, expected=EXPECTED)
    verify()
    qualification = {'kind': kind, 'control': control, 'summary': summary, 'events': events}
    (output/'qualification.json').write_text(json.dumps(qualification, indent=2)+'\n')
    seal = checkpoint_seal.capture(output, kind='allocator-return-'+kind, qualification=qualification)
    audit(output, seal)
    ticket = {'output': str(output), 'seal': seal}
    print(json.dumps(ticket), flush=True)
    return ticket


def audit(output, seal):
    audit_source()
    metadata = json.loads((output/'inputs.json').read_text())
    record = checkpoint_seal.verify(output, seal, factory=metadata['factory'], sdk=metadata['sdk'], tools=metadata['binaries'])
    require(metadata['scope'] == SCOPE and metadata['sources'] == snapshot() and metadata['binaries'] == tools_identity(),
            'Original source, tool or scope identity differs')
    expected_identity = {name: metadata[name] for name in ('factory','sdk','factory_status','sdk_status')}
    require(run_receipt.checkout(ROOT) == expected_identity, 'Original checkout identity differs')
    kind, control = metadata['kind'], metadata['control']
    require(kind in ('kani','native','creusot'), 'Unknown producer kind')
    verify_stage(output, kind, control)
    qualification = json.loads((output/'qualification.json').read_text())
    require(record['qualification'] == qualification and qualification['kind'] == kind and qualification['control'] == control,
            'Qualification record differs')
    events = qualification['events']
    require(metadata['commands'] == planned_commands(output, kind, control)
            == [event['command'] for event in events], 'Actual process commands differ from admitted protocol')
    require(metadata['environment'] == environment_record(selected_environment(kind, output)), 'Tool environment changed')
    for event in events:
        require(set(event) == {'phase','command','cwd','exit','logSha256'} and event['cwd'] == str(output),
                'Actual process directory/record differs')
        require(type(event['exit']) is int and creusot.sha(output/(event['phase']+'.log')) == event['logSha256'],
                'Actual process/log record differs')
    if kind == 'kani':
        require(control in (None, 'negative'), 'Unknown origin control')
        require((output/'report.json').read_bytes() == (output/'result.json').read_bytes(), 'Origin raw report differs')
        require(len(events) == 1 and events[0]['phase'] == 'run', 'Unexpected origin process population')
        require(validate_origin(output, control, events[0]['exit']) == qualification['summary'], 'Origin summary differs')
    elif kind == 'native':
        require([e['phase'] for e in events] == ['compile','native'] and all(e['exit'] == 0 for e in events), 'Native process population differs')
        require(qualification['summary']['compiler'] == native_witness.compiler_identity()
                and qualification['summary']['witnessSha256'] == native_witness.executable_hash(output/'witness')
                and (output/'native.log').read_bytes() == b'ALLOCATOR_RETURN_NATIVE_OK cases=24\n', 'Native record differs')
    else:
        require(set(metadata['origins']) == {'positive','negative'}, 'Origin producer pair absent')
        for expected, ticket in metadata['origins'].items():
            child = audit(Path(ticket['output']), ticket['seal'])
            require(child['kind'] == 'kani' and bool(child['control']) == (expected == 'negative'), 'Wrong origin producer role')
        require(events[0]['phase'] == 'translate', 'Missing original translation')
        if control in ERASURES:
            require(len(events) == 1, 'Erasure control has unexpected proof process')
            creusot.require_erasure_rejection((output/'translate.log').read_text(), events[0]['exit'], ERASURE_TARGET)
        elif control == 'double-owner':
            require(len(events) == 1, 'Move control has unexpected proof process')
            compile_negative((output/'translate.log').read_text(), events[0]['exit'])
        else:
            require([e['phase'] for e in events] == ['translate','prove'] and events[0]['exit'] == 0, 'Proof process population differs')
            inventory = load_inventory(output); proof = output/'verif/page_pool_creusot_rlib/proof'
            log = (output/'prove.log').read_text()
            if control in SEMANTICS:
                creusot.require_logical_rejection(log, events[1]['exit'], 'vc_owning_return')
                summary = creusot_report.validate_negative_directory(proof, inventory, EXPECTED, 'release/owned/owning_return/proof.json')
            else:
                require(control is None and events[1]['exit'] == 0, 'Unexpected proof failure/control')
                creusot.require_no_fatal_diagnostics(log, ())
                summary = creusot_report.validate_directory(proof, inventory, expected=EXPECTED)
            require(summary == qualification['summary'], 'Complete proof summary differs')
    require(metadata['sources'] == snapshot() and metadata['binaries'] == tools_identity()
            and run_receipt.checkout(ROOT) == expected_identity, 'Audit inputs changed during reconsumption')
    return qualification


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('all','positive','origin','native','audit',*SEMANTICS,*ERASURES,'double-owner'))
    parser.add_argument('--output', type=Path); parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    if args.action == 'audit':
        require(args.output is not None and args.seal_sha256 is not None, 'Original output and reviewed seal required')
        print(json.dumps(audit(args.output.resolve(), args.seal_sha256))); return
    with (kani.TEMP/'.allocator-return.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        tickets = {}
        if args.action in ('all','origin','positive',*SEMANTICS,*ERASURES,'double-owner'):
            origins = {name: run('kani', control) for name,control in (('positive',None),('negative','negative'))}
            tickets.update({'origin-'+name: ticket for name,ticket in origins.items()})
        if args.action in ('all','native'): tickets['native'] = run('native')
        if args.action == 'all':
            for control in (None,*SEMANTICS,*ERASURES,'double-owner'):
                tickets[control or 'positive'] = run('creusot', control, origins)
        elif args.action not in ('origin','native'):
            tickets[args.action] = run('creusot', None if args.action == 'positive' else args.action, origins)
        print(json.dumps({'artifacts': tickets}, indent=2), flush=True)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, OSError, ValueError, KeyError) as error:
        print('Allocator return refused:', error, file=sys.stderr); sys.exit(1)
