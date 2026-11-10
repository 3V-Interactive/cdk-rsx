"""Independent source, inventory, native-record and fail-closed controls; no solver."""
import copy
import json
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import kani
import tripwire_window as trip


def synthetic(suite):
    key = 'tripwire-window-' + suite
    manifest = tomllib.loads(trip.MANIFEST.read_text())
    required = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    negative = suite in trip.NEGATIVES
    results = []
    for name in sorted(required):
        checks = [item.check() for item in required[name]]
        if negative:
            marker = trip.NEGATIVES[suite][3]
            for check in checks:
                if check['description'].strip('"') == marker:
                    check['status'] = 'Failure'
        results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
    return {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
            'cbmc': kani.PIN['cbmc_version'] + ' (synthetic test fixture)'},
        'metadata': {'target': kani.PIN['target']},
        'verification_results': {'summary': {'status': 'completed', 'executed': len(results),
            'total_harnesses': len(results), 'successful': 0 if negative else len(results),
            'failed': len(results) if negative else 0}, 'results': results}}


class TripwireWindowTests(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(kani.NEGATIVE_CONTROLS))
        trip.register()
        self.manifest = tomllib.loads(trip.MANIFEST.read_text())

    def validate(self, value, suite):
        return trip.validate_report(value, suite, int(suite in trip.NEGATIVES), self.manifest)

    def test_exact_complete_actual_modules_are_preserved(self):
        for suite, (module, file, _) in trip.SUITES.items():
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as folder:
                output = Path(folder)
                hashes = trip.stage(output, suite)
                trip.verify_stage(output, suite)
                for name in ('source','window','view','error'):
                    expected = (trip.SDK / name / 'mod.rs').read_bytes()
                    actual = (output / (name+'.rs')).read_bytes()
                    self.assertTrue(actual.startswith(expected))
                    if name != module:
                        self.assertEqual(actual, expected)
                self.assertIn(str(trip.PROOFS / 'kani' / file), (output / (module+'.rs')).read_text())
                self.assertEqual(hashes, {name:kani.sha(output/name) for name in hashes})

    def test_resealed_actual_methods_rejected_independently(self):
        for kind,(name,anchor,old,new) in trip.BODY_CONTROLS.items():
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as folder:
                output=Path(folder)
                trip.stage(output,'windows')
                path=output/name
                original=path.read_text()
                method=trip.complete_item(original,anchor)
                self.assertIn(old,method)
                path.write_text(original.replace(method,method.replace(old,new,1),1))
                self.assertNotEqual(path.read_text(),original)
                with self.assertRaisesRegex(RuntimeError,'exact actual source changed'):
                    trip.verify_stage(output,'windows')

    def test_equal_byte_symlink_rejected(self):
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            trip.stage(output,'windows')
            path=output/'source.rs'
            data=path.read_bytes(); path.unlink()
            (output/'copy.rs').write_bytes(data);path.symlink_to(output/'copy.rs')
            with self.assertRaisesRegex(RuntimeError,'exact actual source changed'):
                trip.verify_stage(output,'windows')

    def test_every_declared_positive_and_negative_population_validates(self):
        for suite in trip.SUITES:
            with self.subTest(suite=suite):
                self.validate(synthetic(suite),suite)

    def test_every_authored_assertion_and_cover_is_mandatory(self):
        for suite in trip.SUITES:
            original=synthetic(suite)
            for i,result in enumerate(original['verification_results']['results']):
                for j in range(len(result['checks'])):
                    with self.subTest(suite=suite,harness=i,check=j):
                        altered=copy.deepcopy(original)
                        altered['verification_results']['results'][i]['checks'].pop(j)
                        with self.assertRaises(RuntimeError):self.validate(altered,suite)

    def test_every_assertion_is_reachable_and_cover_satisfied(self):
        for suite in trip.SUITES:
            original=synthetic(suite)
            for i,result in enumerate(original['verification_results']['results']):
                for j,check in enumerate(result['checks']):
                    with self.subTest(suite=suite,harness=i,check=j):
                        altered=copy.deepcopy(original)
                        altered['verification_results']['results'][i]['checks'][j]['status']='Unreachable'
                        with self.assertRaises(RuntimeError):self.validate(altered,suite)

    def test_missing_harness_cannot_be_hidden_by_summary(self):
        for suite in ('windows','reads','publication'):
            altered=synthetic(suite)
            altered['verification_results']['results'].pop()
            n=len(altered['verification_results']['results'])
            altered['verification_results']['summary'].update(executed=n,total_harnesses=n,successful=n)
            with self.assertRaises(RuntimeError):self.validate(altered,suite)

    def test_wrong_negative_failure_location_is_rejected(self):
        for suite in trip.NEGATIVES:
            altered=synthetic(suite)
            for result in altered['verification_results']['results']:
                for check in result['checks']:
                    if check['status']=='Failure':check['location']['line']=str(int(check['location']['line'])+1)
            with self.assertRaisesRegex(RuntimeError,'missing|designated'):self.validate(altered,suite)

    def test_unrelated_pointer_failure_cannot_substitute_for_control(self):
        for suite in trip.NEGATIVES:
            altered=synthetic(suite)
            for result in altered['verification_results']['results']:
                for check in result['checks']:
                    if check['status']=='Failure':check.update(status='Success')
                result['checks'].append({'category':'pointer_dereference','status':'Failure','description':'unrelated pointer failure'})
            with self.assertRaises(RuntimeError):self.validate(altered,suite)

    def test_no_modular_contracts_or_assumed_physical_origin(self):
        for path in (trip.PROOFS/'kani').glob('*.rs'):
            source=path.read_text()
            for forbidden in ('kani::assume','proof_for_contract','stub_verified','#[kani::stub'):
                self.assertNotIn(forbidden,source)
        source=(trip.PROOFS/'kani/publication_support.rs').read_text()
        self.assertIn('Box::leak',source)
        self.assertIn('out.len()',source)
        self.assertIn('first.write(93)',source)
        self.assertIn('out[..length].assume_init_mut()',source)

    def test_all_staged_and_support_sources_are_captured(self):
        captured=set(trip.sources())
        for name in ('source/mod.rs','window/mod.rs','view/mod.rs','error/mod.rs','lib.rs'):
            self.assertIn(trip.SDK/name,captured)
        for path in trip.PROOFS.rglob('*'):
            if path.is_file():self.assertIn(path,captured)
        self.assertIn(trip.MANIFEST,captured)
        self.assertIn(Path(trip.native_witness.__file__),captured)

    def test_dirty_checkout_refused_before_prover_or_native(self):
        with patch.object(trip.run_receipt,'checkout',side_effect=RuntimeError('dirty')):
            with patch.object(trip.subprocess,'run',side_effect=AssertionError('must not execute')):
                for action in (lambda:trip.run('windows'),trip.native,lambda:trip.body_control('pointer')):
                    with self.assertRaisesRegex(RuntimeError,'dirty'):action()

    def test_native_ticket_tamper_rejects_original_record_artifact_and_exit_changes(self):
        # Synthetic admission test only; no compiler/VM execution is fabricated.
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            for name,value in trip.native_staged().items(): (output/name).write_bytes(value)
            for name,value in {'inputs.json':b'{}','witness':b'not executable code',
                'compile.stdout':b'','compile.stderr':b'','run.stdout':b'TRIPWIRE_WINDOW_NATIVE_OK\\n',
                'run.stderr':b''}.items(): (output/name).write_bytes(value)
            (output/'witness').chmod(0o700)
            # Write the exact sentinel separately to keep this fixture literal clear.
            (output/'run.stdout').write_bytes(b'TRIPWIRE_WINDOW_NATIVE_OK\n')
            paths=trip.sources();before=trip.snapshot(paths)
            compiler={'path':'synthetic','sha256':'fixture','version':'synthetic'}
            checkout={'factory':'synthetic','sdk':'synthetic'}
            data={'checkout':checkout,'sources':before,'compiler':compiler,
                'files':{path.name:kani.sha(path) for path in output.iterdir()},
                'compile_exit_code':0,'run_exit_code':0}
            record=output/'native.json'
            record.write_text(json.dumps(data))
            ticket={'output':str(output),'record_sha256':kani.sha(record),'qualification':data}
            with patch.object(trip.native_witness,'checkout_identity',return_value=checkout), \
                    patch.object(trip.native_witness,'compiler_identity',return_value=compiler):
                trip.verify_native(ticket,paths,before)
                for name in data['files']:
                    path=output/name;original=path.read_bytes();path.write_bytes(original+b'x')
                    with self.subTest(name=name),self.assertRaises(RuntimeError):trip.verify_native(ticket,paths,before)
                    path.write_bytes(original)
                altered=copy.deepcopy(ticket);altered['record_sha256']='0'*64
                with self.assertRaisesRegex(RuntimeError,'original record'):trip.verify_native(altered,paths,before)
                for field,value in (('run_exit_code',1),('compile_exit_code',True)):
                    altered=copy.deepcopy(ticket);altered['qualification'][field]=value
                    record.write_text(json.dumps(altered['qualification']));altered['record_sha256']=kani.sha(record)
                    with self.assertRaisesRegex(RuntimeError,'did not succeed'):trip.verify_native(altered,paths,before)
                record.write_text(json.dumps(data))
                trip.verify_native(ticket,paths,before)


if __name__=='__main__':unittest.main()
