#!/usr/bin/env python3
"""Actual Minima clear-call/publication protocol with separate byte-effect research."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, subprocess, sys, tomllib, uuid
import kani, minima_owner, native_witness, run_receipt, stable_authority
from provider_resource import complete_item
ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/minima-publication'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {
    'clear': ('clear.rs', {'proofs::clear::actual_complete_clear_calls_cover_one_page_with_zero_sources'}),
    'collection': ('collection.rs', {'proofs::collection::actual_claim_pages_calls_clear_before_collection_publication'}),
    'linear': ('linear.rs', {'proofs::linear::actual_claim_pages_calls_clear_before_hylix_publication'}),
    'rejected': ('rejected.rs', {'proofs::rejected::actual_capacity_preflight_refuses_before_any_reserve_clear_or_publication'}),
}
NEGATIVES = {
    'omission': ('negative_complete_clear_skips_the_last_node', 'NEGATIVE_CONTROL_MINIMA_CLEAR_NODE_OMISSION'),
    'neighbor': ('negative_claim_changes_neighbor_generation', 'NEGATIVE_CONTROL_MINIMA_PUBLICATION_NEIGHBOR'),
    'ordering': ('negative_collection_publication_precedes_clear', 'NEGATIVE_CONTROL_MINIMA_PREMATURE_PUBLICATION'),
}
for name, (function, _) in NEGATIVES.items():
    SUITES[name] = ('negative.rs', {'proofs::' + name + '::' + function})
CORE = tuple(SUITES)
RESEARCH = {
    'byte-clear-research': ('byte-clear.rs', {'proofs::byte_clear_research::actual_complete_clear_zeroes_one_page_and_frames_its_neighbors'}),
}
SUITES.update(RESEARCH)
RESEARCH_SCOPE = ('UNQUALIFIED native64 full three-page-image byte-effect experiment; complete actual clear body; '
                  'each uniform input is checked at an arbitrary position before full native write_bytes; '
                  'arbitrary u16 payload/header/neighbor observations, source bound geometry; '
                  'not an imported producer or general Memory/backend/IC/Wasm theorem')
SCOPE = ('native64; complete unchanged actual Shared::clear and Shared::claim_pages; '
         'actual Slot/Page/PageDirectory/PageSink and both destination implementations; '
         'Global represents Nyxus allocator; explicit Memory call-protocol model, no physical bytes; '
         'universally checked zero source values, exact write ranges and publication observer; one reused page, two-row preflight; '
         'byte effects and physical authority remain imported Memory laws; no actual Root Rc/RefCell adapter, fresh growth, Block ownership, arbitrary histories, IC stable-world or Wasm theorem')


def register():
    for name, (_, harnesses) in SUITES.items(): kani.EXPECTED_HARNESSES['minima-publication-' + name] = harnesses
    for name, (_, marker) in NEGATIVES.items(): kani.NEGATIVE_CONTROLS['minima-publication-' + name] = marker


def inputs():
    return list(dict.fromkeys([minima_owner.PRODUCT, minima_owner.LIB, kani.PLATFORM / 'memory.rs',
        kani.PLATFORM / 'memory/error.rs', Path(__file__), MANIFEST, Path(minima_owner.__file__),
        Path(stable_authority.__file__), Path(native_witness.__file__),
        ROOT / 'verification/tools/provider_resource.py', ROOT / 'verification/tools/platform_providers.py',
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'), Path(run_receipt.__file__),
        *kani.kani_install.INPUTS, *kani.kani_obligations.INPUTS,
        *sorted(p for p in PROOFS.rglob('*') if p.is_file())]))


def context():
    source, library = minima_owner.PRODUCT.read_text(), minima_owner.LIB.read_text()
    constants = []
    for text, names in ((source, ('LIVE', 'INLINE_PAGES')), (library, ('NODE_BYTES', 'BLOCK_BYTES', 'NODES_PER_BLOCK'))):
        for name in names:
            rows = [line for line in text.splitlines() if line.startswith(('const ' + name + ':', 'pub const ' + name + ':'))]
            kani.require(len(rows) == 1, 'Minima publication constant changed: ' + name)
            constants.extend(rows)
    pieces = [minima_owner.declaration(source, name) for name in ('struct Slot {', 'struct Page {')]
    pieces += [complete_item(source, name) for name in ('impl Page {', '#[repr(C)]\nstruct PageDirectory',
        'impl PageDirectory {', 'impl core::ops::Index<usize> for PageDirectory', 'trait PageSink {',
        'impl PageSink for PageDirectory', 'impl PageSink for RetainedVec<Page>')]
    shared = complete_item(source, 'impl<M: Memory> Shared<M>')
    clear, claim = [complete_item(shared, name) for name in ('fn clear(', 'fn claim_pages(')]
    memory = complete_item((kani.PLATFORM / 'memory.rs').read_text(), 'pub unsafe trait Memory')
    abort = complete_item(memory, 'fn abort(')
    signatures = []
    for signature in ('fn len(&self) -> u64;', 'fn grow_to(&mut self, new_len: u64) -> Result<()>;',
                      'fn read(&self, offset: u64, out: &mut [u8]) -> Result<()>;',
                      'fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()>;'):
        kani.require(memory.count(signature) == 1, 'Minima Memory projection changed: ' + signature)
        signatures.append(signature)
    trait = 'unsafe trait Memory {\n' + abort + '\n' + '\n'.join(signatures) + '\n}\n'
    prefix = ('#![feature(allocator_api)]\n#![allow(dead_code)]\nuse std::alloc::Global as Nyxus;\n'
              'use std::rc::Rc; use core::cell::Cell;\ntype RetainedVec<T> = std::vec::Vec<T, Nyxus>;\n'
              'mod error; use error::{MemoryError as Error, MemoryResult as Result};\n')
    fragments = constants + pieces + [abort, *signatures, clear, claim]
    return (prefix + '\n'.join(constants + pieces) + '\n' + trait +
            '\nstruct Shared<M>(core::marker::PhantomData<M>);\nimpl<M: Memory> Shared<M> {\n' + clear + '\n' + claim + '\n}\n'), fragments


def staged(suite):
    source, fragments = context()
    file, _ = SUITES[suite]
    support = 'byte-support.rs' if suite in RESEARCH else 'support.rs'
    tail = ('\n#[cfg(kani)] mod proofs { use super::*; include!(' + json.dumps(str(PROOFS / 'kani' / support)) + ');\n'
            'mod ' + suite.replace('-', '_') + ' { include!(' + json.dumps(str(PROOFS / 'kani' / file)) + '); }}\nfn main() {}\n')
    return {'main.rs': (source + tail).encode(), 'error.rs': (kani.PLATFORM / 'memory/error.rs').read_bytes()}, fragments


def stage(output, suite):
    files, fragments = staged(suite)
    for name, data in files.items(): (output / name).write_bytes(data)
    return {name: kani.sha(output / name) for name in files}, fragments


def verify_stage(output, suite):
    files, _ = staged(suite)
    kani.require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data for name, data in files.items()),
                 'Minima publication exact source changed')


def directory(suite):
    output = kani.TEMP / ('minima-publication-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(); return output


def validate_report(report, suite, code, manifest):
    summary = kani.validate_report(report, 'minima-publication-' + suite, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required('minima-publication-' + suite, SUITES[suite][1], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
        designated = [item for items in required.values() for item in items if item.category == 'assertion' and item.description == marker]
        failures = [check for row in report['verification_results']['results'] for check in row['checks'] if check['status'] == 'Failure']
        kani.require(len(designated) == 1 and len(failures) == 1 and kani.kani_obligations.check_identity(failures[0]) == designated[0],
                     'Publication negative failed away from designated source assertion')
    return summary


def run(suite):
    register(); manifest_bytes = MANIFEST.read_bytes(); manifest = tomllib.loads(manifest_bytes.decode())
    kani.kani_obligations.required('minima-publication-' + suite, SUITES[suite][1], manifest=manifest)
    run_receipt.checkout(ROOT); paths = inputs(); before = stable_authority.snapshot(paths)
    kani.require(hashlib.sha256(manifest_bytes).hexdigest() == before[str(MANIFEST.relative_to(ROOT))], 'Publication parsed manifest changed')
    tools = kani.kani_install.capture(kani.TEMP); output = directory(suite); files, fragments = stage(output, suite)
    env = kani.environment(); env['CARGO_HOME'] = str(kani.TEMP / 'minima-publication-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target', '-Z', 'unstable-options',
               '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for harness in sorted(SUITES[suite][1]): command += ['--harness', harness]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'toolIdentity': tools,
        'suite': 'minima-publication-' + suite, 'sourceFragments': [hashlib.sha256(s.encode()).hexdigest() for s in fragments],
        'scope': RESEARCH_SCOPE if suite in RESEARCH else SCOPE, 'command': list(map(str, command)),
        'environment': {name: env[name] for name in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('Minima publication', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify(); kani.require(stable_authority.snapshot(paths) == before, 'Publication source changed')
    kani.kani_install.verify(tools, kani.TEMP); verify_stage(output, suite)
    for name in ('result.json', 'run.log'): kani.require(run_receipt.regular(output / name), 'Missing publication result: ' + name)
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    print(json.dumps({'suite': 'minima-publication-' + suite, 'qualified': suite not in RESEARCH, 'summary': summary, 'output': str(output)}), flush=True)
    return output


def body_control():
    run_receipt.checkout(ROOT); output = directory('body-control'); paths = inputs(); before = stable_authority.snapshot(paths)
    files, _ = stage(output, 'clear'); source = (output / 'main.rs').read_text()
    anchor = 'physical * BLOCK_BYTES + node * NODE_BYTES as u64'
    kani.require(source.count(anchor) == 1, 'Publication body anchor changed')
    (output / 'main.rs').write_text(source.replace(anchor, 'physical * BLOCK_BYTES + (node + 1) * NODE_BYTES as u64'))
    files['main.rs'] = kani.sha(output / 'main.rs')
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': files, 'control': 'changed actual complete clear write offset'})
    try: verify_stage(output, 'clear')
    except RuntimeError as error:
        kani.require(str(error) == 'Minima publication exact source changed', 'Unrelated publication body rejection')
        receipt.verify(); kani.require(stable_authority.snapshot(paths) == before, 'Publication body source changed')
        print('EXPECTED_PUBLICATION_BODY_REJECTION', output, flush=True); return output
    raise RuntimeError('Changed Minima publication body admitted')


def native():
    return stable_authority.native(PROOFS / 'native', extra_inputs=inputs(),
        scope='complete actual SDK finite Collection and Hylix same-page dirty-reuse clients; every byte read after full-copy clearing, all16 write ranges, exact neighbor/header frames; separate from formal call-protocol/Memory-laws result')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'body-control', *SUITES), nargs='?', default='all'); args = parser.parse_args()
    with (kani.TEMP / '.minima-publication.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'): native()
        if args.suite in ('all', 'body-control'): body_control()
        for suite in CORE if args.suite == 'all' else (() if args.suite in ('body-control', 'native') else (args.suite,)): run(suite)


if __name__ == '__main__':
    try: main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Minima publication refused:', error, file=sys.stderr); sys.exit(1)
