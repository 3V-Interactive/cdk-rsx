"""Independent source, profile and obligation checks for Nyxus entry."""
from pathlib import Path
import json
import tempfile
import unittest

import kani_obligations
import nyxus_allocator_entry as lane


class NyxusEntryTests(unittest.TestCase):
    def test_complete_actual_wrapper_and_backend_items_remain(self):
        pieces = lane.fragments()
        self.assertIn('self.allocate_zeroed(new)', pieces['resize'])
        self.assertIn('backend::resize(pointer, old, new)?', pieces['resize'])
        self.assertIn('.write_bytes(0, new.size() - old.size())', pieces['resize'])
        self.assertIn('.resize_layout(&mut Pages(&mut s.runs), pointer.as_ptr(), old, new)', pieces['backend_resize'])
        self.assertIn('self.resize(pointer, old, new, true)', pieces['allocator'])

    def test_full_platform_bodies_and_exact_entry_items_are_staged(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            files = lane.staged_sources(output)
            self.assertEqual(files['transient.rs'], lane.TRANSIENT.read_bytes())
            self.assertEqual(files['allocation.rs'], lane.ALLOCATION.read_bytes())
            for text in lane.fragments().values(): self.assertIn(text.encode(), files['main.rs'])

    def test_no_resize_stub_or_manufactured_permission(self):
        context = (lane.PROOFS / 'context.rs').read_text()
        self.assertIn('Global.allocate(layout)', context)
        self.assertIn('Global.deallocate(self.pointer, self.layout)', context)
        self.assertIn("scope: &'s Scope<'a>", context)
        for forbidden in ('kani::assume', 'kani::stub', '#[trusted]', 'Ghost::conjure'):
            self.assertNotIn(forbidden, context)

    def test_every_required_assertion_and_cover_is_independent(self):
        for suite, (name, _, _) in lane.SUITES.items():
            with self.subTest(suite=suite):
                clauses = kani_obligations.required('nyxus-allocator-entry-' + suite,
                    {'entry::' + name}, manifest=lane.manifest(suite))['entry::' + name]
                checks = [clause.check() for clause in clauses]
                self.assertGreater(len(checks), 8)
                self.assertTrue(any(clause.category == 'cover' for clause in clauses))
                kani_obligations.validate(checks, clauses, name)
                with self.assertRaises(RuntimeError): kani_obligations.validate(checks[1:], clauses, name)

    def test_canonical_profile_and_entire_stage_are_reconstructed(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            files = lane.staged_sources(output)
            for name, data in files.items(): (output / name).write_bytes(data)
            metadata = {**lane.declaration('zero', output), 'staged': {name: lane.kani.sha(output / name) for name in files}}
            lane.validate_stage(output, metadata, 'zero')
            metadata['commands'][0] += ['--no-memory-safety-checks']
            with self.assertRaisesRegex(RuntimeError, 'Canonical Nyxus entry declaration'):
                lane.validate_stage(output, metadata, 'zero')
            metadata = {**lane.declaration('zero', output), 'staged': {name: lane.kani.sha(output / name) for name in files}}
            (output / 'main.rs').write_bytes(files['main.rs'] + b'\n// changed\n')
            metadata['staged']['main.rs'] = lane.kani.sha(output / 'main.rs')
            with self.assertRaisesRegex(RuntimeError, 'Canonical complete Nyxus entry stage'):
                lane.validate_stage(output, metadata, 'zero')

    def test_declarations_have_exact_json_representations(self):
        output = Path('/synthetic-profile')
        profiles = [lane.declaration(suite, output) for suite in lane.SUITES]
        profiles += [lane.tail_declaration(output)]
        for profile in profiles: self.assertEqual(json.loads(json.dumps(profile)), profile)


if __name__ == '__main__': unittest.main()
