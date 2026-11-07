"""Source, raw-origin and independent obligation admission checks."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kani_obligations
import shared_tail as lane


class SharedTailTests(unittest.TestCase):
    def test_exact_pointer_origin_and_owning_bodies_retained(self):
        fragments = lane.fragments()
        self.assertIn('ptr::addr_of_mut!((*header.as_ptr()).elements).cast::<T>()', fragments['elements'])
        self.assertIn('header.as_ptr().write(Header {', fragments['building_impl'])
        self.assertIn('let pointer = unsafe { self.tail.add(self.used) };', fragments['append'])
        self.assertIn('self.used = end;', fragments['append'])
        self.assertIn('unsafe { Nyxus.deallocate(self.pointer, self.layout) };', fragments['release_drop'])
        self.assertIn('self.initialized,', fragments['building_drop'])
        self.assertIn('core::mem::forget(self)', fragments['building_impl'])
        self.assertNotIn('split_at', ''.join(fragments.values()))

    def test_changed_original_bodies_refuse(self):
        originals = {name: path.read_text() for name, path in lane.PRODUCTS.items()}
        for key, old, new in (
            ('span', 'self.used = end;', 'self.used = 0;'),
            ('shared', '.checked_add(1)', '.checked_add(2)'),
            ('span', 'self.pointer.as_ptr(), 0, self.len', 'self.pointer.as_ptr(), 1, self.len')):
            changed = dict(originals)
            self.assertIn(old, changed[key])
            changed[key] = changed[key].replace(old, new)
            with self.subTest(old=old), self.assertRaisesRegex(RuntimeError, 'complete production source changed'):
                lane.fragments(changed)

    def test_reconstruction_detects_correctly_receipted_changed_body(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            staged = lane.stage(output, 'append')
            lane.verify_stage(output)
            self.assertIn('fragments/elements.rs', staged)
            path = output / 'fragments/append.rs'
            path.write_text(path.read_text().replace('self.used = end;', 'self.used = 0;'))
            with self.assertRaisesRegex(RuntimeError, 'staged body correspondence'):
                lane.verify_stage(output)

    def test_independent_source_assertions_and_covers_are_complete(self):
        for suite, (_, name, _) in lane.SUITES.items():
            with self.subTest(suite=suite):
                qualified = 'selected::' + name
                obligations = kani_obligations.required('shared-tail-' + suite, {qualified}, manifest=lane.manifest(suite))[qualified]
                self.assertTrue(any(clause.category == 'cover' for clause in obligations))
                self.assertGreater(len(obligations), 5)
                checks = [clause.check() for clause in obligations]
                kani_obligations.validate(checks, obligations, name)
                for index in range(len(checks)):
                    with self.assertRaises(RuntimeError):
                        kani_obligations.validate(checks[:index] + checks[index + 1:], obligations, name)
                with tempfile.TemporaryDirectory() as directory:
                    output = Path(directory)
                    lane.stage(output, suite)
                    product = lane.product_obligations(output, suite)
                    self.assertEqual(len(product), 2 if suite == 'origin' else 3)

    def test_no_assumption_stub_or_safe_origin_replacement(self):
        source = '\n'.join((lane.PROOFS / name).read_text() for name in ('support.rs', 'callers.rs', 'harnesses.rs', 'negative.rs'))
        for forbidden in ('kani::assume', 'kani::stub', '#[trusted]', 'split_at_mut', 'Ghost::conjure'):
            self.assertNotIn(forbidden, source)
        self.assertIn('Global.allocate(layout)?', source)
        self.assertIn('Global.deallocate(pointer, layout)', source)
        self.assertIn('let prefix = first_owner.as_slice();', source)
        self.assertIn('let (second_owner, next_calls) = append_checked', source)
        self.assertIn('MaybeUninit::uninit()', source)

    def test_changed_proof_pin_refused(self):
        authored = lane.manifest('origin')
        authored['files']['shared-tail/callers.rs'] = '0' * 64
        with self.assertRaisesRegex(RuntimeError, 'source obligations changed'):
            kani_obligations.required('shared-tail-origin', {'selected::actual_raw_origin'}, manifest=authored)

    def test_native_uses_actual_product_public_apis_and_natural_drops(self):
        source = (lane.PROOFS / 'native/main.rs').read_text()
        self.assertIn('use cdk_rsx_collections::nyxus', source)
        self.assertIn('catch_unwind', source)
        self.assertIn('drop(second);', source)
        self.assertIn('!cdk_rsx_engine_nyxus::contains', source)
        self.assertNotIn('assume_init', source.replace('// assume_init', ''))


if __name__ == '__main__': unittest.main()
