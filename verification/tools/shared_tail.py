#!/usr/bin/env python3
"""Exact raw-origin shared-slice components, with an explicit allocator seam."""
import native_sdk
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import subprocess
import sys
import tomllib
import uuid

import checkpoint_seal
import creusot
import kani
import kani_obligations
import native_witness
import provider_resource
import run_receipt
import stable_authority
from rust_source import complete_item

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
NATIVE_SCOPE = 'finite native actual product allocator/public append unwinding and generic constructor/final Drop; ' + SCOPE
OPEN_SCOPE = ('OPEN attempted actual Header.elements pointer-origin permission bridge; '
              'no supplied origin axiom, no permission export admitted')
COHORT_SCOPE = SCOPE + '; two explicitly OPEN Creusot origin bridges, no permission export'
BASE_PATH = '/run/current-system/sw/bin:/usr/bin:/bin'
DECLARATION_KEYS = {'scope', 'commands', 'cwd', 'environment', 'target', 'execution_profile'}


def pin(): return tomllib.loads(PIN_PATH.read_text())


def fragments(sources=None):
    sources = {key: path.read_text() for key, path in PRODUCTS.items()} if sources is None else sources
    cfg = pin()
    kani.require({name: hashlib.sha256(text.encode()).hexdigest() for name, text in sources.items()}
                 == cfg['products'], 'Strict source correspondence: complete production source changed')
    shared, span = sources['shared'], sources['span']
    select = complete_item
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


def stage_sources(output, suite, moved=False):
    selected = fragments()
    files = {'fragments/' + name + '.rs': (source + '\n').encode() for name, source in selected.items()}
    body = '#![feature(allocator_api)]\n#![allow(dead_code)]\n'
    body += '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 little-endian required");\n'
    body += 'mod selected {\ninclude!(' + json.dumps(str(PROOFS / 'support.rs')) + ');\n'
    body += '\n'.join('include!(' + json.dumps(str(output / 'fragments' / (name + '.rs'))) + ');' for name in selected)
    body += '\ninclude!(' + json.dumps(str(PROOFS / 'callers.rs')) + ');\n'
    body += 'include!(' + json.dumps(str(PROOFS / ('moved.rs' if moved else SUITES[suite][0]))) + ');\n}\nfn main() {}\n'
    files['main.rs'] = body.encode()
    return files


def stage(output, suite, moved=False):
    files = stage_sources(output, suite, moved)
    (output / 'fragments').mkdir()
    for name, source in files.items(): (output / name).write_bytes(source)
    return {name: kani.sha(output / name) for name in files}


def verify_stage(output, suite=None, moved=False):
    for name, text in fragments().items():
        kani.require((output / 'fragments' / (name + '.rs')).read_text() == text + '\n',
                     'Strict staged body correspondence changed')
    if suite is not None:
        kani.require(all((output / name).read_bytes() == content
                     for name, content in stage_sources(output, suite, moved).items()),
                     'Strict staged caller correspondence changed')


def manifest(suite):
    kani.require(suite in SUITES, 'Unknown shared-tail semantic population')
    declarations = {}
    for name, (filename, harness, helpers) in SUITES.items():
        selectors = ['shared-tail/callers.rs::' + helper for helper in helpers]
        if name == 'partial': selectors += ['shared-tail/support.rs::drop']
        declarations['shared-tail-' + name] = {
            'selected::' + harness: [*selectors, 'shared-tail/' + filename + '::' + harness]}
    return {'files': pin()['files'], 'suites': declarations}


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


def declaration(action, output):
    """Independent canonical execution meaning; never recover this from receipts."""
    output = Path(output)
    env = {'PATH': BASE_PATH, 'LC_ALL': 'C', 'LANG': 'C', 'TZ': 'UTC',
           'RUSTUP_AUTO_INSTALL': '0', 'PYTHONDONTWRITEBYTECODE': '1'}
    scope, cwd = SCOPE, ROOT
    if action in SUITES:
        toolchain = kani.KANI / 'toolchain/bin'
        env.update(PATH=str(toolchain) + ':' + BASE_PATH, KANI_HOME=str(kani.TEMP / kani.PIN['home_dir']),
            RUSTUP_HOME=str(kani.TEMP / 'rustup'), RUSTUP_TOOLCHAIN=kani.PIN['rust_toolchain'],
            RUSTC=str(toolchain / 'rustc'), CARGO=str(toolchain / 'cargo'),
            CARGO_HOME=str(kani.TEMP / 'shared-tail-kani-cargo-home'), CARGO_NET_OFFLINE='true',
            RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)', CARGO_INCREMENTAL='0',
            TMPDIR=str(output / 'temp'))
        commands = [[str(kani.LAUNCHER / 'kani'), str(output / 'main.rs'), '--target-dir', str(output / 'target'),
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--export-json', str(output / 'result.json'),
            '--jobs', '1', '--output-format', 'terse', '--exact', '--harness', 'selected::' + SUITES[action][1]]]
        profile = {'kind': 'kani', 'harness_seconds': 90, 'unwind': 10, 'jobs': 1,
                   'safety_checks': 'all defaults', 'unwinding_assertions': True}
    elif action == 'body-control':
        python = Path('/run/current-system/sw/bin/python3').resolve()
        commands = [[str(python), str(Path(__file__)), '--probe-stage', str(output)]]
        profile = {'kind': 'source-correspondence-child'}
    elif action in ('moved', 'native'):
        compiler = native_witness.equality_bridge.production_compiler().resolve()
        env.update(PATH=str(compiler.parent) + ':' + BASE_PATH, RUSTC=str(compiler))
        if action == 'moved':
            commands = [[str(compiler), '--edition=2024', '--target', kani.PIN['target'],
                         str(output / 'main.rs'), '-o', str(output / 'witness')]]
            profile = {'kind': 'consuming-owner-compiler-control'}
        else:
            scope, cwd = NATIVE_SCOPE, output / 'project'
            env.update(CARGO_HOME=str(kani.TEMP / 'product-cargo-home'), CARGO_TARGET_DIR=str(output / 'target'),
                TMPDIR=str(output / 'temp'), CARGO_NET_OFFLINE='true', CARGO_BUILD_TARGET=kani.PIN['target'],
                CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true', CARGO_BUILD_FINGERPRINT='content',
                RUSTUP_HOME=str(compiler.parents[3]), RUSTDOC=str(compiler.parent / 'rustdoc'), RUSTFLAGS='-Cpanic=unwind')
            cargo, manifest = compiler.parent / 'cargo', cwd / 'Cargo.toml'
            commands = [[str(cargo), 'metadata', '--manifest-path', str(manifest), '--locked', '--offline', '--format-version', '1'],
                [str(cargo), 'build', '--manifest-path', str(manifest), '--locked', '--offline',
                 '--target', kani.PIN['target'], '--bin', 'shared-tail-witness'],
                [str(output / 'target' / kani.PIN['target'] / 'debug/shared-tail-witness')]]
            profile = {'kind': 'native-finite-witness', 'panic': 'unwind',
                       'process_seconds': {'metadata': 120, 'build': 180, 'run': 30}}
    elif action in ('permission-direct', 'permission-frontier'):
        scope, cwd = OPEN_SCOPE, output
        identity = creusot.TOOL.resolve().name
        env.update(PATH=str(creusot.TOOL / 'bin') + ':' + BASE_PATH,
            CARGO_HOME=str(creusot.INSTALL / 'cargo-home'),
            CARGO_TARGET_DIR=str(creusot.INSTALL / 'targets' / identity),
            XDG_CACHE_HOME=str(creusot.INSTALL / 'cache' / identity),
            XDG_CONFIG_HOME=str(creusot.INSTALL / 'config'), CARGO_NET_OFFLINE='true')
        commands = [[str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
            '-j', '1', 'permission', '--only=coma', '--', '--locked', '--offline']]
        profile = {'kind': 'open-frontend-diagnostic', 'jobs': 1, 'why3_seconds': 5.0,
                   'why3_depth': 6, 'solver_stage_reached': False}
    else:
        kani.require(action == 'cohort', 'Unknown canonical declaration')
        scope, commands, env = COHORT_SCOPE, [], {}
        profile = {'kind': 'artifact-aggregation'}
    return {'scope': scope, 'commands': commands, 'cwd': str(cwd), 'environment': env,
            'target': kani.PIN['target'], 'execution_profile': profile}


def permission_sources(direct):
    selected = fragments()
    source = ('use core::{cell::Cell, ptr::{self, NonNull}};\n' + selected['header']
              + '\n#[creusot_std::prelude::trusted]\n' + selected['elements'] + '\nmod permission;\n')
    return {'src/lib.rs': source.encode(),
        'src/permission.rs': (PROOFS / 'creusot' / ('direct.rs' if direct else 'permission.rs')).read_bytes(),
        **{name: (PROOFS / 'creusot' / name).read_bytes() for name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')}}


def canonical_stage(action, output):
    if action in SUITES: return stage_sources(output, action)
    if action == 'moved': return stage_sources(output, 'origin', moved=True)
    if action == 'body-control':
        files = stage_sources(output, 'append')
        files['fragments/append.rs'] = files['fragments/append.rs'].replace(b'self.used = end;', b'self.used = 0;')
        return files
    if action == 'native':
        return {'project/' + name: data for name, data in stable_authority.native_sources(PROOFS / 'native').items()}
    if action in ('permission-direct', 'permission-frontier'):
        return permission_sources(action == 'permission-direct')
    kani.require(action == 'cohort', 'Unknown canonical staged inventory')
    mapping = json.loads((output / 'cohort-map.json').read_text())
    entries = []
    for item in mapping['results']:
        directory = Path(item['output'])
        metadata = json.loads((directory / 'inputs.json').read_text())
        record = checkpoint_seal.verify(directory, item['seal_sha256'], factory=mapping['factory'],
            sdk=mapping['sdk'], tools=metadata['binaries'])
        entries.append({**record['qualification'], 'output': str(directory), 'seal_sha256': item['seal_sha256']})
    expected = {'factory': mapping['factory'], 'sdk': mapping['sdk'], 'factory_status': '', 'sdk_status': '', 'results': entries}
    return {'cohort-map.json': (json.dumps(expected, indent=2) + '\n').encode()}


def validate_declaration(metadata, action, output):
    expected = declaration(action, output)
    present = set(metadata) & (DECLARATION_KEYS | {'command'})
    kani.require(present == DECLARATION_KEYS and all(metadata[key] == value for key, value in expected.items()),
                 'Canonical execution declaration differs: ' + action)
    files = canonical_stage(action, output)
    expected_inventory = {name: hashlib.sha256(data).hexdigest() for name, data in files.items()}
    kani.require(metadata['staged'] == expected_inventory and all(run_receipt.regular(output / name)
        and (output / name).read_bytes() == data for name, data in files.items()),
        'Canonical complete staged inventory differs: ' + action)


def finish(output, record, external=None):
    (output / 'accepted.json').write_text(json.dumps(record, indent=2) + '\n')
    digest = checkpoint_seal.capture(output, kind='shared-tail-batch12', qualification=record, external=external)
    result = {**record, 'output': str(output), 'seal_sha256': digest}
    print(json.dumps(result), flush=True)
    return result


def validate(output, suite, code):
    authored = manifest(suite)
    harness = 'selected::' + SUITES[suite][1]
    required = kani_obligations.required('shared-tail-' + suite, {harness}, manifest=authored)
    key = 'shared-tail-' + suite
    kani.EXPECTED_HARNESSES[key] = {harness}
    if suite in NEGATIVES: kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    summary = kani.validate_run(output, key, code, manifest=authored)
    reports = json.loads((output / 'result.json').read_text())['verification_results']['results']
    clauses = product_obligations(output, suite)
    kani_obligations.validate(reports[0]['checks'], clauses + required[harness], harness,
                             negative=suite in NEGATIVES)
    if suite in NEGATIVES:
        failed = [c for c in reports[0]['checks'] if c['status'] == 'Failure']
        designated = [c for c in required[harness] if c.description == (json.dumps(NEGATIVES[suite]),)]
        kani.require(len(designated) == 1 and kani_obligations.check_identity(failed[0]) == designated[0],
                     'Shared-tail negative failed at a different source assertion')
    return summary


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
    kani.environment()  # Read-only readiness gate; execution uses the canonical declaration.
    (output / 'temp').mkdir()
    profile = declaration(suite, output)
    env, argv = profile['environment'], profile['commands'][0]
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': tool, 'suite': suite, **profile,
        'authored_inventory': authored, 'product_assertions': [clause.__dict__ for clause in clauses],
        'compile_time_assertions': ['layout: Header<T>.elements offset == Header<T> size']})
    def unchanged():
        receipt.verify()
        kani.require(before == snapshot(paths), 'Shared-tail source closure changed')
        verify_stage(output, suite)
        validate_declaration(json.loads(receipt.original), suite, output)
    unchanged()
    print('Shared tail', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run(argv, cwd=profile['cwd'], env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'execution.json').write_text(json.dumps({'actual_exit': proc.returncode}) + '\n')
    unchanged()
    kani.kani_install.verify(tool, kani.TEMP)
    summary = validate(output, suite, proc.returncode)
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
    profile = declaration('body-control', output)
    env, argv = profile['environment'], profile['commands'][0]
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': {'python': {'path': argv[0], 'sha256': kani.sha(Path(argv[0]))}},
        'control': 'changed actual used publication body', **profile})
    validate_declaration(json.loads(receipt.original), 'body-control', output)
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run(argv, cwd=profile['cwd'], env=env, stdout=log, stderr=subprocess.STDOUT)
    reason = 'Shared tail refused: Strict staged body correspondence changed\n'
    kani.require(proc.returncode == 1 and (output / 'run.log').read_text() == reason, 'Wrong body-control refusal')
    receipt.verify()
    validate_declaration(json.loads(receipt.original), 'body-control', output)
    kani.require(before == snapshot(inputs()), 'Body-control sources changed')
    return finish(output, {'suite': 'body-control', 'actual_exit': proc.returncode, 'expected_rejection': reason})


def native_compiler():
    compiler = native_witness.compiler_identity()
    root = Path(compiler['path']).parent.parent
    tree = kani.kani_install.rust_inventory(root, kani.PIN['target'])
    return {**compiler, 'native_sysroot': str(root), 'native_sysroot_sha256': kani.kani_install.digest(tree),
            'native_sysroot_entries': len(tree), 'target': kani.PIN['target']}


def moved():
    original = run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    compiler = native_compiler()
    output = new_output('moved')
    staged = stage(output, 'origin', moved=True)
    profile = declaration('moved', output)
    env, argv = profile['environment'], profile['commands'][0]
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': {'compiler': compiler}, **profile})
    validate_declaration(json.loads(receipt.original), 'moved', output)
    with (output / 'compile.log').open('w') as log:
        proc = subprocess.run(argv, cwd=profile['cwd'], env=env, stdout=log, stderr=subprocess.STDOUT)
    text = (output / 'compile.log').read_text()
    kani.require(proc.returncode == 1 and text.count('error[E0382]: use of moved value: `building`') == 1
        and text.count('error[') == 1 and 'let duplicate = building.finish();' in text
        and str(PROOFS / 'moved.rs') + ':5:21' in text,
        'Building ownership move failed away from the designated use')
    receipt.verify()
    validate_declaration(json.loads(receipt.original), 'moved', output)
    verify_stage(output, 'origin', moved=True)
    kani.require(before == snapshot(paths) and compiler == native_compiler(), 'Move-control inputs changed')
    return finish(output, {'suite': 'moved', 'actual_exit': proc.returncode, 'diagnostic': 'E0382 building.finish'})


def native():
    original = run_receipt.checkout(ROOT)
    paths = inputs(native=True)
    before = snapshot(paths)
    compiler = native_compiler()
    output = new_output('native')
    project = output / 'project'
    project.mkdir()
    files = stable_authority.native_sources(PROOFS / 'native')
    for name, data in files.items(): (project / name).write_bytes(data)
    staged = {'project/' + name: kani.sha(project / name) for name in files}
    supplied, external = native_sdk.native_environment(output, Path(compiler['path']))
    profile = declaration('native', output)
    env, commands = profile['environment'], profile['commands']
    kani.require(all(supplied.get(key) == env[key] for key in ('RUSTC', 'RUSTDOC', 'RUSTUP_HOME',
        'CARGO_HOME', 'CARGO_TARGET_DIR', 'CARGO_BUILD_TARGET', 'TMPDIR', 'CARGO_NET_OFFLINE',
        'CARGO_UNSTABLE_CHECKSUM_FRESHNESS', 'CARGO_BUILD_FINGERPRINT', 'RUSTFLAGS')),
        'Supplied SDK environment differs from canonical native declaration')
    cargo = Path(compiler['path']).parent / 'cargo'
    cargo_sha = kani.sha(cargo)
    artifact = output / 'target' / kani.PIN['target'] / 'debug/shared-tail-witness'
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': {'compiler': compiler, 'cargo': {'path': str(cargo), 'sha256': cargo_sha}, 'environment': external},
        **profile})
    def unchanged():
        receipt.verify()
        validate_declaration(json.loads(receipt.original), 'native', output)
        kani.require(before == snapshot(paths) and compiler == native_compiler()
            and cargo_sha == kani.sha(cargo), 'Native source/compiler changed')
        kani.require(all(kani.sha(Path(path)) == digest for path, digest in external.items()), 'Native environment changed')
    unchanged()
    with (output / 'metadata.json').open('w') as stdout, (output / 'metadata.stderr').open('w') as stderr:
        meta = subprocess.run(commands[0], cwd=profile['cwd'], env=env, stdout=stdout, stderr=stderr, timeout=120)
    exits = {'metadata_exit': meta.returncode}
    (output / 'execution.json').write_text(json.dumps(exits) + '\n')
    kani.require(meta.returncode == 0, 'Native locked metadata failed')
    graph = json.loads((output / 'metadata.json').read_text())
    deps = native_sdk.dependency_snapshot(graph, project)
    (output / 'dependencies.json').write_text(json.dumps(deps, indent=2) + '\n')
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        compiled = subprocess.run(commands[1], cwd=profile['cwd'], env=env, stdout=stdout, stderr=stderr, timeout=180)
    exits['compile_exit'] = compiled.returncode
    (output / 'execution.json').write_text(json.dumps(exits) + '\n')
    unchanged()
    kani.require(compiled.returncode == 0, 'Actual product native build failed')
    creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
    artifact_sha = native_witness.executable_hash(artifact)
    with (output / 'run.stdout').open('w') as stdout, (output / 'run.stderr').open('w') as stderr:
        ran = subprocess.run(commands[2], cwd=profile['cwd'], env=env, stdout=stdout, stderr=stderr, timeout=30)
    exits['actual_exit'] = ran.returncode
    (output / 'execution.json').write_text(json.dumps(exits) + '\n')
    unchanged()
    kani.require(ran.returncode == 0 and (output / 'run.stdout').read_text() == 'SHARED_TAIL_ACTUAL_NATIVE_OK\n'
                 and not (output / 'run.stderr').read_text(), 'Actual product native witness failed')
    kani.require(deps == native_sdk.dependency_snapshot(graph, project), 'Native dependencies changed')
    native_witness.executable_hash(artifact, artifact_sha)
    return finish(output, {'suite': 'native', 'metadata_exit': meta.returncode,
        'compile_exit': compiled.returncode, 'actual_exit': ran.returncode, 'artifact_sha256': artifact_sha})


def validate_permission_frontier(output, direct, code):
    log = (output / 'translate.log').read_text()
    if direct:
        reason = 'error: Dereference of a raw pointer is forbidden in creusot: use `creusot_std::ghost::perm::Perm<*const T>` instead'
        errors = [line for line in log.splitlines() if line.startswith(('error:', 'error[', 'Error:'))]
        kani.require(code == 1 and errors == [reason,
            'error: could not compile `shared-tail-creusot` (lib) due to 1 previous error; 3 warnings emitted',
            'Error: Compilation failed'] and 'src/permission.rs:13:14' in log,
            'Different direct raw-origin frontend boundary')
        creusot.require_no_fatal_diagnostics(log, errors)
        return 'OPEN_FRONTEND_RAW_DEREFERENCE'
    creusot.require_erasure_rejection(log, code, 'permission::elements_origin')
    kani.require('src/permission.rs:15:47' in log and 'Field { variant: 0, field: 2 }' in log,
                 'Different permission-aware field-origin erasure boundary')
    return 'OPEN_PERMISSION_REBORROW_ERASURE'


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
    # The trusted original is solely an erasure target, never a callee. The
    # origin bridge itself retains its raw operation and is wholly untrusted.
    files = permission_sources(direct)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    staged = {name: kani.sha(output / name) for name in files}
    profile = declaration(label, output)
    env, commands = profile['environment'], profile['commands']
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': before, 'staged': staged,
        'binaries': binaries, **profile, 'intended_goal': 'vc_elements_origin', 'no_solver_stage_reached': True,
        'original_source_goals': {}, 'budgets': {'time': 5.0, 'depth': 6}})
    def unchanged():
        receipt.verify()
        validate_declaration(json.loads(receipt.original), label, output)
        kani.require(before == snapshot(paths) and binaries == creusot.validate_binaries(), 'Permission-frontier inputs changed')
        creusot.validate_source()
    unchanged()
    with (output / 'translate.log').open('w') as log:
        translated = subprocess.run(commands[0], cwd=profile['cwd'], env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'translation-exit.json').write_text(json.dumps({'actual_exit': translated.returncode}) + '\n')
    unchanged()
    status = validate_permission_frontier(output, direct, translated.returncode)
    kani.require(not list((output / 'verif').rglob('*.coma')) if (output / 'verif').exists() else True,
                 'Unexpected generated proof population for rejected frontend')
    return finish(output, {'suite': label, 'status': status, 'actual_exit': translated.returncode,
        'generated_goals': 0, 'permission_export': False})


def cohort(results):
    original = run_receipt.checkout(ROOT)
    output = new_output('cohort')
    tools = {}
    external = {}
    for result in results:
        directory = Path(result['output'])
        metadata = json.loads((directory / 'inputs.json').read_text())
        kani.require(metadata['factory'] == original['factory'] and metadata['sdk'] == original['sdk'],
                     'Cohort contains a different producer source identity')
        tools[result['suite']] = metadata['binaries']
        external[str(directory / checkpoint_seal.NAME)] = result['seal_sha256']
    (output / 'cohort-map.json').write_text(json.dumps({**original, 'results': results}, indent=2) + '\n')
    receipt = run_receipt.write(ROOT, output, {**original, 'sources': snapshot(inputs(native=True)),
        'staged': {'cohort-map.json': kani.sha(output / 'cohort-map.json')}, 'binaries': tools,
        **declaration('cohort', output)})
    receipt.verify()
    validate_declaration(json.loads(receipt.original), 'cohort', output)
    return finish(output, {'suite': 'cohort', 'components': len(results), 'actual_driver_exit': 0,
        'permission_export': False}, external)


def audit(output, digest, *, factory, sdk):
    """Reconsume originals against independently supplied identities and seal."""
    output = Path(output)
    metadata = json.loads((output / 'inputs.json').read_text())
    record = checkpoint_seal.verify(output, digest, factory=factory, sdk=sdk, tools=metadata['binaries'])
    kani.require(metadata['sources'] == snapshot(inputs(native=record['qualification']['suite'] in ('native', 'cohort'))),
                 'Audit source/import closure differs from original producer')
    suite = record['qualification']['suite']
    validate_declaration(metadata, suite, output)
    if suite == 'cohort':
        mapping = json.loads((output / 'cohort-map.json').read_text())
        kani.require(mapping['factory'] == factory and mapping['sdk'] == sdk, 'Different cohort source identity')
        kani.require({item['suite'] for item in mapping['results']} ==
            {*SUITES, 'body-control', 'moved', 'native', 'permission-direct', 'permission-frontier'},
            'Incomplete/extra cohort population')
        kani.require(len(mapping['results']) == len({item['suite'] for item in mapping['results']}), 'Duplicate cohort component')
        return [audit(item['output'], item['seal_sha256'], factory=factory, sdk=sdk) for item in mapping['results']]
    if suite in SUITES:
        verify_stage(output, suite)
        expected_stage = {name: hashlib.sha256(content).hexdigest()
                          for name, content in stage_sources(output, suite).items()}
        kani.require(expected_stage == metadata['staged'], 'Original Kani stage inventory differs')
        kani.kani_install.verify(metadata['binaries'], kani.TEMP)
        code = json.loads((output / 'execution.json').read_text())['actual_exit']
        kani.require(code == record['qualification']['actual_exit'], 'Recorded actual Kani exit differs')
        validate(output, suite, code)
    elif suite in ('permission-direct', 'permission-frontier'):
        creusot.validate_source()
        kani.require(creusot.validate_binaries() == metadata['binaries'], 'Original Creusot tools differ')
        code = json.loads((output / 'translation-exit.json').read_text())['actual_exit']
        status = validate_permission_frontier(output, suite == 'permission-direct', code)
        kani.require(status == record['qualification']['status'] and not record['qualification']['permission_export'],
                     'An open frontier was relabeled as a permission theorem')
        source = 'direct.rs' if suite == 'permission-direct' else 'permission.rs'
        kani.require((output / 'src/permission.rs').read_bytes() == (PROOFS / 'creusot' / source).read_bytes(),
                     'Different original permission reproducer')
    elif suite == 'moved':
        verify_stage(output, 'origin', moved=True)
        kani.require(metadata['binaries']['compiler'] == native_compiler(), 'Different native compiler/sysroot')
        text = (output / 'compile.log').read_text()
        kani.require(record['qualification']['actual_exit'] == 1 and text.count('error[') == 1
            and 'error[E0382]: use of moved value: `building`' in text
            and str(PROOFS / 'moved.rs') + ':5:21' in text, 'Different owning move diagnostic')
    elif suite == 'native':
        kani.require(metadata['binaries']['compiler'] == native_compiler(), 'Different native compiler/sysroot')
        kani.require(all(kani.sha(Path(path)) == digest for path, digest in metadata['binaries']['environment'].items()),
                     'Different original SDK environment sources')
        project = output / 'project'
        kani.require(all((project / name).read_bytes() == data
                         for name, data in stable_authority.native_sources(PROOFS / 'native').items()),
                     'Different complete SDK native client stage')
        deps = json.loads((output / 'dependencies.json').read_text())
        kani.require(deps == native_sdk.dependency_snapshot(json.loads((output / 'metadata.json').read_text()), project),
                     'Different native dependency closure')
        kani.require(json.loads((output / 'execution.json').read_text()) ==
            {'metadata_exit': 0, 'compile_exit': 0, 'actual_exit': 0}
            and (output / 'run.stdout').read_text() == 'SHARED_TAIL_ACTUAL_NATIVE_OK\n'
            and not (output / 'run.stderr').read_text(), 'Different actual native outcomes')
        artifact = output / 'target' / kani.PIN['target'] / 'debug/shared-tail-witness'
        native_witness.executable_hash(artifact, record['qualification']['artifact_sha256'])
    else:
        kani.require(suite == 'body-control' and record['qualification']['actual_exit'] == 1
            and (output / 'run.log').read_text() == 'Shared tail refused: Strict staged body correspondence changed\n',
            'Different correspondence refusal')
        expected = stage_sources(output, 'append')
        expected['fragments/append.rs'] = expected['fragments/append.rs'].replace(b'self.used = end;', b'self.used = 0;')
        kani.require(all((output / name).read_bytes() == data for name, data in expected.items()),
                     'Different exact source mutation control')
    return {'suite': suite, 'source': factory, 'seal_sha256': digest, 'reconsumed': True}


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
        mapping = cohort(result) if args.action == 'all' else None
        print(json.dumps({'actual_driver_exit': 0, 'cohort': mapping, 'results': result}), flush=True)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.SubprocessError, BlockingIOError) as error:
        print('Shared tail refused:', error, file=sys.stderr)
        sys.exit(1)
