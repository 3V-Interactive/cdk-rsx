#!/usr/bin/env python3
"""Qualify explicit native comparison/intrinsic imports; no cached approval."""
from pathlib import Path
import argparse
import fcntl
import json
import os
import re
import subprocess
import sys

import kani
from verus import parse_report

ROOT = kani.ROOT
PROOF_DIR = ROOT / 'verification/proofs/page-pool/creusot'
PRODUCT = kani.PLATFORM / 'memory/page_pool.rs'
TARGET = 'x86_64-unknown-linux-gnu'
LEAVES = ('owner_eq', 'owner_ne', 'run_eq', 'run_ne')
OPTION_LEAVES = ('option_run_eq', 'option_run_ne')
COUNT_LEAVES = ('count_ones', 'ceil32')
BRIDGE_SUITES = ('equality', 'equality-negative', 'option-equality', 'count-ones', 'count-ones-negative', 'ceil32', 'ceil32-negative')
STAGED_FILES = ('main.rs', 'page_pool.rs')
# A source change to a producer demands review of its oracle and assertions.
PRODUCERS = {
    'option_equality.rs': 'dba4a768ca35f42c94dd28466680455fab947914a785f5d155cf4adcd36845fa',
    'equality.rs': '8aea2d1505e3fc88382c13aa8357260e8c681a5a23996234496b3534830d4be0',
    'equality_negative.rs': 'c3b8624a33bf31e305712594f4fe0d0113436ad93f1aa13381789d3989d4e69f',
}
COUNT_PRODUCERS = {
    'verification/proofs/page-pool/kani/count_ones.rs': '93f10409c0b87924f8a9b421244084b0edf35038510be72361656ec14c420102',
    'verification/proofs/page-pool/kani/count_ones_negative.rs': 'fc0247c7bed66635be69a5a19d5c4b38800f75b37c73bcd2a10e7e9da4473ad0',
    'verification/proofs/page-pool/kani/ceil32.rs': 'd762a54f86da56898c852d78cd2546dc490f4998cae2e07d8fc1b76a468da5e2',
    'verification/proofs/page-pool/kani/ceil32_negative.rs': 'ddbc9d57172443567bbeba30e542764ca46162a1dbd7de4ddf5340c14f55ca1b',
    'verification/proofs/page-pool/shared/count_model.rs': '9f88dcfaf2d20bd679f45a18ea3a0ce81fc46ac76fed8f0e9d173b65b9641a92',
}
VERSIONS = {
    'kani': 'rustc 1.100.0-nightly (8925ea358 2026-08-20)',
    'creusot': 'rustc 1.99.0-nightly (11177f223 2026-08-02)',
    'production': 'rustc 1.101.0-nightly (7df81381d 2026-10-14)',
}


def require(value, message):
    if not value:
        raise RuntimeError('Equality bridge: ' + message)


def compact(source):
    return re.sub(r'\s+', '', source)


def brace_block(source, start):
    begin = source.index('{', start)
    cursor, depth = begin + 1, 1
    while depth:
        require(cursor < len(source), 'unclosed audited block')
        depth += (source[cursor] == '{') - (source[cursor] == '}')
        cursor += 1
    return source[begin:cursor]


def canonical_impl(expanded, ty):
    """Whitelist complete derive bodies, not a general Rust rewrite engine."""
    marker = 'impl ::core::cmp::PartialEq for ' + ty + ' {'
    require(expanded.count(marker) == 1, 'unexpected expanded ' + ty + ' impl set')
    body = compact(brace_block(expanded, expanded.index(marker)))
    # Self spelling changed between pinned rustc versions. Nothing else is renamed.
    body = body.replace('&Self', '&' + ty)
    if ty == 'Owner':
        direct = '{#[inline]fneq(&self,other:&Owner)->bool{::core::intrinsics::discriminant_value(self)==::core::intrinsics::discriminant_value(other)}}'
        lets = '{#[inline]fneq(&self,other:&Owner)->bool{let__self_discr=::core::intrinsics::discriminant_value(self);let__arg1_discr=::core::intrinsics::discriminant_value(other);__self_discr==__arg1_discr}}'
        # The only accepted inlining substitutes two single-use pure reads.
        require(body in (direct, lets), 'unreviewed Owner derive body')
        return direct
    direct = '{#[inline]fneq(&self,other:&Run)->bool{self.start==other.start&&self.count==other.count}}'
    require(body == direct, 'unreviewed Run derive body')
    return direct


def audit_source():
    original = compact(PRODUCT.read_text())
    for declaration in (
        '#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(u8)]pubenumOwner{Runtime=1,Store=2,Control=3,}',
        '#[derive(Clone,Copy,Debug,PartialEq,Eq)]pubstructRun{pubstart:usize,pubcount:usize,}',
    ):
        require(original.count(declaration) == 1, 'unreviewed comparison type declaration')
    for name, expected in PRODUCERS.items():
        require(kani.sha(ROOT / 'verification/proofs/page-pool/kani' / name) == expected,
                'unreviewed producer: ' + name)
    for name, expected in COUNT_PRODUCERS.items():
        require(kani.sha(ROOT / name) == expected, 'unreviewed counting producer: ' + name)
    audit_count_wrapper((PROOF_DIR / 'counting.rs').read_text())
    audit_wrappers((PROOF_DIR / 'equality.rs').read_text())
    audit_option_wrappers((PROOF_DIR / 'option_equality.rs').read_text())


def audit_wrappers(source):
    trusted = re.findall(r'#\[trusted\]', source)
    require(len(trusted) == 4, 'unexpected equality trusted-leaf count')
    blocks = []
    for ty, oracle in (('Owner', 'same_variant'), ('Run', 'same_fields')):
        for op in ('eq', 'ne'):
            name = ty.lower() + '_' + op
            expected = f'''#[trusted] #[check(terminates)]
                #[erasure(<{ty} as core::cmp::PartialEq>::{op})]
                #[ensures(result == {'!' if op == 'ne' else ''}{oracle}(*left, *right))]
                pub(super) fn {name}(left: &{ty}, right: &{ty}) -> bool {{
                    <{ty} as core::cmp::PartialEq>::{op}(left, right)
                }}'''
            require(compact(source).count(compact(expected)) == 1,
                    'comparison wrapper/contract differs from its qualified direct call: ' + name)
            blocks.append(expected)
    # No hidden additional attributes/preconditions/effects around these leaves.
    prefix = source[:source.index('#[logic(open(super))]')]
    prefix = re.sub(r'//[^\n]*', '', prefix)
    require(compact(prefix) == compact('use super::*;' + ''.join(blocks)),
            'unreviewed wrapper attributes or surrounding code')
    oracles = {
        'same_variant': '{match(left,right){(Owner::Runtime,Owner::Runtime)|(Owner::Store,Owner::Store)|(Owner::Control,Owner::Control)=>true,_=>false,}}',
        'same_fields': '{left.start==right.start&&left.count==right.count}',
    }
    for name, body in oracles.items():
        require(compact(brace_block(source, source.index('fn ' + name + '('))) == body,
                'oracle differs from reviewed Kani producer: ' + name)



def audit_option_wrappers(source):
    require(source.count('#[trusted]') == 2, 'unexpected Option comparison leaves')
    blocks = []
    for op in ('eq', 'ne'):
        expected = f'''#[trusted] #[check(terminates)]
            #[erasure(<Option<Run> as core::cmp::PartialEq>::{op})]
            #[ensures(result == {'!' if op == 'ne' else ''}same_option_fields(*left, *right))]
            pub(super) fn option_run_{op}(left: &Option<Run>, right: &Option<Run>) -> bool {{
                <Option<Run> as core::cmp::PartialEq>::{op}(left, right)
            }}'''
        blocks.append(expected)
    prefix = re.sub(r'//[^\n]*', '', source[:source.index('#[logic(open(super))]')])
    require(compact(prefix) == compact('use super::*; use super::equality::same_fields;' + ''.join(blocks)),
            'unreviewed Option wrapper signature/attributes/body')
    expected = '{match(left,right){(None,None)=>true,(Some(a),Some(b))=>same_fields(a,b),_=>false,}}'
    require(compact(brace_block(source, source.index('fn same_option_fields('))) == expected,
            'Option oracle differs from reviewed Kani producer')

def audit_count_wrapper(source):
    expected = """#[trusted] #[check(terminates)]
        #[erasure(u64::count_ones)]
        #[ensures(result@ == bit_population(word, 64))]
        pub(super) fn count_ones(word: u64) -> u32 { word.count_ones() }
        #[trusted] #[check(terminates)] #[erasure(usize::div_ceil)]
        #[requires(rhs == 32usize)]
        #[ensures(result@ == (value@ + 31) / 32)]
        pub(super) fn ceil32(value: usize, rhs: usize) -> usize { value.div_ceil(rhs) }"""
    prefix = re.sub(r'//[^\n]*', '', source[:source.index('#[logic(open(super))]')])
    require(compact(prefix) == compact('use super::*; use creusot_std::logic::ops::NthBitLogic;' + expected),
            'unreviewed count_ones wrapper signature/attributes/body')


def input_paths(extra=()):
    return [PRODUCT, Path(__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
            Path(__file__).with_name('verus.py'), Path(__file__).with_name('verus.toml'),
            *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS,
            ROOT / 'cdk-rsx/ver1/rust-toolchain.toml', PROOF_DIR / 'equality.rs',
            PROOF_DIR / 'equality_targets.rs', PROOF_DIR / 'option_equality.rs',
            PROOF_DIR / 'option_equality_targets.rs',
            *[ROOT / 'verification/proofs/page-pool/kani' / n for n in PRODUCERS],
            *[ROOT / n for n in COUNT_PRODUCERS], PROOF_DIR / 'counting.rs', *extra]


def snapshot(paths):
    return {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}


def producer_paths(suite):
    require(suite in BRIDGE_SUITES, 'unknown equality producer')
    paths = [PRODUCT, ROOT / 'verification/proofs/page-pool/kani' / kani.SUITES[suite][0]]
    if suite in ('count-ones', 'count-ones-negative', 'ceil32', 'ceil32-negative'):
        paths.append(ROOT / 'verification/proofs/page-pool/shared/count_model.rs')
    return [*paths, Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
            *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]


def producer_staging(suite):
    original = PRODUCT.read_bytes()
    proof = ROOT / 'verification/proofs/page-pool/kani' / kani.SUITES[suite][0]
    tail = ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
    return {'main.rs': b'extern crate core;\nmod page_pool;\nfn main() {}\n',
            'page_pool.rs': original + tail}


def is_digest(value):
    return type(value) is str and re.fullmatch(r'[0-9a-f]{64}', value) is not None


def production_compiler():
    override = os.environ.get('EQUALITY_PRODUCTION_RUSTC')
    if override:
        return Path(override).resolve()
    # Worktrees share an installed SDK compiler read-only; their caches stay private.
    common = Path(kani.git(ROOT, 'rev-parse', '--git-common-dir'))
    if not common.is_absolute():
        common = ROOT / common
    return common.resolve().parent / ('cdk-rsx/ver1/.rustup/toolchains/'
        'nightly-2026-10-15-x86_64-unknown-linux-gnu/bin/rustc')


def compare_compilers(output, creusot_compiler):
    compilers = {'kani': kani.KANI / 'toolchain/bin/rustc',
                 'creusot': creusot_compiler, 'production': production_compiler()}
    records, forms = {}, {}
    env = kani.environment()
    for label, compiler in compilers.items():
        require(compiler.is_file(), 'missing read-only compiler: ' + str(compiler))
        version = subprocess.check_output([str(compiler), '--version'], env=env, text=True).strip()
        require(version == VERSIONS[label], 'unexpected compiler: ' + version)
        path = output / (label + '-expanded.rs')
        with path.open('w') as out, (output / (label + '-expand.log')).open('w') as log:
            subprocess.run([str(compiler), '--edition=2024', '--crate-type=lib',
                            '--target', TARGET, '-Zunpretty=expanded', str(PRODUCT)],
                           env=env, cwd=output, stdout=out, stderr=log, check=True)
        forms[label] = {ty: canonical_impl(path.read_text(), ty) for ty in ('Owner', 'Run')}
        records[label] = {'version': version, 'rustc_sha256': kani.sha(compiler),
                          'expanded_sha256': kani.sha(path), 'target': TARGET,
                          'path': str(compiler.resolve())}
    require(forms['kani'] == forms['creusot'] == forms['production'],
            'compiler-derived comparison bodies differ')
    return records


def verify(ticket, consumer_output, paths):
    """Recheck source identity and full producer results immediately at consumption."""
    require(type(ticket) is dict and set(ticket) == {'consumer', 'target', 'sources', 'producers', 'compilers', 'toolIdentity'},
            'missing producer qualification')
    kani.kani_install.verify(ticket['toolIdentity'], kani.TEMP)
    require(ticket['consumer'] == str(consumer_output), 'producer belongs to a different consumer run')
    require(ticket['target'] == TARGET == kani.PIN['target'], 'producer/consumer target mismatch')
    require(ticket['sources'] == snapshot(paths), 'producer/consumer inputs changed')
    require(type(ticket['producers']) is dict and set(ticket['producers']) == set(BRIDGE_SUITES),
            'missing actual equality producer')
    factory = kani.git(ROOT, 'rev-parse', 'HEAD')
    sdk = kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
    require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK must be clean')
    for suite, record in ticket['producers'].items():
        require(type(record) is dict and set(record) == {'output', 'exit_code', 'result_sha256', 'log_sha256',
                                                       'inputs_sha256', 'staged_sha256'},
                'missing producer report/diagnostic identity')
        require(type(record['output']) is str and type(record['exit_code']) is int
                and record['exit_code'] == int(suite in kani.NEGATIVE_CONTROLS)
                and all(is_digest(record[key]) for key in ('result_sha256', 'log_sha256', 'inputs_sha256'))
                and type(record['staged_sha256']) is dict and set(record['staged_sha256']) == set(STAGED_FILES)
                and all(is_digest(digest) for digest in record['staged_sha256'].values()),
                'invalid producer report/diagnostic identity')
        location = Path(record['output'])
        runs = kani.TEMP / 'runs'
        require(location.parent == runs and location.is_dir() and not location.is_symlink()
                and runs.is_dir() and not runs.is_symlink(),
                'missing producer output')
        files = {name: location / name for name in ('inputs.json', *STAGED_FILES)}
        require(all(path.is_file() and not path.is_symlink() for path in files.values()),
                'missing or symlinked producer metadata/staged file')
        require(kani.sha(files['inputs.json']) == record['inputs_sha256'], 'producer metadata changed')
        require(all(kani.sha(files[name]) == record['staged_sha256'][name] for name in STAGED_FILES),
                'producer staged source changed')
        staged = producer_staging(suite)
        require(all(files[name].read_bytes() == staged[name] for name in STAGED_FILES),
                'producer staged files differ from exact source/configuration')
        sources = snapshot(producer_paths(suite))
        require(all(is_digest(digest) and ticket['sources'].get(name) == digest
                    for name, digest in sources.items()), 'producer source differs from consumer')
        expected = {'factory': factory, 'sdk': sdk, 'sdkStatus': '', 'sources': sources,
                    'toolIdentity': ticket['toolIdentity'], 'staged': record['staged_sha256'],
                    'exactProductionPrefixBytes': len(PRODUCT.read_bytes())}
        require(parse_report(files['inputs.json'].read_text()) == expected,
                'producer metadata/source/configuration differs')
        kani.validate_run(location, suite, record['exit_code'],
                          expected_report_sha256=record['result_sha256'],
                          expected_log_sha256=record['log_sha256'])
    require(set(ticket['compilers']) == set(VERSIONS), 'missing compiler equivalence check')
    require(all(record['target'] == TARGET and record['version'] == VERSIONS[label]
                for label, record in ticket['compilers'].items()), 'changed compiler target/version')
    require(all(Path(record['path']).is_file() and kani.sha(Path(record['path'])) == record['rustc_sha256']
                for record in ticket['compilers'].values()), 'compiler changed after qualification')
    audit_source()


def qualify(output, creusot_compiler, extra=()):
    audit_source()
    paths = input_paths(extra)
    before = snapshot(paths)
    tool_identity = kani.kani_install.capture(kani.TEMP)
    records = compare_compilers(output, creusot_compiler)
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        producers = {suite: kani.run(suite, 180) for suite in BRIDGE_SUITES}
    ticket = {'consumer': str(output), 'target': TARGET, 'sources': before,
              'producers': producers, 'compilers': records, 'toolIdentity': tool_identity}
    verify(ticket, output, paths)
    (output / 'equality-bridge.json').write_text(json.dumps(ticket, indent=2) + '\n')
    return ticket, paths


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('run', 'controls'), nargs='?', default='run')
    options = parser.parse_args()
    import creusot
    creusot.TEMP.mkdir(exist_ok=True)
    with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if options.action == 'controls':
            creusot.run(False, 'equality-model')
            creusot.run(False, 'option-equality-model')
            creusot.run(False, 'count-model')
            creusot.run(False, 'ceil-model')
        else:
            creusot.run(False)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
