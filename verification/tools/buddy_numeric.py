"""Explicit, freshly qualified divisor64 stdlib bridge for buddy contracts."""
from pathlib import Path
import json
import re

import creusot
import equality_bridge
import kani

ROOT = kani.ROOT
PRODUCT = kani.PLATFORM / 'transient.rs'
SPEC = ROOT / 'verification/proofs/allocator/creusot/numeric.rs'
MODEL = ROOT / 'verification/proofs/allocator/shared/ceil64.rs'
SUITES = ('buddy-ceil64', 'buddy-ceil64-negative', 'buddy-minimum', 'buddy-minimum-negative')
INPUTS = [Path(__file__), SPEC, MODEL,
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


def verify(ticket, output, paths, *, suites=SUITES, auditor=audit):
    auditor()
    kani.require(set(ticket) == {'consumer', 'sources', 'producers', 'toolIdentity', 'compilers'}, 'Incomplete numeric qualification')
    kani.require(ticket['consumer'] == str(output) and ticket['sources'] == snapshot(paths), 'Changed numeric consumer/input identity')
    kani.kani_install.verify(ticket['toolIdentity'], kani.TEMP)
    kani.require(set(ticket['producers']) == set(suites), 'Missing numeric producer/control')
    for suite, record in ticket['producers'].items():
        kani.require(isinstance(record, dict) and isinstance(record.get('output'), str)
                     and type(record.get('exit_code')) is int
                     and record['exit_code'] == int(suite.endswith('-negative'))
                     and all(isinstance(record.get(key), str) and re.fullmatch(r'[0-9a-f]{64}', record[key])
                             for key in ('result_sha256', 'log_sha256', 'inputs_sha256', 'staged_sha256')),
                     'Incomplete numeric producer identity')
        location = Path(record['output'])
        kani.require(location.is_relative_to(kani.TEMP / 'runs') and location.is_dir(), 'Missing numeric producer')
        kani.require(kani.sha(location / 'inputs.json') == record['inputs_sha256'], 'Numeric producer metadata changed')
        kani.require(kani.sha(location / 'transient.rs') == record['staged_sha256'], 'Numeric staged source changed')
        kani.validate_run(location, suite, record['exit_code'], expected_report_sha256=record['result_sha256'],
                          expected_log_sha256=record['log_sha256'])
        meta = json.loads((location / 'inputs.json').read_text())
        kani.require(meta['toolIdentity'] == ticket['toolIdentity'], 'Changed numeric tool identity')
        kani.require(all(ticket['sources'].get(name) == digest for name, digest in meta['sources'].items()),
                     'Numeric producer/consumer source differs')
        kani.require((location / 'transient.rs').read_bytes().startswith(PRODUCT.read_bytes()), 'Numeric producer source prefix differs')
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
    producers = {suite: {**record,
                        'inputs_sha256': kani.sha(Path(record['output']) / 'inputs.json'),
                        'staged_sha256': kani.sha(Path(record['output']) / 'transient.rs')}
                 for suite, record in producers.items()}
    ticket = {'consumer': str(output), 'sources': before, 'toolIdentity': identity,
              'producers': producers, 'compilers': compilers}
    verify(ticket, output, paths, suites=suites, auditor=auditor)
    (output / filename).write_text(json.dumps(ticket, indent=2) + '\n')
    return ticket, paths
