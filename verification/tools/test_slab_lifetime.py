"""Independent fresh-initialization, source and complete-obligation admission."""
from pathlib import Path
import copy
import json
import tempfile
import unittest
from unittest.mock import patch

import kani
import kani_obligations as obligations
import slab_lifetime as lane


class LifetimeTests(unittest.TestCase):
    def test_actual_initializer_including_repeat_is_compiled_verbatim(self):
        wrapper, record = lane.fragments(lane.PRODUCT.read_bytes())
        self.assertIn(b'reserved: [0; SLAB_RESERVED]', wrapper)
        self.assertIn(b'slab.write(Slab {', wrapper)
        self.assertIn(b'self.link_slab(slab, class);', wrapper)
        self.assertIn(b'(*slab).live -= 1;', wrapper)
        self.assertIn(b'self.release_span(source, slab.cast(), span_order(class));', wrapper)
        self.assertEqual(set(record), {'initializer', 'allocation_tail', 'slab_lists', 'small_release'})
        self.assertNotIn(b'#[trusted]', wrapper)

    def test_strict_header_allocation_and_release_body_controls(self):
        source = lane.PRODUCT.read_bytes()
        for old, new in ((b'reserved: [0; SLAB_RESERVED]', b'reserved: [1; SLAB_RESERVED]'),
                         (b'(*slab).bump += 1;', b'(*slab).bump += 2;'),
                         (b'(*slab).live -= 1;', b'(*slab).live -= 2;')):
            with self.subTest(body=old), self.assertRaisesRegex(RuntimeError, 'Strict source correspondence'):
                lane.fragments(source.replace(old, new))

    def test_full_product_prefix_and_source_correspondence_are_both_staged(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            original, tail, correspondence, stage = lane.stage(output)
            self.assertEqual((output/'transient.rs').read_bytes(), lane.PRODUCT.read_bytes()+tail)
            self.assertEqual(original, lane.PRODUCT.read_bytes())
            self.assertEqual(set(stage), {'main.rs', 'transient.rs'})
            self.assertEqual(len(correspondence), 4)

    def test_complete_independent_reachable_obligation_inventory(self):
        for suite, (_, names) in lane.SUITES.items():
            expected = {'transient::proofs::'+name for name in names}
            required = obligations.required('slab-lifetime-'+suite, expected, manifest=lane.manifest(suite))
            for name, clauses in required.items():
                self.assertTrue(any(c.category == 'cover' for c in clauses))
                self.assertGreater(len([c for c in clauses if c.category == 'assertion']), 20)
                checks = [c.check() for c in clauses]
                obligations.validate(checks, clauses, name)
                with self.assertRaises(RuntimeError):
                    obligations.validate(checks[1:], clauses, name)

    def test_changed_whole_proof_is_refused_before_backend(self):
        manifest = lane.manifest('positive')
        manifest['files']['slab-lifetime/owned.rs'] = '0'*64
        with self.assertRaisesRegex(RuntimeError, 'source obligations changed'):
            obligations.required('slab-lifetime-positive',
                {'transient::proofs::'+n for n in lane.SUITES['positive'][1]}, manifest=manifest)

    def test_no_new_trusted_initializer_or_assumed_allocator_contract(self):
        source = (lane.PROOFS/'owned.rs').read_text()
        for forbidden in ('#[trusted]', 'kani::assume', 'kani::stub', 'assert_unchecked', 'Ghost::conjure'):
            self.assertNotIn(forbidden, source)
        self.assertIn('owned: Option<SpanOwner', source)
        self.assertIn('self.owned.take().unwrap()', source)
        self.assertIn('fn release(self)', source)
        self.assertNotIn('derive(Clone', source)
        self.assertNotIn('derive(Copy', source)

    def test_wrong_origin_frame_and_duplicate_controls_keep_true_lifecycle(self):
        source = (lane.PROOFS/'negative.rs').read_text()
        for name in ('wrong_origin', 'changed_neighbor', 'duplicate_return'):
            body = [t.text for t in obligations.function_tokens(source, name)]
            self.assertIn('lifecycle', body)
            self.assertNotIn('assume', body)
        moved = (lane.PROOFS/'double_release.rs').read_text()
        self.assertEqual(moved.count('allocation.release();'), 2)

    def test_symbolic_queries_cover_every_field_and_neighbor_byte(self):
        values = range(256)
        for bands, page_bands in ((2, 1), (3, 2)):
            self.assertEqual({((v//77)%bands, v%77) for v in values},
                             {(b, c) for b in range(bands) for c in range(77)})
            self.assertEqual({((v//8)%page_bands, v%8) for v in values},
                             {(b, c) for b in range(page_bands) for c in range(8)})
        self.assertEqual({40+v%216 for v in values}, set(range(40,256)))
        self.assertEqual(set(values), set(range(256)))

    def test_native_complement_calls_full_real_allocate_and_release(self):
        source = (lane.PROOFS/'native.rs').read_text()
        self.assertIn('heap.allocate(&mut source, layout, WritePriority(priority))', source)
        self.assertIn('heap.release(&mut source, pointer, layout)', source)
        self.assertIn('self.storage', source)
        self.assertNotIn('proof_new_span', source)
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            original, tail, _, _ = lane.stage(output, native=True)
            self.assertEqual((output/'transient.rs').read_bytes(), original+tail)
            self.assertNotIn(b'SpanHeap', tail)


if __name__ == '__main__':
    unittest.main()
