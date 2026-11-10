#!/usr/bin/env python3
"""Fail-closed cross-verifier inputs, reviewed derive forms and contract leaves."""
from pathlib import Path
import copy
import hashlib
import json
import sys
import tempfile
import unittest
from unittest.mock import patch

import equality_bridge as bridge
from test_kani import report


class EqualityBridgeTests(unittest.TestCase):
    def setUp(self):
        self.consumer = Path('/unused/consumer')
        self.paths = []
        self.ticket = {'consumer': str(self.consumer), 'target': bridge.TARGET,
                       'sources': {}, 'producers': {}, 'compilers': {}, 'toolIdentity': {'fixture': True}}
        admitted = patch.object(bridge.kani.kani_install, 'verify')
        self.tool_admission = admitted.start()
        self.addCleanup(admitted.stop)

    def test_missing_tool_identity_blocks_consumer(self):
        del self.ticket['toolIdentity']
        self.reject(self.ticket, 'missing producer qualification')
        self.tool_admission.assert_not_called()

    def test_tool_content_rejection_blocks_consumer(self):
        self.tool_admission.side_effect = RuntimeError('changed tool content')
        self.reject(self.ticket, 'changed tool content')

    def reject(self, ticket, message):
        with self.assertRaisesRegex(RuntimeError, message):
            bridge.verify(ticket, self.consumer, self.paths)

    def test_missing_qualification_blocks_consumer(self):
        self.reject(None, 'missing producer qualification')

    def test_missing_actual_producer_blocks_consumer(self):
        self.reject(self.ticket, 'missing actual equality producer')

    def test_changed_target_blocks_consumer(self):
        self.ticket['target'] = 'wasm32-unknown-unknown'
        self.reject(self.ticket, 'target mismatch')

    def test_other_consumer_cannot_reuse_ticket(self):
        self.ticket['consumer'] = '/unused/older-consumer'
        self.reject(self.ticket, 'different consumer run')

    def test_changed_source_blocks_consumer(self):
        with patch.object(bridge, 'snapshot', return_value={'page_pool.rs': 'new'}):
            self.reject(self.ticket, 'inputs changed')

    def test_one_producer_is_insufficient(self):
        self.ticket['producers']['equality'] = {}
        self.reject(self.ticket, 'missing actual equality producer')

    def test_option_comparison_requires_its_own_producer(self):
        self.ticket['producers'] = {'equality': {}, 'equality-negative': {}}
        self.reject(self.ticket, 'missing actual equality producer')

    def test_current_source_and_exact_four_wrappers_are_audited(self):
        bridge.audit_source()

    def test_extra_trusted_leaf_is_rejected(self):
        source = (bridge.PROOF_DIR / 'equality.rs').read_text()
        with self.assertRaisesRegex(RuntimeError, 'trusted-leaf count'):
            bridge.audit_wrappers(source + '\n#[trusted] fn hidden() {}')

    def test_changed_wrapper_body_is_rejected(self):
        source = (bridge.PROOF_DIR / 'equality.rs').read_text()
        source = source.replace('::eq(left, right)', '::ne(left, right)', 1)
        with self.assertRaisesRegex(RuntimeError, 'qualified direct call'):
            bridge.audit_wrappers(source)

    def test_hidden_wrapper_precondition_is_rejected(self):
        source = (bridge.PROOF_DIR / 'equality.rs').read_text()
        source = source.replace('#[trusted]', '#[requires(false)]\n#[trusted]', 1)
        with self.assertRaisesRegex(RuntimeError, 'unreviewed wrapper attributes'):
            bridge.audit_wrappers(source)

    def test_false_mapping_is_rejected_before_import(self):
        source = (bridge.PROOF_DIR / 'equality.rs').read_text()
        source = source.replace('left.count == right.count', 'left.count != right.count')
        with self.assertRaisesRegex(RuntimeError, 'oracle differs'):
            bridge.audit_wrappers(source)

    def test_option_wrappers_are_audited_separately(self):
        source = (bridge.PROOF_DIR / 'option_equality.rs').read_text()
        bridge.audit_option_wrappers(source)
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Option wrapper'):
            bridge.audit_option_wrappers(source.replace('::ne(left, right)', '::eq(left, right)'))

    def test_false_option_mapping_is_rejected_before_import(self):
        source = (bridge.PROOF_DIR / 'option_equality.rs').read_text()
        with self.assertRaisesRegex(RuntimeError, 'Option oracle differs'):
            bridge.audit_option_wrappers(source.replace('(None, None) => true', '(None, None) => false'))

    def test_intrinsic_import_requires_each_fresh_producer(self):
        for missing in ('count-ones', 'count-ones-negative', 'ceil32', 'ceil32-negative'):
            self.ticket['producers'] = {name: {} for name in bridge.BRIDGE_SUITES if name != missing}
            self.reject(self.ticket, 'missing actual equality producer')

    def complete_fixture(self, temp):
        self.paths = bridge.input_paths()
        ticket = {**self.ticket, 'sources': bridge.snapshot(self.paths), 'producers': {}, 'compilers': {}}
        for suite in bridge.BRIDGE_SUITES:
            location = temp / 'runs' / suite
            location.mkdir(parents=True)
            result, log = location / 'result.json', location / 'run.log'
            result.write_text(json.dumps(report(suite)))
            log.write_text('warning: unused import: `Example`\n')
            staged = bridge.producer_staging(suite)
            for name, content in staged.items():
                (location / name).write_bytes(content)
            digests = {name: hashlib.sha256(content).hexdigest() for name, content in staged.items()}
            (location / 'inputs.json').write_text(json.dumps({
                'factory': bridge.kani.git(bridge.ROOT, 'rev-parse', 'HEAD'),
                'sdk': bridge.kani.git(bridge.ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'), 'sdkStatus': '',
                'toolIdentity': ticket['toolIdentity'], 'sources': bridge.snapshot(bridge.producer_paths(suite)),
                'staged': digests, 'exactProductionPrefixBytes': len(bridge.PRODUCT.read_bytes())}))
            ticket['producers'][suite] = {
                'output': str(location), 'exit_code': int(suite in bridge.kani.NEGATIVE_CONTROLS),
                'result_sha256': bridge.kani.sha(result), 'log_sha256': bridge.kani.sha(log),
                'inputs_sha256': bridge.kani.sha(location / 'inputs.json'), 'staged_sha256': digests}
        for label, version in bridge.VERSIONS.items():
            ticket['compilers'][label] = {
                'target': bridge.TARGET, 'version': version, 'path': sys.executable,
                'rustc_sha256': bridge.kani.sha(Path(sys.executable))}
        return ticket

    def test_consumer_requires_producer_log_identity(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(bridge.kani, 'TEMP', Path(directory)):
            ticket = self.complete_fixture(Path(directory))
            bridge.verify(ticket, self.consumer, self.paths)
            del ticket['producers']['equality']['log_sha256']
            self.reject(ticket, 'missing producer report/diagnostic identity')

    def test_consumer_rechecks_missing_or_changed_producer_diagnostics(self):
        for missing in (True, False):
            with self.subTest(missing=missing), tempfile.TemporaryDirectory() as directory:
                temp = Path(directory)
                ticket = self.complete_fixture(temp)
                log = Path(ticket['producers']['equality']['output']) / 'run.log'
                if missing: log.unlink()
                else: log.write_text('changed benign diagnostics\n')
                with patch.object(bridge.kani, 'TEMP', temp):
                    self.reject(ticket, 'diagnostic log')

    def test_null_or_malformed_log_identity_cannot_disable_hash_recheck(self):
        for invalid in (None, False, '', 'not-a-hash'):
            with self.subTest(invalid=invalid), tempfile.TemporaryDirectory() as directory:
                temp = Path(directory)
                ticket = self.complete_fixture(temp)
                ticket['producers']['equality']['log_sha256'] = invalid
                with patch.object(bridge.kani, 'TEMP', temp):
                    self.reject(ticket, 'invalid producer report/diagnostic identity')

    def test_rehashing_an_unsupported_warning_still_does_not_admit_it(self):
        with tempfile.TemporaryDirectory() as directory:
            temp = Path(directory)
            ticket = self.complete_fixture(temp)
            record = ticket['producers']['equality']
            log = Path(record['output']) / 'run.log'
            log.write_text('warning: not enough arguments, inserting non-deterministic value\n')
            record['log_sha256'] = bridge.kani.sha(log)
            with patch.object(bridge.kani, 'TEMP', temp):
                self.reject(ticket, 'backend argument warning')

    def test_complete_source_bound_ticket_passes_real_report_validators(self):
        with tempfile.TemporaryDirectory() as directory:
            temp = Path(directory)
            ticket = self.complete_fixture(temp)
            with patch.object(bridge.kani, 'TEMP', temp):
                bridge.verify(ticket, self.consumer, self.paths)

    def test_all_required_digests_and_staged_members_are_strict(self):
        with tempfile.TemporaryDirectory() as directory:
            temp = Path(directory)
            ticket = self.complete_fixture(temp)
            with patch.object(bridge.kani, 'TEMP', temp):
                for suite in bridge.BRIDGE_SUITES:
                    for field in ('result_sha256', 'log_sha256', 'inputs_sha256', *bridge.STAGED_FILES):
                        for invalid in (None, False, True, 0, '', '0'*63, 'g'*64, {'sha256': '0'*64}):
                            changed = copy.deepcopy(ticket)
                            record = changed['producers'][suite]
                            target = record['staged_sha256'] if field in bridge.STAGED_FILES else record
                            target[field] = invalid
                            with self.subTest(suite=suite, field=field, invalid=invalid):
                                self.reject(changed, 'invalid producer report/diagnostic identity')
                    for mutation in ('missing', 'extra'):
                        changed = copy.deepcopy(ticket)
                        staged = changed['producers'][suite]['staged_sha256']
                        if mutation == 'missing': staged.pop('main.rs')
                        else: staged['extra.rs'] = '0'*64
                        self.reject(changed, 'invalid producer report/diagnostic identity')

    def test_metadata_and_all_staged_files_are_bound_and_reconstructed(self):
        with tempfile.TemporaryDirectory() as directory:
            temp = Path(directory)
            ticket = self.complete_fixture(temp)
            with patch.object(bridge.kani, 'TEMP', temp):
                for suite, record in ticket['producers'].items():
                    for name in ('inputs.json', *bridge.STAGED_FILES):
                        path = Path(record['output']) / name
                        original = path.read_bytes()
                        try:
                            path.write_bytes(original + b'\n// changed tail after native execution\n')
                            self.reject(ticket, 'producer metadata changed|producer staged source changed')
                            if name in bridge.STAGED_FILES:
                                changed = copy.deepcopy(ticket)
                                changed['producers'][suite]['staged_sha256'][name] = bridge.kani.sha(path)
                                self.reject(changed, 'exact source/configuration')
                        finally:
                            path.write_bytes(original)

    def test_resealed_metadata_requires_exact_suite_sources_and_identities(self):
        with tempfile.TemporaryDirectory() as directory:
            temp = Path(directory)
            ticket = self.complete_fixture(temp)
            with patch.object(bridge.kani, 'TEMP', temp):
                for suite, record in ticket['producers'].items():
                    path = Path(record['output']) / 'inputs.json'
                    original = path.read_bytes()
                    try:
                        for mutation in ('empty', 'partial', 'extra', 'null', 'malformed', 'factory', 'sdk',
                                         'sdkStatus', 'toolIdentity', 'staged', 'exactProductionPrefixBytes'):
                            meta = json.loads(original)
                            if mutation == 'empty': meta['sources'] = {}
                            elif mutation == 'partial': meta['sources'].pop(next(iter(meta['sources'])))
                            elif mutation == 'extra': meta['sources']['unexpected.rs'] = '0'*64
                            elif mutation in ('null', 'malformed'):
                                meta['sources'][next(iter(meta['sources']))] = None if mutation == 'null' else 'bad'
                            else: meta[mutation] = {'changed': True}
                            path.write_text(json.dumps(meta))
                            changed = copy.deepcopy(ticket)
                            changed['producers'][suite]['inputs_sha256'] = bridge.kani.sha(path)
                            with self.subTest(suite=suite, mutation=mutation):
                                self.reject(changed, 'metadata/source/configuration')
                    finally:
                        path.write_bytes(original)

    def test_missing_and_equal_content_symlinked_metadata_or_staged_file_fail(self):
        with tempfile.TemporaryDirectory() as directory:
            temp = Path(directory)
            ticket = self.complete_fixture(temp)
            with patch.object(bridge.kani, 'TEMP', temp):
                for name in ('inputs.json', *bridge.STAGED_FILES):
                    path = Path(ticket['producers']['equality']['output']) / name
                    original = path.read_bytes()
                    alternate = temp / 'replacement'
                    alternate.write_bytes(original)
                    path.unlink()
                    try:
                        self.reject(ticket, 'missing or symlinked')
                        path.symlink_to(alternate)
                        self.reject(ticket, 'missing or symlinked')
                    finally:
                        if path.is_symlink(): path.unlink()
                        path.write_bytes(original)
                        alternate.unlink()

    def test_counting_wrappers_are_audited(self):
        source = (bridge.PROOF_DIR / 'counting.rs').read_text()
        bridge.audit_count_wrapper(source)
        for changed in (source.replace('word.count_ones()', '0u32', 1),
                        source.replace('rhs == 32usize', 'rhs == 1usize', 1),
                        source.replace('#[trusted]', '#[requires(false)]\n#[trusted]', 1)):
            with self.assertRaisesRegex(RuntimeError, 'unreviewed count_ones wrapper'):
                bridge.audit_count_wrapper(changed)

    def test_only_reviewed_owner_normalization_is_accepted(self):
        direct = '''impl ::core::cmp::PartialEq for Owner {
          #[inline] fn eq(&self, other: &Self) -> bool {
            ::core::intrinsics::discriminant_value(self) ==
            ::core::intrinsics::discriminant_value(other) } }'''
        lets = '''impl ::core::cmp::PartialEq for Owner {
          #[inline] fn eq(&self, other: &Owner) -> bool {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            let __arg1_discr = ::core::intrinsics::discriminant_value(other);
            __self_discr == __arg1_discr } }'''
        self.assertEqual(bridge.canonical_impl(direct, 'Owner'),
                         bridge.canonical_impl(lets, 'Owner'))
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Owner derive'):
            bridge.canonical_impl(lets.replace('__self_discr == __arg1_discr', 'true'), 'Owner')
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Owner derive'):
            bridge.canonical_impl(direct.replace('==', '!='), 'Owner')
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Owner derive'):
            bridge.canonical_impl(direct[:-1] + 'fn ne(&self, _: &Self) -> bool { false }}', 'Owner')

    def test_run_requires_both_fields(self):
        source = '''impl ::core::cmp::PartialEq for Run { #[inline]
          fn eq(&self, other: &Run) -> bool {
            self.start == other.start && self.count == other.count } }'''
        bridge.canonical_impl(source, 'Run')
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Run derive'):
            bridge.canonical_impl(source.replace(' && self.count == other.count', ''), 'Run')


if __name__ == '__main__':
    unittest.main()
