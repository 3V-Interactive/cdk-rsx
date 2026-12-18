"""No prover or external ledger required for these checks."""
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import icrc_history as history


class ValueTests(unittest.TestCase):
    def test_published_vectors(self):
        self.assertEqual(history.vectors(), ['Nat', 'Int', 'Text', 'Blob', 'Array', 'Map'])

    def test_signed_leb128_boundaries(self):
        for number, hex_bytes in [(-65, 'bf7f'), (-64, '40'), (-1, '7f'), (0, '00'),
                                  (63, '3f'), (64, 'c000'), (127, 'ff00'), (128, '8001')]:
            with self.subTest(number=number):
                self.assertEqual(history.leb128(number, signed=True).hex(), hex_bytes)
        self.assertEqual(history.leb128(64), b'\x40')
        self.assertEqual(history.leb128(128), b'\x80\x01')
        self.assertEqual(history.leb128(1 << 140), b'\x80' * 20 + b'\x01')
        for bad in (-1, 0.0, False):
            with self.assertRaises(ValueError):
                history.leb128(bad)

    def test_parent_chain_and_typed_transfer(self):
        def transfer(amount, parent=None):
            tx = [('amt', amount), ('from', ('Array', [('Blob', b'\x01')])),
                  ('to', ('Array', [('Blob', b'\x02')]))]
            block = [('btype', ('Text', '1xfer')), ('ts', ('Nat', 10)),
                     ('fee', ('Nat', 1)), ('tx', ('Map', tx))]
            if parent is not None:
                block.append(('phash', ('Blob', parent)))
            return history.value_hash(('Map', block))

        first = transfer(('Nat', 42))
        next_block = transfer(('Nat', 17), parent=first)
        tip = transfer(('Nat', 42), parent=next_block)
        self.assertNotEqual(first, tip)
        self.assertNotEqual(tip, transfer(('Nat', 42), parent=first))
        # Verify the schema separately. These values have identical preimages.
        self.assertEqual(tip, transfer(('Blob', b'\x2a'), parent=next_block))

    def test_order_and_schema(self):
        h = history.value_hash
        a, b = ('Text', 'é'), ('Int', -4)
        self.assertEqual(h(a), h(('Blob', b'\xc3\xa9')))
        self.assertNotEqual(h(('Array', [a, b])), h(('Array', [b, a])))
        pairs = [('first', a), ('second', b)]
        self.assertEqual(h(('Map', pairs)), h(('Map', pairs[::-1])))
        self.assertNotEqual(h(('Map', pairs)), h(('Map', [('first', b), ('second', a)])))
        with self.assertRaises(ValueError):
            h(('float', 42.0))


class ReaderTests(unittest.TestCase):
    def test_all_controls_change_only_the_library(self):
        files, cfg, _ = history.audit_source()
        cases = list(history.cases(files, cfg))
        self.assertEqual(len(cases), 22)
        self.assertEqual(len(set(n for n, *_ in cases)), len(cases))
        for name, modules, config, expected in cases:
            changed = [key for key, body in modules.items() if files[key] != body]
            if name in history.CONTROLS:
                self.assertEqual(changed, [history.LIBRARY])
                self.assertEqual((config, expected), (cfg, history.CONTROLS[name][2]))
            else:
                self.assertEqual(changed, [])
                self.assertEqual(expected, None if name == 'Safety' else name)

    def test_changed_untracked_or_linked_model_fails_closed(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'model'
            shutil.copytree(history.PROOFS, path)
            with patch.object(history, 'PROOFS', path):
                history.audit_source()
                extra = path / 'Alien.tla'
                extra.touch()
                with self.assertRaisesRegex(ValueError, 'inventory'):
                    history.audit_source()
                extra.unlink()
                source = path / history.LIBRARY
                source.write_text(source.read_text() + '\n')
                with self.assertRaisesRegex(ValueError, 'inputs'):
                    history.audit_source()
                source.unlink()
                source.symlink_to(Path(__file__).resolve().parents[2] /
                                  'verification/proofs/icrc-history' / history.LIBRARY)
                with self.assertRaisesRegex(ValueError, 'inventory'):
                    history.audit_source()

    def test_changed_jar_cannot_start(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            fake = root / 'tlc.jar'
            fake.write_bytes(b'wrong')
            with patch.object(history.app_kit, 'execute') as runner, self.assertRaisesRegex(ValueError, 'jar'):
                history.run(fake, root / 'run')
            runner.assert_not_called()
            self.assertFalse((root / 'run').exists())

    def test_exact_fault_and_trace_required(self):
        log = ('Error: Invariant Joined is violated.\n'
               'Error: The behavior up to this point is:\n'
               'State 1: <Initial predicate>\nState 2: <Fork>\n'
               '3 states generated, 2 distinct states found, 1 states left on queue.\nFinished in 00s\n')

        def check(code, text):
            return history.check('AllowFork', 'Joined', code, text)

        self.assertEqual(check(12, log)['outcome'], 'control')
        for code, text in [(0, log), (12, log.replace('Joined', 'Atomic')),
                           (12, log.replace('Fork', 'Move')), (12, log.split('Finished')[0])]:
            with self.assertRaises(ValueError):
                check(code, text)
        with self.assertRaisesRegex(ValueError, 'schedule'):
            history.check('NeverArchivedRead', 'NeverArchivedRead', 12, log.replace('Joined', 'NeverArchivedRead'))


if __name__ == '__main__':
    unittest.main()
