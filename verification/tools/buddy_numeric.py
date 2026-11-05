"""Explicit, freshly qualified divisor64 stdlib bridge for buddy contracts."""
from pathlib import Path
import json
import re

import creusot
import equality_bridge
import kani
import run_receipt
from verus import parse_report

ROOT = kani.ROOT
PRODUCT = kani.PLATFORM / 'transient.rs'
SPEC = ROOT / 'verification/proofs/allocator/creusot/numeric.rs'
MODEL = ROOT / 'verification/proofs/allocator/shared/ceil64.rs'
SUITES = ('buddy-ceil64', 'buddy-ceil64-negative', 'buddy-minimum', 'buddy-minimum-negative')
STAGED_FILES = ('main.rs', 'transient.rs')
INPUTS = [Path(__file__), SPEC, MODEL, Path(run_receipt.__file__),
          Path(__file__).with_name('verus.py'), Path(__file__).with_name('verus.toml'),
          *[ROOT / 'verification/proofs/allocator/kani' / name for name in
            ('buddy_ceil64.rs', 'buddy_ceil64_negative.rs', 'buddy_minimum.rs', 'buddy_minimum_negative.rs')],
          PRODUCT, kani.PLATFORM / 'allocation.rs', Path(kani.__file__),
          Path(kani.__file__).with_suffix('.toml'), *kani.kani_obligations.INPUTS,
          *kani.kani_install.INPUTS, ROOT / 'cdk-rsx/ver1/rust-toolchain.toml']
EXPECTED_SPEC = '''//! Explicit denominator64 numeric stdlib leaf, refreshed by native Kani producer.
use creusot_std::prelude::*;

extern_spec! {
    impl usize {
        #[check(terminates)]
        #[requires(rhs == 64usize)]
        #[ensures(result@ == (self@ + 63) / 64)]
        #[ensures(self <= 256usize ==> result <= 4usize)]
        fn div_ceil(self, rhs: usize) -> usize;
    }
}

// Existing library ordering has no termination qualification on this method.
// Fresh native proofs gate the exact usize-only functional/termination leaf.
#[trusted]
#[check(terminates)]
#[erasure(<usize as Ord>::min)]
#[ensures(result == if left <= right { left } else { right })]
pub(super) fn minimum(left: usize, right: usize) -> usize { left.min(right) }'''


def compact(source):
    return re.sub(r'\s+', '', re.sub(r'//[^\n]*', '', source))


def audit():
    kani.require(compact(SPEC.read_text()) == compact(EXPECTED_SPEC), 'Unreviewed buddy numeric contract')
    kani.require(compact(MODEL.read_text()) == compact('pub(crate) fn ceil64(value: usize) -> usize { value.div_ceil(64) }'),
                 'Numeric target changed')
    body = PRODUCT.read_text()
    kani.require(body.count('let count = (CELLS >> order).div_ceil(64);') == 1,
                 'Actual buddy stdlib divisor64 call changed')
    kani.require(kani.PIN['target'] == creusot.PIN['target'] == 'x86_64-unknown-linux-gnu',
                 'Numeric bridge target mismatch')


def snapshot(paths):
    return {str(p.relative_to(ROOT)): kani.sha(p) for p in dict.fromkeys(paths)}


def producer_paths(suite):
    proofs = ROOT / 'verification/proofs/allocator/kani'
    if suite in ('buddy-iteration', 'buddy-iteration-negative'):
        import buddy_induction
        proof = proofs / ('buddy_iteration_negative.rs' if suite.endswith('-negative') else 'buddy_iteration.rs')
        paths = [PRODUCT, kani.PLATFORM / 'allocation.rs', proof, proofs / 'buddy_support.rs',
                 MODEL.parent / 'coverage.rs', Path(buddy_induction.__file__), Path(run_receipt.__file__),
                 Path(__file__).with_name('buddy_fragments.py')]
    else:
        kani.require(suite in (*SUITES, 'buddy', 'buddy-negative'), 'Unknown numeric/bitmap producer')
        paths = [kani.PLATFORM / 'allocation.rs', PRODUCT, proofs / kani.SUITES[suite][0]]
        if suite in ('buddy', 'buddy-negative'):
            paths.append(proofs / 'buddy_support.rs')
        if suite in ('buddy-ceil64', 'buddy-ceil64-negative'):
            paths.append(MODEL)
    return [*paths, Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
            *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]


def producer_staging(suite):
    original = PRODUCT.read_bytes()
    wrapper, fragment = b'', None
    if suite in ('buddy-iteration', 'buddy-iteration-negative'):
        import buddy_induction
        wrapper, fragment = buddy_induction.stage(original)
        filename = 'buddy_iteration_negative.rs' if suite.endswith('-negative') else 'buddy_iteration.rs'
    else:
        filename = kani.SUITES[suite][0]
    proof = ROOT / 'verification/proofs/allocator/kani' / filename
    tail = wrapper + ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
    main = ('extern crate core;\n#[path=' + json.dumps(str(kani.PLATFORM / 'allocation.rs'))
            + '] mod allocation;\nmod transient;\nfn main() {}\n').encode()
    return {'main.rs': main, 'transient.rs': original + tail}, fragment


def is_digest(value):
    return type(value) is str and re.fullmatch(r'[0-9a-f]{64}', value) is not None


def verify(ticket, output, paths, *, suites=SUITES, auditor=audit):
    auditor()
    kani.require(type(ticket) is dict and set(ticket) == {'consumer', 'sources', 'producers', 'toolIdentity', 'compilers'},
                 'Incomplete numeric qualification')
    kani.require(ticket['consumer'] == str(output) and ticket['sources'] == snapshot(paths), 'Changed numeric consumer/input identity')
    kani.kani_install.verify(ticket['toolIdentity'], kani.TEMP)
    kani.require(type(ticket['producers']) is dict and set(ticket['producers']) == set(suites), 'Missing numeric producer/control')
    factory = kani.git(ROOT, 'rev-parse', 'HEAD')
    sdk = kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK must be clean')
    for suite, record in ticket['producers'].items():
        kani.require(type(record) is dict and set(record) == {'output', 'exit_code', 'result_sha256',
                     'log_sha256', 'inputs_sha256', 'staged_sha256'} and type(record.get('output')) is str
                     and type(record.get('exit_code')) is int
                     and record['exit_code'] == int(suite.endswith('-negative'))
                     and all(is_digest(record[key]) for key in ('result_sha256', 'log_sha256', 'inputs_sha256'))
                     and type(record['staged_sha256']) is dict and set(record['staged_sha256']) == set(STAGED_FILES)
                     and all(is_digest(value) for value in record['staged_sha256'].values()),
                     'Incomplete numeric producer identity')
        location = Path(record['output'])
        runs = kani.TEMP / 'runs'
        kani.require(location.parent == runs and location.is_dir() and not location.is_symlink()
                     and runs.is_dir() and not runs.is_symlink(), 'Missing numeric producer')
        kani.require(all((location / name).is_file() and not (location / name).is_symlink()
                         for name in ('inputs.json', *STAGED_FILES)), 'Missing or symlinked numeric metadata/staged file')
        kani.require(kani.sha(location / 'inputs.json') == record['inputs_sha256'], 'Numeric producer metadata changed')
        kani.require(all(kani.sha(location / name) == record['staged_sha256'][name] for name in STAGED_FILES),
                     'Numeric staged source changed')
        staged, fragment = producer_staging(suite)
        kani.require(all((location / name).read_bytes() == staged[name] for name in STAGED_FILES),
                     'Numeric staged files differ from exact source/configuration')
        sources = snapshot(producer_paths(suite))
        kani.require(all(is_digest(digest) and ticket['sources'].get(name) == digest
                         for name, digest in sources.items()), 'Numeric producer/consumer source differs')
        expected = {'factory': factory, 'sdk': sdk, 'sdkStatus': '', 'sources': sources,
                    'toolIdentity': ticket['toolIdentity'], 'staged': record['staged_sha256']}
        if fragment is None:
            expected['exactProductionPrefixBytes'] = len(PRODUCT.read_bytes())
        else:
            expected.pop('sdkStatus')
            expected.update(factory_status='', sdk_status='', fragment=fragment,
                scope='native64, actual iteration in one-iteration loop receiver context; no whole-method claim')
        kani.require(parse_report((location / 'inputs.json').read_text()) == expected,
                     'Numeric producer metadata/source/configuration differs')
        kani.validate_run(location, suite, record['exit_code'], expected_report_sha256=record['result_sha256'],
                          expected_log_sha256=record['log_sha256'])
    kani.require(set(ticket['compilers']) == {'kani', 'creusot', 'production'}, 'Incomplete numeric compiler identities')
    expected_compilers = {'kani': kani.KANI / 'toolchain/bin/rustc', 'creusot': creusot.TOOL / 'bin/rustc',
                          'production': equality_bridge.production_compiler()}
    for name, identity in ticket['compilers'].items():
        kani.require(isinstance(identity, dict) and set(identity) == {'path', 'sha256'}
                     and identity['path'] == str(expected_compilers[name].resolve())
                     and Path(identity['path']).is_file() and kani.sha(Path(identity['path'])) == identity['sha256'],
                     'Numeric compiler changed')


def qualify(output, extra, *, inputs=INPUTS, suites=SUITES, auditor=audit, filename='numeric-bridge.json', producer=None):
    auditor()
    paths = list(dict.fromkeys([*inputs, *extra]))
    before = snapshot(paths)
    identity = kani.kani_install.capture(kani.TEMP)
    compilers = {'kani': kani.KANI / 'toolchain/bin/rustc', 'creusot': creusot.TOOL / 'bin/rustc',
                 'production': equality_bridge.production_compiler()}
    compilers = {name: {'path': str(path.resolve()), 'sha256': kani.sha(path)} for name, path in compilers.items()}
    producers = {suite: producer(suite) if producer is not None else kani.run(suite, 30) for suite in suites}
    ticket = {'consumer': str(output), 'sources': before, 'toolIdentity': identity,
              'producers': producers, 'compilers': compilers}
    verify(ticket, output, paths, suites=suites, auditor=auditor)
    (output / filename).write_text(json.dumps(ticket, indent=2) + '\n')
    return ticket, paths
