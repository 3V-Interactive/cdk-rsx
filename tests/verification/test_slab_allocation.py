"""Exact source-fragment and source-inventory admission regressions."""
from pathlib import Path
import hashlib
import json
import tempfile
import unittest
from unittest.mock import patch

import kani
import slab_allocation
import slab_allocation_fragment as fragment


SOURCE = kani.PLATFORM / 'transient.rs'


class SlabAllocationTests(unittest.TestCase):
    def test_fragment_preserves_complete_partial_path(self):
        source = SOURCE.read_bytes()
        wrapper, receipt = fragment.stage(source)
        selected = fragment.between(source,
            b'            let stride = stride(class);',
            b'        } else {\n            let Some((count, alignment))')
        self.assertEqual(wrapper.count(selected), 1)
        self.assertEqual(receipt['bytes'], len(selected))
        self.assertEqual(receipt['sha256'], hashlib.sha256(selected).hexdigest())
        for exact in (b'(*slab).free = cell.cast::<u16>().read();',
                      b'(*slab).bump += 1;', b'(*slab).live += 1;',
                      b'self.unlink_slab(slab, class);',
                      b'slab.cast::<u8>().add(SLAB_HEADER + index as usize * stride)'):
            self.assertIn(exact, selected)
        self.assertNotIn(b'acquire_span', wrapper)

    def test_missing_duplicate_and_changed_body_fail_closed(self):
        source = SOURCE.read_bytes()
        for changed in (
            source.replace(b'    pub unsafe fn allocate(', b'    pub unsafe fn renamed('),
            source + b'    pub unsafe fn allocate(',
            source.replace(b'(*slab).bump += 1;', b'(*slab).bump += 2;'),
            source.replace(b'(*slab).live += 1;', b'(*slab).live += 1;\n                (*slab).free = NO_SLOT;'),
            source.replace(b'            let stride = stride(class);', b''),
        ):
            with self.subTest(tail=changed[-30:]):
                with self.assertRaises(RuntimeError):
                    fragment.stage(changed)

    def test_verbatim_product_prefix_and_both_compilation_inputs(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            original, tail, receipt, staged = slab_allocation.stage(output, 'slab_allocation.rs')
            self.assertEqual(original, SOURCE.read_bytes())
            self.assertEqual((output / 'transient.rs').read_bytes(), original + tail)
            self.assertEqual(set(staged), {'main.rs', 'transient.rs'})
            self.assertEqual(receipt['sha256'], fragment.FRAGMENT_SHA256)

    def test_complete_semantic_inventory_independent_of_results(self):
        for suite, (_, names) in slab_allocation.SUITES.items():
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
        manifest['files']['allocator/kani/slab_allocation_support.rs'] = '0' * 64
        names = slab_allocation.SUITES['slab-allocation'][1]
        with self.assertRaisesRegex(RuntimeError, 'source obligations changed'):
            kani.kani_obligations.required('slab-allocation', names, manifest=manifest)

    def test_correspondence_has_independent_paired_controls_on_same_prestate(self):
        source = (slab_allocation.PROOFS / slab_allocation.UNLINK_PROOF).read_text()
        lex = kani.kani_obligations
        self.assertEqual(len(slab_allocation.UNLINK_CASES), 9)
        self.assertEqual(len(slab_allocation.SUITES['slab-unlink-correspondence'][1]), 9)
        self.assertEqual(len(slab_allocation.SUITES), 12)
        for name in slab_allocation.UNLINK_CASES:
            true_body = [t.text for t in lex.function_tokens(source, name)]
            false_body = [t.text for t in lex.function_tokens(source, 'negative_' + name)]
            # The only distinction is which postcondition observes the SAME
            # initialized owner/prestate and actual operation instantiation.
            self.assertEqual(['opposite' if t == 'correct' else t for t in true_body], false_body)
            suite = 'slab-unlink-' + name.replace('_', '-') + '-negative'
            names = slab_allocation.SUITES[suite][1]
            self.assertEqual(names, {'transient::proofs::negative_' + name})
            clauses = lex.required(suite, names)['transient::proofs::negative_' + name]
            self.assertTrue(any('NEGATIVE_CONTROL_SLAB_UNLINK_RETAINED_HEAD' in str(c.description)
                                for c in clauses))
            self.assertFalse(any('replaced' in c.description for c in clauses))
        body = [t.text for t in lex.function_tokens(source, 'observe')]
        self.assertNotIn('assume', body)
        self.assertNotIn('correct', body)
        negative = lex.source_obligations(slab_allocation.PROOFS / slab_allocation.UNLINK_PROOF, 'opposite')
        self.assertEqual(len(negative), 1)

    def test_changed_correspondence_pin_is_rejected(self):
        import tomllib
        manifest = tomllib.loads(kani.kani_obligations.MANIFEST.read_text())
        manifest['files']['allocator/kani/' + slab_allocation.UNLINK_PROOF] = '0' * 64
        names = slab_allocation.SUITES['slab-unlink-correspondence'][1]
        with self.assertRaisesRegex(RuntimeError, 'source obligations changed'):
            kani.kani_obligations.required('slab-unlink-correspondence', names, manifest=manifest)

    def test_metadata_and_complete_staged_inputs_are_rechecked(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            original, tail, _, staged = slab_allocation.stage(output, 'slab_allocation.rs')
            identities = {'factory': 'factory', 'sdk': 'sdk', 'staged': staged}
            metadata = output / 'inputs.json'
            metadata.write_text(json.dumps(identities))
            metadata_sha = kani.sha(metadata)
            before = {'verification/tools/slab_allocation.py': kani.sha(Path(slab_allocation.__file__))}
            def git(repo, *args):
                if args[0] == 'status':
                    return ''
                return 'sdk' if Path(repo) == slab_allocation.ROOT / 'cdk-rsx' else 'factory'
            def verify():
                slab_allocation.verify_inputs(output, before, identities, metadata_sha,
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
