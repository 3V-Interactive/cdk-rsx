#!/usr/bin/env python3
"""Actual WorkingSet dirty bookkeeping with standard containers and pinned payloads."""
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
import tempfile
import uuid

import checkpoint_seal
import creusot
import creusot_report
import engine_copy
import kani
import native_witness
import run_receipt
from rust_source import complete_item

ROOT = kani.ROOT
SDK = ROOT / 'cdk-rsx/ver1'
SOURCE = SDK / 'crates/cdk-rsx-engine-hylix/src/working_set.rs'
PROOFS = ROOT / 'verification/proofs/working-set-coherence'
MANIFEST = Path(__file__).with_suffix('.toml')
MEMORY = [kani.PLATFORM / 'memory.rs', *[kani.PLATFORM / ('memory/' + name + '.rs')
           for name in ('error', 'region', 'page_pool')]]
MARKERS = ('struct Pool {', 'impl Pool {', 'enum Buffer {', 'impl Buffer {',
           'impl Drop for Buffer {', 'struct Segment {', 'impl Segment {',
           '#[derive(Default)]\nstruct State {', 'impl State {')
SUITES = {
    'mark-actual-research': ('positive.rs', {'working_set::proofs::actual_mark_dirty_preserves_two_resident_relation'}),
    'remove-actual-research': ('positive.rs', {'working_set::proofs::actual_remove_dirty_repairs_pinned_moved_neighbor'}),
    'position-actual-negative': ('negative.rs', {'working_set::proofs::negative_moved_pinned_neighbor_keeps_old_position'}),
}
NEGATIVES = {'position-actual-negative': ('negative_moved_pinned_neighbor_keeps_old_position',
                                  'NEGATIVE_CONTROL_WORKING_SET_PINNED_POSITION')}
SUITES.update({
    'mark': ('embedded.rs', {'working_set::proofs::selected_mark_tracks_resident_and_preserves_pin'}),
    'remove': ('embedded.rs', {'working_set::proofs::selected_remove_repairs_live_pinned_cell'}),
    'position-negative': ('embedded.rs', {'working_set::proofs::negative_selected_pin_keeps_old_position'}),
})
NEGATIVES['position-negative'] = ('negative_selected_pin_keeps_old_position', 'NEGATIVE_CONTROL_WORKING_SET_SELECTED_PIN_POSITION')
SCOPE = ('native64 exact production source prefix through State, real std HashMap/VecDeque/Vec/Rc/Cell; '
         'two fixed distinct resident keys, arbitrary u64 initialized Scoped payload words and bounded '
         'dirty spans/orders; complete actual mark_dirty/remove_dirty and pinned moved neighbor; '
         'finite transition result, no arbitrary-history induction, Pool physical/alias theorem, '
         'WorkingSet load/FIFO eviction/backing-memory/finish theorem, Wasm/IC/compiler refinement')
BASE_PATH = '/run/current-system/sw/bin:/usr/bin:/bin'


def base_environment(tool_bin):
    return {'PATH': str(tool_bin) + ':' + BASE_PATH, 'RUSTUP_AUTO_INSTALL': '0',
            'PYTHONDONTWRITEBYTECODE': '1', 'LANG': 'C', 'LC_ALL': 'C', 'TZ': 'UTC'}


def scope_for(suite):
    if SUITES[suite][0] != 'embedded.rs': return SCOPE
    return ('native64 exact mark_dirty/remove_dirty control flow, reversible explicit resident '
            'argument/lookup seam; actual std Rc/Cell/Vec and initialized eight-byte Scoped buffers; '
            'two dirty identities and one immutable pinned neighbor; no actual HashMap producer, '
            'arbitrary-history induction, Pool physical/alias, load/backing-memory/finish theorem')


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['working-set-coherence-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['working-set-coherence-' + suite] = marker


def inputs():
    return list(dict.fromkeys([SOURCE, *MEMORY, SDK / 'rust-toolchain.toml', MANIFEST,
        *[creusot.PROOF_DIR / name for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')],
        *[p for p in (ROOT / 'verification/tools').iterdir()
          if p.is_file() and p.suffix in ('.py', '.toml', '.nix', '.patch')],
        *[p for p in PROOFS.rglob('*') if p.is_file()]]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def manifest():
    data = tomllib.loads(MANIFEST.read_text())
    files = {str(path.relative_to(ROOT / 'verification/proofs')): path
             for path in (PROOFS / 'kani').glob('*.rs')}
    kani.require(set(data['files']) == set(files), 'WorkingSet coherence proof input inventory changed')
    for name, path in files.items():
        kani.require(kani.sha(path) == data['files'][name], 'WorkingSet coherence proof/support pin changed: ' + name)
        kani.require(re.search(r'\bkani\s*::\s*(?:assume|stub|stub_verified|requires|ensures|modifies)\b',
                              path.read_text()) is None, 'WorkingSet coherence unchecked assumption/stub or contract instrumentation')
    others = {str(p.relative_to(ROOT / 'verification/proofs')) for p in PROOFS.rglob('*')
              if p.is_file() and p.parent.name != 'kani'}
    kani.require(set(data.get('other_files', {})) == others, 'WorkingSet non-Kani input inventory changed')
    for name, digest in data.get('other_files', {}).items():
        kani.require(kani.sha(ROOT / 'verification/proofs' / name) == digest,
                     'WorkingSet coherence proof/support pin changed: ' + name)
    return data


def selected_source():
    source = SOURCE.read_text()
    boundary = 'pub(crate) struct WorkingSet<M: Memory> {'
    kani.require(source.count(boundary) == 1, 'WorkingSet source boundary changed')
    body = source[:source.index(boundary)]
    fragments = {marker: hashlib.sha256(complete_item(source, marker).encode()).hexdigest()
                 for marker in MARKERS}
    return body, fragments


def selected_methods():
    source = SOURCE.read_text()
    mark = complete_item(source, 'fn mark_dirty(')
    lookup = ('self.segments\n                .get_mut(&offset)\n'
              '                .expect("resident writable segment")')
    selected = mark.replace('fn mark_dirty(&mut self, offset: u64, start: usize, end: usize)',
        "fn selected_mark_dirty<'a>(&'a mut self, offset: u64, start: usize, end: usize, resident: &'a mut Rc<Segment>)")
    kani.require(selected.count(lookup) == 1, 'mark resident seam changed')
    selected = selected.replace(lookup, 'resident')
    restored = selected.replace("fn selected_mark_dirty<'a>(&'a mut self, offset: u64, start: usize, end: usize, resident: &'a mut Rc<Segment>)",
        'fn mark_dirty(&mut self, offset: u64, start: usize, end: usize)').replace('resident,', lookup + ',', 1)
    kani.require(restored == mark, 'mark specialization is not reversible')
    remove = complete_item(source, 'fn remove_dirty(')
    signature = 'fn remove_dirty(&mut self, offset: u64, segment: &Segment)'
    lowered = "fn selected_remove_dirty<'a>(&mut self, offset: u64, segment: &Segment, lookup: impl FnOnce(&u64) -> Option<&'a Rc<Segment>>)"
    old = 'self.segments\n                .get(&self.dirty[position])'
    new = 'lookup(&self.dirty[position])'
    kani.require(remove.count(old) == 1, 'remove resident seam changed')
    modified = remove.replace(signature, lowered).replace(old, new)
    kani.require(modified.replace(lowered, signature).replace(new, old) == remove,
                 'remove specialization is not reversible')
    return selected + '\n' + modified


def staged(suite):
    body, fragments = selected_source()
    tail = ('\n#[cfg(kani)] mod proofs { use super::*; include!('
            + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\ninclude!('
            + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); }\n')
    if SUITES[suite][0] == 'embedded.rs':
        tail = tail.replace('mod proofs { use super::*;', 'mod proofs { use super::*; impl State {\n' + selected_methods() + '\n}')
    files = {
        'main.rs': ( '#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\n'
                     'pub mod memory;pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
                     'mod working_set;fn main() {}\n').encode(),
        'working_set.rs': (body + tail).encode(),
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
                     for name, data in files.items()), 'WorkingSet coherence canonical source changed')


def directory(label):
    output = kani.TEMP / ('working-set-coherence-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def proof_environment():
    kani.environment()  # Read-only readiness gate, not the child environment.
    tool_bin = kani.KANI / 'toolchain/bin'
    env = base_environment(tool_bin)
    env.update(CARGO_HOME=str(kani.TEMP / 'working-set-coherence-kani-cargo-home'),
        RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',
        RUSTUP_HOME=str(kani.TEMP / 'rustup'), RUSTUP_TOOLCHAIN=kani.PIN['rust_toolchain'],
        RUSTC=str(tool_bin / 'rustc'), CARGO=str(tool_bin / 'cargo'),
        KANI_HOME=str(kani.TEMP / kani.PIN['home_dir']), CARGO_NET_OFFLINE='true')
    return env, env.copy()


def proof_command(output, suite):
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]): argv += ['--harness', name]
    return list(map(str, argv))


def validate_proof_declaration(metadata, output, suite):
    _, settings = proof_environment()
    kani.require(metadata['command'] == proof_command(output, suite)
                 and metadata['environment'] == settings
                 and metadata['manifest_sha256'] == kani.sha(MANIFEST),
                 'WorkingSet coherence proof command/settings differ from canonical declaration')


def validate_report(report, suite, code, manifest):
    key = 'working-set-coherence-' + suite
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
                     'WorkingSet coherence negative failed away from designated source assertion')
    return result


def check_sources(paths, before, receipt, suite, output, tools):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'WorkingSet coherence source changed')
    verify_stage(output, suite)
    kani.kani_install.verify(tools, kani.TEMP)


def run(suite):
    register()
    original = run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    inventory = manifest()
    kani.kani_obligations.required('working-set-coherence-' + suite, SUITES[suite][1], manifest=inventory)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env, settings = proof_environment()
    argv = proof_command(output, suite)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': files, 'binaries': tools,
        'scope': scope_for(suite), 'sourceFragments': fragments, 'suite': suite, 'command': list(map(str, argv)),
        'manifest_sha256': kani.sha(MANIFEST), 'environment': settings})
    print('WORKING_SET_COHERENCE_RUN', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'run.exit').write_text(str(result.returncode) + '\n')
    check_sources(paths, before, receipt, suite, output, tools)
    summary = kani.validate_run(output, 'working-set-coherence-' + suite, result.returncode, manifest=inventory)
    validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, inventory)
    seal = checkpoint_seal.capture(output, kind='working-set-coherence-kani', qualification={'suite': suite, 'summary': summary})
    print('WORKING_SET_COHERENCE_PASS', suite, output, seal, flush=True)
    return output, seal


def body_control():
    original = run_receipt.checkout(ROOT)
    paths, output = inputs(), directory('body-control')
    before = snapshot(paths)
    files, _ = stage(output, 'remove-actual-research')
    path = output / 'working_set.rs'
    anchor = '.dirty_position\n                .set(position);'
    source = path.read_text()
    kani.require(source.count(anchor) == 1, 'WorkingSet position-repair anchor changed')
    path.write_text(source.replace(anchor, '.dirty_position\n                .set(position + 1);'))
    files['working_set.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': files,
        'binaries': {}, 'control': 'resealed wrong moved dirty-position update'})
    try:
        verify_stage(output, 'remove-actual-research')
    except RuntimeError as error:
        kani.require(str(error) == 'WorkingSet coherence canonical source changed', 'Unrelated body rejection')
        receipt.verify()
        kani.require(snapshot(paths) == before, 'WorkingSet control inputs changed')
        seal = checkpoint_seal.capture(output, kind='working-set-coherence-body-control',
                                       qualification={'status': 'EXPECTED_REJECTION'})
        print('WORKING_SET_COHERENCE_BODY_REJECTED', output, seal, flush=True)
        return output, seal
    raise RuntimeError('Altered WorkingSet position repair admitted')


def projection_methods():
    source = SOURCE.read_text()
    originals = {name: complete_item(source, marker) for name, marker in (
        ('range', 'fn range(&self)'), ('mark', 'fn mark(&self'),
        ('clear_dirty', 'fn clear_dirty(&self)'), ('remove', 'fn remove_dirty('), ('register','fn mark_dirty('))}
    bodies = {}
    for name, original in originals.items():
        selected = original
        substitutions = []
        def change(old, new):
            nonlocal selected
            kani.require(old in selected, 'metadata projection anchor changed: ' + old)
            selected = selected.replace(old, new)
            substitutions.append((old, new))
        if name in ('mark', 'clear_dirty'): change('(&self', '(&mut self')
        if name == 'register':
            change('fn mark_dirty(', 'fn mark_source(')
            block = ('Rc::get_mut(\n            self.segments\n                .get_mut(&offset)\n'
                     '                .expect("resident writable segment"),\n        )\n'
                     '        .expect("exclusive writable segment")')
            change(block, 'self.segments.get_mut(&offset).expect("resident writable segment")')
            change('segment.dirty_position.set(self.dirty.len());', 'segment.dirty_position = self.dirty.len();')
        if name == 'remove':
            change('fn remove_dirty(', 'fn remove_source(')
            change('segment: &Segment', 'segment: &mut Segment')
            change('.get(&self.dirty[position])', '.get_mut(&self.dirty[position])')
            change('.dirty_position\n                .set(position);', '.dirty_position = position;')
        if name == 'mark':
            change('self.dirty_start.set(start.min(self.dirty_start.get()));',
                   'self.dirty_start = start.min(self.dirty_start);')
            change('self.dirty_end.set(end.max(self.dirty_end.get()));',
                   'self.dirty_end = end.max(self.dirty_end);')
        if name == 'clear_dirty':
            change('self.dirty_start.set(usize::MAX);', 'self.dirty_start = usize::MAX;')
            change('self.dirty_end.set(0);', 'self.dirty_end = 0;')
        for field in ('dirty_start','dirty_end','dirty_position'):
            if 'self.' + field + '.get()' in selected:
                change('self.' + field + '.get()', 'self.' + field)
            if 'segment.' + field + '.get()' in selected:
                change('segment.' + field + '.get()', 'segment.' + field)
        restored = selected
        for old, new in reversed(substitutions): restored = restored.replace(new, old)
        kani.require(restored == original, 'metadata projection is not reversible: ' + name)
        bodies[name] = selected
    return bodies


def deductive_staged(suite):
    base = PROOFS / 'creusot'
    methods = projection_methods()
    attrs = {
        'range': '#[ensures(result == if self.dirty_start == usize::MAX {None} else {Some((self.dirty_start,self.dirty_end))})]\n',
        'mark': ('#[ensures((^self).dirty_position == self.dirty_position)]\n'
                 '#[ensures((^self).dirty_start == if start == end {self.dirty_start} else {if start < self.dirty_start {start} else {self.dirty_start}})]\n'
                 '#[ensures((^self).dirty_end == if start == end {self.dirty_end} else {if end > self.dirty_end {end} else {self.dirty_end}})]\n'),
        'clear_dirty': '#[ensures((^self).dirty_start == usize::MAX && (^self).dirty_end == 0usize)]\n',
    }
    checked = methods['remove'].replace('fn remove_source(', 'pub fn remove_checked(')
    if suite == 'erasure': checked = checked.replace('.dirty_position = position;', '.dirty_position = position + 1;')
    remove_attrs = (base / 'remove.attrs').read_text()
    if suite == 'inverse-negative': remove_attrs += '#[ensures(segment.dirty_position@ == self.dirty@.len()-1 ==> (^self).dirty@.len() == self.dirty@.len())]\n'
    register = methods['register'].replace('fn mark_source(', 'pub fn mark_checked(')
    register_attrs = (base / 'mark.attrs').read_text()
    wrapper = '''
#[requires(coherent(self.segments@,self.dirty@))]
#[requires(self.segments@.contains(offset@))]
#[requires(self.dirty@.len() < usize::MAX@)]
#[requires(start <= end && end < usize::MAX)]
#[ensures(coherent((^self).segments@,(^self).dirty@))]
pub fn mark_transition(&mut self,offset:u64,start:usize,end:usize) {
    self.mark_checked(offset,start,end);
}
'''
    body = ('#![feature(allocator_api)]\n#![allow(dead_code,unused_imports)]\n'
        '#![deny(creusot::contractless_external_function)]\nuse creusot_std::{prelude::*,logic::FMap};\n'
        'use std::collections::HashMap;mod metadata;use metadata::*;mod stdlib;\nimpl Segment {\n'
        + '\n'.join(attrs[name] + methods[name] for name in ('range','mark','clear_dirty'))
        + '\n}\nimpl State { #[trusted]\n' + methods['remove'] + '\n' + remove_attrs + checked
        + '\n#[trusted]\n' + methods['register'] + '\n' + register_attrs + register + wrapper + '\n}\n')
    files = {'src/lib.rs': body.encode(),
             'src/metadata.rs': (base / 'metadata.rs').read_bytes(),
             'src/stdlib.rs': (base / 'stdlib.rs').read_bytes()}
    files.update({name: (creusot.PROOF_DIR / name).read_bytes() for name in ('Cargo.toml','Cargo.lock','why3find.json')})
    return files


DEDUCTIVE_EXPECTED = {
    **{'impl_Segment/'+name+'/proof.json': 'vc_'+name for name in ('range','mark','clear_dirty')},
    'impl_State/remove_checked/proof.json': 'vc_remove_checked',
    'impl_State/mark_checked/proof.json': 'vc_mark_checked',
    'impl_State/mark_transition/proof.json': 'vc_mark_transition',
    **{'metadata/'+name+'/proof.json': 'vc_'+name for name in
       ('empty_relation_witness','inverse_is_injective','nonempty_relation_witness')},
}


def deductive_inventory(output, scratch=None):
    root = output / 'verif/page_pool_creusot_rlib'
    printed = output / 'goal-inventory'
    if scratch is not None:
        original = root
        root, printed = Path(scratch) / 'translation', Path(scratch) / 'printed'
        for source in original.rglob('*'):
            if source.is_file() and source.suffix in ('.coma','.why','.mlw'):
                kani.require(run_receipt.regular(source), 'nonregular translation')
                target = root / source.relative_to(original)
                target.parent.mkdir(parents=True,exist_ok=True)
                target.write_bytes(source.read_bytes())
    return creusot_report.goal_inventory(root, DEDUCTIVE_EXPECTED, creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output,env=deductive_environment(output)[0],output_dir=printed,translation_root=root)


def validate_deductive(output,suite,code,inventory):
    root = output / 'verif/page_pool_creusot_rlib'
    log = (output / 'prove.log').read_text()
    if suite == 'inductive':
        creusot.require_no_fatal_diagnostics(log,())
        kani.require(code == 0,'dirty inverse proof failed')
        return creusot_report.validate_directory(root,inventory,DEDUCTIVE_EXPECTED)
    creusot.require_logical_rejection(log,code,'vc_remove_checked')
    return creusot_report.validate_negative_directory(root,inventory,DEDUCTIVE_EXPECTED,
                                                       'impl_State/remove_checked/proof.json')


def deductive_commands():
    return [[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','--only=coma','--','--locked','--offline'],
            [str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--only=prove','-j','4','--','--locked','--offline']]


def deductive_environment(output):
    identity = creusot.TOOL.resolve().name
    env = base_environment(creusot.TOOL / 'bin')
    env.update(CARGO_HOME=str(creusot.INSTALL / 'cargo-home'),
        CARGO_TARGET_DIR=str(creusot.INSTALL / 'targets' / identity),
        XDG_CACHE_HOME=str(creusot.INSTALL / 'cache' / identity),
        XDG_CONFIG_HOME=str(creusot.INSTALL / 'config'), CARGO_NET_OFFLINE='true')
    return env,env.copy()


def validate_process(output,label,command,cap):
    process=json.loads((output/(label+'-process.json')).read_text())
    kani.require(type(process.get('returncode')) is int and process=={
        'command':command,'returncode':process.get('returncode'),'capped':False,'timeout_seconds':cap},
        'WorkingSet actual process command/settings changed')
    return process['returncode']


def verify_deductive_stage(output,suite):
    kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data
                     for name,data in deductive_staged(suite).items()),'WorkingSet deductive canonical source changed')


def validate_deductive_declaration(metadata,output):
    _,settings=deductive_environment(output)
    kani.require(metadata['commands']==deductive_commands() and metadata['environment']==settings,
                 'WorkingSet deductive command/settings changed')


def deductive(suite):
    manifest()
    original = run_receipt.checkout(ROOT)
    paths, output = inputs(), directory('deductive-' + suite)
    before = snapshot(paths)
    creusot.validate_source()
    tools = creusot.validate_binaries()
    files = deductive_staged(suite)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    env,settings=deductive_environment(output)
    commands=deductive_commands()
    receipt = run_receipt.write(ROOT, output, {**original,'sources':before,
        'staged':{name:kani.sha(output/name) for name in files},'binaries':tools,'deductive':suite,
        'commands':commands,'environment':settings,
        'scope':'arbitrary finite Seq/FMap dirty membership/inverse-position preservation by reversible exclusive metadata projection of production mark_dirty/remove_dirty, exact mark range union and returned metadata-loan frame; '
                'explicit standard HashMap get_mut and Vec swap_remove TCB; no shared Cell/Rc/Buffer or Pool refinement theorem'})
    print('WORKING_SET_DEDUCTIVE', suite, output, flush=True)
    code = engine_copy.process(output,'translate',commands[0],env,180)
    kani.require(validate_process(output,'translate',commands[0],180)==code,'translate exit mismatch')
    receipt.verify()
    verify_deductive_stage(output,suite)
    kani.require(snapshot(paths)==before,'deductive inputs changed')
    if suite == 'erasure':
        creusot.require_erasure_rejection((output/'translate.log').read_text(),code,'<impl metadata::State>::remove_checked')
        summary = {'status':'EXPECTED_STRICT_ERASURE_REJECTION','actual_exit':code}
    else:
        creusot.require_no_fatal_diagnostics((output/'translate.log').read_text(),())
        kani.require(code == 0,'dirty inverse translation failed')
        inventory = deductive_inventory(output)
        code = engine_copy.process(output,'prove',commands[1],env,240)
        kani.require(validate_process(output,'prove',commands[1],240)==code,'prove exit mismatch')
        receipt.verify()
        verify_deductive_stage(output,suite)
        kani.require(snapshot(paths)==before,'deductive inputs changed')
        inventory.verify()
        summary = validate_deductive(output,suite,code,inventory)
    kani.require(creusot.validate_binaries()==tools,'deductive tools changed')
    seal = checkpoint_seal.capture(output,kind='working-set-coherence-deductive',
        qualification={'suite':suite,'actual_exit':code,'summary':summary})
    print('WORKING_SET_DEDUCTIVE_PASS',output,seal,json.dumps(summary),flush=True)
    return output,seal


def cell_staged():
    source = SOURCE.read_text()
    declaration = complete_item(source,'struct Segment {')
    body = complete_item(source,'fn clear_dirty(&self)')
    root = ('#![allow(dead_code,unused_imports)]\n#![deny(creusot::contractless_external_function)]\n'
            'use creusot_std::prelude::*;use std::cell::Cell;type Buffer = ();\n'
            + declaration + '\nimpl Segment {#[ensures(true)]\n' + body + '\n}\n')
    return {'src/lib.rs': root.encode(), **{name:(creusot.PROOF_DIR/name).read_bytes()
            for name in ('Cargo.toml','Cargo.lock','why3find.json')}}


def validate_cell_log(log,code):
    errors=re.findall(r'^(?:error:|Error:).*$',creusot.diagnostic_text(log),re.M)
    missing='error: calling external function `set` with no contract will yield an impossible precondition'
    kani.require(code==1 and errors==[missing,missing,
        'error: could not compile `page-pool-creusot` (lib) due to 2 previous errors','Error: Compilation failed'],
        'Cell feasibility diagnostic changed')
    creusot.require_no_fatal_diagnostics(log,errors)


def cell_feasibility():
    original = run_receipt.checkout(ROOT)
    paths,output = inputs(),directory('cell-feasibility')
    before=snapshot(paths)
    creusot.validate_source()
    tools=creusot.validate_binaries()
    files=cell_staged()
    for name,data in files.items():
        path=output/name
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_bytes(data)
    env,settings=deductive_environment(output)
    command=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','--only=coma','--','--locked','--offline']
    receipt=run_receipt.write(ROOT,output,{**original,'sources':before,
        'staged':{name:kani.sha(output/name) for name in files},'binaries':tools,
        'cell_feasibility':True,'command':command,
        'environment':settings,
        'scope':'exact Segment declaration and clear_dirty body; actual std Cell, excluded unused Buffer represented by unit; '
                'diagnostic for missing Cell set permission/value specification, not an impossibility theorem'})
    code=engine_copy.process(output,'translate',command,env,180)
    receipt.verify()
    kani.require(snapshot(paths)==before,'Cell diagnostic input drift')
    kani.require(creusot.validate_binaries()==tools,'Cell diagnostic tool drift')
    log=(output/'translate.log').read_text()
    validate_cell_log(log,code)
    seal=checkpoint_seal.capture(output,kind='working-set-coherence-cell-diagnostic',
        qualification={'actual_exit':code,'status':'UNQUALIFIED_CURRENT_CELL_SPECIFICATION_BOUNDARY'})
    print('WORKING_SET_CELL_DIAGNOSTIC',output,seal,flush=True)
    return output,seal


NATIVE_SENTINEL = b'WORKING_SET_NATIVE_DIRTY_PIN_REFILL_FINISH_OK\n'
NATIVE_QUALIFICATION = {'actual_compile_exit': 0, 'actual_run_exit': 0, 'dirty_orders': 4,
                       'complete_failure_retry_finish_history': 1,
                       'all_pinned_bypass_rotated_victim_retry_finish_history': 1}


def native_staged():
    files, fragments = staged('remove-actual-research')
    files['working_set.rs'] = (SOURCE.read_bytes() +
        ('\npub mod native { use super::*; include!('
         + json.dumps(str(PROOFS / 'native.rs')) + '); }\n').encode())
    files['main.rs'] = ( '#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\n'
        'pub mod memory;pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
        'mod working_set;fn main() {working_set::native::run();}\n').encode()
    return files


def native_environment(compiler):
    env = base_environment(Path(compiler['path']).parent)
    env['RUSTC'] = compiler['path']
    return env, env.copy()


def native_commands(output, compiler):
    return [[compiler['path'], '--edition=2024', '--target', kani.PIN['target'],
             '-Cpanic=unwind', str(output / 'main.rs'), '-o', str(output / 'witness')],
            [str(output / 'witness')]]


def verify_native_stage(output):
    kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                     for name, data in native_staged().items()), 'Native WorkingSet canonical source changed')


def native():
    manifest()
    original = run_receipt.checkout(ROOT)
    paths, output = inputs(), directory('native')
    before = snapshot(paths)
    compiler = native_witness.compiler_identity()
    files = native_staged()
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    env, settings = native_environment(compiler)
    commands = native_commands(output, compiler)
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before,
        'staged': {name: kani.sha(output / name) for name in files}, 'binaries': compiler,
        'commands': commands, 'environment': settings, 'native': True,
        'scope': 'finite native exact complete WorkingSet/Pool/Buffer plus actual dirty containers; '
                 'four dirty-removal orders and dirty-victim publication before failed refill with '
                 'pinned moved neighbor, pool release, retry, finish and reopen; all-pinned uncached admission followed by pin release, FIFO rotation and failure/retry/finish; no formal Pool/Memory '
                 'or IC rollback theorem'})
    print('WORKING_SET_COHERENCE_NATIVE', output, flush=True)
    for label, command in zip(('compile', 'native'), commands):
        process = subprocess.run(command, cwd=output, env=env, capture_output=True, timeout=120)
        for suffix, content in (('stdout', process.stdout), ('stderr', process.stderr),
                                ('exit', (str(process.returncode) + '\n').encode())):
            (output / (label + '.' + suffix)).write_bytes(content)
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Native WorkingSet input changed')
        verify_native_stage(output)
        kani.require(native_witness.compiler_identity() == compiler, 'Native compiler changed')
        kani.require(process.returncode == 0, 'Native WorkingSet ' + label + ' failed: ' + str(output))
    kani.require((output / 'native.stdout').read_bytes() == NATIVE_SENTINEL
                 and not (output / 'native.stderr').read_bytes(), 'Native WorkingSet sentinel changed')
    seal = checkpoint_seal.capture(output, kind='working-set-coherence-native',
        qualification=NATIVE_QUALIFICATION)
    print('WORKING_SET_COHERENCE_NATIVE_PASS', output, seal, flush=True)
    return output, seal


def audit(output, seal):
    register()
    output = Path(output).resolve()
    metadata = json.loads((output / 'inputs.json').read_text())
    current = run_receipt.checkout(ROOT)
    if metadata.get('cell_feasibility'):
        tools=creusot.validate_binaries()
        record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools)
        _,settings=deductive_environment(output)
        kani.require(record['kind']=='working-set-coherence-cell-diagnostic'
                     and metadata['sources']==snapshot(inputs())
                     and metadata['command']==deductive_commands()[0]
                     and metadata['environment']==settings,'Cell diagnostic declaration changed')
        kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data
                         for name,data in cell_staged().items()),'Cell diagnostic stage changed')
        code=validate_process(output,'translate',deductive_commands()[0],180)
        validate_cell_log((output/'translate.log').read_text(),code)
        print('WORKING_SET_COHERENCE_AUDIT_PASS',output,seal,flush=True)
        return
    if 'deductive' in metadata:
        suite = metadata['deductive']
        tools = creusot.validate_binaries()
        record = checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=tools)
        kani.require(record['kind']=='working-set-coherence-deductive'
                     and metadata['sources']==snapshot(inputs()),'deductive source changed')
        verify_deductive_stage(output,suite)
        validate_deductive_declaration(metadata,output)
        code=validate_process(output,'translate',deductive_commands()[0],180)
        if suite=='erasure':
            creusot.require_erasure_rejection((output/'translate.log').read_text(),code,'<impl metadata::State>::remove_checked')
        else:
            kani.require(code==0,'deductive translation exit changed')
            with tempfile.TemporaryDirectory(dir=kani.TEMP,prefix='working-set-audit-') as name:
                inventory=deductive_inventory(output,Path(name))
                code=validate_process(output,'prove',deductive_commands()[1],240)
                validate_deductive(output,suite,code,inventory)
        print('WORKING_SET_COHERENCE_AUDIT_PASS',output,seal,flush=True)
        return
    if metadata.get('native'):
        compiler = native_witness.compiler_identity()
        _, settings = native_environment(compiler)
        record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=compiler)
        kani.require(record['kind'] == 'working-set-coherence-native'
                     and record['qualification'] == NATIVE_QUALIFICATION
                     and metadata['sources'] == snapshot(inputs())
                     and metadata['commands'] == native_commands(output, compiler)
                     and metadata['environment'] == settings, 'Native WorkingSet declaration changed')
        verify_native_stage(output)
        kani.require((output / 'compile.exit').read_text() == (output / 'native.exit').read_text() == '0\n'
                     and (output / 'native.stdout').read_bytes() == NATIVE_SENTINEL
                     and not (output / 'native.stderr').read_bytes(), 'Native WorkingSet exits/sentinel changed')
        print('WORKING_SET_COHERENCE_AUDIT_PASS', output, seal, flush=True)
        return
    kind = 'working-set-coherence-kani' if 'suite' in metadata else 'working-set-coherence-body-control'
    record = checkpoint_seal.verify(output, seal, factory=current['factory'], sdk=current['sdk'], tools=metadata['binaries'])
    kani.require(record['kind'] == kind, 'Wrong WorkingSet artifact kind')
    paths = inputs()
    kani.require(metadata['sources'] == snapshot(paths), 'WorkingSet coherence audit input closure changed')
    if kind == 'working-set-coherence-kani':
        suite = metadata['suite']
        validate_proof_declaration(metadata, output, suite)
        verify_stage(output, suite)
        _, fragments = staged(suite)
        kani.require(metadata['sourceFragments'] == fragments and metadata['scope'] == scope_for(suite),
                     'WorkingSet coherence source fragments/scope changed')
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = int((output / 'run.exit').read_text())
        inventory = manifest()
        kani.validate_run(output, 'working-set-coherence-' + suite, code, manifest=inventory)
        validate_report(json.loads((output / 'result.json').read_text()), suite, code, inventory)
    else:
        files, _ = staged('remove-actual-research')
        files['working_set.rs'] = files['working_set.rs'].replace(
            b'.dirty_position\n                .set(position);',
            b'.dirty_position\n                .set(position + 1);')
        kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                         for name, data in files.items()), 'Body-control exact mutation changed')
    print('WORKING_SET_COHERENCE_AUDIT_PASS', output, seal, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'inductive', 'inverse-negative', 'erasure', 'cell-feasibility', 'body-control', 'audit', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.working-set-coherence.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Audit needs output and original seal SHA256')
            audit(args.output, args.seal_sha256)
            return
        if args.suite in ('inductive', 'inverse-negative', 'erasure'):
            output,seal=deductive(args.suite)
            audit(output,seal)
            return
        if args.suite == 'cell-feasibility':
            output,seal=cell_feasibility()
            audit(output,seal)
            return
        artifacts = []
        if args.suite in ('all', 'native'): artifacts.append(native())
        if args.suite in ('all', 'body-control'): artifacts.append(body_control())
        for suite in ('mark', 'remove', 'position-negative') if args.suite == 'all' else (() if args.suite in ('native', 'body-control') else (args.suite,)):
            artifacts.append(run(suite))
        if args.suite == 'all':
            for suite in ('inductive','inverse-negative','erasure'): artifacts.append(deductive(suite))
            artifacts.append(cell_feasibility())
        for output, seal in artifacts: audit(output, seal)
        print('WORKING_SET_COHERENCE_COHORT', json.dumps({str(output): seal for output, seal in artifacts}), flush=True)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(1)
