"""Receipt tamper tests using actual current product sources and runner staging."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import creusot
import native_provider_growth as growth
import provider_resource
import provider_zero
import retained_regions
import run_receipt
import stable_io
import stable_leases
import wasm_authority


ROOT = creusot.ROOT


def core_stage(output):
    creusot.stage(output)
    return {str(path.relative_to(output)): creusot.sha(path)
            for path in output.rglob('*') if path.is_file()}


STAGES = {
    'native-growth': lambda output: growth.stage(output, None),
    'provider-resource': lambda output: provider_resource.stage(output, None),
    'native-zero': lambda output: provider_zero.stage(output, None),
    'wasm-authority': lambda output: wasm_authority.stage(output, 'wasm-authority'),
    'stable-leases': lambda output: stable_leases.stage(output, 'positive'),
    'stable-io': lambda output: stable_io.stage(output, 'writer'),
    'retained-regions': lambda output: retained_regions.stage(output, 'positive'),
    'core': core_stage,
}


class OriginalRunReceipt(unittest.TestCase):
    def context(self, name, output):
        staged = STAGES[name](output)
        paths = [provider_resource.MEMORY, provider_resource.POOL, growth.PROOF,
                 retained_regions.REGION, ROOT / 'verification/tools/run_receipt.py']
        before = {str(path.relative_to(ROOT)): creusot.sha(path) for path in paths}
        receipt = run_receipt.write(ROOT, output,
            {'sources': before, 'staged': staged, 'scope': 'actual staging admission test, not a proof run'})
        return receipt, paths, before

    def consume(self, name, receipt, paths, before):
        if name in ('native-growth', 'provider-resource', 'native-zero'):
            with patch.object(creusot, 'validate_binaries', return_value={}):
                provider_resource.verify_inputs(paths, before, {}, receipt)
        elif name == 'wasm-authority':
            with patch.object(wasm_authority.kani.kani_install, 'verify'):
                wasm_authority.verify_inputs(paths, before, {}, receipt)
        else:
            receipt.verify()

    def test_actual_sources_staging_and_current_source_identities(self):
        current = run_receipt.checkout(ROOT)
        for name in STAGES:
            with self.subTest(runner=name), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                receipt, paths, before = self.context(name, output)
                original = json.loads(receipt.original)
                self.assertTrue(original['sources'] and original['staged'])
                self.assertEqual({key: original[key] for key in current}, current)
                self.assertEqual((output / 'inputs.json').read_bytes(), receipt.original)
                self.consume(name, receipt, paths, before)

    def test_receipt_removal_change_and_identical_bytes_symlink_rejected(self):
        for name in STAGES:
            for mutation in ('missing', 'changed', 'symlink'):
                with self.subTest(runner=name, mutation=mutation), tempfile.TemporaryDirectory() as temporary:
                    output = Path(temporary)
                    receipt, paths, before = self.context(name, output)
                    record = output / 'inputs.json'
                    if mutation == 'missing':
                        record.unlink()
                    elif mutation == 'changed':
                        data = json.loads(record.read_text())
                        data.update(factory='wrong', sdk='wrong', scope='unbounded physical proof')
                        record.write_text(json.dumps(data))
                    else:
                        alternate = output / 'same-inputs.json'
                        record.rename(alternate)
                        record.symlink_to(alternate)
                    with self.assertRaisesRegex(RuntimeError, 'original input receipt'):
                        self.consume(name, receipt, paths, before)

    def test_staged_removal_change_and_identical_bytes_symlink_rejected(self):
        for name in STAGES:
            for mutation in ('missing', 'changed', 'symlink'):
                with self.subTest(runner=name, mutation=mutation), tempfile.TemporaryDirectory() as temporary:
                    output = Path(temporary)
                    receipt, paths, before = self.context(name, output)
                    path = output / receipt.staged[0][0]
                    if mutation == 'missing':
                        path.unlink()
                    elif mutation == 'changed':
                        path.write_bytes(path.read_bytes() + b'\n')
                    else:
                        alternate = path.with_name(path.name + '.original')
                        path.rename(alternate)
                        path.symlink_to(alternate)
                    with self.assertRaisesRegex(RuntimeError, 'staged input|Staged input'):
                        self.consume(name, receipt, paths, before)

    def test_staged_directory_symlink_cannot_hide_behind_regular_leaf(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            receipt, paths, before = self.context('native-growth', output)
            (output / 'src').rename(output / 'saved-src')
            (output / 'src').symlink_to(output / 'saved-src', target_is_directory=True)
            with self.assertRaisesRegex(RuntimeError, 'symlinked staged'):
                self.consume('native-growth', receipt, paths, before)

    def test_declared_wrong_checkout_identity_is_not_sealed(self):
        for field in ('factory', 'sdk', 'sdk_status'):
            with self.subTest(field=field), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                staged = STAGES['stable-leases'](output)
                with self.assertRaisesRegex(RuntimeError, 'actual checkout'):
                    run_receipt.write(ROOT, output, {'staged': staged, field: 'wrong'})

    def test_helper_is_captured_by_shared_core_and_declared_inputs(self):
        path = Path(run_receipt.__file__)
        self.assertIn(path, creusot.proof_inputs())
        self.assertIn(path, wasm_authority.inputs())
        self.assertIn(path, retained_regions.sources())

    def git(self, directory, *args):
        return subprocess.check_output(['git', '-C', str(directory), *args], text=True,
                                       stderr=subprocess.DEVNULL).strip()

    def repository(self, directory):
        directory.mkdir()
        self.git(directory, 'init', '-q')
        self.git(directory, '-c', 'user.name=Verifier test', '-c', 'user.email=verify@example.invalid',
                 'commit', '--allow-empty', '-qm', 'initial test identity')

    def test_dirty_factory_and_sdk_rejected_at_capture_and_consumption(self):
        for dirty in ('factory', 'sdk'):
            for after in (False, True):
                with self.subTest(dirty=dirty, after=after), tempfile.TemporaryDirectory() as temporary:
                    factory = Path(temporary) / 'factory'
                    self.repository(factory)
                    (factory / '.gitignore').write_text('/cdk-rsx/\n/run/\n')
                    self.git(factory, 'add', '.gitignore')
                    self.git(factory, '-c', 'user.name=Verifier test', '-c', 'user.email=verify@example.invalid',
                             'commit', '-qm', 'ignore owned test output')
                    self.repository(factory / 'cdk-rsx')
                    output = factory / 'run'
                    output.mkdir()
                    staged = STAGES['retained-regions'](output)
                    if after:
                        receipt = run_receipt.write(factory, output, {'staged': staged})
                    target = factory if dirty == 'factory' else factory / 'cdk-rsx'
                    (target / 'uncommitted').write_text('not represented by the recorded commit')
                    with self.assertRaisesRegex(RuntimeError, 'must be clean'):
                        if after:
                            receipt.verify()
                        else:
                            run_receipt.write(factory, output, {'staged': staged})

    def test_actual_clean_head_movement_without_staged_or_source_changes_rejected(self):
        for moved in ('factory', 'sdk'):
            with self.subTest(moved=moved), tempfile.TemporaryDirectory() as temporary:
                factory = Path(temporary) / 'factory'
                self.repository(factory)
                (factory / '.gitignore').write_text('/cdk-rsx/\n/run/\n')
                self.git(factory, 'add', '.gitignore')
                self.git(factory, '-c', 'user.name=Verifier test', '-c', 'user.email=verify@example.invalid',
                         'commit', '-qm', 'ignore owned test output')
                self.repository(factory / 'cdk-rsx')
                output = factory / 'run'
                output.mkdir()
                staged = STAGES['retained-regions'](output)
                receipt = run_receipt.write(factory, output,
                    {'staged': staged, 'source_checkout': run_receipt.checkout(ROOT)})
                self.assertEqual(dict(receipt.identities)['factory_status'], '')
                target = factory if moved == 'factory' else factory / 'cdk-rsx'
                self.git(target, '-c', 'user.name=Verifier test', '-c', 'user.email=verify@example.invalid',
                         'commit', '--allow-empty', '-qm', 'new clean identity, same bytes')
                self.assertEqual(self.git(target, 'status', '--porcelain'), '')
                with self.assertRaisesRegex(RuntimeError, 'Checkout identity/status changed'):
                    receipt.verify()


if __name__ == '__main__':
    unittest.main()
