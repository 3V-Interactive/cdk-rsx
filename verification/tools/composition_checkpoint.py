"""The reviewed batch-eight checkpoint roles; no count-based discovery."""
from pathlib import Path
import hashlib
import json
import re
import subprocess

import checkpoint_seal
import creusot
import creusot_report
import run_receipt

SDK = '16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3'
BASE = 'af6f967362a299ec973c89d5b7cfaec813c1a678'
CLAIM = 'fb091872053c822f7ac74cd674c33e61c294c76d'
FIXED = {
    'core': (BASE, 'creusot-20261106T020426Z-48876649'),
    'claim': (CLAIM, 'creusot-20261106T021432Z-57888d70'),
    'buddy': ('aeb3338af6376bbd5748c8b4a87dd557fdc57e44', 'buddy-owner-20261106T022317Z-positive-efc8a324'),
}
MODULES = {'core': 'creusot', 'claim': 'creusot', 'buddy': 'buddy_owner',
           'slab': 'slab_embedding', 'resize': 'resize_entry', 'query': 'vec_bounds'}
AUDIT_SHA = 'dc1be6b466a029bd402b5d848b64272552f69e3cec2142e1c1946fb97dfc78c9'
DELTA = 'page_pool/proof/provider/resource_admission/committed_claim_borrowed_image.why'
DELTA_BEFORE = '2dc6a13245f54f03b3196b2f14c8ebd5e210363a55d15b4951cd9bff5df7832d'
DELTA_AFTER = 'fafd26b0462e352fcbeedf13381d3785a92eba00c8028057c2f31bdca8f9bfc6'


def require(ok, message):
    run_receipt.require(ok, 'Composition: ' + message)


def role_scope(role):
    module = __import__(MODULES[role])
    if role in ('core', 'claim'):
        expected = creusot_report.EXPECTED if role == 'core' else creusot.scope_reports('claim-chain')
        return module, expected, creusot_report.EXPECTED, creusot.ORIGINAL_SOURCE_GOALS, 'page_pool/proof'
    if role == 'query':
        return module, module.EXPECTED, {**creusot_report.EXPECTED, **module.NEW}, module.ORIGINAL, 'page_pool/proof'
    originals = getattr(module, 'ORIGINAL_GOALS', {})
    return module, module.EXPECTED, module.EXPECTED, originals, ('resize' if role == 'resize' else 'proof')


def source_hashes(metadata):
    """Historical source bytes are checked against their original Git objects."""
    require(metadata['sources'] and metadata['staged'], 'Missing historical source/stage bindings')
    for name, digest in metadata['sources'].items():
        path = Path(name)
        require(not path.is_absolute() and '..' not in path.parts, 'Non-source historical input')
        repo, revision, relative = creusot.ROOT, metadata['factory'], name
        if name.startswith('cdk-rsx/'):
            repo, revision, relative = creusot.ROOT / 'cdk-rsx', SDK, name[len('cdk-rsx/'):]
        blob = subprocess.check_output(['git', '-C', str(repo), 'show', revision + ':' + relative])
        require(hashlib.sha256(blob).hexdigest() == digest, 'Historical Git source differs: ' + name)


def reconsume(output, role, factory):
    output = Path(output)
    metadata = json.loads((output / 'inputs.json').read_text())
    require(role in MODULES and metadata['factory'] == factory and metadata['sdk'] == SDK,
            'Wrong reference source identity')
    if role in FIXED:
        # Fresh requalification can have a new output ID. The source role is
        # fixed; the owner approves that particular artifact seal separately.
        require(factory == FIXED[role][0], 'Unreviewed fixed checkpoint source role')
    require(metadata.get('negative_control') is None and metadata.get('control') is None,
            'Negative reference cannot supply a positive')
    if role in ('core', 'claim'):
        require(metadata['scope'] == ('all' if role == 'core' else 'claim-chain'), 'Wrong core reference scope')
    source_hashes(metadata)
    run_receipt.verify_staged(output, metadata['staged'])
    require(metadata['binaries'] == creusot.validate_binaries(), 'Reference tool/configuration differs')
    _, selected, complete, originals, prefix = role_scope(role)
    theories = output / 'goal-inventory'
    expected_paths = {prefix + '/' + str(Path(name).parent) + '.why': name for name in complete}
    original_paths = {str(Path(name).with_suffix('.why')): frozenset(goals) for name, goals in originals.items()}
    actual = {path.relative_to(theories).as_posix() for path in theories.rglob('*.why')}
    require(actual == set(expected_paths) | set(original_paths), 'Reference theory tree incomplete/unexpected')
    goals = {name: creusot_report.theory_goals((theories / path).read_text()) for path, name in expected_paths.items()}
    require(all(creusot_report.theory_goals((theories / path).read_text(), extra_names=('refines',)) == names
                for path, names in original_paths.items()), 'Original-source classification differs')
    translation = output / 'verif/page_pool_creusot_rlib'
    for path in expected_paths:
        coma = translation / Path(path).with_suffix('.coma')
        creusot_report.audit_checked_coma(coma.read_text(), source_path=coma)
    summary = creusot_report.validate_directory(translation / prefix,
        {name: goals[name] for name in selected}, selected)
    return summary, metadata


def check_audit(path):
    """Explicit import of the one independently reviewed af6 audit, not an old-format reader."""
    path = Path(path)
    require(checkpoint_seal.sha(path) == AUDIT_SHA, 'Unreviewed historical core audit')
    audit = json.loads(path.read_text())
    require(audit['status'] == 'PASS' and audit['qualification_factory'] == BASE and audit['sdk'] == SDK,
            'Historical core audit identity differs')
    external = {str(path.resolve()): AUDIT_SHA}
    for action in audit['actions']:
        output = path.parent / action['output']
        for name, digest in action['artifact_hashes'].items():
            require(checkpoint_seal.sha(output / name) == digest, 'Historical audited artifact changed: ' + name)
            external[str(output / name)] = digest
        metadata = json.loads((output / 'inputs.json').read_text())
        run_receipt.verify_staged(output, metadata['staged'])
        for native in action['native']:
            root = Path(native['output'])
            for filename, key in (('result.json', 'result_sha256'), ('run.log', 'log_sha256'), ('inputs.json', 'inputs_sha256')):
                require(checkpoint_seal.sha(root / filename) == native[key], 'Audited native artifact changed')
                external[str(root / filename)] = native[key]
            run_receipt.verify_staged(root, native['staged_sha256'])
            external.update({str(root / name): digest for name, digest in native['staged_sha256'].items()})
        for compiler in action['compilers'].values():
            external[compiler['path']] = compiler['rustc_sha256']
    return {'path': str(path.resolve()), 'sha256': AUDIT_SHA, 'actions': len(audit['actions'])}, external


def extra_artifacts(role, extras, factory):
    """Bind the exact owner-declared missing records; existing validators establish semantics."""
    required = {'bins', 'native'} if role == 'buddy' else {'native'} if role in ('slab', 'resize') else set()
    require(type(extras) is dict and set(extras) - {'cohorts'} == required, 'Incomplete declared external extras')
    result = {}
    if 'bins' in extras:
        require(set(extras['bins']) == {'buddy-bins', 'buddy-bins-negative', 'buddy-bins-heap-negative'},
                'Complete three-suite buddy bin family required')
        for root in extras['bins'].values():
            root = Path(root)
            metadata = json.loads((root / 'inputs.json').read_text())
            require(metadata['factory'] == factory and metadata['sdk'] == SDK, 'Buddy bin source differs')
            run_receipt.verify_staged(root, metadata['staged'])
            names = {'inputs.json', 'result.json', 'run.log'} | set(metadata['staged'])
            result.update({str(root / name): checkpoint_seal.sha(root / name) for name in names})
    if 'native' in extras:
        declared = extras['native']
        require(set(declared) == {'record', 'factory', 'output'}, 'Exact native record/source/output required')
        path = Path(declared['record'])
        native_output = Path(declared['output'])
        require(path.is_relative_to(native_output), 'Native record escapes its declared output')
        data = json.loads(path.read_text())
        require(data['checkout'] == {'factory': declared['factory'], 'sdk': SDK}, 'Native witness source differs')
        result[str(path)] = checkpoint_seal.sha(path)
        result[data['compiler']['path']] = data['compiler']['sha256']
        sentinel = {'buddy': 'BUDDY_OWNER_NATIVE_OK', 'slab': 'SLAB_EMBEDDING_NATIVE_OK', 'resize': 'RESIZE_ENTRY_NATIVE_OK'}[role]
        require(len(data['witnesses']) == 1, 'Complete fixed native witness required')
        for source, record in data['witnesses'].items():
            require(set(record['files']) == {'witness.rs', 'witness', 'compile.stdout', 'compile.stderr', 'run.stdout', 'run.stderr'}
                and record['compile_exit_code'] == record['run_exit_code'] == 0 and record['sentinel'] == sentinel,
                'Native witness artifact record differs')
            directory = path.parent / Path(source).stem
            result.update({str(directory / name): digest for name, digest in record['files'].items()})
        for artifact in native_output.rglob('*'):
            require(not artifact.is_symlink(), 'Symlinked native witness artifact')
            if artifact.is_file():
                digest = checkpoint_seal.sha(artifact)
                require(str(artifact) not in result or result[str(artifact)] == digest,
                        'Recorded native witness artifact changed')
                result[str(artifact)] = digest
    for root in extras.get('cohorts', []):
        root = Path(root)
        result.update({str(root / name): digest for name, digest in checkpoint_seal.files(root).items()})
        result.update(recorded_artifacts(root, role))
    return result


def recorded_artifacts(output, role):
    known = {}
    if role in ('buddy', 'slab'):
        metadata = json.loads((Path(output) / 'inputs.json').read_text())
        # These two runners reject erasure before importing native evidence.
        # Logical/positive cohorts must still have every recorded bridge.
        if metadata['control'] == 'erasure':
            return known
    bridge_names = {'core': ('equality-bridge.json',), 'claim': ('equality-bridge.json',), 'query': ('equality-bridge.json',),
                    'buddy': ('numeric-bridge.json', 'bitmap-bridge.json')}.get(role, ())
    for name in bridge_names:
        known.update(checkpoint_seal.bridge_artifacts(json.loads((Path(output) / name).read_text()),
            compiler_digest='sha256' if role == 'buddy' else 'rustc_sha256'))
    if role == 'slab':
        import slab_embedding_native
        records = json.loads((Path(output) / 'native-imports.json').read_text())['records']
        require(set(records) == set(slab_embedding_native.SUITES), 'Complete fixed six-suite slab family required')
        for record in records.values():
            known.update({str(Path(record['output']) / name): digest for name, digest in record['hashes'].items()})
    return known


def import_reference(output, role, factory, seal_path, audit=None, external_evidence=None, external_sha=None):
    summary, metadata = reconsume(output, role, factory)
    qualification = {'role': role, 'summary': summary, 'review': 'pending owner digest approval; no new SMT'}
    external = {}
    if role == 'core':
        if Path(output).name == FIXED['core'][1]:
            require(audit is not None, 'Original core historical import requires its independently reviewed audit')
        if audit is not None:
            qualification['audit'], external = check_audit(audit)
    if external_evidence is not None:
        path = Path(external_evidence).resolve()
        require(checkpoint_seal.sha(path) == external_sha, 'Unreviewed external evidence map')
        evidence = json.loads(path.read_text())
        require(type(evidence) is dict and set(evidence) == {'files', 'extras'}, 'Invalid external evidence map fields')
        provided = evidence['files']
        require(type(provided) is dict and provided and all(Path(name).is_absolute() and '..' not in Path(name).parts
            and isinstance(digest, str) and re.fullmatch('[0-9a-f]{64}', digest)
            for name, digest in provided.items()), 'Invalid external evidence digest map')
        require(all(name not in external or external[name] == digest for name, digest in provided.items()),
                'External map changes an independently audited digest')
        required_extras = extra_artifacts(role, evidence['extras'], factory)
        require(all(provided.get(name) == digest for name, digest in required_extras.items()),
                'External map omits or changes declared cohort/native extras')
        external.update(provided)
        external[str(path)] = external_sha
        qualification['external_evidence'] = {'path': str(path), 'sha256': external_sha}
    else:
        require(role == 'core' and audit is not None, 'Owner-pinned external evidence map required')
    known = recorded_artifacts(output, role)
    require(all(external.get(name) == digest for name, digest in known.items()),
            'External evidence map omits or changes a recorded native producer artifact')
    external.update(creusot_report.input_hashes([creusot.TOOL / 'share/why3find/packages/creusot'],
        [creusot.TOOL / 'bin/why3', creusot.TOOL / 'creusot_why3.conf']))
    digest = checkpoint_seal.capture(output, kind='historical-reconsumption', qualification=qualification,
        seal_path=seal_path, external=external)
    return digest, summary


def checked_reference(role, reference):
    require(set(reference) == {'path', 'factory', 'seal', 'seal_sha256'}, 'Unreviewed reference-map fields')
    record = checkpoint_seal.verify(reference['path'], reference['seal_sha256'], factory=reference['factory'],
        sdk=SDK, tools=creusot.validate_binaries(), seal_path=reference['seal'])
    require(record['qualification']['role'] == role, 'Seal role differs from reviewed map')
    require(record['external'], 'Checkpoint lacks external evidence bindings')
    summary, _ = reconsume(reference['path'], role, reference['factory'])
    require(summary == record['qualification']['summary'], 'Sealed proof summary differs')
    return record


def upstream(path, digest):
    """The only downstream core reuse: exactly the reviewed af6+fb roles."""
    path = Path(path).resolve()
    require(checkpoint_seal.sha(path) == digest, 'Unreviewed upstream-map digest')
    data = json.loads(path.read_text())
    require(set(data) == {'core', 'claim'}, 'Exact core/claim upstream map required')
    bindings = {str(path): digest}
    for role, reference in data.items():
        record = checked_reference(role, reference)
        groups = ({reference['seal']: reference['seal_sha256']}, record['external'],
                  {str(Path(reference['path']) / name): value for name, value in record['files'].items()})
        for group in groups:
            for name, value in group.items():
                require(name not in bindings or bindings[name] == value, 'Conflicting upstream artifact digests')
                bindings[name] = value
    core_source_match(*(json.loads((Path(data[role]['path']) / 'inputs.json').read_text())
                        for role in ('core', 'claim')))
    return data, bindings


def query_core_context(theories, data):
    """Check the complete 233-theory query context, including all 217 core theories."""
    import vec_bounds
    theories = Path(theories)
    core = Path(data['core']['path']) / 'goal-inventory'
    claim = Path(data['claim']['path']) / 'goal-inventory'
    checked = {'page_pool/proof/' + str(Path(name).parent) + '.why' for name in creusot_report.EXPECTED}
    originals = {str(Path(name).with_suffix('.why')) for name in creusot.ORIGINAL_SOURCE_GOALS}
    additions = {'page_pool/proof/' + str(Path(name).parent) + '.why' for name in vec_bounds.NEW}
    additions.add('page_pool/impl_Clone_for_VecBounds/clone.why')
    paths = list(theories.rglob('*.why'))
    require(all(not path.is_symlink() for path in paths) and
            {path.relative_to(theories).as_posix() for path in paths} == checked | originals | additions,
            'Complete query theory context differs')
    for name in checked | originals:
        before, proved, current = (root / name for root in (core, claim, theories))
        if name == DELTA:
            require(checkpoint_seal.sha(before) == DELTA_BEFORE and checkpoint_seal.sha(proved) == DELTA_AFTER,
                    'Unreviewed upstream caller override')
        else:
            require(before.read_bytes() == proved.read_bytes(), 'Unreviewed upstream core delta: ' + name)
        require(current.read_bytes() == proved.read_bytes(), 'Query differs from qualified core theory: ' + name)
    return {str(path.resolve()): checkpoint_seal.sha(path) for path in paths}


def query_upstream(theories, path, digest):
    data, bindings = upstream(path, digest)
    bindings.update(query_core_context(theories, data))
    return data, bindings


def references(path, digest):
    path = Path(path)
    require(checkpoint_seal.sha(path) == digest, 'Unreviewed reference-map digest')
    data = json.loads(path.read_text())
    require(set(data) == set(MODULES), 'Exact core/claim/buddy/slab/resize/query reference map required')
    for role, reference in data.items():
        record = checked_reference(role, reference)
        if role == 'query':
            qualification = record['qualification']
            require(qualification['scope'] == 'query-local-15-with-checked-core', 'Query lacks fixed upstream reuse qualification')
            parent = qualification['upstream']
            parents, bindings = query_upstream(Path(reference['path']) / 'goal-inventory', parent['path'], parent['sha256'])
            require(parents == {name: data[name] for name in ('core', 'claim')}, 'Query upstream differs from composition map')
            require(all(record['external'].get(name) == value for name, value in bindings.items()),
                    'Query seal omits upstream evidence')
    return data


def candidate_delta(result):
    require(not result['added'] and not result['removed'] and set(result['changed']) == {DELTA}
            and result['changed'][DELTA] == {'before_sha256': DELTA_BEFORE, 'after_sha256': DELTA_AFTER},
            'Candidate differs from the exact reviewed af6/fb theory map')


def require_selected_unchanged(paths):
    require(not paths, 'Selected query differences require unperformed SMT replay: ' + str(paths))


def core_source_match(core, claim):
    """Trusted Rust bodies can disappear from Why theories; pin proof/SDK bytes too."""
    override = 'verification/proofs/page-pool/creusot/resource_admission.rs'
    for name, digest in core['sources'].items():
        if name.startswith(('verification/proofs/', 'cdk-rsx/')):
            expected = claim['sources'][name] if name == override else digest
            require(checkpoint_seal.sha(creusot.ROOT / name) == expected,
                    'Combined core source/contract bytes differ: ' + name)


def native_source_match(reference):
    record = json.loads(Path(reference['seal']).read_text())
    evidence = json.loads(Path(record['qualification']['external_evidence']['path']).read_text())
    native = json.loads(Path(evidence['extras']['native']['record']).read_text())
    for name, digest in native['sources'].items():
        if name.startswith(('verification/proofs/', 'cdk-rsx/')):
            require(checkpoint_seal.sha(creusot.ROOT / name) == digest,
                    'Combined native Rust/SDK source differs: ' + name)
