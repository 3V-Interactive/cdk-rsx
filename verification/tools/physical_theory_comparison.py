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
import composition_checkpoint as checkpoints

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
expected = {**module.creusot_report.EXPECTED, **module.NEW} if sys.argv[2] == 'vec_bounds' else module.EXPECTED
data = {'expected': expected, 'original': {name: sorted(goals) for name, goals in getattr(module, 'ORIGINAL', getattr(module, 'ORIGINAL_GOALS', {})).items()},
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
    prefix = {'vec_bounds': 'page_pool/proof', 'resize_entry': 'resize'}.get(module, 'proof')
    proof = translation / prefix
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
    checkpoints.candidate_delta(comparisons['query-baseline-current'])
    checkpoints.require_selected_unchanged(comparisons['query-historical-current']['selected_differences'])
    print('COMPARISON_ONLY_COMPLETE', output, flush=True)


def compare_core(comparison, references_path, references_sha):
    """Reconsume a completed comparison and the independently qualified core."""
    import vec_bounds
    checkout = run_receipt.checkout(ROOT)
    comparison = comparison.resolve()
    references = checkpoints.references(references_path, references_sha)
    checkpoint = Path(references['core']['path'])
    claim_checkpoint = Path(references['claim']['path'])
    original = (comparison / 'comparison.json').read_bytes()
    data = json.loads(original)
    require(data['invocation'] == checkout, 'Query comparison must use this exact combined source freeze')
    core_original = (checkpoint / 'inputs.json').read_bytes()
    core = json.loads(core_original)
    checkpoints.core_source_match(core, json.loads((claim_checkpoint / 'inputs.json').read_text()))
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    require(data['tools'] == core['binaries'] == binaries, 'Core/query tools differ')
    require(core['factory'] == BASE and core['sdk'] == checkout['sdk'] == SDK
            and core['scope'] == 'all' and core['negative_control'] is None,
            'Wrong full-core checkpoint identity/scope')
    case = data['cases']['query-current']
    query = comparison / 'query-current'
    query_reference = references['query']
    query_metadata = json.loads((Path(query_reference['path']) / 'inputs.json').read_text())
    query_inputs_match(query_metadata, checkout['sdk'], binaries)
    query_delta = compare(Path(query_reference['path']) / 'goal-inventory', query / 'theories')
    require(not differences(query_delta), 'Fresh query proof context differs from combined translation')
    staged_source_match(case['staged'], query_metadata['staged'])
    run_receipt.verify_staged(query, case['staged'])
    require(manifest(query / 'theories', '.why') == case['printed'], 'Query printed inventory changed')
    require(all(creusot.sha(Path(path)) == digest for path, digest in case['inventory_inputs'].items()),
            'Query translation/import/tool input changed')
    checkpoints.candidate_delta(data['comparisons']['query-baseline-current'])
    checkpoints.require_selected_unchanged(data['comparisons']['query-historical-current']['selected_differences'])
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
    require(set(result['changed']) == {checkpoints.DELTA}
            and result['changed'][checkpoints.DELTA] == {'before_sha256': checkpoints.DELTA_BEFORE,
                                                       'after_sha256': checkpoints.DELTA_AFTER}
            and not result['removed'] and set(result['added']) == additions,
            'Core/query theory delta requires affected-scope replay: ' + str(output))
    require((query / 'theories' / checkpoints.DELTA).read_bytes()
            == (claim_checkpoint / 'goal-inventory' / checkpoints.DELTA).read_bytes(),
            'Query owning caller differs from the qualified fb theory')
    record['claim_reference'] = references['claim']
    record['query_reference'] = query_reference
    record['query_input_reuse'] = {'producer_factory': query_metadata['factory'], 'sources': query_metadata['sources']}
    record['query_comparison'] = query_delta
    record['references_sha256'] = references_sha
    # All checked and original theories in the claim context must match the
    # current query context, not just the one overridden caller.
    claim_comparison = compare(claim_checkpoint / 'goal-inventory', query / 'theories')
    require(not claim_comparison['changed'] and not claim_comparison['removed']
            and set(claim_comparison['added']) == additions, 'Claim/query complete context differs')
    record['claim_comparison'] = claim_comparison
    record['components'] = {}
    component_inventories = []
    for role in ('buddy', 'slab', 'resize'):
        checkpoints.native_source_match(references[role])
        component = output / role
        metadata = stage(ROOT, component, checkpoints.MODULES[role])
        component_case, inventory = translate_and_print(component, checkpoints.MODULES[role], metadata,
            lambda: require(run_receipt.checkout(ROOT) == checkout, 'Combined source changed'))
        reference = Path(references[role]['path'])
        delta = compare(reference / 'goal-inventory', component / 'theories')
        require(not differences(delta), role + ' complete printed theory tree differs')
        previous = json.loads((reference / 'inputs.json').read_text())['staged']
        staged_source_match(component_case['staged'], previous)
        inventory.verify()
        component_inventories.append(inventory)
        record['components'][role] = {'reference': references[role], 'case': component_case, 'comparison': delta}
    checkpoints.references(references_path, references_sha)
    query_inputs_match(query_metadata, checkout['sdk'], binaries)
    for inventory in component_inventories:
        inventory.verify()
    for role, component in record['components'].items():
        run_receipt.verify_staged(output / role, component['case']['staged'])
        require(manifest(output / role / 'theories', '.why') == component['case']['printed'], 'Component theories changed')
    require(run_receipt.checkout(ROOT) == checkout and binaries == creusot.validate_binaries(), 'Combined inputs changed')
    (output / 'comparison.json').write_text(json.dumps(record, indent=2) + '\n')
    print('CORE_COMPARISON_ONLY_PASS', summary, output, flush=True)


def staged_source_match(current, previous):
    def source(staged):
        return {name: digest for name, digest in staged.items()
                if name.startswith('src/') or name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')}
    require(source(current) == source(previous), 'Component staged source/contract bytes differ')


def query_inputs_match(metadata, sdk, tools):
    """Reuse a producer identity only when every captured proof input still matches."""
    require(metadata['sdk'] == sdk and metadata['binaries'] == tools and metadata['sources'],
            'Qualified query SDK/tool/input identity differs')
    for name, digest in metadata['sources'].items():
        relative = Path(name)
        require(not relative.is_absolute() and '..' not in relative.parts
                and (ROOT / relative).is_file() and creusot.sha(ROOT / relative) == digest,
                'Captured query proof input differs: ' + name)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--comparison', type=Path)
    parser.add_argument('--references', type=Path)
    parser.add_argument('--references-sha256')
    parser.add_argument('--import-reference', choices=tuple(checkpoints.MODULES))
    parser.add_argument('--checkpoint', type=Path)
    parser.add_argument('--factory')
    parser.add_argument('--historical-core-audit', type=Path)
    parser.add_argument('--external-evidence', type=Path)
    parser.add_argument('--external-evidence-sha256')
    args = parser.parse_args()
    try:
        with creusot.cache_lease():
            require(bool(args.comparison) == bool(args.references) == bool(args.references_sha256), 'Reviewed comparison map required')
            require(bool(args.external_evidence) == bool(args.external_evidence_sha256), 'Both external evidence pins are required')
            with ExitStack() as stack:
                for name in ('.physical-theory-comparison.lock', '.creusot-runner.lock', '.buddy-owner.lock', '.vec-bounds.lock'):
                    lease = stack.enter_context((creusot.TEMP / name).open('w'))
                    fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
                if args.import_reference:
                    require(args.checkpoint and args.factory and not args.comparison, 'Historical checkpoint identity required')
                    output = creusot.TEMP / ('composition-reference-' + args.import_reference + '-' + uuid.uuid4().hex[:8])
                    output.mkdir()
                    digest, summary = checkpoints.import_reference(args.checkpoint, args.import_reference, args.factory,
                        output / 'checkpoint-seal.json', args.historical_core_audit,
                        args.external_evidence, args.external_evidence_sha256)
                    print('HISTORICAL_RECONSUMPTION_PENDING_OWNER_APPROVAL', digest, summary, output, flush=True)
                elif args.comparison:
                    compare_core(args.comparison, args.references, args.references_sha256)
                else:
                    run()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(1)
