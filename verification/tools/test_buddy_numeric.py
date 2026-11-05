"""Explicit numeric imports must retain their producer/model/log identities."""
from pathlib import Path
from unittest.mock import patch
import json
import tempfile
import unittest

import buddy_numeric
import kani


class BuddyNumericAdmission(unittest.TestCase):
    def fixture(self, temp):
        input_file = temp / 'source.rs'
        input_file.write_text('authored input\n')
        output = temp / 'consumer'
        output.mkdir()
        identity = {'fixture': 'tool'}
        ticket = {'consumer': str(output), 'sources': buddy_numeric.snapshot([input_file]),
                  'toolIdentity': identity, 'producers': {},
                  'compilers': {name: {'path': str(path.resolve()), 'sha256': kani.sha(path)}
                    for name, path in {'kani': kani.KANI / 'toolchain/bin/rustc',
                                      'creusot': buddy_numeric.creusot.TOOL / 'bin/rustc',
                                      'production': buddy_numeric.equality_bridge.production_compiler()}.items()}}
        for suite in buddy_numeric.SUITES:
            directory = kani.TEMP / 'runs' / (temp.name + '-' + suite)
            directory.mkdir(parents=True)
            self.addCleanup(lambda p=directory: __import__('shutil').rmtree(p))
            (directory / 'result.json').write_text('{}')
            (directory / 'run.log').write_text('pinned diagnostic output\n')
            (directory / 'transient.rs').write_bytes(buddy_numeric.PRODUCT.read_bytes())
            (directory / 'inputs.json').write_text(json.dumps({'toolIdentity': identity, 'sources': ticket['sources']}))
            ticket['producers'][suite] = {'output': str(directory), 'exit_code': int(suite.endswith('-negative')),
                'result_sha256': kani.sha(directory / 'result.json'), 'log_sha256': kani.sha(directory / 'run.log'),
                'inputs_sha256': kani.sha(directory / 'inputs.json'), 'staged_sha256': kani.sha(directory / 'transient.rs')}
        return output, input_file, ticket

    def test_changed_rounding_contract_is_rejected(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            source = Path(directory) / 'numeric.rs'
            source.write_text(buddy_numeric.SPEC.read_text().replace('self@ + 63', 'self@ + 62'))
            with patch.object(buddy_numeric, 'SPEC', source), self.assertRaisesRegex(RuntimeError, 'Unreviewed buddy numeric contract'):
                buddy_numeric.audit()

    def test_missing_negative_producer_is_rejected(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            del ticket['producers']['buddy-ceil64-negative']
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'Missing numeric producer/control'):
                buddy_numeric.verify(ticket, output, [source])

    def test_changed_inputs_are_rejected_before_result_consumption(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            source.write_text('changed input\n')
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'Changed numeric consumer/input identity'):
                buddy_numeric.verify(ticket, output, [source])

    def test_changed_diagnostic_log_is_rejected_before_parsing_report(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            record = ticket['producers']['buddy-ceil64']
            (Path(record['output']) / 'run.log').write_text('changed diagnostic output\n')
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'Changed producer diagnostic log'):
                buddy_numeric.verify(ticket, output, [source])

    def test_changed_installed_producer_identity_is_rejected(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            record = ticket['producers']['buddy-ceil64']
            meta = Path(record['output']) / 'inputs.json'
            packet = json.loads(meta.read_text())
            packet['toolIdentity'] = {'different': 'tool'}
            meta.write_text(json.dumps(packet))
            record['inputs_sha256'] = kani.sha(meta)
            with patch.object(kani.kani_install, 'verify'), patch.object(kani, 'validate_run'), self.assertRaisesRegex(RuntimeError, 'Changed numeric tool identity'):
                buddy_numeric.verify(ticket, output, [source])

    def test_null_or_malformed_digest_cannot_disable_optional_hash_checks(self):
        for key in ('result_sha256', 'log_sha256', 'inputs_sha256', 'staged_sha256'):
            for value in (None, False, '', 'not-a-digest'):
                with self.subTest(key=key, value=value), tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
                    output, source, ticket = self.fixture(Path(directory))
                    ticket['producers']['buddy-ceil64'][key] = value
                    with patch.object(kani.kani_install, 'verify'), patch.object(kani, 'validate_run'), self.assertRaisesRegex(RuntimeError, 'producer identity'):
                        buddy_numeric.verify(ticket, output, [source])

    def test_producer_metadata_cannot_be_emptied_after_qualification(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            meta = Path(ticket['producers']['buddy-ceil64']['output']) / 'inputs.json'
            packet = json.loads(meta.read_text())
            packet['sources'] = {}
            meta.write_text(json.dumps(packet))
            with patch.object(kani.kani_install, 'verify'), patch.object(kani, 'validate_run'), self.assertRaisesRegex(RuntimeError, 'producer metadata changed'):
                buddy_numeric.verify(ticket, output, [source])

    def test_changed_staged_tail_is_rejected_even_if_product_prefix_matches(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            staged = Path(ticket['producers']['buddy-ceil64']['output']) / 'transient.rs'
            staged.write_bytes(staged.read_bytes() + b'changed proof tail')
            with patch.object(kani.kani_install, 'verify'), patch.object(kani, 'validate_run'), self.assertRaisesRegex(RuntimeError, 'staged source changed'):
                buddy_numeric.verify(ticket, output, [source])

    def test_complete_ticket_binds_both_result_and_log_hashes(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            with patch.object(kani.kani_install, 'verify'), patch.object(kani, 'validate_run') as validate:
                buddy_numeric.verify(ticket, output, [source])
            self.assertEqual(validate.call_count, len(buddy_numeric.SUITES))
            for call in validate.call_args_list:
                record = ticket['producers'][call.args[1]]
                self.assertEqual(call.kwargs['expected_log_sha256'], record['log_sha256'])
                self.assertEqual(call.kwargs['expected_report_sha256'], record['result_sha256'])

    def test_alternate_valid_binary_cannot_replace_expected_compiler(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            alternate = Path(directory) / 'arbitrary-rustc'
            alternate.write_text('unapproved compiler')
            ticket['compilers']['production'] = {'path': str(alternate), 'sha256': kani.sha(alternate)}
            with patch.object(kani.kani_install, 'verify'), patch.object(kani, 'validate_run'), self.assertRaisesRegex(RuntimeError, 'Numeric compiler changed'):
                buddy_numeric.verify(ticket, output, [source])


if __name__ == '__main__':
    unittest.main()
