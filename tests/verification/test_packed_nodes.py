from pathlib import Path
from unittest.mock import patch
import hashlib
import tempfile
import tomllib
import unittest

import packed_nodes as subject


class PackedNodeAdmission(unittest.TestCase):
    def test_exact_selected_bodies_and_normalization(self):
        native, bodies, fragments = subject.source_parts()
        original = subject.MAP.read_text()
        self.assertIn(subject.complete_item(original, 'struct EncodedNode {'), native)
        for name in subject.METHODS:
            expected = subject.normalize(subject.complete_item(original, 'fn ' + name + '('))
            self.assertEqual(bodies[name], expected)
            self.assertIn(expected, native)
            self.assertIn('fn ' + name + '(', fragments)
        self.assertIn('const CAPACITY: usize = {', native)
        self.assertIn('std::vec::Vec<u8>', native)
        self.assertNotIn('K::SIZE', native)
        self.assertNotIn('Block::SIZE', native)

    def test_every_variant_is_canonical(self):
        for control in (None, *subject.CONTROLS, 'erasure'):
            with self.subTest(control=control), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, control)
                subject.verify_stage(output, control)
                self.assertEqual(files, {path: subject.creusot.sha(output / path) for path in files})
                self.assertEqual((output / 'src/laws.rs').read_bytes(), subject.STDLIB.read_bytes())
                self.assertEqual((output / 'src/lib.rs').read_bytes(), subject.staged()[0]['src/lib.rs'])

    def test_resealed_body_mutation_cannot_replace_canonical_source(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            files, _ = subject.stage(output)
            path = output / 'src/lib.rs'
            path.write_bytes(path.read_bytes().replace(b'Self::key_offset(index + 1),', b'Self::key_offset(index),'))
            files['src/lib.rs'] = subject.creusot.sha(path)
            subject.run_receipt.verify_staged(output, files)
            with self.assertRaisesRegex(RuntimeError, 'exact source changed'):
                subject.verify_stage(output)

    def test_staged_same_bytes_symlink_is_rejected(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output)
            path = output / 'src/proof.rs'
            path.rename(output / 'src/actual.rs')
            path.symlink_to(output / 'src/actual.rs')
            with self.assertRaisesRegex(RuntimeError, 'exact source changed'):
                subject.verify_stage(output)

    def test_stdlib_law_change_is_refused_before_translation(self):
        with tempfile.TemporaryDirectory() as name:
            changed = Path(name) / 'stdlib.rs'
            changed.write_text(subject.STDLIB.read_text() + '\n#[trusted] fn false_library_fact() {}\n')
            with patch.object(subject, 'STDLIB', changed), self.assertRaisesRegex(RuntimeError, 'Unreviewed'):
                subject.staged()

    def test_checked_algorithm_cannot_add_an_assumption(self):
        with tempfile.TemporaryDirectory() as name:
            copied = Path(name)
            for path in subject.PROOFS.iterdir():
                if path.is_file(): (copied / path.name).write_bytes(path.read_bytes())
            (copied / 'client.rs').write_text('#[trusted] fn fake_owner() {}')
            with patch.object(subject, 'PROOFS', copied), self.assertRaisesRegex(RuntimeError, 'Unchecked packed-node proof assumption'):
                subject.checked_source()

    def test_checked_algorithm_cannot_call_an_unchecked_target(self):
        with tempfile.TemporaryDirectory() as name:
            copied = Path(name)
            for path in subject.PROOFS.iterdir():
                if path.is_file(): (copied / path.name).write_bytes(path.read_bytes())
            (copied / 'client.rs').write_text('fn bad(node:&mut EncodedNode) { Native::open_entry(node,0); }')
            with patch.object(subject, 'PROOFS', copied), self.assertRaisesRegex(RuntimeError, 'Unchecked packed-node erasure target'):
                subject.checked_source()

    def test_finite_expected_function_and_control_populations(self):
        self.assertEqual(len(subject.METHODS), 10)
        self.assertEqual(len(subject.EXPECTED), 14)
        self.assertEqual(set(subject.CONTROLS), {'row-negative', 'value-negative', 'child-negative', 'merge-negative'})
        positive = subject.checked_source()
        for control, (old, new, _) in subject.CONTROLS.items():
            changed = subject.checked_source(control)
            self.assertEqual(changed, positive.replace(old, new))
        erasure = subject.checked_source('erasure')
        self.assertEqual(erasure, positive.replace('Self::key_offset_checked(index + 1),', 'Self::key_offset_checked(index),'))

    def test_environment_key_set_is_source_known(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            env = subject.environment(output)
            captured = {key: env.get(key) for key in subject.ENV_KEYS}
            self.assertIn('CARGO_TARGET_DIR', captured)
            self.assertIn('LD_PRELOAD', captured)
            self.assertEqual(captured['RUSTUP_AUTO_INSTALL'], '0')
            self.assertIsNone(captured['LD_PRELOAD'])
            self.assertEqual(env['XDG_CACHE_HOME'], str(output / 'cache'))
            source = Path(subject.__file__).read_text()
            self.assertIn("data['environment'] == {key: env.get(key) for key in ENV_KEYS}", source)

    def test_dirty_checkout_stops_before_tool_admission(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
                patch.object(subject.creusot, 'validate_source') as tool:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'): subject.run()
            tool.assert_not_called()

    def test_inputs_bind_all_specs_imports_and_tool_helpers(self):
        paths = subject.inputs()
        for path in (Path(subject.__file__), subject.MANIFEST, subject.MAP, subject.CODEC, subject.ARENA,
                     subject.STDLIB, subject.PROOFS / 'logic.rs', subject.PROOFS / 'contracts.toml', subject.PROOFS / 'client.rs',
                     Path(subject.creusot_report.__file__), Path(subject.checkpoint_seal.__file__)):
            self.assertIn(path, paths)
        pin = tomllib.loads(subject.MANIFEST.read_text())
        self.assertEqual(pin['stdlib']['sha256'], hashlib.sha256(subject.STDLIB.read_bytes()).hexdigest())

    def test_all_dispatches_every_declared_control(self):
        calls = []
        with tempfile.TemporaryDirectory() as name, patch.object(subject.creusot, 'TEMP', Path(name)), \
                patch.object(subject.sys, 'argv', ['packed_nodes.py', 'all']), \
                patch.object(subject, 'run', side_effect=lambda action: calls.append(action)), \
                patch.object(subject, 'source_body', side_effect=lambda: calls.append('source-body')), \
                patch.object(subject, 'directory', side_effect=RuntimeError('stop before map')):
            with self.assertRaisesRegex(RuntimeError, 'stop before map'): subject.main()
        self.assertEqual(calls, [None, *subject.CONTROLS, 'erasure', 'source-body'])


if __name__ == '__main__': unittest.main()
