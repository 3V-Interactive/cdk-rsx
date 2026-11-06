#!/usr/bin/env python3
"""Reconstruct Git sources and compare complete printed theories; never run SMT."""
from contextlib import ExitStack
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import subprocess
import sys
import tarfile
import uuid

import creusot
import creusot_report
import run_receipt

ROOT = creusot.ROOT
SDK = '16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3'
BUDDY = '67a75a12e6096ad82134513578579e67f6b03182'
QUERY = 'f9c97ac7d2a50e378b1b660585dbee1ce98162da'
BASE = 'af6f967362a299ec973c89d5b7cfaec813c1a678'


def require(condition, message):
    if not condition:
        raise RuntimeError('Physical theory comparison: ' + message)


def manifest(root, suffix=None):
    """Record every path, including symlinks; theory trees must be regular files."""
    result = {}
    for path in sorted(root.rglob('*')):
        if path.is_symlink():
            require(suffix is None, 'Symlink in printed theory tree: ' + str(path))
            result[path.relative_to(root).as_posix()] = {'symlink': os.readlink(path)}
        elif path.is_file() and (suffix is None or path.suffix == suffix):
            result[path.relative_to(root).as_posix()] = creusot.sha(path)
    require(result, 'Empty input tree: ' + str(root))
    return result


def compare(left, right):
    """Compare raw bytes over the union of all printed paths, without rewriting."""
    old, new = manifest(left, '.why'), manifest(right, '.why')
    common = old.keys() & new.keys()
    return {'before_files': len(old), 'after_files': len(new),
        'unchanged': sorted(name for name in common if (left / name).read_bytes() == (right / name).read_bytes()),
        'changed': {name: {'before_sha256': old[name], 'after_sha256': new[name]}
                    for name in sorted(common) if (left / name).read_bytes() != (right / name).read_bytes()},
        'added': {name: new[name] for name in sorted(new.keys() - old.keys())},
        'removed': {name: old[name] for name in sorted(old.keys() - new.keys())}}


def differences(comparison):
    return set(comparison['changed']) | set(comparison['added']) | set(comparison['removed'])


def archive(repo, revision, path, destination):
    require(not destination.exists() and not path.exists(), 'Snapshot destination already exists')
    commit = creusot.git(repo, 'rev-parse', '--verify', revision + '^{commit}')
    tree = creusot.git(repo, 'rev-parse', commit + '^{tree}')
    with path.open('xb') as handle:
        subprocess.run(['git', '-C', str(repo), 'archive', '--format=tar', commit],
                       stdout=handle, check=True)
    destination.mkdir()
    with tarfile.open(path) as handle:
        handle.extractall(destination, filter='data')
    return {'commit': commit, 'tree': tree, 'archive_sha256': creusot.sha(path)}


def snapshot(output, label, revision):
    root = output / ('source-' + label)
    require(creusot.git(ROOT, 'rev-parse', revision + ':cdk-rsx') == SDK, 'Historical SDK gitlink differs')
    source = archive(ROOT, revision, output / (label + '-factory.tar'), root)
    # The archived gitlink has no contents; fill it from the exact SDK Git object.
    sdk_root = root / 'cdk-rsx'
    if sdk_root.exists():
        require(sdk_root.is_dir() and not any(sdk_root.iterdir()), 'Nonempty archived SDK gitlink')
        sdk_root.rmdir()
    source['sdk'] = archive(ROOT / 'cdk-rsx', SDK, output / (label + '-sdk.tar'), sdk_root)
    source['files'] = manifest(root)
    return root, source


def stage(source, output, module):
    output.mkdir()
    script = '''import importlib, json, pathlib, sys
sys.path.insert(0, sys.argv[1])
module = importlib.import_module(sys.argv[2])
output = pathlib.Path(sys.argv[3])
module.stage(output)
expected = module.EXPECTED if sys.argv[2] == 'buddy_owner' else {**module.creusot_report.EXPECTED, **module.NEW}
data = {'expected': expected, 'original': {name: sorted(goals) for name, goals in getattr(module, 'ORIGINAL', {}).items()},
        'selected': sorted(module.EXPECTED)}
(output / 'stage-manifest.json').write_text(json.dumps(data, indent=2) + '\\n')
'''
    with (output / 'stage.log').open('w') as log:
        subprocess.run([sys.executable, '-B', '-c', script, str(source / 'verification/tools'),
                        module, str(output)], cwd=source, check=True, stdout=log, stderr=subprocess.STDOUT)
    return json.loads((output / 'stage-manifest.json').read_text())


def translate_and_print(output, module, metadata, verify):
    staged = {str(path.relative_to(output)): creusot.sha(path) for path in output.rglob('*')
              if path.is_file() and path.name != 'stage.log'}
    env = creusot.environment(output)
    command = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error']
    if module == 'buddy_owner':
        command.append('proof')
    command += ['--only=coma', '-j', '4', '--', '--locked', '--offline']
    with (output / 'translation.log').open('w') as log:
        result = subprocess.run(command, cwd=output, env=env, stdout=log, stderr=subprocess.STDOUT)
    verify()
    run_receipt.verify_staged(output, staged)
    creusot.require_no_fatal_diagnostics((output / 'translation.log').read_text(), ())
    require(result.returncode == 0, 'Strict translation failed: ' + str(output / 'translation.log'))
    translation = output / 'verif/page_pool_creusot_rlib'
    proof = translation / ('proof' if module == 'buddy_owner' else 'page_pool/proof')
    inventory = creusot_report.goal_inventory(proof, metadata['expected'], creusot.TOOL / 'bin/why3',
        load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'], config=creusot.TOOL / 'creusot_why3.conf',
        cwd=output, env=env, output_dir=output / 'theories', translation_root=translation,
        original_source_goals=metadata['original'])
    inventory.verify()
    verify()
    return {'staged': staged, 'printed': manifest(output / 'theories', '.why'),
        'checked_files': len(inventory.goals), 'checked_goals': sum(map(len, inventory.goals.values())),
        'original_files': len(inventory.original_source_goals),
        'original_goals': sum(map(len, inventory.original_source_goals.values())),
        'inventory_inputs': inventory.hashes, 'selected': metadata['selected']}, inventory


def run():
    checkout = run_receipt.checkout(ROOT)
    require(checkout['sdk'] == SDK, 'Unexpected SDK checkout')
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    output = creusot.TEMP / ('physical-theories-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                            + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    sources = {label: snapshot(output, label, revision) for label, revision in (
        ('buddy-historical', BUDDY), ('query-historical', QUERY), ('baseline', BASE), ('current', checkout['factory']))}

    def verify():
        require(run_receipt.checkout(ROOT) == checkout, 'Invocation checkout changed')
        creusot.validate_source()
        require(creusot.validate_binaries() == binaries, 'Pinned tool/configuration changed')
        for label, (root, identity) in sources.items():
            require(manifest(root) == identity['files'], 'Git snapshot changed: ' + label)
            for kind, expected in (('factory', identity['archive_sha256']), ('sdk', identity['sdk']['archive_sha256'])):
                require(creusot.sha(output / (label + '-' + kind + '.tar')) == expected, 'Source archive changed')

    receipt = {'invocation': checkout, 'tools': binaries,
        'scope': 'Git-source strict erasure translation and complete raw printed-theory comparison only; no SMT replay',
        'sources': {label: identity for label, (_, identity) in sources.items()}, 'cases': {}}
    (output / 'inputs.json').write_text(json.dumps(receipt, indent=2) + '\n')
    original = (output / 'inputs.json').read_bytes()
    inventories = []
    for label, source_label, module in (
        ('buddy-historical', 'buddy-historical', 'buddy_owner'), ('buddy-current', 'current', 'buddy_owner'),
        ('query-historical', 'query-historical', 'vec_bounds'), ('query-baseline', 'baseline', 'vec_bounds'),
        ('query-current', 'current', 'vec_bounds')):
        print('TRANSLATE_AND_PRINT', label, output, flush=True)
        case = output / label
        metadata = stage(sources[source_label][0], case, module)
        verify()
        receipt['cases'][label], inventory = translate_and_print(case, module, metadata, verify)
        inventories.append(inventory)
    for inventory in inventories:
        inventory.verify()
    for label, case in receipt['cases'].items():
        run_receipt.verify_staged(output / label, case['staged'])
        require(manifest(output / label / 'theories', '.why') == case['printed'], 'Printed theories changed: ' + label)
    comparisons = {name: compare(output / left / 'theories', output / right / 'theories')
        for name, left, right in (('buddy-historical-current', 'buddy-historical', 'buddy-current'),
            ('query-historical-current', 'query-historical', 'query-current'),
            ('query-baseline-current', 'query-baseline', 'query-current'))}
    selected = {'page_pool/proof/' + str(Path(name).parent) + '.why'
                for name in receipt['cases']['query-current']['selected']}
    comparisons['query-historical-current']['selected_differences'] = sorted(
        differences(comparisons['query-historical-current']) & selected)
    verify()
    require((output / 'inputs.json').read_bytes() == original, 'Original comparison metadata changed')
    receipt['comparisons'] = comparisons
    (output / 'comparison.json').write_text(json.dumps(receipt, indent=2) + '\n')
    require(not differences(comparisons['buddy-historical-current']), 'Buddy printed theories changed')
    require(not differences(comparisons['query-baseline-current']), 'Baseline/current query printed theories changed')
    if comparisons['query-historical-current']['selected_differences']:
        print('AFFECTED_QUERY_SMT_REPLAY_REQUIRED', comparisons['query-historical-current']['selected_differences'], flush=True)
    print('COMPARISON_ONLY_COMPLETE', output, flush=True)


def compare_core(comparison, checkpoint):
    """Reconsume a completed comparison and the independently qualified core."""
    import vec_bounds
    checkout = run_receipt.checkout(ROOT)
    comparison, checkpoint = comparison.resolve(), checkpoint.resolve()
    original = (comparison / 'comparison.json').read_bytes()
    data = json.loads(original)
    core_original = (checkpoint / 'inputs.json').read_bytes()
    core = json.loads(core_original)
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    require(data['tools'] == core['binaries'] == binaries, 'Core/query tools differ')
    require(core['factory'] == BASE and core['sdk'] == checkout['sdk'] == SDK
            and core['scope'] == 'all' and core['negative_control'] is None,
            'Wrong full-core checkpoint identity/scope')
    case = data['cases']['query-current']
    query = comparison / 'query-current'
    run_receipt.verify_staged(query, case['staged'])
    require(manifest(query / 'theories', '.why') == case['printed'], 'Query printed inventory changed')
    require(all(creusot.sha(Path(path)) == digest for path, digest in case['inventory_inputs'].items()),
            'Query translation/import/tool input changed')
    require(not differences(data['comparisons']['query-baseline-current'])
            and not data['comparisons']['query-historical-current']['selected_differences'],
            'Query has pending affected-scope qualification')
    core_theories = checkpoint / 'goal-inventory'
    before = manifest(core_theories, '.why')
    expected_paths = {'page_pool/proof/' + str(Path(name).parent) + '.why': name
                      for name in creusot_report.EXPECTED}
    originals = {str(Path(name).with_suffix('.why')) for name in creusot.ORIGINAL_SOURCE_GOALS}
    require(set(before) == set(expected_paths) | originals, 'Incomplete full-core theory tree')
    goals = {name: creusot_report.theory_goals((core_theories / path).read_text())
             for path, name in expected_paths.items()}
    reports = checkpoint / 'verif/page_pool_creusot_rlib/page_pool/proof'
    report_hashes = {str(path.relative_to(reports)): creusot.sha(path) for path in reports.rglob('proof.json')}
    summary = creusot_report.validate_directory(reports, goals, creusot_report.EXPECTED)
    result = compare(core_theories, query / 'theories')
    additions = {'page_pool/proof/' + str(Path(name).parent) + '.why' for name in vec_bounds.NEW}
    additions.add('page_pool/impl_Clone_for_VecBounds/clone.why')
    output = creusot.TEMP / ('physical-core-comparison-'
        + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    record = {'invocation': checkout, 'scope': 'Raw printed-core comparison and report reconsumption only; no SMT',
        'comparison': str(comparison), 'comparison_sha256': hashlib.sha256(original).hexdigest(),
        'core_checkpoint': str(checkpoint), 'core_receipt_sha256': hashlib.sha256(core_original).hexdigest(),
        'core_source': {'factory': core['factory'], 'sdk': core['sdk']}, 'core_summary': summary,
        'core_theories': before, 'core_reports': report_hashes, 'comparison_result': result}
    require(run_receipt.checkout(ROOT) == checkout and binaries == creusot.validate_binaries(), 'Invocation changed')
    require((comparison / 'comparison.json').read_bytes() == original
            and (checkpoint / 'inputs.json').read_bytes() == core_original
            and manifest(core_theories, '.why') == before
            and manifest(query / 'theories', '.why') == case['printed']
            and report_hashes == {str(path.relative_to(reports)): creusot.sha(path) for path in reports.rglob('proof.json')},
            'Comparison inputs changed')
    (output / 'comparison.json').write_text(json.dumps(record, indent=2) + '\n')
    require(not result['changed'] and not result['removed'] and set(result['added']) == additions,
            'Core/query theory delta requires affected-scope replay: ' + str(output))
    print('CORE_COMPARISON_ONLY_PASS', summary, output, flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--comparison', type=Path)
    parser.add_argument('--core-checkpoint', type=Path)
    args = parser.parse_args()
    try:
        require(bool(args.comparison) == bool(args.core_checkpoint), 'Both comparison paths are required')
        with ExitStack() as stack:
            for name in ('.physical-theory-comparison.lock', '.creusot-runner.lock', '.buddy-owner.lock', '.vec-bounds.lock'):
                lease = stack.enter_context((creusot.TEMP / name).open('w'))
                fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
            if args.comparison:
                compare_core(args.comparison, args.core_checkpoint)
            else:
                run()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(1)
