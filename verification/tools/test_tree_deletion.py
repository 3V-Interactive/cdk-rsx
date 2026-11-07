"""Source/admission regressions; these are not runtime proof results."""
from pathlib import Path
import os, tempfile, tomllib, unittest
from unittest.mock import patch
import tree_deletion as d

class DeletionAdmission(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(dir=d.kani.TEMP)
        self.addCleanup(self.temp.cleanup)
        self.output=Path(self.temp.name)
    def test_exact_original_methods_and_geometry(self):
        parts=d.fragments();text=d.sources('proof')['main.rs'].decode()
        for name in d.METHODS:self.assertEqual(text.count(parts[name]),1)
        self.assertIn(parts['geometry'],text)
        self.assertIn('const DEGREE: usize = (Self::CAPACITY + 1) / 2;',text)
    def test_native_and_proof_share_actual_source(self):
        proof=d.sources('proof')['main.rs'].decode();native=d.sources('native')['main.rs'].decode()
        for name in d.METHODS:self.assertIn(d.fragments()[name],proof);self.assertIn(d.fragments()[name],native)
        self.assertIn('phases.rs',proof);self.assertIn('native.rs',native)
    def test_support_and_native_pins_are_enforced(self):
        original=d.kani.sha
        for name in ('support.rs','native.rs'):
            target=d.PROOFS/name
            with self.subTest(name=name),patch.object(d.kani,'sha',side_effect=lambda p:'0'*64 if p==target else original(p)):
                with self.assertRaisesRegex(RuntimeError,'authored proof/native file pins changed'):d.sources('proof')
    def test_resealed_opening_source_mutation_rejected(self):
        d.stage(self.output,'proof');path=self.output/'main.rs'
        original=path.read_text();anchor='Self::key_offset(index)..Self::key_offset(old),\n            Self::key_offset(index + 1),'
        self.assertEqual(original.count(anchor),1)
        path.write_text(original.replace(anchor,anchor.replace('index + 1','index')))
        with self.assertRaisesRegex(RuntimeError,'actual selected source differs'):d.verify_stage(self.output,'proof')
    def test_obligations_are_declared_before_execution(self):
        manifest=tomllib.loads(d.PIN.read_text());d.register()
        counts={}
        for suite,harnesses in d.SUITES.items():
            rows=d.kani.kani_obligations.required('tree-deletion-'+suite,harnesses,manifest=manifest)
            counts[suite]=sum(len(v) for v in rows.values())
        self.assertEqual(counts,{'proof':47,'negative':1})
    def test_unknown_staged_suite_refused(self):
        with self.assertRaisesRegex(RuntimeError,'unknown staged suite'):d.sources('invented')
    def test_proof_environment_ignores_poison(self):
        selected={k:'fixed-'+k for k in ('KANI_HOME','RUSTUP_HOME','RUSTUP_AUTO_INSTALL','RUSTC','CARGO','RUSTUP_TOOLCHAIN','PYTHONDONTWRITEBYTECODE')}
        with patch.object(d.kani,'environment',return_value={**selected,'RUSTC_WRAPPER':'poison','LD_PRELOAD':'poison'}):
            baseline=d.environment(self.output)
            with patch.dict(os.environ,{'RUSTFLAGS':'poison','CARGO_BUILD_TARGET':'wasm32'}):self.assertEqual(d.environment(self.output),baseline)
        self.assertNotIn('LD_PRELOAD',baseline);self.assertNotIn('RUSTC_WRAPPER',baseline)
    def test_normal_budgets_and_sufficient_memcmp_bound(self):
        argv=d.command(self.output,'proof')
        self.assertEqual(argv[argv.index('--harness-timeout')+1],'90s')
        self.assertEqual(argv[-3:],['--cbmc-args','--unwindset','memcmp.0:17'])
        self.assertNotIn('--no-unwinding-checks',argv)
    def test_artifact_inventory_cannot_omit_outputs(self):
        (self.output/'main.rs').write_text('a');(self.output/'result.json').write_text('b')
        self.assertEqual(set(d.artifacts(self.output)),{'main.rs','result.json'})

if __name__=='__main__':unittest.main()
