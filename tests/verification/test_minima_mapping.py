import tempfile
from pathlib import Path
import unittest
from unittest.mock import patch
import minima_mapping as m

class MappingAdmission(unittest.TestCase):
    def test_complete_actual_loops_and_full_width_geometry_are_staged(self):
        _,constant,_,parts=m.parts()
        self.assertIn('65_536',constant)
        self.assertIn('self.shared.memory.borrow_mut()',parts['original_write'])
        self.assertIn('self.shared.memory.borrow()',parts['original_read'])
        self.assertIn('.unwrap_or_else(|error| memory.abort(error))',parts['original_write'])
        source=m.staged('positive')['src/lib.rs'].decode()
        self.assertEqual(source.count('while !out.is_empty()'),2)
        self.assertEqual(source.count('while !bytes.is_empty()'),2)

    def test_guard_source_retains_both_actual_overflow_checks(self):
        source=m.guard_staged()['main.rs'].decode()
        self.assertEqual(source.count('.checked_add(length as u64)'),2)
        self.assertEqual(source.count('.is_none_or(|end| end > total)'),2)

    def test_resealed_guard_source_is_not_canonical(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            for name,data in m.guard_staged().items():(root/name).write_bytes(data)
            m.verify_guard_stage(root)
            target=root/'main.rs'
            target.write_text(target.read_text().replace('at > total ||','at >= total ||'))
            with self.assertRaisesRegex(RuntimeError,'canonical source changed'):m.verify_guard_stage(root)

    def test_resealed_mapping_body_is_not_canonical(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            for name,data in m.staged('positive').items():
                target=root/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
            m.verify_stage(root,'positive')
            target=root/'src/lib.rs'
            target.write_text(target.read_text().replace('page.physical * BLOCK_BYTES + offset','offset',1))
            with self.assertRaisesRegex(RuntimeError,'canonical source changed'):m.verify_stage(root,'positive')

    def test_origin_and_frame_controls_change_only_the_designated_claim(self):
        positive=m.staged('positive')
        for suite,(old,new) in m.CONTROLS.items():
            other=m.staged(suite)
            self.assertEqual(set(positive),set(other))
            changed=[name for name in positive if positive[name]!=other[name]]
            self.assertEqual(changed,['src/clients.rs'])
            self.assertEqual(other['src/clients.rs'],positive['src/clients.rs'].replace(old.encode(),new.encode()))

    def test_erasure_control_changes_the_write_shadow_only(self):
        positive=m.staged('positive');other=m.staged('erasure')
        before,after=positive['src/lib.rs'].rsplit(b'.write(page.physical * BLOCK_BYTES + offset,',1)
        self.assertEqual(other['src/lib.rs'],before+b'.write(page.physical * BLOCK_BYTES,'+after)
        self.assertNotEqual(positive['src/lib.rs'],other['src/lib.rs'])
        for name in positive:
            if name!='src/lib.rs':self.assertEqual(positive[name],other[name])
        self.assertEqual(other['src/lib.rs'].count(b'.write(page.physical * BLOCK_BYTES, &bytes[..len])'),1)

    def test_authored_inventory_and_claim_manifest_are_complete(self):
        manifest=m.manifest()
        self.assertEqual(manifest['proofs'],m.EXPECTED)
        self.assertEqual(len(m.EXPECTED),13)
        m.register()
        for suite,names in m.GUARD_SUITES.items():
            rows=m.kani_obligations.required('minima-mapping-'+suite,names,manifest=manifest)
            self.assertEqual(set(rows),names)

    def test_helper_environment_is_not_inherited(self):
        # No tool execution: checks only canonical declaration construction.
        with patch.dict('os.environ',{'RUSTFLAGS':'bad','WHY3CONFIG':'bad','LD_PRELOAD':'bad'}):
            env=m.environment(Path('/owned/output'))
            self.assertNotIn('RUSTFLAGS',env)
            self.assertNotIn('WHY3CONFIG',env)
            self.assertNotIn('LD_PRELOAD',env)

    def test_erasure_admission_requires_the_exact_lifetime_qualified_method(self):
        log="error: failed #[erasure] check for HylixMemory::<'_>::write\nError: Compilation failed\n"
        m.creusot.require_erasure_rejection(log,1,m.ERASURE_TARGET)
        with self.assertRaisesRegex(RuntimeError,'designated erasure check'):
            m.creusot.require_erasure_rejection(log.replace('::write','::read'),1,m.ERASURE_TARGET)

if __name__=='__main__':unittest.main()
