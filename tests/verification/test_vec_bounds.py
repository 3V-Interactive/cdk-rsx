import tempfile
from pathlib import Path
import unittest
import hashlib
import json
from unittest.mock import patch

import vec_bounds as bounds
import composition_checkpoint as checkpoints


class BoundsStaging(unittest.TestCase):
    def test_local_scope_is_exactly_the_fifteen_query_reports(self):
        self.assertEqual(bounds.EXPECTED, bounds.NEW)
        self.assertEqual(len(bounds.EXPECTED), 15)
        self.assertEqual(bounds.PROVE_PATHS, ('queries/vec_bounds_query', 'claim/vec_bounds_witness',
                                            'provider/vec_bounds_binding'))
        self.assertEqual(len(bounds.SUPPORT), 16)
        self.assertTrue(all(name + '/proof.json' in bounds.creusot_report.EXPECTED for name in bounds.SUPPORT))
        self.assertFalse(set(bounds.EXPECTED) & set(bounds.creusot_report.EXPECTED))

    def test_upstream_map_cannot_omit_a_role_or_add_an_arbitrary_subset(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'upstream.json'
            for data in ({'core': {}}, {'core': {}, 'claim': {}, 'support': []}):
                path.write_text(json.dumps(data))
                with self.assertRaisesRegex(RuntimeError, 'Exact core/claim upstream map'):
                    checkpoints.upstream(path, checkpoints.checkpoint_seal.sha(path))
            with self.assertRaisesRegex(RuntimeError, 'upstream-map digest'):
                checkpoints.upstream(path, '0' * 64)

    def test_upstream_binding_carries_every_local_external_seal_and_map_digest(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            refs, records = {}, {}
            for role in ('core', 'claim'):
                output = root / role; output.mkdir()
                (output / 'inputs.json').write_text('{}')
                refs[role] = {'path': str(output), 'factory': 'a' * 40, 'seal': str(root / (role + '-seal.json')),
                              'seal_sha256': role + '-approved-seal'}
                records[role] = {'files': {'inputs.json': role + '-original-receipt', 'proof.json': role + '-report'},
                                 'external': {str(root / (role + '-native.json')): role + '-native'}}
            path = root / 'upstream.json'; path.write_text(json.dumps(refs))
            digest = checkpoints.checkpoint_seal.sha(path)
            with patch.object(checkpoints, 'checked_reference', side_effect=lambda role, ref: records[role]), \
                 patch.object(checkpoints, 'core_source_match') as source_check:
                actual, bindings = checkpoints.upstream(path, digest)
            self.assertEqual(actual, refs)
            source_check.assert_called_once_with({}, {})
            self.assertEqual(bindings[str(path)], digest)
            for role in ('core', 'claim'):
                self.assertEqual(bindings[refs[role]['seal']], refs[role]['seal_sha256'])
                self.assertEqual(bindings[str(root / role / 'proof.json')], role + '-report')
                self.assertEqual(bindings[str(root / (role + '-native.json'))], role + '-native')

    def test_full_query_context_requires_every_original_and_checked_core_theory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            query, core, claim = (root / name for name in ('query', 'core', 'claim'))
            core_paths = {'page_pool/proof/' + str(Path(name).parent) + '.why'
                          for name in bounds.creusot_report.EXPECTED}
            core_paths |= {str(Path(name).with_suffix('.why')) for name in bounds.creusot.ORIGINAL_SOURCE_GOALS}
            extras = {'page_pool/proof/' + str(Path(name).parent) + '.why' for name in bounds.NEW}
            extras.add('page_pool/impl_Clone_for_VecBounds/clone.why')
            for name in core_paths:
                for tree in (query, core / 'goal-inventory', claim / 'goal-inventory'):
                    path = tree / name; path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(name.encode())
            for name in extras:
                path = query / name; path.parent.mkdir(parents=True, exist_ok=True); path.write_bytes(b'local')
            delta = checkpoints.DELTA
            (claim / 'goal-inventory' / delta).write_bytes(b'reviewed caller')
            (query / delta).write_bytes(b'reviewed caller')
            refs = {'core': {'path': str(core)}, 'claim': {'path': str(claim)}}
            before = hashlib.sha256(delta.encode()).hexdigest()
            after = hashlib.sha256(b'reviewed caller').hexdigest()
            with patch.object(checkpoints, 'DELTA_BEFORE', before), patch.object(checkpoints, 'DELTA_AFTER', after):
                bindings = checkpoints.query_core_context(query, refs)
                self.assertEqual(len(bindings), 233)
                initializer = query / 'page_pool/proof/initialize/impl_Pool_B/initialize_proof.why'
                original = initializer.read_bytes()
                initializer.write_bytes(original + b'changed imported contract')
                with self.assertRaisesRegex(RuntimeError, 'differs from qualified core theory'):
                    checkpoints.query_core_context(query, refs)
                initializer.write_bytes(original)
                unproved = query / 'page_pool/impl_Clone_for_VecBounds/clone.why'
                unproved.unlink()
                with self.assertRaisesRegex(RuntimeError, 'Complete query theory context'):
                    checkpoints.query_core_context(query, refs)

    def test_extra_original_derive_is_explicit_and_cannot_supply_a_checked_helper(self):
        extra = set(bounds.ORIGINAL) - set(bounds.creusot.ORIGINAL_SOURCE_GOALS)
        self.assertEqual(extra, {'page_pool/impl_Clone_for_VecBounds/clone.coma'})
        self.assertEqual(bounds.ORIGINAL[next(iter(extra))], frozenset(('vc_clone_VecBounds',)))
        self.assertEqual(len(bounds.ORIGINAL), 21)
        self.assertEqual(sum(map(len, bounds.ORIGINAL.values())), 26)
        with self.assertRaisesRegex(RuntimeError, 'Unchecked original-derived.*clone_VecBounds'):
            bounds.creusot_report.audit_checked_coma('let clone_VecBounds = any')

    def test_context_preserves_the_actual_query_receiver_and_targets(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            staged = bounds.stage(output)
            self.assertIn('src/vec_bounds_query.rs', staged)
            source = (output / 'src/page_pool.rs').read_text()
            recovered = __import__('re').sub(r'(?m)^\s*#\[creusot_std::prelude::trusted\]\n', '', source)
            original = bounds.MEMORY.read_text()
            for signature in ('struct VecBounds', 'unsafe impl page_pool::Backing for VecBounds',
                              'impl VecBounds', 'unsafe impl RetainedBounds for VecBounds'):
                self.assertIn(bounds.provider_resource.complete_item(original, signature), recovered)
            self.assertNotIn('impl ResourceBacking for VecBounds', source)
            self.assertIn('target_pointer_width="64"', (output / 'src/lib.rs').read_text())

    def test_extra_trust_and_unchecked_original_calls_are_refused(self):
        source = bounds.QUERY.read_text()
        bounds.audit(source)
        for extra in ('\n#[trusted]\nfn unrelated() {}', '\n#[creusot_std::prelude::trusted] fn extra() {}', '\nfn unchecked() { self.contains(0..1); }',
                      '\nimpl ResourceBacking for VecBounds {}', '\nfn manufactured() { Ghost::conjure(); }'):
            with self.subTest(extra=extra), self.assertRaises(RuntimeError):
                bounds.audit(source + extra)

    def test_raw_bridge_body_is_exact(self):
        source = bounds.QUERY.read_text().replace('ptr::read_unaligned(', 'ptr::read(')
        with self.assertRaisesRegex(RuntimeError, 'Raw read differs'):
            bounds.audit(source)

    def test_erasure_control_changes_only_the_selected_executable_branch(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'erasure')
            staged = (output / 'src/vec_bounds_query.rs').read_text()
            self.assertIn('if bytes.end <= page_pool::ROOT_BYTES {\n            return false;', staged)
            self.assertEqual((output / 'src/vec_bounds_witness.rs').read_text(), bounds.WITNESS.read_text())

    def test_derive_control_calls_the_actual_unproved_clone_from_checked_code(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'derive')
            self.assertIn('bounds.clone().contains_query(bytes, metadata)',
                          (output / 'src/vec_bounds_query.rs').read_text())
            self.assertEqual((output / 'src/vec_bounds_witness.rs').read_text(), bounds.WITNESS.read_text())
            self.assertIn('page_pool/impl_Clone_for_VecBounds/clone.coma', bounds.ORIGINAL)

    def test_boundary_control_changes_only_the_owning_assertion(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'boundary')
            staged = (output / 'src/vec_bounds_query.rs').read_text()
            self.assertEqual(staged, bounds.QUERY.read_text())
            self.assertIn('assert!(!view.contains_query(0..ROOT_BYTES, metadata));',
                          (output / 'src/vec_bounds_witness.rs').read_text())

    def test_frame_control_keeps_the_actual_query_implementation(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'frame')
            self.assertEqual((output / 'src/vec_bounds_query.rs').read_text(), bounds.QUERY.read_text())
            self.assertIn('assert!(image[0] == 0x5au8);', (output / 'src/vec_bounds_witness.rs').read_text())

    def test_witness_cannot_assume_its_own_validity(self):
        source = bounds.WITNESS.read_text()
        bounds.audit_witness(source)
        for extra in ('\n#[requires(false)] fn vacuous() {}', '\n#[trusted] fn unproved() {}',
                      '\nfn manufactured() { Ghost::conjure(); }'):
            with self.subTest(extra=extra), self.assertRaises(RuntimeError):
                bounds.audit_witness(source + extra)

    def test_origin_control_uses_the_same_real_image_at_the_wrong_origin(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'origin')
            self.assertEqual((output / 'src/vec_bounds_query.rs').read_text(), bounds.QUERY.read_text())
            self.assertIn('let view = VecBounds { pointer: payload_start, pages };',
                          (output / 'src/vec_bounds_witness.rs').read_text())


if __name__ == '__main__':
    unittest.main()
