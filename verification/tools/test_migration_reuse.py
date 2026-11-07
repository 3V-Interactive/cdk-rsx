"""Admission/source regressions, separate from the actual migration proof."""
from pathlib import Path
import os, tempfile, unittest
from unittest.mock import patch
import migration_reuse as m

class MigrationReuseAdmission(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(dir=m.kani.TEMP)
        self.addCleanup(temp.cleanup); self.out = Path(temp.name)
    def test_complete_production_builder_and_drain_retained(self):
        parts = m.source_items(); stage = m.sources('positive')
        restored = stage['map/build.rs'].decode().replace('use crate::std;\n', '', 1)
        self.assertEqual(restored[:len(m.BUILD.read_text())], m.BUILD.read_text())
        self.assertIn('mod reuse_step', restored[len(m.BUILD.read_text()):])
        native = m.sources('native')['map/build.rs'].decode().replace('use crate::std;\n', '', 1)
        self.assertEqual(native, m.BUILD.read_text())
        self.assertIn(parts['leaf'], stage['main.rs'].decode())
        self.assertIn(parts['geometry'], stage['main.rs'].decode())
    def test_every_authored_helper_is_in_the_independent_inventory(self):
        m.register()
        counts = {suite: [len(v) for v in m.kani.kani_obligations.required(
            'migration-reuse-' + suite, hs, manifest=m.pin()).values()]
            for suite, hs in m.SUITES.items()}
        self.assertEqual(counts, {'positive': [2, 22], 'negative': [21]})
    def test_actual_finished_source_release_cannot_be_resealed(self):
        m.stage(self.out, 'positive'); p = self.out / 'map/build.rs'
        p.write_bytes(p.read_bytes().replace(b'storage.deallocate(finished.block)', b'storage.deallocate(Block::NULL)'))
        with self.assertRaisesRegex(RuntimeError, 'canonical complete stage differs'): m.verify_stage(self.out, 'positive')
    def test_model_and_old_vector_are_explicit_pinned_inputs(self):
        self.assertIn(m.VECTOR, m.inputs())
        original = m.kani.sha
        for p in (m.VECTOR, m.PROOFS / 'support.rs'):
            with self.subTest(path=p), patch.object(m.kani, 'sha', side_effect=lambda x: '0' * 64 if x == p else original(x)):
                with self.assertRaisesRegex(RuntimeError, 'authored source/vector pins changed'): m.source_items()
    def test_environment_does_not_inherit_wrappers(self):
        selected = {k: 'known-' + k for k in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN')}
        with patch.object(m.kani, 'environment', return_value=selected):
            env = m.environment(self.out)
            with patch.dict(os.environ, {'RUSTC_WRAPPER': 'poison', 'RUSTFLAGS': 'poison'}): self.assertEqual(env, m.environment(self.out))
        self.assertNotIn('RUSTC_WRAPPER', env)
    def test_normal_kani_budget_and_safety_remain(self):
        command = m.command(self.out, 'positive')
        self.assertEqual(command[command.index('--harness-timeout') + 1], '90s')
        self.assertFalse(any(v.startswith('--no-') for v in command))
        self.assertIn('#[kani::unwind(9)]', (m.PROOFS / 'cases.rs').read_text())
        self.assertEqual(command[-3:], ['--cbmc-args', '--unwindset', m.DRAIN_LOOP + ':3'])
    def test_unknown_suite_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, 'unknown suite'): m.sources('unreviewed')

if __name__ == '__main__': unittest.main()
