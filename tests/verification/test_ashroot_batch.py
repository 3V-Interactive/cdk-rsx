"""Audit the bounded Ashroot batch source and harness inventories without launching Kani."""
from pathlib import Path
import unittest
from unittest.mock import patch

import ashroot_batch as batch
from rust_source import complete_item


class AshrootBatch(unittest.TestCase):
    def test_composed_protocol(self):
        manifest = batch.audit_source()
        self.assertIn('verification/tools/ashroot_integrity.py', manifest['source'])
        for name in ('build.rs', 'src/lib.rs', 'src/database.rs', 'src/check_inserts.rs'):
            self.assertIn('cdk-rsx/crates/cdk-rsx-ashroot/' + name, manifest['source'])
        files = batch.stage('proof')
        preflight = files['protocol.rs'].decode()
        for call in ('table.contains_key(*id)?', 'ids.insert(*id)', 'ids.contains(&key)',
                     'Pair::<SELF>::prepare_batch(', 'Pair::<SELF>::validate_batch(',
                     'self.mutate_locked(scope, id, WriteMode::Insert, false, |_| Ok(input)',
                     'Row::edit_with(', 'let entry = rows.entry(key);',
                     'Pair::<SELF>::commit('):
            self.assertIn(call, preflight)
        index = files['index.rs'].decode()
        self.assertIn('&& !affected.contains(&owner)', index)
        self.assertIn('&& previous != id', index)
        self.assertIn('Foreign::<SELF>::prepare_batch(', index)
        self.assertIn('Unique::validate_batch(', index)
        self.assertIn('fn entry(&mut self, key: u8)', (batch.PROOFS / 'effects.rs').read_text())
        self.assertNotIn('kani::assume', (batch.PROOFS / 'cases.rs').read_text())

    def test_source_pins_include_all_selected_sdk_bodies_and_lower_model(self):
        original = batch.kani.sha
        for path in (*batch.SDK, batch.CONTRACTS, Path(batch.scalar.__file__)):
            self.assertIn(path, batch.inputs())
            with self.subTest(path=path), patch.object(
                    batch.kani, 'sha', lambda p: '0' * 64 if p == path else original(p)):
                with self.assertRaisesRegex(RuntimeError, 'batch source drift'):
                    batch.stage('proof')

    def test_controls_change_only_the_declared_rule_or_caller(self):
        base = batch.stage('proof')
        for suite, file, old, new in (
                ('unique-negative', 'index.rs', b'&& previous != id', b'&& previous == id'),
                ('index-negative', 'index.rs', b'Unique::commit(&mut state.0, id, delta.0);', b''),
                ('limit-negative', 'protocol.rs', b'if rows.len() > max_items', b'if rows.len() >= max_items')):
            self.assertEqual(base[file].count(old), 1)
            self.assertEqual(batch.stage(suite), {**base, file: base[file].replace(old, new)})
        for suite in ('input-negative', 'order-negative'):
            self.assertEqual(batch.stage(suite), base)
        with self.assertRaisesRegex(RuntimeError, 'Unknown Ashroot batch suite'):
            batch.stage('unknown')

    def test_sequential_rule_is_independent_and_covers_are_required(self):
        source = (batch.PROOFS / 'cases.rs').read_text()
        for name in ('authorized', 'lawful', 'exact'):
            body = complete_item(source, 'fn ' + name)
            for forbidden in ('check_inserts', 'Pair::', 'mutate_locked', 'db.insert', 'Row::candidate'):
                self.assertNotIn(forbidden, body)
        manifest = batch.audit_source()
        for suite, harnesses in batch.SUITES.items():
            obligations = batch.kani.kani_obligations.required(
                'ashroot-batch-' + suite, harnesses, manifest=manifest)
            for name, items in obligations.items():
                if suite != 'proof':
                    expected = (1, 1)
                elif name == 'empty':
                    expected = (1, 2)
                else:
                    expected = (4 if name.endswith('_single') else 6, 4)
                self.assertEqual((sum(it.category == 'cover' for it in items),
                                  sum(it.category == 'assertion' for it in items)), expected)
