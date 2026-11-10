from pathlib import Path
from unittest.mock import patch
import copy
import json
import subprocess
import tempfile
import unittest

import engine_copy as e


class EngineCopyAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(e.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(e.kani.NEGATIVE_CONTROLS))

    def report(self, suite):
        key = e.register(suite)
        manifest = e.manifest(suite)
        required = e.kani_obligations.required(key, e.kani.EXPECTED_HARNESSES[key], manifest=manifest)
        negative = suite in e.NEGATIVES
        results = []
        for name, rows in required.items():
            checks = [o.check() for o in rows]
            if negative:
                next(c for c in checks if e.NEGATIVES[suite] in c['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        report = {'tools': {'kani': e.kani.PIN['version'], 'rustc': e.kani.PIN['rustc_version'],
                           'cbmc': e.kani.PIN['cbmc_version'] + ' pinned'},
                  'metadata': {'target': e.kani.PIN['target']},
                  'verification_results': {'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1,
                      'successful': 0 if negative else 1, 'failed': 1 if negative else 0}, 'results': results}}
        return report, manifest

    def test_complete_source_reconstruction_and_visible_normalizations(self):
        items = e.source_items()
        selected = e.scheduler_source()
        self.assertIn(items['workspace'], e.sources('bytes')['src/lib.rs'].decode())
        self.assertNotIn(e.CONSTANT, selected)
        self.assertNotIn(e.CALLBACK, selected)
        for original in ('remaining -= count;', 'let at = if backward {', 'remaining - count', 'len - remaining',
                         'core::mem::MaybeUninit::<[u8; COPY_BYTES]>::uninit()'):
            self.assertIn(original, selected)
        self.assertIn(e.RANGE_CHAIN, e.bounds_source('original_bounds', normalize=False))
        self.assertIn(e.RANGE_MATCH, e.bounds_source('bounds_checked', normalize=True))
        self.assertNotIn('extern_spec', e.sources('bytes')['src/proof.rs'].decode())

    def test_canonical_body_and_same_byte_symlink_refused(self):
        for mutation in ('scheduler', 'workspace', 'symlink'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as d:
                out = Path(d)
                e.stage(out, 'bytes')
                e.verify_stage(out, 'bytes')
                path = out / 'src/lib.rs'
                if mutation == 'symlink':
                    other = out / 'same.rs'
                    path.rename(other)
                    path.symlink_to(other)
                else:
                    old, new = ('remaining - count', 'remaining') if mutation == 'scheduler' else (
                        'pointer.write_bytes(0, count)', 'pointer.write_bytes(1, count)')
                    path.write_text(path.read_text().replace(old, new))
                with self.assertRaisesRegex(RuntimeError, 'canonical stage changed'):
                    e.verify_stage(out, 'bytes')

    def test_full_support_and_product_input_closure(self):
        inputs = e.inputs()
        for path in (e.PRODUCT, e.MEMORY, e.ERROR, Path(e.__file__), e.PIN, e.PROOFS / 'native.rs',
                     e.ROOT / 'verification/tools/buddy_fragments.py', e.ROOT / 'verification/tools/equality_bridge.py',
                     e.ROOT / 'verification/tools/standard_contracts.py', e.creusot.PROOF_DIR / 'Cargo.lock'):
            self.assertIn(path, inputs)
        self.assertEqual(set(p.name for p in e.PROOFS.iterdir()), set(e.pin()['proof_files']))

    def test_all_source_assertions_and_covers_are_required(self):
        for suite in e.KANI_SUITES:
            report, manifest = self.report(suite)
            key = e.register(suite)
            code = int(suite in e.NEGATIVES)
            e.kani.validate_report(report, key, code, manifest=manifest)
            for index, check in enumerate(report['verification_results']['results'][0]['checks']):
                missing = copy.deepcopy(report)
                missing['verification_results']['results'][0]['checks'].pop(index)
                with self.assertRaises(RuntimeError):
                    e.kani.validate_report(missing, key, code, manifest=manifest)
                unreachable = copy.deepcopy(report)
                unreachable['verification_results']['results'][0]['checks'][index]['status'] = (
                    'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable')
                with self.assertRaises(RuntimeError):
                    e.kani.validate_report(unreachable, key, code, manifest=manifest)

    def test_negative_needs_one_exact_source_location_and_real_exit(self):
        for suite in e.NEGATIVES:
            report, manifest = self.report(suite)
            key = e.register(suite)
            with self.assertRaises(RuntimeError):
                e.kani.validate_report(report, key, 0, manifest=manifest)
            moved = copy.deepcopy(report)
            next(c for c in moved['verification_results']['results'][0]['checks'] if c['status'] == 'Failure')['location']['line'] = '999'
            with self.assertRaises(RuntimeError):
                e.kani.validate_report(moved, key, 1, manifest=manifest)
            extra = copy.deepcopy(report)
            extra['verification_results']['results'][0]['checks'].append({'status': 'Failure', 'category': 'assertion', 'description': 'unrelated'})
            with self.assertRaises(RuntimeError):
                e.kani.validate_report(extra, key, 1, manifest=manifest)

    def test_semantic_and_body_controls_are_distinct(self):
        original = e.sources('bytes')
        for suite in ('neighbor', 'origin', 'bounds-negative'):
            changed = e.sources(suite)
            self.assertEqual(original['src/lib.rs'], changed['src/lib.rs'])
            self.assertEqual(original['src/image.rs'], changed['src/image.rs'])
            self.assertNotEqual(original['src/proof.rs'], changed['src/proof.rs'])
        self.assertIn(b'remaining - count', original['src/proof.rs'])
        self.assertNotIn(b'remaining - count', e.sources('erasure')['src/proof.rs'])
        self.assertNotEqual(e.sources('range')['main.rs'], e.sources('range-body')['main.rs'])
        self.assertEqual(e.sources('range')['main.rs'], e.sources('range-model')['main.rs'])

    def test_native_includes_whole_original_module_and_minimum_interface(self):
        source = e.sources('native')['main.rs'].decode()
        self.assertIn(json.dumps(str(e.PRODUCT)), source)
        self.assertIn(json.dumps(str(e.ERROR)), source)
        self.assertIn(e.source_items()['abort'], source)
        self.assertIn(e.source_items()['memory_interface'], source)
        self.assertNotIn('initialize_prefix', source)
        fixture = (e.PROOFS / 'native.rs').read_text()
        for marker in ('COPY_NATIVE_COMPLETE_IMAGE', 'COPY_NATIVE_LATE_READ_MUST_ABORT',
                       'COPY_NATIVE_PARTIAL_FIRST_WRITE_MUST_ABORT', 'COPY_NATIVE_WORKSPACE_TAIL_FRAME'):
            self.assertIn(marker, fixture)

    def test_dirty_checkout_is_rejected_before_tools(self):
        with patch.object(e.run_receipt, 'checkout', side_effect=RuntimeError('dirty')), patch.object(e, 'tools_identity') as tool:
            with self.assertRaisesRegex(RuntimeError, 'dirty'):
                e.run('range')
            tool.assert_not_called()
            with self.assertRaisesRegex(RuntimeError, 'dirty'):
                e.run('bytes')
            tool.assert_not_called()

    def test_consumer_requires_positive_reconsumed_producer(self):
        with self.assertRaisesRegex(RuntimeError, 'complete producer ticket'):
            e.verify_producer(None)
        with tempfile.TemporaryDirectory() as d, patch.object(e, 'audit') as audit:
            out = Path(d)
            (out / 'inputs.json').write_text(json.dumps({'suite': 'range-model'}))
            ticket = {'output': str(out), 'seal_sha256': '0' * 64}
            with self.assertRaisesRegex(RuntimeError, 'positive range'):
                e.verify_producer(ticket)
            audit.assert_called_once_with(out, '0' * 64, quiet=True)
        with self.assertRaisesRegex(RuntimeError, 'wrong range producer'):
            e.producer_ticket({'suite': 'range-body'})

    def test_actual_process_record_rejects_changed_command_exit_and_cap(self):
        for mutation in ('command', 'returncode', 'capped', 'timeout_seconds', 'output'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as d:
                out = Path(d)
                record = {'command': ['fixture'], 'returncode': 0, 'capped': False, 'timeout_seconds': 30}
                for name, text in (('native.stdout', 'synthetic only'), ('native.stderr', ''), ('native.log', 'synthetic only')):
                    (out / name).write_text(text)
                if mutation == 'command': record['command'] = ['other']
                if mutation == 'returncode': record['returncode'] = False
                if mutation == 'capped': record['capped'] = True
                if mutation == 'timeout_seconds': record['timeout_seconds'] = 31
                if mutation == 'output': (out / 'native.stdout').write_text('changed')
                (out / 'native-process.json').write_text(json.dumps(record))
                with self.assertRaises(RuntimeError):
                    e.audited_process(out, 'native', ['fixture'], 30)

    def test_native_sentinel_and_stderr_are_required(self):
        for mutation in ('exit', 'sentinel', 'stderr'):
            with tempfile.TemporaryDirectory() as d:
                out = Path(d)
                (out / 'native.stdout').write_text('ENGINE_COPY_NATIVE_OK\n' if mutation != 'sentinel' else 'other\n')
                (out / 'native.stderr').write_text('unexpected' if mutation == 'stderr' else '')
                with self.assertRaises(RuntimeError):
                    e.validate_native(out, int(mutation == 'exit'))

    def test_timeout_reaps_own_group_and_records_real_exit(self):
        for raced in (False, True):
            with self.subTest(raced=raced), tempfile.TemporaryDirectory() as d, patch.object(e.subprocess, 'Popen') as spawn, patch.object(e.os, 'killpg') as kill:
                child = spawn.return_value
                child.pid = 123456789
                child.wait.side_effect = ([subprocess.TimeoutExpired(['synthetic'], 1), -15, -15] if raced else
                    [subprocess.TimeoutExpired(['synthetic'], 1), subprocess.TimeoutExpired(['synthetic'], 5), -9])
                if raced:
                    kill.side_effect = [ProcessLookupError(), ProcessLookupError()]
                out = Path(d)
                with self.assertRaisesRegex(RuntimeError, 'exceeded its cap'):
                    e.process(out, 'run', ['synthetic'], {}, 1)
                record = json.loads((out / 'run-process.json').read_text())
                self.assertEqual(record, {'command': ['synthetic'], 'returncode': -15 if raced else -9,
                                         'capped': True, 'timeout_seconds': 1})
                self.assertEqual(kill.call_args_list, [unittest.mock.call(child.pid, e.signal.SIGTERM),
                                                      unittest.mock.call(child.pid, e.signal.SIGKILL)])
                self.assertTrue(spawn.call_args.kwargs['start_new_session'])
                self.assertEqual(child.wait.call_args_list[-1], unittest.mock.call())

    def test_all_generated_goals_are_explicit(self):
        self.assertEqual(len(e.EXPECTED), 8)
        for name in ('checked', 'admitted_copy', 'owner_backward', 'owner_forward', 'owner_empty_and_rejected'):
            self.assertEqual(e.EXPECTED['proof/' + name + '/proof.json'], 'vc_' + name)
        self.assertIn('#![deny(creusot::contractless_external_function)]', e.sources('bytes')['src/lib.rs'].decode())


if __name__ == '__main__':
    unittest.main()
