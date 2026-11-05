#!/usr/bin/env python3
"""All-class source steps and a separate conditional slab partition induction."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import re
import subprocess
import tomllib
import uuid

import kani
import run_receipt
import slab_allocation_fragment
import slab_release_fragment
import slab_chain_fragments
import verus

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/allocator'
MODEL = PROOFS / 'verus/slab_chain.rs'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {
    'slab-chain-geometry': ('slab_chain_geometry.rs', {'transient::proofs::all_classes_reserve_complete_slots'}),
    'slab-chain-steps': ('slab_chain_steps.rs', {'transient::proofs::' + name for name in (
        'heap_all_class_allocation', 'hinted_all_class_allocation', 'heap_all_class_release', 'hinted_all_class_release')}),
    'slab-chain-negative': ('slab_chain_negative.rs', {'transient::proofs::negative_release_preserves_user_prefix'}),
    'slab-chain-list-negative': ('slab_chain_list_negative.rs', {'transient::proofs::negative_released_full_slab_stays_unlisted'}),
}
NEGATIVES = {'slab-chain-negative': 'NEGATIVE_CONTROL_SLAB_CHAIN_USER_PREFIX',
             'slab-chain-list-negative': 'NEGATIVE_CONTROL_SLAB_CHAIN_STILL_FULL'}

# Each control starts with the same independently proved nonmonotone chain.
# Only the named invalid mutation changes; no new assumption is introduced.
MUTATIONS = {
    'cycle': 'State { links: s.links.update(7, 7), ..s }',
    'duplicate': 'State { live: s.live.push(7), count: s.count + 1, ..s }',
    'lost-tail': 'State { free: seq![7], ..s }',
    'cardinality': 'State { count: s.count + 1, ..s }',
    'live-prefix': 'State { initialized: after.initialized.update(2, 1), requested: after.requested.update(2, 8), ..after }',
}

def manifest():
    return tomllib.loads(MANIFEST.read_text())

def audit_model(source, inventory):
    names = tuple(re.findall(r'^pub proof fn (\w+)\(', source, re.MULTILINE))
    kani.require(names == tuple(inventory['model']['proofs']), 'Slab model proof inventory drift')
    kani.require(not re.search(r'\b(?:assume|admit)\s*\(|external_body|\btrusted\b', source),
                 'Unchecked slab model proof/body')
    kani.require(source.endswith('\n}\n'), 'Slab model macro boundary drift')
    kani.require(kani.sha(MODEL) == inventory['model']['sha256'], 'Slab model source pin drift')

def paths():
    return [Path(__file__), MANIFEST, MODEL, Path(run_receipt.__file__),
            *sorted((PROOFS / 'kani').glob('slab_chain*.rs')),
            Path(slab_allocation_fragment.__file__), Path(slab_release_fragment.__file__),
            Path(slab_chain_fragments.__file__),
            Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
            Path(verus.__file__), Path(verus.__file__).with_suffix('.toml'),
            kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs',
            *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]

def fresh(kind):
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + kind + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    return output

def recheck(receipt, sources, tool=None):
    receipt.verify()
    kani.require(sources == {name: kani.sha(ROOT / name) for name in sources}, 'Slab chain source drift')
    if tool is not None:
        kani.kani_install.verify(tool, kani.TEMP)
    else:
        verus.validate_install()

def stage_source(output, proof):
    original = (kani.PLATFORM / 'transient.rs').read_bytes()
    wrapper, fragments = slab_chain_fragments.stage(original)
    tail = wrapper + ('\n#[cfg(kani)] mod proofs { include!('
        + json.dumps(str(PROOFS / 'kani' / proof)) + '); }\n').encode()
    staged = output / 'transient.rs'
    staged.write_bytes(original + tail)
    main = output / 'main.rs'
    main.write_text('extern crate core;\n#[path=' + json.dumps(str(kani.PLATFORM / 'allocation.rs'))
                    + '] mod allocation;\nmod transient;\nfn main() {}\n')
    return original, tail, fragments, {
        item.name: kani.sha(item) for item in (main, staged)}

def run_source(suite, timeout):
    checkout = run_receipt.checkout(ROOT)
    inventory = manifest()
    proof, expected = SUITES[suite]
    kani.kani_obligations.required(suite, expected, manifest=inventory)
    tool = kani.kani_install.capture(kani.TEMP)
    sources = {str(path.relative_to(ROOT)): kani.sha(path) for path in paths()}
    output = fresh(suite)
    original, tail, fragments, staged = stage_source(output, proof)
    receipt = run_receipt.write(ROOT, output, {**checkout, 'staged': staged, 'sources': sources,
        'toolIdentity': tool, 'fragments': fragments, 'scope':
        'native64 all77 scalar geometry; conditional exact scalar/owned-u16/list components with typed real Slab/Heap, '
        'arbitrary local counts/head/successor, separate initialized word frame; pointer offset/slot binding and '
        'full-stride owned span are consumer premises; NOT whole path, general chain embedding or allocator theorem'})
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'slab-chain-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's', '--export-json',
        output / 'result.json', '--jobs', '1', '--output-format', 'terse']
    print('SOURCE_RUN ' + suite + ' ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    recheck(receipt, sources, tool)
    kani.require((output / 'transient.rs').read_bytes() == original + tail, 'Slab source embedding drift')
    kani.EXPECTED_HARNESSES[suite] = expected
    if suite in NEGATIVES: kani.NEGATIVE_CONTROLS[suite] = NEGATIVES[suite]
    result = kani.validate_run(output, suite, process.returncode, manifest=inventory)
    digests = {name: kani.sha(output / name) for name in ('inputs.json', 'result.json', 'run.log')}
    (output / 'admission.json').write_text(json.dumps({'exit_code': process.returncode, 'suite': suite,
        'hashes': digests, 'summary': result}, indent=2) + '\n')
    recheck(receipt, sources, tool)
    kani.validate_run(output, suite, process.returncode, manifest=inventory,
        expected_report_sha256=digests['result.json'], expected_log_sha256=digests['run.log'])
    print(json.dumps({'suite': suite, 'status': 'EXPECTED_REJECTION' if suite.endswith('negative') else 'SOURCE_PASS',
                      'output': str(output), 'summary': result}), flush=True)
    return output

def negative_source(source, kind):
    name = 'negative_' + kind.replace('-', '_')
    preparation = ('''    nonfinal_release_preserves_partition(g, s, 0);
    let after = release(g, s, 0);
    assert(after.live[0] == 2);
''' if kind == 'live-prefix' else '')
    check = ('    assert(partition(g, invalid));\n'
             '    let designated_slab_chain_fault = step(g, s, invalid);\n'
             if kind == 'live-prefix' else '    let designated_slab_chain_fault = partition(g, invalid);\n')
    return source[:-3] + '\n' + f'''pub proof fn {name}() {{
    nonmonotone_chain_exists();
    let g = witness_geometry();
    let s = chain_witness();
    assert(partition(g, s));
{preparation}    let invalid = {MUTATIONS[kind]};
{check}\
    assert(designated_slab_chain_fault);
}}
''' + '\n}\n'

def validate_model(report, code, inventory, negative):
    verus.validate_version(report)
    result = report.get('verification-results', {})
    kani.require(result.get('is-verifying-entire-crate') is True and result.get('encountered-vir-error') is False,
                 'Incomplete slab model/frontend failure')
    kani.require(type(result.get('verified')) is int and type(result.get('errors')) is int,
                 'Malformed slab model result counts')
    kani.require(code == (1 if negative else 0) and result.get('success') is (not negative)
        and result.get('encountered-error') is bool(negative) and result['verified'] == inventory['model']['obligations']
        and result['errors'] == (1 if negative else 0), 'Missing slab model obligations/unexpected rejection')
    details = report.get('func-details')
    required = inventory['model']['proofs'] + inventory['model']['recursive_specs']
    if negative: required = required + ['negative_' + negative.replace('-', '_')]
    kani.require(isinstance(details, dict) and all('slab_chain::' + name in details for name in required),
                 'Missing slab model theorem identity')
    for name, detail in details.items():
        kani.require(isinstance(detail, dict) and isinstance(detail.get('failed_proof_notes'), list),
                     'Malformed slab proof result ' + name)
        if not negative: kani.require(not detail['failed_proof_notes'], 'Failed slab model proof notes')
    return result

def validate_model_negative(stderr, staged):
    kani.require(re.findall(r'^error(?:\[[^\]]+\])?: (.+)$', stderr, re.MULTILINE)
        == ['assertion failed', 'aborting due to 1 previous error'], 'Unrelated slab model negative rejection')
    line = staged.read_text().splitlines().index('    assert(designated_slab_chain_fault);') + 1
    locations = re.findall(r'^\s*--> (.+):(\d+):(\d+)\s*$', stderr, re.MULTILINE)
    kani.require(locations and Path(locations[0][0]).resolve() == staged.resolve() and int(locations[0][1]) == line
                 and 'assert(designated_slab_chain_fault)' in stderr, 'Wrong slab model negative assertion')

def run_model(timeout):
    checkout = run_receipt.checkout(ROOT)
    inventory = manifest()
    source = MODEL.read_text()
    audit_model(source, inventory)
    verus.validate_install()
    sources = {str(path.relative_to(ROOT)): kani.sha(path) for path in paths()}
    output = fresh('slab-chain-model')
    staged = {}
    for kind in ('positive', *MUTATIONS):
        directory = output / kind
        directory.mkdir()
        path = directory / 'slab_chain.rs'
        path.write_text(source if kind == 'positive' else negative_source(source, kind))
        staged[str(path.relative_to(output))] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': sources, 'staged': staged,
        'verusArchiveSha256': kani.sha(verus.BUNDLE), 'verusExecutableSha256': kani.sha(verus.TOOL / 'verus'),
        'scope': 'separate mathematical chain/live/bump/history partition for any class geometry/capacity1..28; '
                 'conditional owned-span and source-correspondence premise, not actual whole allocator/physical proof'})
    print('MODEL_RUN ' + str(output), flush=True)
    results = {}
    completed = {}
    for kind in ('positive', *MUTATIONS):
        directory = output / kind
        path = directory / 'slab_chain.rs'
        argv = [verus.TOOL / 'verus', path, '--crate-type', 'lib', '--crate-name', 'slab_chain',
                '--output-json', '--no-cheating', '--num-threads', '4', '--log-dir', directory / 'logs']
        with (directory / 'result.json').open('w') as out, (directory / 'stderr.log').open('w') as err:
            process = subprocess.run([str(x) for x in argv], cwd=ROOT, env=verus.environment(),
                                     stdout=out, stderr=err, timeout=timeout)
        recheck(receipt, sources)
        negative = kind if kind != 'positive' else False
        results[kind] = validate_model(verus.parse_report((directory / 'result.json').read_text()),
                                       process.returncode, inventory, negative)
        if negative: validate_model_negative((directory / 'stderr.log').read_text(), path)
        completed[kind] = {'exit_code': process.returncode,
            'hashes': {name: kani.sha(directory / name) for name in ('result.json', 'stderr.log')}}
        print(('EXPECTED_REJECTION ' if negative else 'MODEL_PASS ') + kind + ' ' + json.dumps(results[kind]), flush=True)
    # Reconsume earlier outputs after the entire suite, using their original
    # digests rather than treating the current file contents as their identity.
    recheck(receipt, sources)
    for kind, record in completed.items():
        directory = output / kind
        for name, digest in record['hashes'].items():
            path = directory / name
            kani.require(path.is_file() and not path.is_symlink() and kani.sha(path) == digest,
                         'Completed slab model report/diagnostic drift')
        negative = kind if kind != 'positive' else False
        validate_model(verus.parse_report((directory / 'result.json').read_text()),
                       record['exit_code'], inventory, negative)
        if negative: validate_model_negative((directory / 'stderr.log').read_text(), directory / 'slab_chain.rs')
    (output / 'admission.json').write_text(json.dumps({'results': results, 'completed': completed}, indent=2) + '\n')
    return output

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*SUITES, 'model', 'all'))
    parser.add_argument('--timeout', type=int, default=90)
    options = parser.parse_args()
    kani.require(1 <= options.timeout <= 90, 'Slab chain normal cap is at most90s')
    with (kani.TEMP / '.slab-chain.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if options.suite in ('model', 'all'): run_model(options.timeout)
        for suite in SUITES if options.suite == 'all' else (options.suite,):
            if suite != 'model': run_source(suite, options.timeout)

if __name__ == '__main__': main()
