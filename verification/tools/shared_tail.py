#!/usr/bin/env python3
"""Exact raw-origin shared-slice components, with an explicit allocator seam."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import subprocess
import sys
import tomllib
import uuid

import checkpoint_seal
import creusot
import creusot_report
import kani
import kani_obligations
import native_witness
import provider_resource
import run_receipt
import stable_authority

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/shared-tail'
PIN_PATH = Path(__file__).with_suffix('.toml')
COLLECTIONS = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-collections/src/nyxus'
PRODUCTS = {'shared': COLLECTIONS / 'shared.rs', 'span': COLLECTIONS / 'span.rs'}
SUITES = {
    'origin': ('harnesses.rs', 'actual_raw_origin', ('raw_origin',)),
    'append': ('harnesses.rs', 'actual_append_live_prefix', ('append_live',)),
    'cleanup': ('harnesses.rs', 'actual_unpublished_cleanup', ('cleanup_destination',)),
    'partial': ('harnesses.rs', 'actual_partial_initialization', ('initialized_prefix',)),
    'prefix-negative': ('negative.rs', 'prefix_negative', ('append_live',)),
    'count-negative': ('negative.rs', 'count_negative', ('append_live',)),
    'reset-negative': ('negative.rs', 'reset_negative', ('cleanup_destination',)),
}
NEGATIVES = {'prefix-negative': 'NEGATIVE_CONTROL_SHARED_TAIL_PREFIX',
             'count-negative': 'NEGATIVE_CONTROL_SHARED_TAIL_COUNT',
             'reset-negative': 'NEGATIVE_CONTROL_SHARED_TAIL_RESET'}
SCOPE = ('native64 little-endian; exact production Header/layout/elements/Building/Release, '
         'zeroed_for_spans, len/range/strong_count/Clone/Drop, SharedBytes range, '
         'UnpublishedBytes Drop and complete SharedBytesBuilder; real Global allocation '
         'supplies an explicit lower allocator seam, NOT actual Nyxus Heap/provider refinement; '
         'capacity4 bytes and capacity3 non-Copy inline elements, fixed owning history; '
         'Kani memory checks do NOT establish Rust alias/provenance permissions; '
         'panic-unwind composition is native finite execution only; no IC/KEEP theorem')


def pin(): return tomllib.loads(PIN_PATH.read_text())


def fragments(sources=None):
    sources = {key: path.read_text() for key, path in PRODUCTS.items()} if sources is None else sources
    cfg = pin()
    kani.require({name: hashlib.sha256(text.encode()).hexdigest() for name, text in sources.items()}
                 == cfg['products'], 'Strict source correspondence: complete production source changed')
    shared, span = sources['shared'], sources['span']
    select = provider_resource.complete_item
    result = {}
    for name, signature in (
        ('header', '#[repr(C)]\nstruct Header<T>'), ('layout', 'fn layout<T>'),
        ('elements', 'fn elements<T>'), ('building', 'struct Building<T:'),
        ('building_impl', 'impl<T: NyxusData> Building<T>'),
        ('building_drop', 'impl<T: NyxusData> Drop for Building<T>'),
        ('release', 'struct Release {'), ('release_drop', 'impl Drop for Release'),
        ('owner', '#[repr(transparent)]\npub struct SharedSlice<T:'),
        ('clone', 'impl<T: NyxusData> Clone for SharedSlice<T>'),
        ('owner_drop', 'impl<T: NyxusData> Drop for SharedSlice<T>')):
        result[name] = select(shared, signature)
    byte_impl = select(shared, 'impl SharedSlice<u8>')
    result['zeroed'] = 'impl SharedSlice<u8> {\n' + select(byte_impl, '    pub(super) fn zeroed_for_spans(') + '\n}'
    owner_impl = select(shared, 'impl<T: NyxusData> SharedSlice<T>')
    result['projections'] = 'impl<T: NyxusData> SharedSlice<T> {\n' + '\n'.join(
        select(owner_impl, signature) for signature in ('    pub fn len(',
            '    pub(super) unsafe fn as_range_unchecked(', '    pub fn strong_count(')) + '\n}'
    for name, signature in (
        ('bytes', '#[repr(C)]\n#[derive(Clone)]\npub struct SharedBytes'),
        ('builder', 'pub struct SharedBytesBuilder'),
        ('unpublished', 'struct UnpublishedBytes'),
        ('unpublished_drop', 'impl Drop for UnpublishedBytes'),
        ('append', 'impl SharedBytesBuilder')):
        result[name] = select(span, signature)
    bytes_impl = select(span, 'impl SharedBytes {')
    result['byte_projection'] = 'impl SharedBytes {\n' + '\n'.join(
        select(bytes_impl, signature) for signature in ('    pub fn as_slice(', '    pub fn len(')) + '\n}'
    digests = {name: hashlib.sha256(text.encode()).hexdigest() for name, text in result.items()}
    kani.require(digests == cfg['fragments'], 'Strict source correspondence: selected body changed')
    return result


def inputs(native=False):
    # Broad, static source closure includes every imported verification helper
    # and its pins; imports cannot silently disappear from the receipt.
    paths = [*sorted(path for path in (ROOT / 'verification/tools').rglob('*')
                    if path.is_file() and path.suffix in ('.py', '.toml', '.patch', '.nix')),
             *PRODUCTS.values(), *sorted(p for p in PROOFS.rglob('*') if p.is_file())]
    if native:
        paths += [ROOT / 'tools/env.sh', ROOT / 'cdk-rsx/ver1/tools/env.sh']
        names = subprocess.check_output(['git', '-C', str(ROOT / 'cdk-rsx'), 'ls-files', 'ver1'], text=True).splitlines()
        paths += [ROOT / 'cdk-rsx' / name for name in names if name.endswith(('.rs', '.toml', '.lock'))]
    return list(dict.fromkeys(paths))


def snapshot(paths): return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def stage(output, suite, moved=False):
    selected = fragments()
    (output / 'fragments').mkdir()
    for name, source in selected.items(): (output / 'fragments' / (name + '.rs')).write_text(source + '\n')
    body = '#![feature(allocator_api)]\n#![allow(dead_code)]\n'
    body += '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian required");\n'
    body += 'mod selected {\ninclude!(' + json.dumps(str(PROOFS / 'support.rs')) + ');\n'
    body += '\n'.join('include!(' + json.dumps(str(output / 'fragments' / (name + '.rs'))) + ');' for name in selected)
    body += '\ninclude!(' + json.dumps(str(PROOFS / 'callers.rs')) + ');\n'
    body += 'include!(' + json.dumps(str(PROOFS / ('moved.rs' if moved else SUITES[suite][0]))) + ');\n}\nfn main() {}\n'
    (output / 'main.rs').write_text(body)
    return {str(path.relative_to(output)): kani.sha(path) for path in output.rglob('*.rs')}


def verify_stage(output):
    for name, text in fragments().items():
        kani.require((output / 'fragments' / (name + '.rs')).read_text() == text + '\n',
                     'Strict staged body correspondence changed')


def manifest(suite):
    filename, harness, helpers = SUITES[suite]
    selectors = ['shared-tail/callers.rs::' + name for name in helpers]
    if suite == 'partial': selectors += ['shared-tail/support.rs::drop']
    return {'files': pin()['files'], 'suites': {'shared-tail-' + suite: {
        'selected::' + harness: [*selectors, 'shared-tail/' + filename + '::' + harness]}}}


def product_obligations(output, suite):
    # Enumerate source assertions independently before execution, from exactly
    # reconstructed complete source items. Layout's const offset assertion is
    # discharged by compilation; its debug assertion is a backend check.
    selectors = [('building_impl', 'finish')]
    if suite == 'partial': selectors += [('building_impl', 'push')]
    if suite not in ('origin', 'partial'): selectors += [('append', 'append_from_reader')]
    clauses = [clause for name, function in selectors for clause in kani_obligations.source_obligations(
        output / 'fragments' / (name + '.rs'), function)]
    layout = output / 'fragments/layout.rs'
    source = layout.read_text()
    items = kani_obligations.function_tokens(source, 'layout')
    positions = [index for index, token in enumerate(items) if token.text == 'debug_assert_eq']
    kani.require(len(positions) == 1, 'Layout debug assertion changed')
    index = positions[0]
    args = kani_obligations.arguments(items[index + 3:kani_obligations.closing(items, index + 2)])
    description = (kani_obligations.normalized('assertion failed:') + tuple(t.text for t in args[0])
                   + ('=', '=') + tuple(t.text for t in args[1]))
    start = items[index].offset
    clauses.append(kani_obligations.Obligation(str(layout), source.count('\n', 0, start) + 1,
        start - source.rfind('\n', 0, start), 'assertion', description))
    return clauses


def new_output(action):
    output = kani.TEMP / ('shared-tail-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                          + '-' + action + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def fixed_environment(env):
    # Use and record this complete allowlist; ambient wrappers, Cargo options,
    # credentials and loader injection never reach verifier/native processes.
    result = {key: value for key, value in env.items() if key in (
        'PATH', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN', 'RUSTUP_AUTO_INSTALL', 'RUSTC', 'CARGO',
        'KANI_HOME', 'CARGO_HOME', 'CARGO_TARGET_DIR', 'CARGO_NET_OFFLINE', 'TMPDIR',
        'RUSTFLAGS', 'CARGO_INCREMENTAL', 'CARGO_CACHE_RUSTC_INFO', 'CARGO_BUILD_DEP_INFO_BASEDIR',
        'CARGO_BUILD_INCREMENTAL', 'PYTHONDONTWRITEBYTECODE', 'RUSTDOC', 'CARGO_BUILD_TARGET',
        'CARGO_UNSTABLE_CHECKSUM_FRESHNESS', 'CARGO_BUILD_FINGERPRINT', 'XDG_CONFIG_HOME',
        'XDG_CACHE_HOME', 'CARGO_TERM_COLOR')}
    result.update(LC_ALL='C', LANG='C', TZ='UTC', RUSTUP_AUTO_INSTALL='0', PYTHONDONTWRITEBYTECODE='1')
    return result


def finish(output, record):
    (output / 'accepted.json').write_text(json.dumps(record, indent=2) + '\n')
    digest = checkpoint_seal.capture(output, kind='shared-tail-batch12', qualification=record)
    result = {**record, 'output': str(output), 'seal_sha256': digest}
    print(json.dumps(result), flush=True)
    return result


def qualify(suite):
    original = run_receipt.checkout(ROOT)  # Must precede tool authentication.
    paths = inputs()
    before = snapshot(paths)
    tool = kani.kani_install.capture(kani.TEMP)
    kani.require(original == run_receipt.checkout(ROOT), 'Checkout changed during tool authentication')
    output = new_output(suite)
    staged = stage(output, suite)
    clauses = product_obligations(output, suite)
    authored = manifest(suite)
    harness = 'selected::' + SUITES[suite][1]
    required = kani_obligations.required('shared-tail-' + suite, {harness}, manifest=authored)
    env = kani.environment()
    env.update(CARGO_HOME=str(kani.TEMP / 'shared-tail-kani-cargo-home'), CARGO_NET_OFFLINE='true',
               RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)', CARGO_INCREMENTAL='0')
    (output / 'temp').mkdir()
    env['TMPDIR'] = str(output / 'temp')
    env = fixed_environment(env)
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--export-json', output / 'result.json',
        '--jobs', '1', '--output-format', 'terse', '--exact', '--harness', harness]
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': tool, 'scope': SCOPE, 'suite': suite, 'target': kani.PIN['target'],
        'command': list(map(str, argv)), 'cwd': str(ROOT), 'environment': env,
        'authored_inventory': authored, 'product_assertions': [clause.__dict__ for clause in clauses],
        'compile_time_assertions': ['layout: Header<T>.elements offset == Header<T> size']})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot(paths), 'Shared-tail source closure changed')
        verify_stage(output)
    unchanged()
    print('Shared tail', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run(list(map(str, argv)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'execution.json').write_text(json.dumps({'actual_exit': proc.returncode}) + '\n')
    unchanged()
    kani.kani_install.verify(tool, kani.TEMP)
    key = 'shared-tail-' + suite
    kani.EXPECTED_HARNESSES[key] = {harness}
    if suite in NEGATIVES: kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    summary = kani.validate_run(output, key, proc.returncode, manifest=authored)
    reports = json.loads((output / 'result.json').read_text())['verification_results']['results']
    kani_obligations.validate(reports[0]['checks'], clauses + [clause for clause in required[harness]
        if clause.category == 'cover'], harness)
    # Pin designated negative identity as well as its description.
    if suite in NEGATIVES:
        failed = [c for c in reports[0]['checks'] if c['status'] == 'Failure']
        designated = [c for c in required[harness] if c.description == (json.dumps(NEGATIVES[suite]),)]
        kani.require(len(designated) == 1 and kani_obligations.check_identity(failed[0]) == designated[0],
                     'Shared-tail negative failed at a different source assertion')
    unchanged()
    return finish(output, {'suite': suite, 'actual_exit': proc.returncode, 'summary': summary,
                           'authored_obligations': len(required[harness]), 'product_assertions': len(clauses)})


def body_control():
    original = run_receipt.checkout(ROOT)
    before = snapshot(inputs())
    output = new_output('body-control')
    staged = stage(output, 'append')
    path = output / 'fragments/append.rs'
    source = path.read_text()
    old = 'self.used = end;'
    kani.require(source.count(old) == 1, 'Body-control anchor changed')
    path.write_text(source.replace(old, 'self.used = 0;'))
    staged['fragments/append.rs'] = kani.sha(path)
    env = fixed_environment(os.environ)
    argv = [sys.executable, str(Path(__file__)), '--probe-stage', str(output)]
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': {'python': {'path': sys.executable, 'sha256': kani.sha(Path(sys.executable))}},
        'scope': SCOPE, 'control': 'changed actual used publication body', 'command': argv,
        'cwd': str(ROOT), 'environment': env})
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    reason = 'Shared tail refused: Strict staged body correspondence changed\n'
    kani.require(proc.returncode == 1 and (output / 'run.log').read_text() == reason, 'Wrong body-control refusal')
    receipt.verify()
    kani.require(before == snapshot(inputs()), 'Body-control sources changed')
    return finish(output, {'suite': 'body-control', 'actual_exit': proc.returncode, 'expected_rejection': reason})


def moved():
    original = run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    compiler = native_witness.compiler_identity()
    output = new_output('moved')
    staged = stage(output, 'origin', moved=True)
    env = fixed_environment(native_witness.environment(Path(compiler['path'])))
    argv = [compiler['path'], '--edition=2024', '--target', kani.PIN['target'],
            str(output / 'main.rs'), '-o', str(output / 'witness')]
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': {'compiler': compiler}, 'scope': SCOPE, 'command': argv,
        'cwd': str(ROOT), 'environment': env})
    with (output / 'compile.log').open('w') as log:
        proc = subprocess.run(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    text = (output / 'compile.log').read_text()
    kani.require(proc.returncode == 1 and text.count('error[E0382]: use of moved value: `building`') == 1
        and text.count('error[') == 1 and 'let duplicate = building.finish();' in text,
        'Building ownership move failed away from the designated use')
    receipt.verify()
    verify_stage(output)
    kani.require(before == snapshot(paths) and compiler == native_witness.compiler_identity(), 'Move-control inputs changed')
    return finish(output, {'suite': 'moved', 'actual_exit': proc.returncode, 'diagnostic': 'E0382 building.finish'})


def native():
    original = run_receipt.checkout(ROOT)
    paths = inputs(native=True)
    before = snapshot(paths)
    compiler = native_witness.compiler_identity()
    output = new_output('native')
    project = output / 'project'
    project.mkdir()
    files = stable_authority.native_sources(PROOFS / 'native')
    for name, data in files.items(): (project / name).write_bytes(data)
    staged = {'project/' + name: kani.sha(project / name) for name in files}
    env, external = stable_authority.native_environment(output, Path(compiler['path']))
    env = fixed_environment(env)
    cargo = Path(compiler['path']).parent / 'cargo'
    cargo_sha = kani.sha(cargo)
    commands = [[str(cargo), 'metadata', '--manifest-path', str(project / 'Cargo.toml'),
        '--locked', '--offline', '--format-version', '1'],
        [str(cargo), 'build', '--manifest-path', str(project / 'Cargo.toml'), '--locked', '--offline',
         '--target', kani.PIN['target'], '--bin', 'shared-tail-witness']]
    artifact = output / 'target' / kani.PIN['target'] / 'debug/shared-tail-witness'
    commands += [[str(artifact)]]
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': {'compiler': compiler, 'cargo': {'path': str(cargo), 'sha256': cargo_sha}, 'environment': external},
        'scope': 'finite native actual product allocator/public append unwinding and generic constructor/final Drop; ' + SCOPE,
        'commands': commands, 'cwd': str(project), 'environment': env})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot(paths) and compiler == native_witness.compiler_identity()
            and cargo_sha == kani.sha(cargo), 'Native source/compiler changed')
        kani.require(all(kani.sha(Path(path)) == digest for path, digest in external.items()), 'Native environment changed')
    unchanged()
    with (output / 'metadata.json').open('w') as stdout, (output / 'metadata.stderr').open('w') as stderr:
        meta = subprocess.run(commands[0], cwd=project, env=env, stdout=stdout, stderr=stderr, timeout=120)
    kani.require(meta.returncode == 0, 'Native locked metadata failed')
    graph = json.loads((output / 'metadata.json').read_text())
    deps = stable_authority.dependency_snapshot(graph, project)
    (output / 'dependencies.json').write_text(json.dumps(deps, indent=2) + '\n')
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        compiled = subprocess.run(commands[1], cwd=project, env=env, stdout=stdout, stderr=stderr, timeout=180)
    unchanged()
    kani.require(compiled.returncode == 0, 'Actual product native build failed')
    artifact_sha = native_witness.executable_hash(artifact)
    with (output / 'run.stdout').open('w') as stdout, (output / 'run.stderr').open('w') as stderr:
        ran = subprocess.run(commands[2], cwd=project, env=env, stdout=stdout, stderr=stderr, timeout=30)
    unchanged()
    kani.require(ran.returncode == 0 and (output / 'run.stdout').read_text() == 'SHARED_TAIL_ACTUAL_NATIVE_OK\n'
                 and not (output / 'run.stderr').read_text(), 'Actual product native witness failed')
    kani.require(deps == stable_authority.dependency_snapshot(graph, project), 'Native dependencies changed')
    native_witness.executable_hash(artifact, artifact_sha)
    return finish(output, {'suite': 'native', 'metadata_exit': meta.returncode,
        'compile_exit': compiled.returncode, 'actual_exit': ran.returncode, 'artifact_sha256': artifact_sha})


def permission_frontier(direct=False):
    """Attempt the original address-of bridge without a trusted origin leaf."""
    original = run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    kani.require(original == run_receipt.checkout(ROOT), 'Checkout changed during Creusot authentication')
    label = 'permission-direct' if direct else 'permission-frontier'
    output = new_output(label)
    selected = fragments()
    (output / 'src').mkdir()
    source = ('use core::{cell::Cell, ptr::{self, NonNull}};\n' + selected['header']
              + '\n#[creusot_std::prelude::trusted]\n' + selected['elements']
              + '\nmod permission;\n')
    # The trusted original is solely an erasure target, never a callee. The
    # origin bridge itself retains its raw operation and is wholly untrusted.
    (output / 'src/lib.rs').write_text(source)
    (output / 'src/permission.rs').write_bytes((PROOFS / 'creusot' / ('direct.rs' if direct else 'permission.rs')).read_bytes())
    for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json'):
        (output / name).write_bytes((PROOFS / 'creusot' / name).read_bytes())
    staged = {str(path.relative_to(output)): kani.sha(path) for path in output.rglob('*') if path.is_file()}
    env = fixed_environment(creusot.environment(output))
    env['CARGO_NET_OFFLINE'] = 'true'
    commands = [[str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
        '-j', '1', 'permission', '--only=coma', '--', '--locked', '--offline'],
        [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove',
         '-j', '1', 'permission', '--', '--locked', '--offline']]
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': binaries, 'scope': 'OPEN attempted actual Header.elements pointer-origin permission bridge; '
        'no supplied origin axiom, no permission export admitted', 'commands': commands, 'cwd': str(output),
        'environment': env, 'expected_goals': {'elements_origin/proof.json': 'vc_elements_origin'},
        'original_source_goals': {}, 'budgets': {'time': 5.0, 'depth': 6}})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot(paths) and binaries == creusot.validate_binaries(), 'Permission-frontier inputs changed')
        creusot.validate_source()
    with (output / 'translate.log').open('w') as log:
        translated = subprocess.run(commands[0], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'translation-exit.json').write_text(json.dumps({'actual_exit': translated.returncode}) + '\n')
    unchanged()
    if direct:
        log = (output / 'translate.log').read_text()
        reason = 'error: Dereference of a raw pointer is forbidden in creusot: use `creusot_std::ghost::perm::Perm<*const T>` instead'
        errors = [line for line in log.splitlines() if line.startswith(('error:', 'error[', 'Error:'))]
        kani.require(translated.returncode == 1 and errors == [reason,
            'error: could not compile `shared-tail-creusot` (lib) due to 1 previous error; 3 warnings emitted',
            'Error: Compilation failed'] and 'src/permission.rs:13:14' in log,
            'Different direct raw-origin frontend boundary')
        creusot.require_no_fatal_diagnostics(log, errors)
        return finish(output, {'suite': label, 'status': 'OPEN_FRONTEND_RAW_DEREFERENCE',
            'actual_exit': translated.returncode, 'generated_goals': 0,
            'reason': reason, 'permission_export': False})
    kani.require(translated.returncode == 0, 'Actual raw-origin permission translation did not complete')
    root = output / 'verif/shared_tail_creusot_rlib/permission'
    expected = {'elements_origin/proof.json': 'vc_elements_origin'}
    inventory = creusot_report.goal_inventory(root, expected, creusot.TOOL / 'bin/why3',
        translation_root=output / 'verif/shared_tail_creusot_rlib', original_source_goals={},
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
        config=creusot.TOOL / 'creusot_why3.conf', cwd=output, env=env, output_dir=output / 'goal-inventory')
    (output / 'goal-inventory.json').write_text(json.dumps({'goals': {name: sorted(goals)
        for name, goals in inventory.goals.items()}, 'inputs': inventory.hashes}, indent=2) + '\n')
    with (output / 'prove.log').open('w') as log:
        proved = subprocess.run(commands[1], cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'proof-exit.json').write_text(json.dumps({'actual_exit': proved.returncode}) + '\n')
    unchanged()
    inventory.verify()
    # This action is an open-frontier diagnosis, never a passing permission
    # export. Fail closed if a different backend outcome appears.
    creusot.require_logical_rejection((output / 'prove.log').read_text(), proved.returncode, 'vc_elements_origin')
    report = creusot_report.parse_report((root / 'elements_origin/proof.json').read_text())
    goals = creusot_report.report_goals(report, 'vc_elements_origin')
    kani.require(set(goals) == set(inventory.goals['elements_origin/proof.json']), 'Incomplete frontier goals')
    counts = [creusot_report.proof_counts(node, allow_open=True) for node in goals.values()]
    opened = sum(pair[1] for pair in counts)
    kani.require(opened == 1, 'Unexpected raw-origin frontier population')
    return finish(output, {'suite': 'permission-frontier', 'status': 'OPEN_NO_PERMISSION_EXPORT',
        'translation_exit': translated.returncode, 'actual_exit': proved.returncode,
        'goals': len(goals), 'open_goals': opened, 'prover_leaves': sum(pair[0] for pair in counts)})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('all', *SUITES, 'body-control', 'moved', 'native', 'permission-direct', 'permission-frontier'), default='all', nargs='?')
    parser.add_argument('--probe-stage', type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.probe_stage:
        verify_stage(args.probe_stage)
        raise RuntimeError('Changed product body admitted')
    with (kani.TEMP / '.shared-tail.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        actions = (*SUITES, 'body-control', 'moved', 'native', 'permission-direct', 'permission-frontier') if args.action == 'all' else (args.action,)
        result = [qualify(action) if action in SUITES else body_control() if action == 'body-control'
                  else moved() if action == 'moved' else native() if action == 'native'
                  else permission_frontier(action == 'permission-direct') for action in actions]
        print(json.dumps({'actual_driver_exit': 0, 'results': result}), flush=True)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.SubprocessError, BlockingIOError) as error:
        print('Shared tail refused:', error, file=sys.stderr)
        sys.exit(1)
