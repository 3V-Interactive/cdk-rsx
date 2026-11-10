"""Independent source inventories, exact-fragment drift and result admission."""
import copy
import json
from pathlib import Path
import re
import tempfile
import unittest

import kani
import slab_chain as chain

class SourceTests(unittest.TestCase):
    def test_every_source_macro_is_reviewed_and_required(self):
        inventory = chain.manifest()
        for suite, (_, names) in chain.SUITES.items():
            obligations = kani.kani_obligations.required(suite, names, manifest=inventory)
            for name, clauses in obligations.items():
                self.assertTrue(any(c.category == 'assertion' for c in clauses))
                self.assertTrue(any(c.category == 'cover' for c in clauses))
                checks = [c.check() for c in clauses]
                kani.kani_obligations.validate(checks, clauses, name)
                for i in range(len(checks)):
                    with self.assertRaises(RuntimeError):
                        kani.kani_obligations.validate(checks[:i] + checks[i + 1:], clauses, name)

    def test_exact_implementation_prefix_and_both_path_fragments(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            original, tail, _, staged = chain.stage_source(output, 'slab_chain_steps.rs')
            self.assertEqual(original, (kani.PLATFORM / 'transient.rs').read_bytes())
            self.assertEqual((output / 'transient.rs').read_bytes(), original + tail)
            self.assertEqual(set(staged), {'main.rs', 'transient.rs'})
            self.assertIn(b'(*slab).free = cell.cast::<u16>().read();', tail)
            self.assertIn(b'pointer.cast::<u16>().write((*slab).free);', tail)
            self.assertNotIn(b'fn release_span', tail)

    def test_body_boundary_or_guard_drift_rejected(self):
        source = (kani.PLATFORM / 'transient.rs').read_bytes()
        for changed in (
            source.replace(b'(*slab).bump += 1;', b'(*slab).bump += 2;'),
            source.replace(b'(*slab).free = cell.cast::<u16>().read();', b'(*slab).free = NO_SLOT;'),
            source.replace(b'if (*slab).live == 0 {', b'if (*slab).live <= 1 {'),
            source.replace(b'pointer.cast::<u16>().write((*slab).free);', b'pointer.cast::<u16>().write(NO_SLOT);'),
            source + b'    pub unsafe fn allocate(',
            source.replace(b'    /// Reallocate without changing the old allocation on failure.', b''),
        ):
            with self.subTest(fragment=changed[-40:]), self.assertRaises(RuntimeError):
                chain.slab_allocation_fragment.stage(changed)
                chain.slab_release_fragment.nonfinal(changed)

    def test_model_source_inventory_and_extra_solver_obligations(self):
        source = chain.MODEL.read_text()
        inventory = chain.manifest()
        chain.audit_model(source, inventory)
        # One VC per proof, one occurrence-recursion VC, six separately
        # checked nonlinear arithmetic blocks. No count is learned from JSON.
        self.assertEqual(inventory['model']['obligations'], len(inventory['model']['proofs'])
                         + len(inventory['model']['recursive_specs']) + source.count('by (nonlinear_arith)'))
        with self.assertRaises(RuntimeError):
            chain.audit_model(source.replace('pub proof fn push_occurrences', 'pub proof fn renamed'), inventory)
        with self.assertRaises(RuntimeError):
            chain.audit_model(source.replace('let a = allocate(g, s, request);', 'assume(false);'), inventory)

    def test_native_components_have_real_word_ownership_and_explicit_binding_gap(self):
        source = (chain.PROOFS / 'kani/slab_chain_steps.rs').read_text()
        self.assertIn('let mut cell = MaybeUninit::<u16>::uninit()', source)
        self.assertNotIn('write_bytes', source)
        self.assertIn('pointer-offset embedding is not proved', source)
        self.assertIn('assert!((*slab).live > 0)', source)
        self.assertIn('1 < count && count <= capacity', source)
        wrapper, _ = chain.slab_chain_fragments.stage((kani.PLATFORM / 'transient.rs').read_bytes())
        self.assertNotIn(b'let cell = slab.cast', wrapper)
        self.assertNotIn(b'let index = (pointer.addr()', wrapper)
        self.assertEqual(len(chain.slab_chain_fragments.PINS), 6)

    def test_each_fault_uses_same_positive_invalidity_witness(self):
        source = chain.MODEL.read_text()
        inventory = chain.manifest()['model']
        for kind, (constructor, proof) in chain.MUTATIONS.items():
            with self.subTest(kind=kind):
                self.assertIn(proof, inventory['proofs'])
                self.assertIn('pub open spec fn ' + constructor + '()', source)
                start = source.index('pub proof fn ' + proof + '(')
                contract = source[start:source.index('\n{', start)]
                self.assertIn(constructor + '()', contract)
                negative = chain.negative_source(source, kind)
                self.assertIn('    ' + proof + '();', negative)
                self.assertIn('    let invalid = ' + constructor + '();', negative)
                self.assertIn('    assert(designated_slab_chain_fault);', negative)
                self.assertNotIn('assume(', negative)

class ModelAdmissionTests(unittest.TestCase):
    def report(self, negative=False):
        import verus
        inventory = chain.manifest()
        names = inventory['model']['proofs'] + inventory['model']['recursive_specs']
        if negative: names += ['negative_' + negative.replace('-', '_')]
        return {'verus': {'profile': 'release', 'version': verus.PIN['version'],
            'commit': verus.PIN['revision'], 'platform': {'os': 'linux', 'arch': 'x86_64'},
            'toolchain': verus.PIN['rust_toolchain'] + ' (overridden by environment variable RUSTUP_TOOLCHAIN)'},
            'verification-results': {'is-verifying-entire-crate': True, 'encountered-vir-error': False,
                'success': not negative, 'encountered-error': bool(negative),
                'verified': inventory['model']['obligations'], 'errors': int(bool(negative))},
            'func-details': {'slab_chain::' + name: {'failed_proof_notes': []} for name in names}}

    def test_complete_positive_and_five_exact_negative_sets(self):
        for negative in (False, *chain.MUTATIONS):
            chain.validate_model(self.report(negative), int(bool(negative)), chain.manifest(), negative)

    def test_missing_counter_frontend_failure_or_wrong_exit_cannot_pass(self):
        for negative in (False, *chain.MUTATIONS):
            original = self.report(negative)
            for field, value in (('verified', 0), ('errors', 2), ('is-verifying-entire-crate', False),
                                 ('encountered-vir-error', True)):
                report = copy.deepcopy(original)
                report['verification-results'][field] = value
                with self.assertRaises(RuntimeError):
                    chain.validate_model(report, int(bool(negative)), chain.manifest(), negative)
            with self.assertRaises(RuntimeError):
                chain.validate_model(original, 2, chain.manifest(), negative)
            original['func-details'].pop('slab_chain::allocation_preserves_partition')
            with self.assertRaises(RuntimeError):
                chain.validate_model(original, int(bool(negative)), chain.manifest(), negative)

    def test_negative_is_exact_semantic_assertion_only(self):
        for kind in chain.MUTATIONS:
            with tempfile.TemporaryDirectory() as directory:
                source = Path(directory) / 'slab_chain.rs'
                source.write_text(chain.negative_source(chain.MODEL.read_text(), kind))
                line = source.read_text().splitlines().index('    assert(designated_slab_chain_fault);') + 1
                diagnostic = f'error: assertion failed\n --> {source}:{line}:5\nassert(designated_slab_chain_fault)\nerror: aborting due to 1 previous error\n'
                chain.validate_model_negative(diagnostic, source)
                for wrong in (diagnostic.replace('assertion failed', 'precondition not satisfied'),
                              diagnostic.replace(f':{line}:5', f':{line + 1}:5'),
                              diagnostic + 'error: extra unrelated failure\n'):
                    with self.assertRaises(RuntimeError): chain.validate_model_negative(wrong, source)

if __name__ == '__main__': unittest.main()
