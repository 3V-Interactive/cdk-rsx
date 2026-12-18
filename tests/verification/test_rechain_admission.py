"""Source correspondence and admission tests for bounded Rechain dispatch."""
import unittest
from unittest.mock import patch

import rechain_admission as admission
from rust_source import complete_item


class RechainAdmission(unittest.TestCase):
    def test_exact_dispatch_and_record_paths(self):
        files = admission.stage('proof')
        for filename, product, items in (
            ('main.rs', admission.LIB, ('pub fn dispatch<C: Chain, R:', 'fn count(&self, id: u8,',
                                       "fn record<'s>(", 'fn record_time(')),
            ('main.rs', admission.STATE, ('impl ParentHash {',)),
            ('block_items.rs', admission.BLOCK, ('pub fn validate_parts(', 'pub fn validate(&self)')),
            ('memory_items.rs', admission.MEMORY,
             ('pub(crate) fn load(', 'pub(crate) fn save_block(', 'pub(crate) fn stored_bytes(')),
        ):
            for anchor in items:
                with self.subTest(anchor=anchor):
                    item = complete_item(product.read_text(), anchor)
                    self.assertEqual(files[filename].decode().count(item), 1)
        for name in (admission.pure.STORE, admission.pure.ADAPTER):
            self.assertEqual(files[name], (admission.pure.SDK / admission.pure.SOURCES[name]).read_bytes())

    def test_mutations_are_single_dispatch_changes(self):
        files = admission.stage('proof')
        method = complete_item(admission.LIB.read_text(), 'pub fn dispatch<C: Chain, R:')
        expected = {
            'size-negative': ('+ 32) as u64', '+ 31) as u64'),
            'sequence-negative': ('.next = next;', '.next = block_id;'),
            'append-negative': ('state.history.push_back(memory::save_block(header, block));',
                                'drop((header, block));'),
            'payload-negative': ('payload: record.bytes,', 'payload: [record.bytes[1], record.bytes[0]],'),
        }
        self.assertEqual(set(admission.CONTROLS), set(expected))
        for suite, (old, new) in expected.items():
            with self.subTest(suite=suite):
                self.assertEqual(method.count(old), 1)
                changed = files['main.rs'].replace(method.encode(), method.replace(old, new).encode())
                self.assertEqual(admission.stage(suite), {**files, 'main.rs': changed})
        with self.assertRaises(RuntimeError):
            admission.stage('missing')

    def test_pins_and_witness_population(self):
        manifest = admission.audit_source()
        captured = set(admission.inputs())
        for path in (*admission.PRODUCTS, admission.FIXTURE, *admission.PROOFS.glob('*.rs')):
            self.assertIn(path, captured)
        entries = admission.kani.kani_obligations.required(
            'rechain-admission-proof', admission.SUITES['proof'], manifest=manifest)
        self.assertEqual({name: sum(row.category == 'cover' for row in rows)
                          for name, rows in entries.items()},
                         {'boundary': 3, 'two_dispatches': 5, 'disabled': 2})

    def test_mutated_source_is_rejected_before_solving(self):
        original = admission.kani.sha
        for path in (*admission.PRODUCTS, admission.FIXTURE, *admission.PROOFS.glob('*.rs')):
            with self.subTest(file=path), patch.object(
                    admission.kani, 'sha', lambda p: '0' * 64 if p == path else original(p)):
                with self.assertRaisesRegex(RuntimeError, 'drift'):
                    admission.audit_source()
