#!/usr/bin/env python3
"""Actual Hylix exact dirty-byte flush consumer with a supplied resident embedding."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import os
import subprocess
import sys
import tomllib
import uuid

import hylix_publication as publication
import kani
import native_witness
import run_receipt
import stable_authority

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/hylix-flush'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {
    'flush': ('flush.rs', {'working_set::proofs::selected_finish_publishes_exact_owned_bytes'}),
}
NEGATIVES = {
    'effect-negative': ('negative_flush_loses_dirty_byte', 'NEGATIVE_CONTROL_HYLIX_FLUSH_EFFECT'),
    'neighbor-negative': ('negative_flush_changes_clean_neighbor', 'NEGATIVE_CONTROL_HYLIX_FLUSH_NEIGHBOR'),
}
for label, (name, _) in NEGATIVES.items():
    SUITES[label] = ('negative.rs', {'working_set::proofs::' + name})
SCOPE = ('native64 selected complete actual WorkingSet::finish body with only resident-map lookup replaced '
         'by an explicit supplied two-resident embedding; actual WorkingSet fields, dirty Vec, Rc/Segment/Scoped '
         'buffers, Memory writes and range clearing; one owned initialized 1024-byte Memory authority, '
         'initially-zero bytes except one arbitrary q/old byte, then two exact one-byte dirty effects; '
         'ordinary Box/Rc/Vec/native models; map/cache construction, arbitrary histories, Arena/Store ownership, '
         'physical IC authority and Wasm refinement remain open; native complement is finite complete-SDK only')


def register():
    for suite, (_, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['hylix-flush-' + suite] = names
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['hylix-flush-' + suite] = marker


def inputs():
    return list(dict.fromkeys([*publication.inputs(), Path(__file__), MANIFEST,
        *sorted(path for path in PROOFS.rglob('*') if path.is_file())]))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def selected_finish():
    original = publication.complete_item(publication.WORKING.read_text(), 'pub fn finish(&mut self)')
    lookup = 'state.segments.get(&offset).expect("dirty resident segment")'
    kani.require(original.count(lookup) == 1, 'Hylix finish resident seam changed')
    selected = original.replace('pub fn finish(&mut self)',
        "fn selected_finish<'a>(&mut self, lookup: impl Fn(u64) -> &'a Rc<Segment>)")
    selected = selected.replace(lookup, 'lookup(offset)')
    return original, selected


def staged(suite):
    original, selected = selected_finish()
    tail = ('\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / 'kani/support.rs')) + ');\n'
        + 'impl<M: Memory> WorkingSet<M> {' + selected + '}\n'
        + 'include!(' + json.dumps(str(PROOFS / 'kani' / SUITES[suite][0])) + '); }\n')
    storage, fragments = publication.storage_source()
    fragments['WorkingSet::finish'] = __import__('hashlib').sha256(original.encode()).hexdigest()
    files = {
        'main.rs': ('#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\n'
                    'pub mod memory;pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
                    'mod storage;pub use storage::{Storage,Block};mod context;mod working_set;\n'
                    'fn main(){}\n').encode(),
        'working_set.rs': publication.WORKING.read_bytes() + tail.encode(),
        'context.rs': publication.CONTEXT.read_bytes(),
        'storage.rs': storage.encode(),
        'memory.rs': publication.COMPONENTS[0].read_bytes(),
    }
    for path in publication.COMPONENTS[1:]: files['memory/' + path.name] = path.read_bytes()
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
                     for name, data in files.items()), 'Hylix flush exact source changed')


def directory(label):
    output = kani.TEMP / ('hylix-flush-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def validate_report(report, suite, code, manifest):
    key = 'hylix-flush-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, SUITES[suite][1], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
        designated = [item for rows in required.values() for item in rows
                      if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks']
                  if check['status'] == 'Failure']
        kani.require(len(designated) == 1 and len(failed) == 1
                     and kani.kani_obligations.check_identity(failed[0]) == designated[0],
                     'Hylix flush negative failed away from designated source assertion')
    return summary


def unchanged(paths, before, receipt, suite, output, tools=None):
    receipt.verify()
    kani.require(snapshot(paths) == before, 'Hylix flush source changed')
    verify_stage(output, suite)
    if tools is not None:
        kani.kani_install.verify(tools, kani.TEMP)


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = inputs()
    before = snapshot(paths)
    manifest_bytes = MANIFEST.read_bytes()
    kani.require(kani.sha(MANIFEST) == before[str(MANIFEST.relative_to(ROOT))], 'Hylix flush manifest changed')
    manifest = tomllib.loads(manifest_bytes.decode())
    kani.kani_obligations.required('hylix-flush-' + suite, SUITES[suite][1], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    files, fragments = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'hylix-flush-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(SUITES[suite][1]):
        argv += ['--harness', name]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'scope': SCOPE, 'sourceFragments': fragments, 'suite': suite, 'command': list(map(str, argv)),
        'manifest_sha256': kani.sha(MANIFEST), 'environment': {name: env[name] for name in
        ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('Hylix flush', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, argv)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / 'run.exit').write_text(str(result.returncode) + '\n')
    unchanged(paths, before, receipt, suite, output, tools)
    for name in ('result.json', 'run.log'):
        kani.require(run_receipt.regular(output / name), 'Missing/symlinked Hylix flush output: ' + name)
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    print(json.dumps({'suite': suite, 'status': 'EXPERIMENTAL_UNQUALIFIED' if suite.endswith('-research') else kani.result_status('hylix-flush-' + suite),
                      'summary': summary, 'output': str(output)}), flush=True)
    return output


def body_control(selected=False):
    run_receipt.checkout(ROOT)
    paths, output = inputs(), directory('selected-body-control' if selected else 'body-control')
    before = snapshot(paths)
    files, _ = stage(output, 'flush')
    path = output / 'working_set.rs'
    original = publication.WORKING.read_text()
    source = path.read_text()
    anchor = '                segment.clear_dirty();'
    head, tail = source[:len(original)], source[len(original):]
    target = tail if selected else head
    kani.require(target.count(anchor) == 1, 'Hylix flush clear anchor changed')
    changed = target.replace(anchor, '                // deliberately omitted clear')
    path.write_text(head + changed if selected else changed + tail)
    files['working_set.rs'] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files,
        'control': 'resealed omitted dirty clearing in ' + ('selected adapter' if selected else 'original SDK')})
    try:
        verify_stage(output, 'flush')
    except RuntimeError as error:
        kani.require(str(error) == 'Hylix flush exact source changed', 'Unrelated flush body rejection')
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Flush body-control inputs changed')
        print('EXPECTED_HYLIX_FLUSH_BODY_REJECTION', output, flush=True)
        return output
    raise RuntimeError('Changed Hylix flush body admitted')


def native_files():
    files = {p.name: p.read_bytes() for p in (PROOFS / 'native').iterdir() if p.is_file()}
    old = '../../../../cdk-rsx/'
    manifest = files['Cargo.toml'].decode()
    kani.require(manifest.count(old) == 4, 'Hylix native dependency anchors changed')
    rewritten = manifest.replace(old, str(ROOT / 'cdk-rsx') + '/')
    kani.require(rewritten.replace(str(ROOT / 'cdk-rsx') + '/', old) == manifest,
                 'Hylix native relocation changed more than dependency paths')
    files['Cargo.toml'] = rewritten.encode()
    return files


def native_sdk():
    run_receipt.checkout(ROOT)
    sdk_names = subprocess.check_output(['git', '-C', str(ROOT / 'cdk-rsx'), 'ls-files', 'ver1'], text=True).splitlines()
    paths = list(dict.fromkeys([*inputs(), ROOT / 'tools/env.sh', ROOT / 'cdk-rsx/ver1/tools/env.sh',
        *[ROOT / 'cdk-rsx' / name for name in sdk_names if name.endswith(('.rs', '.toml', '.lock'))]]))
    before, compiler = snapshot(paths), native_witness.compiler_identity()
    output = directory('native')
    project = output / 'project'
    project.mkdir()
    files = native_files()
    for name, data in files.items(): (project / name).write_bytes(data)
    staged = {'project/' + name: kani.sha(project / name) for name in files}
    cargo = (Path(compiler['path']).parent / 'cargo').resolve()
    cargo_sha = native_witness.executable_hash(cargo)
    env, env_sources = stable_authority.native_environment(output, Path(compiler['path']))
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'compiler': compiler,
        'cargo': {'path': str(cargo), 'sha256': cargo_sha}, 'environmentSources': env_sources,
        'scope': 'finite complete actual SDK Store/FrameRecords/Record/Vec/Arena/WorkingSet finish and reopen; '
                 'exclusive owned VecMemory; metadata-only observer; retained native Store tree; '
                 'no installed IC upgrade, failure rollback or all-history ownership theorem'})
    metadata = subprocess.run([str(cargo), 'metadata', '--manifest-path', str(project / 'Cargo.toml'),
        '--locked', '--offline', '--format-version', '1'], env=env, cwd=project,
        capture_output=True, text=True, timeout=120)
    (output / 'metadata.stdout').write_text(metadata.stdout)
    (output / 'metadata.stderr').write_text(metadata.stderr)
    kani.require(metadata.returncode == 0, 'Hylix native locked metadata failed: ' + metadata.stderr)
    graph = json.loads(metadata.stdout)
    dependencies = stable_authority.dependency_snapshot(graph, project)
    (output / 'dependencies.json').write_text(json.dumps(dependencies, indent=2) + '\n')
    sealed = {name: kani.sha(output / name) for name in ('metadata.stdout', 'metadata.stderr', 'dependencies.json')}

    def unchanged():
        receipt.verify()
        kani.require(snapshot(paths) == before, 'Hylix native SDK/source changed')
        kani.require(native_witness.compiler_identity() == compiler, 'Hylix native compiler changed')
        native_witness.executable_hash(cargo, cargo_sha)
        kani.require(all(run_receipt.regular(Path(name)) and kani.sha(Path(name)) == digest
                         for name, digest in env_sources.items()), 'Hylix native environment changed')
        kani.require(stable_authority.dependency_snapshot(graph, project) == dependencies, 'Hylix dependency source changed')
        kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                         for name, digest in sealed.items()), 'Hylix native sealed artifact changed')

    unchanged()
    command = [str(cargo), 'build', '--manifest-path', str(project / 'Cargo.toml'), '--locked', '--offline',
               '--target', kani.PIN['target'], '--bin', 'hylix-flush-witness']
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        built = subprocess.run(command, env=env, cwd=project, stdout=stdout, stderr=stderr, timeout=180)
    (output / 'compile.exit').write_text(str(built.returncode) + '\n')
    unchanged()
    kani.require(built.returncode == 0, 'Hylix complete-SDK native compilation failed: ' + str(output))
    native_witness.creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
    artifact = output / 'target' / kani.PIN['target'] / 'debug/hylix-flush-witness'
    sealed.update({name: kani.sha(output / name) for name in ('compile.stdout', 'compile.stderr', 'compile.exit')})
    sealed[str(artifact.relative_to(output))] = native_witness.executable_hash(artifact)
    with (output / 'run.stdout').open('w') as stdout, (output / 'run.stderr').open('w') as stderr:
        ran = subprocess.run([str(artifact)], env=env, cwd=project, stdout=stdout, stderr=stderr, timeout=30)
    (output / 'run.exit').write_text(str(ran.returncode) + '\n')
    unchanged()
    kani.require(ran.returncode == 0 and (output / 'run.stdout').read_text() == 'HYLIX_FLUSH_NATIVE_OK\n'
                 and not (output / 'run.stderr').read_text(), 'Hylix complete-SDK native client failed: ' + str(output))
    artifacts = {**staged, **sealed, **{name: kani.sha(output / name) for name in ('run.stdout', 'run.stderr', 'run.exit')}}
    (output / 'native.json').write_text(json.dumps({'checkout': run_receipt.checkout(ROOT),
        'sources': before, 'compiler': compiler, 'artifacts': artifacts,
        'compile_exit': built.returncode, 'run_exit': ran.returncode, 'scope': 'finite complete-SDK native only'}, indent=2) + '\n')
    kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                     for name, digest in artifacts.items()), 'Hylix native final inventory changed')
    print('HYLIX_FLUSH_NATIVE_PASS', output, flush=True)
    return output


def native():
    return native_sdk()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'body-control', 'selected-body-control', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.hylix-flush.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'): native()
        if args.suite in ('all', 'body-control'): body_control()
        if args.suite in ('all', 'selected-body-control'): body_control(True)
        for suite in SUITES if args.suite == 'all' else (() if args.suite in ('native', 'body-control', 'selected-body-control') else (args.suite,)):
            run(suite)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Hylix flush refused:', error, file=sys.stderr)
        sys.exit(1)
