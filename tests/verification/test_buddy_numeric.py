"""Explicit numeric imports must retain their producer/model/log identities."""
from pathlib import Path
from unittest.mock import patch
import json
import tempfile
import unittest

import buddy_numeric
import buddy_induction
import run_receipt
from contextlib import redirect_stdout
import io
import subprocess
from types import SimpleNamespace
import buddy_steps_bridge
import kani
from test_kani import report


class BuddyNumericAdmission(unittest.TestCase):
    def setUp(self):
        # Ticket fixtures bind real files and hashes, without relying on any
        # installed compiler. These synthetic binaries are never executed.
        temporary = tempfile.TemporaryDirectory(prefix='numeric-compilers-')
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        paths = {name: root / name / suffix for name, suffix in (
            ('kani', 'toolchain/bin/rustc'), ('creusot', 'bin/rustc'), ('production', 'bin/rustc'))}
        for name, path in paths.items():
            path.parent.mkdir(parents=True)
            path.write_text('synthetic ' + name + ' compiler identity\n')
        self.enterContext(patch.object(kani, 'KANI', root / 'kani'))
        self.enterContext(patch.object(buddy_numeric.creusot, 'TOOL', root / 'creusot'))
        self.enterContext(patch.object(buddy_numeric.equality_bridge, 'production_compiler', return_value=paths['production']))

    def fixture(self, temp, suites=buddy_numeric.SUITES):
        input_file = temp / 'source.rs'
        input_file.write_text('authored input\n')
        output = temp / 'consumer'
        output.mkdir()
        identity = {'fixture': 'tool'}
        self.paths = [input_file, *buddy_numeric.INPUTS,
                      *[path for suite in suites for path in buddy_numeric.producer_paths(suite)]]
        ticket = {'consumer': str(output), 'sources': buddy_numeric.snapshot(self.paths),
                  'toolIdentity': identity, 'producers': {},
                  'compilers': {name: {'path': str(path.resolve()), 'sha256': kani.sha(path)}
                    for name, path in {'kani': kani.KANI / 'toolchain/bin/rustc',
                                      'creusot': buddy_numeric.creusot.TOOL / 'bin/rustc',
                                      'production': buddy_numeric.equality_bridge.production_compiler()}.items()}}
        for suite in suites:
            directory = kani.TEMP / 'runs' / (temp.name + '-' + suite)
            directory.mkdir(parents=True)
            self.addCleanup(lambda p=directory: __import__('shutil').rmtree(p))
            (directory / 'result.json').write_text(json.dumps(report(suite)))
            (directory / 'run.log').write_text('pinned diagnostic output\n')
            staged, fragment = buddy_numeric.producer_staging(suite)
            for name, content in staged.items(): (directory / name).write_bytes(content)
            digests = {name: kani.sha(directory / name) for name in staged}
            meta = {
                'factory': kani.git(kani.ROOT, 'rev-parse', 'HEAD'),
                'sdk': kani.git(kani.ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'), 'sdkStatus': '',
                'toolIdentity': identity, 'sources': buddy_numeric.snapshot(buddy_numeric.producer_paths(suite)),
                'staged': digests}
            if fragment is None: meta['exactProductionPrefixBytes'] = len(buddy_numeric.PRODUCT.read_bytes())
            else:
                meta.pop('sdkStatus')
                meta.update(factory_status='', sdk_status='', fragment=fragment,
                    scope='native64, actual iteration in one-iteration loop receiver context; no whole-method claim')
            (directory / 'inputs.json').write_text(json.dumps(meta))
            ticket['producers'][suite] = {'output': str(directory), 'exit_code': int(suite.endswith('-negative')),
                'result_sha256': kani.sha(directory / 'result.json'), 'log_sha256': kani.sha(directory / 'run.log'),
                'inputs_sha256': kani.sha(directory / 'inputs.json'), 'staged_sha256': digests}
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
                buddy_numeric.verify(ticket, output, self.paths)

    def test_changed_inputs_are_rejected_before_result_consumption(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            source.write_text('changed input\n')
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'Changed numeric consumer/input identity'):
                buddy_numeric.verify(ticket, output, self.paths)

    def test_changed_diagnostic_log_is_rejected_before_parsing_report(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            record = ticket['producers']['buddy-ceil64']
            (Path(record['output']) / 'run.log').write_text('changed diagnostic output\n')
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'Changed producer diagnostic log'):
                buddy_numeric.verify(ticket, output, self.paths)

    def test_changed_installed_producer_identity_is_rejected(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            record = ticket['producers']['buddy-ceil64']
            meta = Path(record['output']) / 'inputs.json'
            packet = json.loads(meta.read_text())
            packet['toolIdentity'] = {'different': 'tool'}
            meta.write_text(json.dumps(packet))
            record['inputs_sha256'] = kani.sha(meta)
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'metadata/source/configuration'):
                buddy_numeric.verify(ticket, output, self.paths)

    def test_null_or_malformed_digest_cannot_disable_optional_hash_checks(self):
        for key in ('result_sha256', 'log_sha256', 'inputs_sha256', *buddy_numeric.STAGED_FILES):
            for value in (None, False, '', 'not-a-digest'):
                with self.subTest(key=key, value=value), tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
                    output, source, ticket = self.fixture(Path(directory))
                    record = ticket['producers']['buddy-ceil64']
                    target = record['staged_sha256'] if key in buddy_numeric.STAGED_FILES else record
                    target[key] = value
                    with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'producer identity'):
                        buddy_numeric.verify(ticket, output, self.paths)

    def test_producer_metadata_cannot_be_emptied_after_qualification(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            meta = Path(ticket['producers']['buddy-ceil64']['output']) / 'inputs.json'
            packet = json.loads(meta.read_text())
            packet['sources'] = {}
            meta.write_text(json.dumps(packet))
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'producer metadata changed'):
                buddy_numeric.verify(ticket, output, self.paths)

    def test_changed_staged_tail_is_rejected_even_if_product_prefix_matches(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            staged = Path(ticket['producers']['buddy-ceil64']['output']) / 'transient.rs'
            staged.write_bytes(staged.read_bytes() + b'changed proof tail')
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'staged source changed'):
                buddy_numeric.verify(ticket, output, self.paths)

    def test_complete_ticket_passes_real_report_and_log_validators(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            with patch.object(kani.kani_install, 'verify'):
                buddy_numeric.verify(ticket, output, self.paths)

    def test_bitmap_and_iteration_records_pass_the_same_complete_admission(self):
        buddy_steps_bridge.audit()
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory), buddy_steps_bridge.SUITES)
            with patch.object(kani.kani_install, 'verify'):
                buddy_steps_bridge.verify(ticket, output, self.paths)

    def test_actual_iteration_runner_receipts_feed_the_bridge(self):
        # Run real staging/receipt/report code; only external execution and its
        # installation are mocked. This does not synthesize the receipt schema.
        buddy_steps_bridge.audit()
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory), buddy_steps_bridge.SUITES)
            original_run = subprocess.run
            checkout = {'factory': kani.git(kani.ROOT, 'rev-parse', 'HEAD'),
                        'sdk': kani.git(kani.ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
                        'factory_status': '', 'sdk_status': ''}
            def backend(argv, **kwargs):
                if Path(argv[0]).name == 'git':
                    return original_run(argv, **kwargs)
                self.assertEqual(Path(argv[0]).name, 'kani')
                path = Path(argv[argv.index('--export-json') + 1])
                suite = 'buddy-iteration-negative' if '-buddy-iteration-negative-' in path.parent.name else 'buddy-iteration'
                path.write_text(json.dumps(report(suite)))
                return SimpleNamespace(returncode=int(suite.endswith('-negative')))
            with patch.object(kani.kani_install, 'capture', return_value=ticket['toolIdentity']), \
                 patch.object(kani.kani_install, 'verify'), \
                 patch.object(kani, 'environment', return_value={}), \
                 patch.object(run_receipt, 'checkout', return_value=checkout), \
                 patch.object(subprocess, 'run', side_effect=backend), redirect_stdout(io.StringIO()):
                for suite in ('buddy-iteration', 'buddy-iteration-negative'):
                    record = buddy_induction.run(suite, 1)
                    self.addCleanup(lambda p=Path(record['output']): __import__('shutil').rmtree(p))
                    ticket['producers'][suite] = record
                buddy_steps_bridge.verify(ticket, output, self.paths)

    def test_current_iteration_receipt_schema_and_sources_remain_exact(self):
        buddy_steps_bridge.audit()
        for mutation in ('factory_status', 'sdk_status', 'old-schema', 'missing-status', 'missing-receipt-source'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
                output, source, ticket = self.fixture(Path(directory), buddy_steps_bridge.SUITES)
                record = ticket['producers']['buddy-iteration']
                path = Path(record['output']) / 'inputs.json'
                meta = json.loads(path.read_text())
                if mutation in ('factory_status', 'sdk_status'): meta[mutation] = ' M changed.rs'
                elif mutation == 'old-schema':
                    meta.pop('factory_status'); meta.pop('sdk_status'); meta['sdkStatus'] = ''
                elif mutation == 'missing-status': meta.pop('factory_status')
                else: meta['sources'].pop('verification/tools/run_receipt.py')
                path.write_text(json.dumps(meta))
                record['inputs_sha256'] = kani.sha(path)
                with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'metadata/source/configuration'):
                    buddy_steps_bridge.verify(ticket, output, self.paths)

    def test_resealed_numeric_metadata_requires_full_sources_and_identity(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            record = ticket['producers']['buddy-ceil64']
            path = Path(record['output']) / 'inputs.json'
            original = path.read_text()
            for mutation in ('empty', 'partial', 'extra', 'null', 'malformed', 'factory', 'sdk', 'sdkStatus',
                             'toolIdentity', 'staged', 'exactProductionPrefixBytes'):
                meta = json.loads(original)
                if mutation == 'empty': meta['sources'] = {}
                elif mutation == 'partial': meta['sources'].pop(next(iter(meta['sources'])))
                elif mutation == 'extra': meta['sources']['unexpected.rs'] = '0'*64
                elif mutation in ('null', 'malformed'):
                    meta['sources'][next(iter(meta['sources']))] = None if mutation == 'null' else 'bad'
                else: meta[mutation] = {'changed': True}
                path.write_text(json.dumps(meta))
                record['inputs_sha256'] = kani.sha(path)
                with self.subTest(mutation=mutation), patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(
                        RuntimeError, 'metadata/source/configuration'):
                    buddy_numeric.verify(ticket, output, self.paths)

    def test_numeric_main_and_metadata_cannot_be_symlinked_or_resealed(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            record = ticket['producers']['buddy-ceil64']
            for name in ('inputs.json', *buddy_numeric.STAGED_FILES):
                path = Path(record['output']) / name
                original = path.read_bytes()
                try:
                    alternate = Path(directory) / 'replacement'
                    alternate.write_bytes(original)
                    path.unlink()
                    path.symlink_to(alternate)
                    with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'symlinked'):
                        buddy_numeric.verify(ticket, output, self.paths)
                    path.unlink()
                    if name in buddy_numeric.STAGED_FILES:
                        path.write_bytes(original + b'\n// resealed change\n')
                        record['staged_sha256'][name] = kani.sha(path)
                        with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'exact source/configuration'):
                            buddy_numeric.verify(ticket, output, self.paths)
                finally:
                    path.write_bytes(original)
                    if name in buddy_numeric.STAGED_FILES: record['staged_sha256'][name] = kani.sha(path)

    def test_alternate_valid_binary_cannot_replace_expected_compiler(self):
        with tempfile.TemporaryDirectory(dir=kani.TEMP) as directory:
            output, source, ticket = self.fixture(Path(directory))
            alternate = Path(directory) / 'arbitrary-rustc'
            alternate.write_text('unapproved compiler')
            ticket['compilers']['production'] = {'path': str(alternate), 'sha256': kani.sha(alternate)}
            with patch.object(kani.kani_install, 'verify'), self.assertRaisesRegex(RuntimeError, 'Numeric compiler changed'):
                buddy_numeric.verify(ticket, output, self.paths)


if __name__ == '__main__':
    unittest.main()
