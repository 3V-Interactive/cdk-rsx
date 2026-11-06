"""Manifest snapshots and authored negative identities stay bound before admission."""
from contextlib import ExitStack
from pathlib import Path
import copy
import json
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import kani
import minima_generations
import stable_authority
import target_configs


def negative_report(suite, harnesses, marker, manifest=None):
    required = kani.kani_obligations.required(suite, harnesses, manifest=manifest)
    results = []
    for harness, obligations in required.items():
        checks = [item.check() for item in obligations]
        target = next(check for check in checks if check['category'] == 'assertion'
                      and kani.kani_obligations.normalized(check['description'])
                      == kani.kani_obligations.normalized(json.dumps(marker)))
        target['status'] = 'Failure'
        results.append({'harness_id': harness, 'status': 'Failure', 'checks': checks})
    return {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
        'cbmc': kani.PIN['cbmc_version'] + ' pinned'}, 'metadata': {'target': kani.PIN['target']},
        'verification_results': {'summary': {'status': 'completed', 'executed': 1,
            'total_harnesses': 1, 'successful': 0, 'failed': 1}, 'results': results}}


class ManifestSnapshotAdmission(unittest.TestCase):
    def test_selector_change_between_parse_and_capture_is_refused_before_launch(self):
        cases = ((stable_authority, 'leases', 'stable-authority-leases'),
                 (minima_generations, 'owners', 'minima-generations-owners'))
        for subject, suite, key in cases:
            with self.subTest(subject=subject.__name__), \
                 tempfile.TemporaryDirectory(dir=kani.TEMP) as directory, ExitStack() as stack:
                manifest_path = Path(directory) / 'manifest.toml'
                original = subject.MANIFEST.read_bytes()
                manifest_path.write_bytes(original)
                parsed = tomllib.loads(original.decode())
                selectors = list(parsed['suites'][key].values())
                changed = original.replace(json.dumps(selectors[0][0]).encode(),
                                           json.dumps(selectors[1][0]).encode(), 1)
                self.assertNotEqual(changed, original)
                self.assertEqual(tomllib.loads(changed.decode())['files'], parsed['files'])
                required = kani.kani_obligations.required
                def selected(*args, **kwargs):
                    result = required(*args, **kwargs)
                    manifest_path.write_bytes(changed)
                    return result
                stack.enter_context(patch.dict(kani.EXPECTED_HARNESSES))
                stack.enter_context(patch.dict(kani.NEGATIVE_CONTROLS))
                stack.enter_context(patch.object(subject, 'MANIFEST', manifest_path))
                stack.enter_context(patch.object(subject, 'inputs', return_value=[manifest_path]))
                stack.enter_context(patch.object(subject.run_receipt, 'checkout', return_value={}))
                stack.enter_context(patch.object(kani.kani_obligations, 'required', side_effect=selected))
                authenticate = stack.enter_context(patch.object(kani.kani_install, 'capture'))
                launch = stack.enter_context(patch.object(subject.subprocess, 'run'))
                with self.assertRaisesRegex(RuntimeError, 'parsed manifest differs from captured source'):
                    subject.run(suite)
                authenticate.assert_not_called()
                launch.assert_not_called()


class AuthoredNegativeAdmission(unittest.TestCase):
    def test_the_exact_authored_failure_and_required_cover_are_both_mandatory(self):
        cases = ((stable_authority, 'early-negative'), (target_configs, 'target-width-negative'))
        for subject, suite in cases:
            with self.subTest(subject=subject.__name__), tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
                output = Path(directory)
                stack.enter_context(patch.dict(kani.EXPECTED_HARNESSES))
                stack.enter_context(patch.dict(kani.NEGATIVE_CONTROLS))
                if subject is stable_authority:
                    subject.register()
                    key = subject.key(suite)
                    manifest = tomllib.loads(subject.MANIFEST.read_text())
                    report = negative_report(key, subject.SUITES[suite][1], subject.NEGATIVES[suite], manifest)
                    consume = lambda: subject.validate(output, suite, 1, manifest)
                else:
                    kani.EXPECTED_HARNESSES.update(subject.EXPECTED)
                    marker = 'NEGATIVE_CONTROL_HEADER_WIDTH_LOSSLESS'
                    kani.NEGATIVE_CONTROLS[suite] = marker
                    report = negative_report(suite, subject.EXPECTED[suite], marker)
                    consume = lambda: subject.validate_kani_run(output, suite, 1)
                (output / 'run.log').write_text('')
                (output / 'result.json').write_text(json.dumps(report))
                consume()
                for field, value in (('file', str(output / 'other.rs')), ('line', '1'), ('column', '1')):
                    changed = copy.deepcopy(report)
                    checks = changed['verification_results']['results'][0]['checks']
                    authored = next(check for check in checks if check['status'] == 'Failure')
                    authored['status'] = 'Success'
                    copied = copy.deepcopy(authored)
                    copied['status'] = 'Failure'
                    copied['location'][field] = value
                    checks.append(copied)
                    (output / 'result.json').write_text(json.dumps(changed))
                    with self.subTest(field=field), self.assertRaisesRegex(RuntimeError, 'designated source assertion'):
                        consume()
                for mutate in ('cover-missing', 'cover-unsatisfied', 'extra-failure'):
                    changed = copy.deepcopy(report)
                    checks = changed['verification_results']['results'][0]['checks']
                    cover = next(check for check in checks if check['category'] == 'cover')
                    if mutate == 'cover-missing': checks.remove(cover)
                    elif mutate == 'cover-unsatisfied': cover['status'] = 'Unsatisfied'
                    else:
                        extra = copy.deepcopy(next(check for check in checks if check['status'] == 'Failure'))
                        extra['location']['line'] = '1'
                        checks.append(extra)
                    (output / 'result.json').write_text(json.dumps(changed))
                    with self.subTest(mutation=mutate), self.assertRaises(RuntimeError): consume()


if __name__ == '__main__':
    unittest.main()
