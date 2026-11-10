from pathlib import Path
import json
import tempfile
import unittest

import checkpoint_seal as seal
import composition_checkpoint as composition
import physical_theory_comparison as comparison


class CheckpointArtifactBinding(unittest.TestCase):
    def checkpoint(self, output):
        (output / 'source.rs').write_bytes(b'checked source')
        (output / 'proof.json').write_bytes(b'qualified report fixture; not a proof')
        metadata = {'factory': 'a' * 40, 'sdk': composition.SDK, 'binaries': {},
                    'staged': {'source.rs': seal.sha(output / 'source.rs')}}
        (output / 'inputs.json').write_text(json.dumps(metadata))
        return seal.capture(output, kind='test-only', qualification={'scope': 'fixture'})

    def verify(self, output, digest):
        return seal.verify(output, digest, factory='a' * 40, sdk=composition.SDK, tools={})

    def test_changed_missing_added_report_and_symlink_rejected(self):
        for mutation in ('changed', 'missing', 'added', 'symlink'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as directory:
                output = Path(directory)
                digest = self.checkpoint(output)
                self.verify(output, digest)
                report = output / 'proof.json'
                if mutation == 'changed': report.write_bytes(b'changed')
                elif mutation == 'missing': report.unlink()
                elif mutation == 'added': (output / 'extra-proof.json').write_bytes(b'new')
                else:
                    report.rename(output / 'moved')
                    report.symlink_to('moved')
                with self.assertRaisesRegex(RuntimeError, 'artifact|Symlink'):
                    self.verify(output, digest)

    def test_resealed_unknown_artifacts_cannot_replace_owner_pin(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            approved = self.checkpoint(output)
            (output / seal.NAME).unlink()
            (output / 'proof.json').write_bytes(b'unknown copied report')
            replacement = seal.capture(output, kind='test-only', qualification={'scope': 'fixture'})
            self.assertNotEqual(approved, replacement)
            with self.assertRaisesRegex(RuntimeError, 'unreviewed checkpoint seal'):
                self.verify(output, approved)
            with self.assertRaisesRegex(RuntimeError, 'source/tool identity'):
                seal.verify(output, replacement, factory='b' * 40, sdk=composition.SDK, tools={})

    def test_exact_core_delta_and_unperformed_selected_replay_fail_closed(self):
        accepted = {'changed': {composition.DELTA: {'before_sha256': composition.DELTA_BEFORE,
                                                  'after_sha256': composition.DELTA_AFTER}},
                    'added': {}, 'removed': {}}
        composition.candidate_delta(accepted)
        for mutation in ('other-theory', 'wrong-imported-contract', 'removed'):
            changed = json.loads(json.dumps(accepted))
            if mutation == 'other-theory': changed['changed']['other.why'] = changed['changed'][composition.DELTA]
            elif mutation == 'wrong-imported-contract': changed['changed'][composition.DELTA]['after_sha256'] = '0' * 64
            else: changed['removed']['missing.why'] = '0' * 64
            with self.subTest(mutation=mutation), self.assertRaisesRegex(RuntimeError, 'exact reviewed'):
                composition.candidate_delta(changed)
        with self.assertRaisesRegex(RuntimeError, 'unperformed SMT replay'):
            composition.require_selected_unchanged(['checked-query.why'])

    def test_trusted_contract_stage_changes_cannot_hide_behind_identical_theories(self):
        reference = {'src/body.rs': 'trusted-contract-before', 'Cargo.lock': 'locked'}
        comparison.staged_source_match({**reference, 'stage-manifest.json': 'metadata'}, reference)
        with self.assertRaisesRegex(RuntimeError, 'source/contract bytes'):
            comparison.staged_source_match({**reference, 'src/body.rs': 'stronger-contract'}, reference)

    def test_missing_or_unknown_reference_roles_not_admitted(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'references.json'
            path.write_text(json.dumps({'core': {'summary': {'files': 197}}}))
            with self.assertRaisesRegex(RuntimeError, 'Exact core/claim/buddy/slab/resize/query'):
                composition.references(path, seal.sha(path))

    def test_resize_complete_scope_keeps_both_original_refinement_theories(self):
        _, selected, complete, originals, prefix = composition.role_scope('resize')
        self.assertEqual(prefix, 'resize')
        self.assertEqual(len(selected), 12)
        self.assertEqual(set(selected), set(complete))
        self.assertEqual(set(originals), {'impl_PageSource_for_ResizeSource/allocate_pages__refines.coma',
                                         'impl_PageSource_for_ResizeSource/release_pages__refines.coma'})

    def test_core_trusted_source_change_cannot_hide_in_identical_theories(self):
        name = 'verification/proofs/page-pool/creusot/provider.rs'
        core = {'sources': {name: seal.sha(comparison.ROOT / name)}}
        composition.core_source_match(core, {'sources': {}})
        with self.assertRaisesRegex(RuntimeError, 'source/contract bytes differ'):
            composition.core_source_match({'sources': {name: '0' * 64}}, {'sources': {}})

    def test_new_ordinary_sealer_is_captured_by_query_and_core_inputs(self):
        import creusot
        self.assertIn(Path(seal.__file__), creusot.proof_inputs())

    def test_external_native_artifact_change_or_removal_invalidates_a_seal(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            output = root / 'run'; output.mkdir()
            native = root / 'native-result.json'; native.write_bytes(b'accepted producer fixture')
            self.checkpoint(output)
            (output / seal.NAME).unlink()
            digest = seal.capture(output, kind='test-only', qualification={}, external={str(native): seal.sha(native)})
            self.verify(output, digest)
            native.write_bytes(b'changed producer')
            with self.assertRaisesRegex(RuntimeError, 'External checkpoint input changed'):
                self.verify(output, digest)
            native.unlink()
            with self.assertRaisesRegex(RuntimeError, 'External checkpoint input changed'):
                self.verify(output, digest)

    def test_declared_missing_bin_family_or_native_extras_fail_closed(self):
        for role in ('buddy', 'slab', 'resize'):
            with self.subTest(role=role), self.assertRaisesRegex(RuntimeError, 'Incomplete declared external extras'):
                composition.extra_artifacts(role, {}, 'a' * 40)
        with self.assertRaisesRegex(RuntimeError, 'Complete three-suite buddy bin family'):
            composition.extra_artifacts('buddy', {'bins': {'buddy-bins': '/missing'}, 'native': {}}, 'a' * 40)

    def test_producer_hashes_are_retained_instead_of_relearned_at_seal_time(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            output = root / 'run'; output.mkdir()
            self.checkpoint(output); (output / seal.NAME).unlink()
            producer = root / 'producer'; producer.mkdir()
            for name in ('inputs.json', 'result.json', 'run.log', 'main.rs'):
                (producer / name).write_bytes(b'validated producer fixture')
            record = {'output': str(producer), 'exit_code': 0,
                      'result_sha256': seal.sha(producer / 'result.json'),
                      'log_sha256': seal.sha(producer / 'run.log'),
                      'inputs_sha256': seal.sha(producer / 'inputs.json'),
                      'staged_sha256': {'main.rs': seal.sha(producer / 'main.rs')}}
            retained = seal.bridge_artifacts({'producers': {'fixture': record}, 'compilers': {}})
            (producer / 'result.json').write_bytes(b'replacement result')
            with self.assertRaisesRegex(RuntimeError, 'External checkpoint input changed'):
                seal.capture(output, kind='test-only', qualification={}, external=retained)

    def test_declared_cohorts_include_their_external_equality_producers(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            cohort = root / 'cohort'; cohort.mkdir()
            self.checkpoint(cohort)
            producer = root / 'native'; producer.mkdir()
            for name in ('inputs.json', 'result.json', 'run.log', 'main.rs'):
                (producer / name).write_bytes(b'previously validated fixture')
            ticket = {'producers': {'fixture': {'output': str(producer), 'exit_code': 0,
                'result_sha256': seal.sha(producer / 'result.json'), 'log_sha256': seal.sha(producer / 'run.log'),
                'inputs_sha256': seal.sha(producer / 'inputs.json'),
                'staged_sha256': {'main.rs': seal.sha(producer / 'main.rs')}}}, 'compilers': {}}
            (cohort / 'equality-bridge.json').write_text(json.dumps(ticket))
            required = composition.extra_artifacts('claim', {'cohorts': [str(cohort)]}, 'a' * 40)
            self.assertEqual(required[str(producer / 'result.json')], ticket['producers']['fixture']['result_sha256'])
            (cohort / 'equality-bridge.json').unlink()
            with self.assertRaises(FileNotFoundError):
                composition.extra_artifacts('claim', {'cohorts': [str(cohort)]}, 'a' * 40)

    def test_only_component_erasure_can_omit_native_bridges(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            for role in ('buddy', 'slab'):
                (output / 'inputs.json').write_text(json.dumps({'control': 'erasure'}))
                self.assertEqual(composition.recorded_artifacts(output, role), {})
                (output / 'inputs.json').write_text(json.dumps({'control': 'wrong-cell'}))
                with self.assertRaises(FileNotFoundError):
                    composition.recorded_artifacts(output, role)


if __name__ == '__main__':
    unittest.main()
