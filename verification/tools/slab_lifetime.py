#!/usr/bin/env python3
"""Fresh actual Slab initialization and local exclusive span lifetime."""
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

import kani
import kani_obligations
import native_witness
import run_receipt
import slab_allocation_fragment
import slab_release_fragment

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/slab-lifetime'
PIN_PATH = Path(__file__).with_suffix('.toml')
PRODUCT = kani.PLATFORM / 'transient.rs'
SUITES = {
    'positive': ('harnesses.rs', ('heap_fresh_span_lifetime', 'hinted_fresh_span_lifetime')),
    'wrong-origin': ('negative.rs', ('wrong_origin',)),
    'neighbor': ('negative.rs', ('changed_neighbor',)),
    'duplicate-return': ('negative.rs', ('duplicate_return',)),
}
NEGATIVES = {
    'wrong-origin': 'NEGATIVE_CONTROL_SLAB_LIFETIME_WRONG_ORIGIN',
    'neighbor': 'NEGATIVE_CONTROL_SLAB_LIFETIME_CHANGED_NEIGHBOR',
    'duplicate-return': 'NEGATIVE_CONTROL_SLAB_LIFETIME_DUPLICATE_RETURN',
}
BODY_CONTROLS = ('header-body', 'allocation-body', 'release-body')
SCOPE = ('native64 little-endian, actual 32-byte Slab initialization from one fresh owned aligned256-byte '
         'MaybeUninit span; actual class0 capacity28/stride8; ordinary and all hinted domains; first issued '
         'one-byte allocation and last-live selected release/list bodies; checked consuming local span-resource '
         'seam, NOT actual buddy/provider release; fixed one-allocation history and supplied exclusive span; '
         'no escaping ticket, no arbitrary histories, no Wasm or universal Rust provenance theorem')


def pin():
    return tomllib.loads(PIN_PATH.read_text())


def fragments(source):
    """Select exact contiguous production expressions, retaining all branches."""
    cfg = pin()
    kani.require(hashlib.sha256(source).hexdigest() == cfg['product_sha256'],
                 'Strict source correspondence: complete production body changed')
    allocate = slab_allocation_fragment.between(source, b'    pub unsafe fn allocate(', b'    /// `pointer` and `layout`')
    initialize = slab_allocation_fragment.between(allocate, b'                unsafe {\n                    slab.write(Slab {',
                                                     b'            let stride = stride(class);')
    kani.require(initialize.endswith(b'            }\n'), 'New-slab enclosing branch changed')
    # Only the closing brace of `if slab.is_null()` is outside this selected
    # expression. The actual unsafe initializer and link call remain unchanged.
    initialize = initialize[:-len(b'            }\n')]
    allocate_tail = slab_allocation_fragment.between(allocate, b'            let stride = stride(class);',
                                          b'        } else {\n            let Some((count, alignment))')
    kani.require(allocate_tail.endswith(b'            }\n'), 'Small allocation unsafe boundary changed')
    lists = slab_allocation_fragment.between(source, b'    unsafe fn link_slab(', b'    unsafe fn acquire_span(')
    release_wrapper, release_receipt = slab_release_fragment.stage(source, receiver='AllocatorHeap')
    selected_release = slab_allocation_fragment.between(release_wrapper, b'            unsafe {', b'    }\n}\n')
    pieces = {'initializer': initialize, 'allocation_tail': allocate_tail, 'slab_lists': lists,
              'small_release': selected_release}
    kani.require({name: hashlib.sha256(data).hexdigest() for name, data in pieces.items()} == cfg['fragments'],
                 'Strict source correspondence: selected expression changed')
    impl = b"\nimpl<'a, const B: usize, const P: usize> SpanHeap<'a, B, P> {\n"
    output = impl + lists
    output += (b'    unsafe fn proof_new_span(&mut self, slab: *mut Slab, class: usize, domain: usize) -> *mut u8 {\n'
               + initialize + allocate_tail + b'    }\n')
    output += (b'    unsafe fn proof_small_release(&mut self, source: &mut impl PageSource, pointer:*mut u8, '
               b'slab:*mut Slab, class:usize) {\n' + selected_release + b'    }\n}\n')
    receipt = {name: {'sha256': hashlib.sha256(data).hexdigest(), 'bytes': len(data)} for name, data in pieces.items()}
    return output, receipt


def inputs():
    return list(dict.fromkeys([PRODUCT, kani.PLATFORM / 'allocation.rs', *sorted(PROOFS.glob('*.rs')),
        Path(__file__), PIN_PATH, Path(__file__).with_name('test_slab_lifetime.py'),
        Path(slab_allocation_fragment.__file__), Path(slab_release_fragment.__file__),
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'), *kani_obligations.INPUTS,
        *kani.kani_install.INPUTS, Path(run_receipt.__file__), *native_witness.INPUTS,
        Path(native_witness.creusot.__file__), Path(native_witness.creusot.__file__).with_suffix('.toml')]))


def snapshot():
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in inputs()}


def stage(output, suite='positive', *, double=False, native=False):
    original = PRODUCT.read_bytes()
    wrapped, correspondence = fragments(original)
    owned = PROOFS / 'owned.rs'
    if native:
        tail = ('\npub mod native { include!(' + json.dumps(str(PROOFS / 'native.rs')) + '); }\n').encode()
    else:
        tail = ('\nmod proofs { include!(' + json.dumps(str(owned)) + ');\n').encode() + wrapped
        tail += ('include!(' + json.dumps(str(PROOFS / ('double_release.rs' if double else SUITES[suite][0]))) + '); }\n').encode()
    (output / 'transient.rs').write_bytes(original + tail)
    (output / 'main.rs').write_text('extern crate core;\n#[path=' + json.dumps(str(kani.PLATFORM / 'allocation.rs'))
        + '] mod allocation;\nmod transient;\nfn main() {' + ('transient::native::run();' if native else '') + '}\n')
    return original, tail, correspondence, {name: kani.sha(output / name) for name in ('main.rs', 'transient.rs')}


def manifest(suite):
    cfg = pin()
    result = {'files': cfg['files'], 'suites': {}}
    path, names = SUITES[suite]
    # Reviewed complete call closure: every reachable authored assert/cover is
    # inventoried before running Kani; expected obligations never come from JSON.
    shared = ['slab-lifetime/owned.rs::' + name for name in cfg['reachable']]
    result['suites']['slab-lifetime-' + suite] = {
        'transient::proofs::' + name: shared + ['slab-lifetime/' + path + '::' + name] for name in names}
    return result


def validate(output, suite, code):
    key = 'slab-lifetime-' + suite
    kani.EXPECTED_HARNESSES[key] = {'transient::proofs::' + name for name in SUITES[suite][1]}
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[key] = NEGATIVES[suite]
    return kani.validate_run(output, key, code, manifest=manifest(suite))


def new_output(action):
    output = kani.TEMP / ('slab-lifetime-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                          + '-' + action + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def qualify(suite):
    before = snapshot()
    tool = kani.kani_install.capture(kani.TEMP)
    obligations = manifest(suite)
    key = 'slab-lifetime-' + suite
    expected = {'transient::proofs::' + name for name in SUITES[suite][1]}
    kani_obligations.required(key, expected, manifest=obligations)
    output = new_output(suite)
    original, tail, correspondence, staged = stage(output, suite)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'tool': tool,
        'source_correspondence': correspondence, 'exactProductionPrefixBytes': len(original),
        'target': kani.PIN['target'], 'scope': SCOPE, 'suite': suite, 'independent_obligations': obligations})
    def verify():
        receipt.verify()
        kani.require(before == snapshot(), 'Slab lifetime input closure changed')
        kani.require((output / 'transient.rs').read_bytes() == original + tail, 'Exact product prefix/body changed')
        kani.kani_install.verify(tool, kani.TEMP)
    verify()
    env = kani.environment()
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', '90s', '--export-json', output / 'result.json',
            '--jobs', '1', '--output-format', 'terse']
    if suite != 'positive':
        argv += ['--harness', 'transient::proofs::' + SUITES[suite][1][0]]
    print('Slab lifetime', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    summary = validate(output, suite, proc.returncode)
    result = {'suite': suite, 'actual_exit': proc.returncode, 'summary': summary,
              'files': {name: kani.sha(output / name) for name in ('inputs.json', 'result.json', 'run.log')},
              'output': str(output)}
    (output / 'accepted.json').write_text(json.dumps(result, indent=2) + '\n')
    verify()
    print(json.dumps(result), flush=True)
    return result


def mutated_body(name):
    source = PRODUCT.read_bytes()
    old, new = {
        'header-body': (b'reserved: [0; SLAB_RESERVED]', b'reserved: [1; SLAB_RESERVED]'),
        'allocation-body': (b'(*slab).bump += 1;', b'(*slab).bump += 2;'),
        'release-body': (b'(*slab).live -= 1;', b'(*slab).live -= 2;'),
    }[name]
    kani.require(source.count(old) == 1, 'Body-control anchor ambiguous')
    return source.replace(old, new)


def body_control(name):
    output = new_output(name)
    before = snapshot()
    changed = mutated_body(name)
    (output / 'mutated.rs').write_bytes(changed)
    staged = {'mutated.rs': kani.sha(output / 'mutated.rs')}
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'scope': SCOPE,
        'control': name, 'kind': 'strict source correspondence child process'})
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run([sys.executable, str(Path(__file__)), '--probe-body', name],
            cwd=ROOT, env={**os.environ, 'PYTHONDONTWRITEBYTECODE': '1', 'RUSTUP_AUTO_INSTALL': '0'},
            stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(before == snapshot(), 'Body-control sources changed')
    reason = 'Slab lifetime refused: Strict source correspondence: complete production body changed\n'
    kani.require(proc.returncode == 1 and (output / 'run.log').read_text() == reason, 'Wrong body refusal')
    result = {'control': name, 'actual_exit': proc.returncode, 'output': str(output),
              'files': {n: kani.sha(output/n) for n in ('inputs.json', 'mutated.rs', 'run.log')}}
    (output / 'accepted.json').write_text(json.dumps(result, indent=2) + '\n')
    print(name, 'expected strict correspondence rejection', output, flush=True)
    return result


def native(double=False):
    before = snapshot()
    compiler = native_witness.compiler_identity()
    output = new_output('double-release' if double else 'native')
    original, tail, correspondence, staged = stage(output, double=double, native=not double)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'compiler': compiler,
        'target': kani.PIN['target'], 'source_correspondence': correspondence, 'scope': SCOPE,
        'kind': 'moved-ticket compiler negative' if double else 'complete unchanged production native finite witness'})
    def verify():
        receipt.verify()
        kani.require(before == snapshot() and compiler == native_witness.compiler_identity(), 'Native inputs changed')
        kani.require((output / 'transient.rs').read_bytes() == original + tail, 'Native full-source stage changed')
    verify()
    executable = Path(compiler['path'])
    env = native_witness.environment(executable)
    argv = [str(executable), '--edition=2024', '--target', kani.PIN['target'], '-Cpanic=unwind',
            str(output / 'main.rs'), '-o', str(output / 'witness')]
    with (output / 'compile.log').open('w') as log:
        proc = subprocess.run(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    if double:
        text = (output / 'compile.log').read_text()
        kani.require(proc.returncode == 1 and text.count('error[E0382]: use of moved value: `allocation`') == 1
            and text.count('error[') == 1 and 'allocation.release();' in text, 'Double release did not fail solely at move')
        code = None
    else:
        kani.require(proc.returncode == 0, 'Actual-source native compilation failed')
        artifact = kani.sha(output / 'witness')
        with (output / 'run.log').open('w') as log:
            ran = subprocess.run([str(output / 'witness')], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=30)
        kani.require(ran.returncode == 0 and (output / 'run.log').read_text() == 'SLAB_LIFETIME_ACTUAL_NATIVE_OK\n',
                     'Actual-source native return witness failed')
        kani.require(artifact == kani.sha(output / 'witness'), 'Native artifact changed')
        code = ran.returncode
    verify()
    record = {'output': str(output), 'compile_exit': proc.returncode, 'run_exit': code,
              'files': {p.name: kani.sha(p) for p in output.iterdir() if p.is_file()}}
    (output / 'accepted.json').write_text(json.dumps(record, indent=2) + '\n')
    print(json.dumps(record), flush=True)
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', nargs='?', default='all', choices=('all', *SUITES, *BODY_CONTROLS, 'double-release', 'native'))
    parser.add_argument('--probe-body', choices=BODY_CONTROLS, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.probe_body:
        fragments(mutated_body(args.probe_body))
        raise RuntimeError('Body mutation admitted')
    run_receipt.checkout(ROOT)
    with (kani.TEMP / '.slab-lifetime.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        results = []
        for action in (*SUITES, *BODY_CONTROLS, 'double-release', 'native') if args.action == 'all' else (args.action,):
            results.append(qualify(action) if action in SUITES else body_control(action) if action in BODY_CONTROLS
                           else native(action == 'double-release'))
        print(json.dumps({'actual_driver_exit': 0, 'results': results}), flush=True)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.SubprocessError, BlockingIOError) as error:
        print('Slab lifetime refused:', error, file=sys.stderr)
        sys.exit(1)
