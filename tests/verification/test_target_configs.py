"""Guard source/precondition correspondence and exact compiler controls."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import platform_providers
import target_configs as targets
import wasm_authority


class TargetSourceChecks(unittest.TestCase):
    def test_native_profile_manifest_is_part_of_each_input_snapshot(self):
        manifest = targets.PLATFORM.parent / 'Cargo.toml'
        self.assertIn('include_bytes!("../Cargo.toml")', (targets.PLATFORM / 'profile.rs').read_text())
        actual = targets.kani.sha
        for paths in (targets.all_inputs(), wasm_authority.inputs(),
                      platform_providers.inputs(platform_providers.PROOFS / 'positive.rs')):
            with self.subTest(runner=paths[0]):
                before = targets.snapshot(paths)
                self.assertIn(str(manifest.relative_to(targets.ROOT)), before)
                with patch.object(targets.kani, 'sha', lambda p: 'changed' if p == manifest else actual(p)):
                    self.assertNotEqual(before, targets.snapshot(paths))

    def test_precondition_expression_is_retained_verbatim(self):
        source = targets.VALIDATION.read_text()
        selected = targets.item(source, 'pub(super) fn config_well_formed(')
        expression = selected.split('pearlite! {', 1)[1].rsplit('}', 2)[0]
        self.assertEqual(targets.predicate_source(source),
                         'const fn config_well_formed(config: Config) -> bool {' + expression + '}\n')

    def test_changed_precondition_cannot_reuse_a_stale_copy(self):
        source = targets.VALIDATION.read_text()
        changed = source.replace('config.max_pages <= MAX_PAGES', 'config.max_pages < MAX_PAGES')
        self.assertNotEqual(targets.predicate_source(source), targets.predicate_source(changed))
        self.assertIn('config.max_pages < MAX_PAGES', targets.predicate_source(changed))

    def test_unsupported_or_ambiguous_precondition_is_refused(self):
        source = targets.VALIDATION.read_text()
        for changed in (source + source, source.replace('pearlite! {', '{')):
            with self.subTest(changed=changed[:40]), self.assertRaises(RuntimeError):
                targets.predicate_source(changed)

    def test_actual_config_bodies_are_preserved(self):
        context = targets.context_source()
        wasm = (targets.PLATFORM / 'wasm.rs').read_text()
        memory = (targets.PLATFORM / 'memory.rs').read_text()
        self.assertIn(targets.item(wasm, 'const POOL_CONFIG: Config'), context)
        native = targets.item(memory, 'fn native_pool_config() -> page_pool::Config')
        self.assertIn(native, context)
        self.assertIn('const NATIVE_CONFIG: Config = ' + native[native.index('{'):], context)

    def test_query_fixture_has_exact_production_source_and_native_backing(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / 'fresh'
            original, suffix = targets.stage(output)
            self.assertEqual(original, (targets.PLATFORM / 'memory/page_pool.rs').read_bytes())
            self.assertEqual((output / 'page_pool.rs').read_bytes(), original + suffix)
            backing = targets.item((targets.PLATFORM / 'memory.rs').read_text(),
                                   "unsafe impl page_pool::Backing for VecBacking<'_>")
            self.assertIn(backing, (output / 'runtime.rs').read_text())

    def test_config_negative_rejects_only_its_compiler_error(self):
        intended = ('error[E0080]: evaluation panicked: NEGATIVE_CONFIG_ADMISSION\n'
                    'error: aborting due to 1 previous error\n')
        targets.validate_config_rejection(intended, 1)
        for wrong, code in ((intended, 0), (intended, -9), (intended, 101), ('error[E0308]: wrong type\n', 1),
                            (intended + 'error[E0308]: wrong type\n', 1),
                            (intended.replace('NEGATIVE_CONFIG_ADMISSION', 'other panic'), 1)):
            with self.subTest(log=wrong), self.assertRaises(RuntimeError):
                targets.validate_config_rejection(wrong, code)


if __name__ == '__main__':
    unittest.main()
