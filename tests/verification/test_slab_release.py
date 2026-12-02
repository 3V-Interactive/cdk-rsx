"""Exact source-fragment and source-inventory admission regressions."""
from pathlib import Path
import hashlib
import json
import tempfile
import unittest
from unittest.mock import patch

import kani
import slab_release
import slab_release_fragment as fragment


SOURCE = kani.PLATFORM / 'transient.rs'


class SlabReleaseTests(unittest.TestCase):
    def test_fragment_preserves_complete_small_release_path(self):
        source = SOURCE.read_bytes()
        wrapper, receipt = fragment.stage(source)
        selected = fragment.between(source,
            b'            unsafe {\n                let was_full = (*slab).live as usize == slots(class);',
            b'        } else {\n            let (count, _) = run_geometry(layout)')
        self.assertEqual(wrapper.count(selected), 1)
        self.assertEqual(receipt['bytes'], len(selected))
        self.assertEqual(receipt['sha256'], hashlib.sha256(selected).hexdigest())
        for exact in (b'(*slab).live -= 1;',
                      b'self.unlink_slab(slab, class);',
                      b'self.release_span(source, slab.cast(), span_order(class));',
                      b'pointer.cast::<u16>().write((*slab).free);',
                      b'(*slab).free = index as u16;',
                      b'self.link_slab(slab, class);'):
            self.assertIn(exact, selected)
        self.assertIn(b'AllocatorHeap<B, P>', wrapper)
        self.assertNotIn(b'BoundaryHeap', wrapper)
        self.assertNotIn(b'span_base(', wrapper)

    def test_missing_duplicate_and_changed_body_fail_closed(self):
        source = SOURCE.read_bytes()
        for changed in (
            source.replace(b'    pub unsafe fn release(', b'    pub unsafe fn renamed('),
            source + b'    pub unsafe fn release(',
            source.replace(b'(*slab).live -= 1;', b'(*slab).live -= 2;'),
            source.replace(b'(*slab).free = index as u16;', b'(*slab).free = NO_SLOT;'),
            source.replace(b'                let was_full = (*slab).live as usize == slots(class);', b''),
        ):
            with self.subTest(tail=changed[-30:]):
                with self.assertRaises(RuntimeError):
                    fragment.stage(changed)

    def test_nonfinal_path_binds_guard_prefix_and_tail_without_a_physical_stub(self):
        source = SOURCE.read_bytes()
        wrapper, receipt = fragment.nonfinal(source)
        complete, _ = fragment.stage(source)
        prefix = fragment.between(complete,
            b'                let was_full = (*slab).live as usize == slots(class);',
            b'                if (*slab).live == 0 {')
        tail = fragment.between(complete, b'                    let index = (pointer.addr()',
                                b'                }\n            }\n')
        self.assertEqual(wrapper.count(prefix), 1)
        self.assertEqual(wrapper.count(tail), 1)
        self.assertLess(wrapper.index(prefix), wrapper.index(tail))
        self.assertEqual(receipt['sha256'], fragment.FRAGMENT_SHA256)
        self.assertNotIn(b'release_span', wrapper)
        self.assertIn(b'was_full\n', wrapper)
        altered = source.replace(b'                if (*slab).live == 0 {',
                                 b'                if (*slab).live <= 1 {')
        with self.assertRaises(RuntimeError):
            fragment.nonfinal(altered)

    def test_boundary_receiver_is_explicit_and_helpers_are_exact(self):
        source = SOURCE.read_bytes()
        wrapper, receipt = fragment.stage(source, receiver='BoundaryHeap')
        self.assertEqual(receipt['receiver'], 'BoundaryHeap')
        self.assertIn(b'BoundaryHeap<B, P>', wrapper)
        helper = fragment.boundary_helpers(source)
        self.assertIn(b'unsafe fn link_slab(', helper)
        self.assertIn(b'unsafe fn unlink_slab(', helper)
        changed = source.replace(b'(*slab).previous = ptr::null_mut();', b'(*slab).previous = slab;')
        with self.assertRaises(RuntimeError):
            fragment.boundary_helpers(changed)
        with self.assertRaises(RuntimeError):
            fragment.stage(source, receiver='UnknownReceiver')

    def test_final_path_retains_exact_then_tail_and_guard_binding(self):
        source = SOURCE.read_bytes()
        wrapper, receipt = fragment.final_boundary(source)
        complete, _ = fragment.stage(source, receiver='BoundaryHeap')
        tail = fragment.between(complete, b'                    if !was_full {', b'                } else {')
        self.assertEqual(wrapper.count(tail), 1)
        self.assertEqual(receipt['sha256'], fragment.FRAGMENT_SHA256)
        self.assertIn(b'self.release_span(source, slab.cast(), span_order(class));', wrapper)
        self.assertIn(b'proof_release_prefix', wrapper)
        self.assertNotIn(b'pointer.cast::<u16>().write', wrapper)
        changed = source.replace(b'                if (*slab).live == 0 {', b'                if (*slab).live != 0 {')
        with self.assertRaises(RuntimeError):
            fragment.final_boundary(changed)

    def test_verbatim_product_prefix_and_both_compilation_inputs(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            original, tail, receipt, staged = slab_release.stage(output, 'slab_release.rs')
            self.assertEqual(original, SOURCE.read_bytes())
            self.assertEqual((output / 'transient.rs').read_bytes(), original + tail)
            self.assertEqual(set(staged), {'main.rs', 'transient.rs'})
            self.assertEqual(receipt['sha256'], fragment.FRAGMENT_SHA256)

    def test_complete_semantic_inventory_independent_of_results(self):
        for suite, (_, names) in slab_release.SUITES.items():
            required = kani.kani_obligations.required(suite, names)
            self.assertEqual(set(required), names)
            for name, clauses in required.items():
                self.assertTrue(any(c.category == 'assertion' for c in clauses))
                self.assertTrue(any(c.category == 'cover' for c in clauses))
                checks = [c.check() for c in clauses]
                kani.kani_obligations.validate(checks, clauses, name)
                with self.assertRaises(RuntimeError):
                    kani.kani_obligations.validate(checks[1:], clauses, name)

    def test_changed_source_pin_is_rejected_before_proving(self):
        import tomllib
        manifest = tomllib.loads(kani.kani_obligations.MANIFEST.read_text())
        manifest['files']['allocator/kani/slab_release_support.rs'] = '0' * 64
        names = slab_release.SUITES['slab-release'][1]
        with self.assertRaisesRegex(RuntimeError, 'source obligations changed'):
            kani.kani_obligations.required('slab-release', names, manifest=manifest)

    def test_metadata_and_complete_staged_inputs_are_rechecked(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            original, tail, _, staged = slab_release.stage(output, 'slab_release.rs')
            identities = {'factory': 'factory', 'sdk': 'sdk', 'staged': staged}
            metadata = output / 'inputs.json'
            metadata.write_text(json.dumps(identities))
            metadata_sha = kani.sha(metadata)
            before = {'verification/tools/slab_release.py': kani.sha(Path(slab_release.__file__))}
            def git(repo, *args):
                if args[0] == 'status':
                    return ''
                return 'sdk' if Path(repo) == slab_release.ROOT / 'cdk-rsx' else 'factory'
            def verify():
                slab_release.verify_inputs(output, before, identities, metadata_sha,
                                               original, tail, {})
            with patch.object(kani, 'git', side_effect=git), patch.object(kani.kani_install, 'verify'):
                verify()
                for name in ('inputs.json', 'main.rs', 'transient.rs'):
                    path = output / name
                    saved = path.read_bytes()
                    path.write_bytes(saved + b'\n')
                    with self.subTest(name=name), self.assertRaises(RuntimeError):
                        verify()
                    path.write_bytes(saved)
                main = output / 'main.rs'
                saved = main.read_bytes()
                actual = output / 'actual.rs'
                actual.write_bytes(saved)
                main.unlink()
                main.symlink_to(actual)
                with self.assertRaisesRegex(RuntimeError, 'symlinked'):
                    verify()


if __name__ == '__main__':
    unittest.main()
