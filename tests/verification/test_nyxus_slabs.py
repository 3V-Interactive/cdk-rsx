from unit_fixtures import synthetic_kani_environment
from pathlib import Path
import tempfile,unittest
from unittest.mock import patch
import nyxus_slabs as n

class SlabAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(n.kani, "environment", return_value=synthetic_kani_environment(n.kani)))

    def test_complete_product_prefix_is_unchanged(self):
        files=n.sources()
        self.assertTrue(files['transient.rs'].startswith(n.SOURCE.read_bytes()))
        self.assertEqual(files['allocation.rs'],n.ALLOCATION.read_bytes())

    def test_exact_released_and_allocated_fragments_are_present(self):
        original=n.SOURCE.read_bytes();released,_=n.slab_release_fragment.nonfinal(original);allocated,_=n.slab_allocation_fragment.stage(original)
        content=n.sources()['transient.rs']
        self.assertEqual(content.count(released),1);self.assertEqual(content.count(allocated),1)

    def test_resealed_source_modification_fails_canonical_admission(self):
        with tempfile.TemporaryDirectory() as directory:
            output=Path(directory)
            for name,content in n.sources().items():(output/name).write_bytes(content)
            n.verify_stage(output)
            path=output/'transient.rs';text=path.read_text();path.write_text(text.replace('*head = slab;','*head = ptr::null_mut();',1))
            with self.assertRaisesRegex(RuntimeError,'canonical complete source changed'):n.verify_stage(output)

    def test_move_variant_changes_only_the_explicit_control_include(self):
        ordinary=n.sources();moved=n.sources('move')
        self.assertEqual(ordinary['main.rs'],moved['main.rs']);self.assertEqual(ordinary['allocation.rs'],moved['allocation.rs'])
        include=('include!("'+str(n.PROOFS/'move.rs')+'");\n').encode()
        self.assertNotIn(include,ordinary['transient.rs']);self.assertEqual(moved['transient.rs'].replace(include,b''),ordinary['transient.rs'])

    def test_manifest_registers_every_declared_assertion_and_cover(self):
        n.register();manifest=n.manifest()
        for suite,(name,_) in n.SUITES.items():
            expected={'transient::proofs::'+name}
            rows=n.kani_obligations.required('nyxus-slabs-'+suite,expected,manifest=manifest)
            self.assertEqual(set(rows),expected)

    def test_numeric_metadata_is_not_the_owning_scope(self):
        self.assertIn('not a valid whole-Heap',n.scope('link-heap'))
        self.assertIn('full public entry capped/open',n.scope('owned-hinted'))
        self.assertIn('queried byte initialized',n.scope('owned-heap'))

    def test_proof_environment_excludes_inherited_overrides(self):
        with patch.dict('os.environ',{'LD_PRELOAD':'bad','RUSTFLAGS':'bad','CARGO_HOME':'bad'}):
            env=n.environment(Path('/owned/output'))
            self.assertNotIn('LD_PRELOAD',env)
            self.assertNotEqual(env['RUSTFLAGS'],'bad')
            self.assertEqual(env['CARGO_HOME'],str(n.kani.TEMP/'nyxus-slabs-kani-cargo-home'))

    def test_normal_caps_and_checks_are_preserved(self):
        command=n.command(Path('/owned/output'),'owned-heap')
        self.assertEqual(command[command.index('--harness-timeout')+1],'90s')
        self.assertFalse(any(flag.startswith('--no-') for flag in command))
        self.assertIn('--exact',command)

if __name__=='__main__':unittest.main()
