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
import uuid

import checkpoint_seal
import kani
import run_receipt
from provider_resource import complete_item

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
PROOF_ENVIRONMENT_KEYS = ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN',
                          'RUSTUP_AUTO_INSTALL', 'RUSTC', 'CARGO', 'KANI_HOME', 'PATH',
                          'PYTHONDONTWRITEBYTECODE')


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
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'working-set-coherence-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    return env, {name: env[name] for name in PROOF_ENVIRONMENT_KEYS}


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


def audit(output, seal):
    register()
    output = Path(output).resolve()
    metadata = json.loads((output / 'inputs.json').read_text())
    current = run_receipt.checkout(ROOT)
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
    parser.add_argument('suite', choices=('all', 'body-control', 'audit', *SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.working-set-coherence.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Audit needs output and original seal SHA256')
            audit(args.output, args.seal_sha256)
            return
        artifacts = []
        if args.suite in ('all', 'body-control'): artifacts.append(body_control())
        for suite in SUITES if args.suite == 'all' else (() if args.suite == 'body-control' else (args.suite,)):
            artifacts.append(run(suite))
        for output, seal in artifacts: audit(output, seal)
        print('WORKING_SET_COHERENCE_COHORT', json.dumps({str(output): seal for output, seal in artifacts}), flush=True)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(1)
