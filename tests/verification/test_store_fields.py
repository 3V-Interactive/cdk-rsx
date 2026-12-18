"""Source and obligation controls for the Hylix field projection proof."""
from pathlib import Path
import unittest
from unittest.mock import patch

import store_fields as fields
from rust_source import complete_item


class FieldProjectionTests(unittest.TestCase):
    def test_write_only_threads_the_provider_borrow(self):
        restored = fields.write_source().replace(
            'pub fn selected_write_field_in<', 'pub fn write_field<'
        ).replace(
            '    storage: &dyn Storage,\n', ''
        ).replace(
            '.selected_get_in::<M::HylixData>(record.block,storage)?',
            '.get::<M::HylixData>(record.block)?'
        )
        self.assertEqual(restored, complete_item(fields.STORE.read_text(), "pub fn write_field<'a, M:"))
        self.assertIn('entry.dirty.set(true);', restored)
        self.assertIn('field.get_mut(value)', restored)

    def test_reuses_full_field_and_scalar_implementations(self):
        source = fields.CODEC.read_text()
        staged = fields.field_source()
        for item in ('pub struct Field<Record:', 'impl<Record: Codec, Value: Codec> Field<Record, Value> {',
                     'macro_rules! scalars {', 'impl Codec for u8 {'):
            self.assertIn(complete_item(source, item), staged)
        self.assertIn('scalars!(u64);', staged)

    def test_derive_input_and_expansion_are_bound(self):
        files = fields.project()
        self.assertEqual(files['project/layout.rs'], (fields.PROOFS / 'layout.rs').read_bytes())
        self.assertEqual(files['project/Cargo.lock'], (fields.PROOFS / 'Cargo.lock').read_bytes())
        path = (fields.PROOFS / '../../../cdk-rsx/crates/cdk-rsx-engine-hylix').resolve()
        self.assertIn(str(path).encode(), files['project/Cargo.toml'])
        self.assertIn(fields.DERIVE, fields.inputs())
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Rust expansion'):
            fields.stage('write', '#[repr(C)] struct Handwritten;')

    def test_missing_dirty_mark_rejected_even_before_solver(self):
        source = fields.STORE.read_text()
        write = complete_item(source, "pub fn write_field<'a, M:")
        mutant = write.replace('entry.dirty.set(true);', 'entry.dirty.set(false);')
        self.assertNotEqual(mutant, write)
        read_bytes = Path.read_bytes

        def altered(path):
            return source.replace(write, mutant).encode() if path == fields.STORE else read_bytes(path)

        with patch.object(Path, 'read_bytes', altered):
            with self.assertRaisesRegex(RuntimeError, 'field source changed'):
                fields.audit_source()

    def test_mandatory_claims_and_distinct_negative_targets(self):
        manifest = fields.audit_source()
        targets = set()
        for suite in fields.SUITES:
            key = fields.PREFIX + suite
            inventory = fields.kani.kani_obligations.required(
                key, {fields.HARNESS}, manifest=manifest
            )[fields.HARNESS]
            self.assertEqual(len(inventory), 9)
            if suite in fields.NEGATIVES:
                target = fields.NEGATIVES[suite]
                self.assertEqual(sum(item.description == ('"' + target + '"',) for item in inventory), 1)
                targets.add(target)
        self.assertEqual(len(targets), 3)


if __name__ == '__main__':
    unittest.main()
