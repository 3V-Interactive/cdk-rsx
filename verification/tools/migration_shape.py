#!/usr/bin/env python3
"""Actual builder height/bounds, plus source-specialized child distribution."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import re
import subprocess
import sys
import tempfile
import tomllib
import uuid

import checkpoint_seal
import creusot
import creusot_report
import kani
import kani_obligations
import run_receipt
from rust_source import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/migration-shape'
PRODUCT = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/map_build.rs'
CAPACITY = PRODUCT.with_name('map.rs')
PIN = Path(__file__).with_suffix('.toml')
FANOUTS = tuple(range(4, 33, 2))
KANI_SUITES = {
    'height': tuple('fanout_' + str(f) for f in FANOUTS),
    'wrong-height': ('wrong_height',),
    'height-body': ('changed_height_body',),
}
NEGATIVES = {
    'wrong-height': 'NEGATIVE_SHAPE_WRONG_HEIGHT',
    'height-body': 'NEGATIVE_SHAPE_CHANGED_HEIGHT_BODY',
}
CREUSOT_SUITES = ('distribution', 'remainder', 'occupancy', 'separators', 'erasure')
EXPECTED = {name + '/proof.json': 'vc_' + name for name in
            ('checked', 'sum_with_separators', 'reachable_cases')}
SCOPE = ('native64; exact actual bounds/height with all15 production even fanouts4..32 and arbitrary u64 count; '
         'separate strict-erasure child_sizes specialization exposing its initial bounds tuple as parameters, '
         'remaining complete production scalar/map/collect/Vec body unchanged; compatible root/nonroot child bounds supplied; '
         'pinned std u128 div_ceil and iterator/Vec laws; no automatic cross-verifier import, complete build/Drain/value/codec '
         'ownership, allocator, Wasm or IC theorem')
SIGNATURE = 'fn child_sizes(fanout: usize, height: usize, count: u64, root: bool) -> std::vec::Vec<u64>'
SPECIALIZED = 'fn sizes(fanout: usize, count: u64, root: bool, min_child: u128, max_child: u128) -> std::vec::Vec<u64>'
BOUND_LINE = '    let (min_child, max_child) = bounds(fanout, height - 1);\n'


def pin():
    return tomllib.loads(PIN.read_text())


def digest(value):
    return hashlib.sha256(value.encode()).hexdigest()


def source_items():
    cfg = pin()
    source = PRODUCT.read_text()
    kani.require(digest(source) == cfg['product_sha256'] and kani.sha(CAPACITY) == cfg['capacity_sha256'],
                 'Migration shape production source changed')
    items = {name: complete_item(source, 'fn ' + name + '(') for name in ('bounds', 'height', 'child_sizes')}
    kani.require({name: digest(item) for name, item in items.items()} == cfg['fragments'],
                 'Migration shape selected source changed')
    return items


def specialized_source():
    original = source_items()['child_sizes']
    kani.require(original.count(SIGNATURE) == original.count(BOUND_LINE) == 1,
                 'Migration shape specialization anchors changed')
    selected = original.replace(SIGNATURE, SPECIALIZED).replace(BOUND_LINE, '')
    restored = selected.replace(SPECIALIZED, SIGNATURE).replace('{\n', '{\n' + BOUND_LINE, 1)
    kani.require(restored == original, 'Migration shape specialization was not reversible')
    return selected


def inputs():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir()
               if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([PRODUCT, CAPACITY, *helpers, *sorted(PROOFS.iterdir()),
                              *[creusot.PROOF_DIR / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]))


def snapshot():
    paths = inputs()
    kani.require(all(run_receipt.regular(path) for path in paths), 'Migration shape source must be regular files')
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def audit_proofs():
    cfg = pin()
    for path in PROOFS.iterdir():
        if path.is_file():
            kani.require(kani.sha(path) == cfg['proof_files'][path.name], 'Migration shape proof changed without pin review')
            if path.name != 'stdlib.rs':
                code = '\n'.join(line for line in path.read_text().splitlines() if not line.lstrip().startswith('//'))
                kani.require(not re.search(r'\b(?:trusted|ignore|assume|conjure|external_body|extern_spec)\b', code),
                             'Migration shape unchecked proof helper')
    source = (PROOFS / 'height.rs').read_text()
    cases = [(int(a), int(b), int(c)) for a, b, c in re.findall(
        r'fn fanout_(\d+)\(\) \{ check_height\((\d+), (\d+)\); \}', source)]
    expected = []
    for fanout in FANOUTS:
        height = 0
        while fanout ** (height + 1) - 1 < 2 ** 64 - 1:
            height += 1
        expected.append((fanout, fanout, height))
    kani.require(cases == expected, 'Migration shape fanout/height case coverage changed')
    kani.require(kani.sha(PROOFS / 'stdlib.rs') == cfg['stdlib_sha256'], 'Migration shape standard leaf changed')


def sources(suite):
    audit_proofs()
    items = source_items()
    if suite in KANI_SUITES:
        height = items['height']
        if suite == 'height-body':
            kani.require(height.count('height += 1;') == 1, 'Height mutation anchor changed')
            height = height.replace('height += 1;', 'height += 2;')
        main = ('#![allow(dead_code,unexpected_cfgs)]\n' + items['bounds'] + '\n' + height +
                '\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(PROOFS / 'height.rs')) + '); }\nfn main(){}\n')
        return {'main.rs': main.encode()}
    kani.require(suite in CREUSOT_SUITES, 'Unknown migration shape suite')
    target = specialized_source()
    attrs = (PROOFS / 'vector.attrs').read_text()
    if suite == 'remainder':
        attrs += '#[ensures(fanout == 4usize && count == 4u64 && root && min_child == 1u128 && max_child == 3u128 ==> result@[0]@ == 1)]\n'
    if suite == 'occupancy':
        attrs += '#[ensures(fanout == 4usize && count == 4u64 && root && min_child == 1u128 && max_child == 3u128 ==> result@.len() < 2)]\n'
    checked = target.replace('fn sizes(', 'pub fn checked(', 1)
    if suite == 'erasure':
        old = 'base + u64::from((index as u64) < extra)'
        kani.require(checked.count(old) == 1, 'Remainder mutation anchor changed')
        checked = checked.replace(old, 'base + u64::from((index as u64) <= extra)')
    client = (PROOFS / 'clients.rs').read_text()
    if suite == 'separators':
        client = client.replace('#[ensures(result@ == count@)]', '#[ensures(result@ == count@)]\n#[ensures(fanout == 4usize && count == 4u64 && root && min_child == 1u128 && max_child == 3u128 ==> result@ == count@ + 1)]')
    root = ('#![allow(dead_code,unused_imports)]\n#![deny(creusot::contractless_external_function)]\n'
            '#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\n'
            'use creusot_std::prelude::*;\n#[trusted]\n' + target + '\nmod proof;\n')
    proof = ('use super::*;\n#[path="stdlib.rs"] mod stdlib;\n' + attrs + checked + '\n' + client)
    return {'src/lib.rs': root.encode(), 'src/proof.rs': proof.encode(),
            'src/stdlib.rs': (PROOFS / 'stdlib.rs').read_bytes(),
            **{n: (creusot.PROOF_DIR / n).read_bytes() for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')}}


def stage(output, suite):
    files = sources(suite)
    for name, data in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    return {name: kani.sha(output / name) for name in files}


def verify_stage(output, suite):
    kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
                     for name, data in sources(suite).items()), 'Migration shape canonical stage changed')


def manifest(suite):
    cfg = pin()
    kani.require(suite in KANI_SUITES, 'Unknown migration-shape semantic population')
    declarations = {}
    for action, names in KANI_SUITES.items():
        selectors = ['migration-shape/height.rs::' + ('check_height' if action == 'height' else names[0])]
        declarations['migration-shape-' + action] = {'proofs::' + n: selectors for n in names}
    return {'files': {'migration-shape/height.rs': cfg['proof_files']['height.rs']},
            'suites': declarations}


def register(suite):
    key = 'migration-shape-' + suite
    kani.EXPECTED_HARNESSES[key] = {'proofs::' + n for n in KANI_SUITES[suite]}
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    return key


def directory(suite):
    result = kani.TEMP / ('migration-shape-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                         + '-' + suite + '-' + uuid.uuid4().hex[:8])
    result.mkdir()
    return result


def kani_command(output, suite):
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target', '-Z', 'unstable-options',
            '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json', '--jobs', '1', '--output-format', 'terse']
    for name in KANI_SUITES[suite]:
        argv += ['--harness', 'proofs::' + name]
    return list(map(str, argv))


def inventory(output, *, scratch=None):
    original = output / 'verif/page_pool_creusot_rlib'
    root = original
    printed = output / 'goal-inventory'
    if scratch is not None:
        # The shared printer deliberately requires a report-free translation.
        # Copy the sealed original raw inputs byte-for-byte; never touch its
        # reports, translations or its original pre-search inventory.
        root = Path(scratch) / 'translation'
        printed = Path(scratch) / 'printed'
        originals = {path.relative_to(original): path for path in original.rglob('*')
                     if path.is_file() and path.suffix in ('.coma', '.why', '.mlw')}
        kani.require(originals and all(run_receipt.regular(path) for path in originals.values()),
                     'Migration audit raw translation missing or symlinked')
        for relative, source in originals.items():
            target = root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(source.read_bytes())
        kani.require(all((root / relative).read_bytes() == source.read_bytes()
                         for relative, source in originals.items()), 'Migration raw translation copy changed')
    return creusot_report.goal_inventory(root / 'proof', EXPECTED, creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=creusot.environment(output), output_dir=printed, translation_root=root)


def process(output, label, argv, env):
    argv = list(map(str, argv))
    with (output / (label + '.log')).open('w') as log:
        child = subprocess.run(argv, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    record = {'command': argv, 'returncode': child.returncode}
    (output / (label + '-process.json')).write_text(json.dumps(record, indent=2) + '\n')
    return child.returncode


def creusot_commands():
    binary = creusot.TOOL / 'bin/cargo-creusot'
    return ([binary, 'creusot', '--erasure-check=error', '--only=coma', '--', '--locked', '--offline'],
            [binary, 'creusot', '--only=prove', '-j', '4', 'proof', '--', '--locked', '--offline'])


def validate_creusot(output, suite, code, obligations):
    log = (output / 'prove.log').read_text()
    if suite == 'distribution':
        creusot.require_no_fatal_diagnostics(log, ())
        kani.require(code == 0, 'Migration distribution proof failed')
        return creusot_report.validate_directory(output / 'verif/page_pool_creusot_rlib/proof', obligations, EXPECTED)
    target = 'sum_with_separators' if suite == 'separators' else 'checked'
    creusot.require_logical_rejection(log, code, 'vc_' + target)
    return creusot_report.validate_negative_directory(output / 'verif/page_pool_creusot_rlib/proof', obligations,
                                                      EXPECTED, target + '/proof.json')


ENVIRONMENT_KEYS = ('PATH', 'RUSTC', 'CARGO', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN',
                    'RUSTUP_AUTO_INSTALL', 'CARGO_HOME', 'CARGO_TARGET_DIR', 'XDG_CACHE_HOME',
                    'XDG_CONFIG_HOME', 'LD_LIBRARY_PATH', 'LD_PRELOAD', 'WHY3CONFIG', 'WHY3_CONFIG')


def environment(suite, output):
    if suite in KANI_SUITES:
        env = kani.environment()
        env.update(CARGO_HOME=str(output / 'cargo-home'), RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)')
        return env
    return creusot.environment(output)


def environment_identity(env):
    return {key: env.get(key) for key in ENVIRONMENT_KEYS}


def run(suite):
    run_receipt.checkout(ROOT)
    before = snapshot()
    output = directory(suite)
    staged = stage(output, suite)
    if suite in KANI_SUITES:
        key = register(suite)
        declared = manifest(suite)
        expected = kani.EXPECTED_HARNESSES[key]
        kani_obligations.required(key, expected, manifest=declared)
        tool = kani.kani_install.capture(kani.TEMP)
        argv = kani_command(output, suite)
    else:
        creusot.validate_source()
        tool = creusot.validate_binaries()
        argv, prove = creusot_commands()
    env = environment(suite, output)
    invocation = environment_identity(env)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': tool,
        'scope': SCOPE, 'suite': suite, 'command': list(map(str, argv)), 'environment': invocation})

    def unchanged():
        receipt.verify()
        kani.require(snapshot() == before, 'Migration shape source closure changed')
        verify_stage(output, suite)
        kani.require(environment_identity(env) == invocation == environment_identity(environment(suite, output)),
                     'Migration shape invocation environment changed')
        if suite in KANI_SUITES:
            kani.kani_install.verify(tool, kani.TEMP)
        else:
            creusot.validate_source()
            kani.require(tool == creusot.validate_binaries(), 'Migration shape tools changed')

    print('Migration shape', suite, output, flush=True)
    code = process(output, 'run', argv, env)
    unchanged()
    if suite in KANI_SUITES:
        summary = kani.validate_run(output, key, code, manifest=declared)
    elif suite == 'erasure':
        creusot.require_erasure_rejection((output / 'run.log').read_text(), code, 'proof::checked')
        summary = {'status': 'EXPECTED_STRICT_ERASURE_REJECTION'}
    else:
        creusot.require_no_fatal_diagnostics((output / 'run.log').read_text(), ())
        kani.require(code == 0, 'Migration distribution translation failed')
        obligations = inventory(output)
        unchanged()
        code = process(output, 'prove', prove, env)
        unchanged()
        obligations.verify()
        summary = validate_creusot(output, suite, code, obligations)
    unchanged()
    seal = checkpoint_seal.capture(output, kind='migration-shape', qualification={'suite': suite, 'actual_exit': code, 'summary': summary})
    result = {'suite': suite, 'output': str(output), 'seal_sha256': seal, 'summary': summary}
    print(json.dumps(result), flush=True)
    return result


def body_control():
    run_receipt.checkout(ROOT)
    before = snapshot()
    output = directory('body-binding')
    staged = stage(output, 'distribution')
    path = output / 'src/lib.rs'
    original = path.read_text()
    kani.require(original.count('payload % children as u64') == 1, 'Body-binding anchor changed')
    path.write_text(original.replace('payload % children as u64', 'payload / children as u64'))
    staged['src/lib.rs'] = kani.sha(path)
    tool = creusot.validate_binaries()
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'binaries': tool, 'suite': 'body-binding', 'scope': SCOPE})
    try:
        verify_stage(output, 'distribution')
    except RuntimeError as error:
        kani.require(str(error) == 'Migration shape canonical stage changed', 'Unrelated canonical body rejection')
    else:
        raise RuntimeError('Changed migration distribution source was admitted')
    receipt.verify()
    kani.require(snapshot() == before, 'Body-control source changed')
    seal = checkpoint_seal.capture(output, kind='migration-shape', qualification={'suite': 'body-binding', 'status': 'EXPECTED_CANONICAL_BODY_REJECTION'})
    result = {'suite': 'body-binding', 'output': str(output), 'seal_sha256': seal}
    print(json.dumps(result), flush=True)
    return result


def audit(output, seal):
    output = Path(output)
    data = json.loads((output / 'inputs.json').read_text())
    suite = data['suite']
    identity = run_receipt.checkout(ROOT)
    kani.require(data['factory'] == identity['factory'] and data['sdk'] == identity['sdk'] and data['sources'] == snapshot(),
                 'Migration shape audit source identity changed')
    record = checkpoint_seal.verify(output, seal, factory=identity['factory'], sdk=identity['sdk'], tools=data['binaries'])
    if suite == 'body-binding':
        expected = sources('distribution')
        expected['src/lib.rs'] = expected['src/lib.rs'].replace(b'payload % children as u64', b'payload / children as u64')
        kani.require(all(run_receipt.regular(output / n) and (output / n).read_bytes() == b for n, b in expected.items()),
                     'Body control artifact differs')
        kani.require(record['qualification'] == {'suite': suite, 'status': 'EXPECTED_CANONICAL_BODY_REJECTION'}, 'Wrong body-control seal')
        kani.require(data['binaries'] == creusot.validate_binaries(), 'Body control tool drift')
    else:
        verify_stage(output, suite)
        child = json.loads((output / 'run-process.json').read_text())
        kani.require(data['command'] == child['command']
                     and data['environment'] == environment_identity(environment(suite, output)),
                     'Audited invocation identity changed')
        if suite in KANI_SUITES:
            kani.kani_install.verify(data['binaries'], kani.TEMP)
            kani.require(child['command'] == kani_command(output, suite), 'Kani command changed')
            key = register(suite)
            summary = kani.validate_run(output, key, child['returncode'], manifest=manifest(suite))
            code = child['returncode']
        else:
            creusot.validate_source()
            kani.require(data['binaries'] == creusot.validate_binaries(), 'Creusot tool drift')
            translate, prove = creusot_commands()
            kani.require(child['command'] == list(map(str, translate)), 'Translation command changed')
            if suite == 'erasure':
                creusot.require_erasure_rejection((output / 'run.log').read_text(), child['returncode'], 'proof::checked')
                summary = {'status': 'EXPECTED_STRICT_ERASURE_REJECTION'}
                code = child['returncode']
            else:
                kani.require(child['returncode'] == 0, 'Translation exit changed')
                creusot.require_no_fatal_diagnostics((output / 'run.log').read_text(), ())
                final = json.loads((output / 'prove-process.json').read_text())
                kani.require(final['command'] == list(map(str, prove)), 'Proof command changed')
                with tempfile.TemporaryDirectory(dir=kani.TEMP) as scratch:
                    obligations = inventory(output, scratch=Path(scratch))
                    summary = validate_creusot(output, suite, final['returncode'], obligations)
                    obligations.verify()
                code = final['returncode']
        kani.require(record['qualification'] == {'suite': suite, 'actual_exit': code, 'summary': summary}, 'Qualification seal differs')
    kani.require(data['sources'] == snapshot() and identity == run_receipt.checkout(ROOT), 'Audit inputs changed')
    checkpoint_seal.verify(output, seal, factory=identity['factory'], sdk=identity['sdk'], tools=data['binaries'])
    print('MIGRATION_SHAPE_AUDIT_PASS', suite, output, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('all', 'audit', 'body-binding', *KANI_SUITES, *CREUSOT_SUITES), nargs='?', default='all')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--seal-sha256')
    args = parser.parse_args()
    with (kani.TEMP / '.migration-shape.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.action == 'audit':
            kani.require(args.output is not None and args.seal_sha256 is not None, 'Original output/seal required')
            audit(args.output, args.seal_sha256)
        elif args.action == 'all':
            results = [run(suite) for suite in (*KANI_SUITES, *CREUSOT_SUITES)]
            results.append(body_control())
            print('MIGRATION_SHAPE_COHORT', json.dumps(results), flush=True)
        elif args.action == 'body-binding':
            body_control()
        else:
            run(args.action)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, ValueError, KeyError, OSError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Migration shape refused:', error, file=sys.stderr)
        sys.exit(1)
