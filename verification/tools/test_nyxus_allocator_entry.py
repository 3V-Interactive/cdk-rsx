"""Independent source, profile and obligation checks for Nyxus entry."""
from pathlib import Path
import json
import tempfile
import unittest
from unittest.mock import patch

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

    def test_exact_tail_and_untrusted_targets_are_canonically_selected(self):
        files = lane.tail_sources(Path('/synthetic-output'))
        self.assertIn(lane.result_tail().encode(), files['src/lib.rs'])
        self.assertNotIn(b'#[trusted]', files['src/lib.rs'])
        proof = files['src/tail.rs'].decode()
        self.assertIn('Perm::from_mut(image)', proof)
        self.assertIn('drop(permission);', proof)
        self.assertIn('image[3]@ == None', proof)
        self.assertIn('fn shrink_empty', (lane.PROOFS / 'callers.rs').read_text())

    def test_zero_output_contracts_are_positive_authored_obligations(self):
        source = (lane.PROOFS / 'callers.rs').read_text()
        self.assertIn('fn zero_layouts(power: u8, next_power: u8)', source)
        self.assertIn('Layout::from_size_align(0, 1usize << (next_power % 64))', source)
        self.assertIn('zero_layouts(power, next_power)', (lane.PROOFS / 'harnesses.rs').read_text())
        for name in ('resize_empty', 'shrink_empty'):
            body = lane.provider_resource.complete_item(source, '    fn ' + name)
            self.assertIn('assert!(self.bytes.len() == new.size())', body)
            self.assertIn('(new.align() - 1)) == 0', body)
        self.assertIn('assert!(plain.bytes.len() == 0 && zeroed.bytes.len() == 0)', source)
        self.assertIn('assert!((zeroed.bytes.cast::<u8>().addr().get() & (alignment - 1)) == 0)', source)

    def test_every_tail_control_keeps_the_original_target_unchanged(self):
        base = lane.tail_sources(Path('/synthetic-output'))
        for control in lane.TAIL_CONTROLS:
            with self.subTest(control=control):
                changed = lane.tail_sources(Path('/synthetic-output'), control)
                self.assertEqual(changed['src/lib.rs'], base['src/lib.rs'])
                self.assertNotEqual(changed['src/tail.rs'], base['src/tail.rs'])
                for name in lane.pin()['trusted']:
                    self.assertEqual(lane.trusted_items.decorated_function(changed['src/tail.rs'].decode(), name),
                                     lane.trusted_items.decorated_function(base['src/tail.rs'].decode(), name))

    def fixture(self, output, action):
        files = lane.component_sources(action, output)
        for name, data in files.items():
            path = output / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        metadata = {'factory': 'f' * 40, 'sdk': 'a' * 40, 'binaries': {},
            'sources': lane.snapshot(native=action == 'native'),
            'staged': {name: lane.kani.sha(output / name) for name in files},
            **lane.component_declaration(action, output)}
        lane.validate_component(output, metadata, action)
        return metadata

    def reseal(self, output, action, metadata):
        (output / 'inputs.json').write_text(json.dumps(metadata, indent=2) + '\n')
        (output / 'accepted.json').write_text(json.dumps({'suite': action}) + '\n')
        digest = lane.checkpoint_seal.capture(output, kind='synthetic-admission-fixture-only', qualification={'suite': action})
        lane.audit(output, digest, factory='f' * 40, sdk='a' * 40)

    def test_resealed_profiles_refuse_changed_scope_argv_environment_cwd_target_budgets(self):
        for action in ('zero', 'tail', 'tail-erasure-start', 'empty-move', 'source-control', 'native'):
            for field in ('scope', 'commands', 'cwd', 'environment', 'target', 'execution_profile'):
                with self.subTest(action=action, field=field), tempfile.TemporaryDirectory() as directory:
                    output = Path(directory)
                    metadata = self.fixture(output, action)
                    if field == 'scope': metadata[field] = 'unqualified whole dispatch/ownership theorem'
                    elif field == 'commands': metadata[field][0] += ['--no-memory-safety-checks']
                    elif field == 'environment': metadata[field]['LD_PRELOAD'] = '/injected'
                    elif field == 'execution_profile': metadata[field]['unrecorded_solver_cap'] = 900
                    else: metadata[field] = 'incorrect'
                    with self.assertRaisesRegex(RuntimeError, 'Canonical allocator component profile differs'):
                        self.reseal(output, action, metadata)

    def test_resealed_full_stages_refuse_even_matching_changed_inventory_hashes(self):
        for action, target in (('zero', 'main.rs'), ('tail', 'src/lib.rs'), ('tail-spare-negative', 'src/tail.rs'),
                ('tail-erasure-end', 'why3find.json'), ('empty-move', 'main.rs'), ('source-control', 'main.rs'), ('native', 'project/main.rs')):
            for extra in (False, True):
                with self.subTest(action=action, extra=extra), tempfile.TemporaryDirectory() as directory:
                    output = Path(directory)
                    metadata = self.fixture(output, action)
                    name = 'injected.rs' if extra else target
                    path = output / name
                    path.write_bytes((b'' if extra else path.read_bytes()) + b'\n// resealed drift\n')
                    metadata['staged'][name] = lane.kani.sha(path)
                    with self.assertRaisesRegex(RuntimeError, 'Canonical complete allocator component stage differs'):
                        self.reseal(output, action, metadata)

    def test_contractless_warnings_are_only_allowed_for_the_unproved_targets(self):
        text = ''.join('warning: calling external function `' + name + '` with no contract will yield an impossible precondition\n'
            ' --> src/lib.rs:8:5\n\n' for name in ('slice_from_raw_parts', 'add', 'write_bytes'))
        lane.validate_tail_diagnostics(text)
        for wrong in (text.replace('src/lib.rs', 'src/tail.rs'), text.replace('`add`', '`unchecked_resize`')):
            with self.assertRaises(RuntimeError): lane.validate_tail_diagnostics(wrong)

    def test_resealed_unlisted_physical_inputs_are_rejected(self):
        for action, name in (('tail', 'build.rs'), ('tail', 'src/unlisted.rs'), ('tail', '.cargo/config.toml'),
                ('tail-spare-negative', 'tests/unlisted.rs'), ('tail-erasure-end', 'examples/unlisted.rs'),
                ('native', 'project/build.rs'), ('native', 'project/.cargo/config.toml'),
                ('native', 'project/unlisted.rs'), ('zero', 'unlisted.rs'), ('empty-move', 'unlisted.rs')):
            with self.subTest(action=action, name=name), tempfile.TemporaryDirectory() as directory:
                output = Path(directory)
                metadata = self.fixture(output, action)
                path = output / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text('fn main(){}\n')
                with self.assertRaisesRegex(RuntimeError, 'Unlisted .* input'):
                    self.reseal(output, action, metadata)

    def test_effective_cargo_configuration_paths_are_complete(self):
        output = Path('/owned/results/stage')
        for action in ('native', 'tail', 'tail-erasure-start', 'tail-spare-negative'):
            with self.subTest(action=action):
                declaration = lane.component_declaration(action, output)
                cwd, home = Path(declaration['cwd']), Path(declaration['environment']['CARGO_HOME'])
                expected = {home / name for name in ('config', 'config.toml')}
                expected.update(root / '.cargo' / name for root in (cwd, *cwd.parents) for name in ('config', 'config.toml'))
                self.assertEqual(set(lane.cargo_configuration_paths(output, action)), expected)

    def test_resealed_ancestor_and_private_home_cargo_configuration_refused(self):
        for action in ('native', 'tail', 'tail-erasure-end'):
            for name in ('config', 'config.toml'):
                for location in ('ancestor', 'home'):
                    with self.subTest(action=action, name=name, location=location), tempfile.TemporaryDirectory() as directory:
                        root = Path(directory)
                        output = root / 'stage'
                        output.mkdir()
                        metadata = self.fixture(output, action)
                        paths = lane.cargo_configuration_paths(output, action)
                        config = root / ('.cargo' if location == 'ancestor' else 'mock-private-home') / name
                        config.parent.mkdir(parents=True)
                        config.write_text('[build]\nrustflags = ["--cfg", "unrecorded"]\n')
                        with patch.object(lane, 'cargo_configuration_paths', return_value=[*paths, config]), \
                                self.assertRaisesRegex(RuntimeError, 'Unlisted Cargo configuration input'):
                            self.reseal(output, action, metadata)

    def test_native_reads_only_initialized_values_and_invokes_actual_sdk(self):
        source = (lane.PROOFS / 'native/main.rs').read_text()
        self.assertIn('use cdk_rsx_engine_nyxus::{Nyxus, contains}', source)
        self.assertIn('Nyxus.grow_zeroed', source)
        self.assertIn('Nyxus.shrink', source)
        self.assertIn('old.resize(impossible, true).err().unwrap()', source)
        self.assertIn('ordinary grow tail may be uninitialized', source)
        self.assertNotIn('assume_init', source)


if __name__ == '__main__': unittest.main()
