"""The reviewed batch-eight checkpoint roles; no count-based discovery."""
from pathlib import Path
import hashlib
import json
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
    for action in audit['actions']:
        output = path.parent / action['output']
        for name, digest in action['artifact_hashes'].items():
            require(checkpoint_seal.sha(output / name) == digest, 'Historical audited artifact changed: ' + name)
        metadata = json.loads((output / 'inputs.json').read_text())
        run_receipt.verify_staged(output, metadata['staged'])
        for native in action['native']:
            root = Path(native['output'])
            for filename, key in (('result.json', 'result_sha256'), ('run.log', 'log_sha256'), ('inputs.json', 'inputs_sha256')):
                require(checkpoint_seal.sha(root / filename) == native[key], 'Audited native artifact changed')
            run_receipt.verify_staged(root, native['staged_sha256'])
    return {'path': str(path.resolve()), 'sha256': AUDIT_SHA, 'actions': len(audit['actions'])}


def import_reference(output, role, factory, seal_path, audit=None):
    summary, metadata = reconsume(output, role, factory)
    qualification = {'role': role, 'summary': summary, 'review': 'pending owner digest approval; no new SMT'}
    if role == 'core':
        if Path(output).name == FIXED['core'][1]:
            require(audit is not None, 'Original core historical import requires its independently reviewed audit')
        if audit is not None:
            qualification['audit'] = check_audit(audit)
    digest = checkpoint_seal.capture(output, kind='historical-reconsumption', qualification=qualification,
        seal_path=seal_path)
    return digest, summary


def references(path, digest):
    path = Path(path)
    require(checkpoint_seal.sha(path) == digest, 'Unreviewed reference-map digest')
    data = json.loads(path.read_text())
    require(set(data) == set(MODULES), 'Exact core/claim/buddy/slab/resize/query reference map required')
    for role, reference in data.items():
        require(set(reference) == {'path', 'factory', 'seal', 'seal_sha256'}, 'Unreviewed reference-map fields')
        record = checkpoint_seal.verify(reference['path'], reference['seal_sha256'], factory=reference['factory'],
            sdk=SDK, tools=creusot.validate_binaries(), seal_path=reference['seal'])
        require(record['qualification']['role'] == role, 'Seal role differs from reviewed map')
        summary, _ = reconsume(reference['path'], role, reference['factory'])
        require(summary == record['qualification']['summary'], 'Sealed proof summary differs')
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
