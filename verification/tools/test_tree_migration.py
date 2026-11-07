from copy import deepcopy
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import tree_migration as subject

class TreeMigrationAdmission(unittest.TestCase):
    def test_complete_original_and_source_cut_are_bound(self):
        original=subject.source_items()
        self.assertEqual(set(original),{'new','push','next'})
        cut=subject.specialized_source()
        self.assertIn('frame.next <= frame.node.count * 2',cut)
        self.assertIn('Event::Child(child)',cut)
        self.assertEqual(cut.count('checked_sub(1)'),2)
        self.assertIn('self.frames.push(Frame {',subject.source_items()['push'])
        self.assertIn('frames.push(Frame {',subject.push_source())

    def test_full_loop_attempt_contains_complete_original_control(self):
        source=subject.full_loop_source()
        for expected in ('loop {','self.frames.last_mut()?','self.push(child);','continue;',
                         'self.frames.pop().unwrap()','self.decoder.deallocate(finished.block)',
                         'self.decoder.read_encoded(block)','self.remaining@ == stack_rows(self.frames@)'):
            self.assertIn(expected,source)

    def test_exact_source_and_pin_drift_refuse(self):
        with tempfile.TemporaryDirectory() as name:
            path=Path(name)/'changed.rs';path.write_text(subject.PRODUCT.read_text()+'\n// changed\n')
            with patch.object(subject,'PRODUCT',path),self.assertRaisesRegex(RuntimeError,'production source changed'):
                subject.source_items()

    def test_all_imported_tool_support_is_bound(self):
        captured=set(subject.inputs());root=subject.ROOT/'verification/tools'
        for name in ('creusot.py','creusot_report.py','run_receipt.py','checkpoint_seal.py','kani_install.toml','standard_contracts.py','creusot.nix'):
            self.assertIn(root/name,captured)
        for f in root.iterdir():
            if f.is_file() and f.suffix in ('.py','.toml','.nix','.patch'):self.assertIn(f,captured)

    def test_lower_typed_helpers_are_complete_checked_goals(self):
        expected=subject.EXPECTED_ALL()
        for n in ('must','impl_Map/key_at','impl_Map/value_at','impl_Map/child_at'):
            self.assertIn('model/'+n+'/proof.json',expected)
        self.assertEqual(len(expected),18)
        self.assertIn('proof/reachable_resource_handoff/proof.json',expected)
        self.assertIn('proof/dispatch_handoff/proof.json',expected)

    def test_canonical_stage_and_same_byte_symlink_refuse(self):
        for link in (False,True):
            with self.subTest(link=link),tempfile.TemporaryDirectory() as name:
                out=Path(name);subject.stage(out,'cursor');path=out/'src/lib.rs'
                if link:
                    target=out/'original';path.rename(target);path.symlink_to(target)
                else:path.write_text(path.read_text().replace('event / 2','event / 3',1))
                with self.assertRaisesRegex(RuntimeError,'canonical stage changed'):subject.verify_stage(out,'cursor')

    def test_semantic_negatives_preserve_source_and_lower_bodies(self):
        normal=subject.sources('cursor')
        for suite in ('row-negative','resource-negative'):
            with self.subTest(suite=suite):
                changed=subject.sources(suite)
                self.assertEqual(changed['src/lib.rs'],normal['src/lib.rs'])
                self.assertEqual(changed['src/model.rs'],normal['src/model.rs'])
                self.assertIn(subject.specialized_source().replace('fn cursor_source(','pub fn checked(',1).encode(),changed['src/proof.rs'])

    def test_strict_erasure_control_changes_only_one_actual_increment(self):
        ordinary=subject.sources('cursor');changed=subject.sources('erasure')
        self.assertEqual(ordinary['src/lib.rs'],changed['src/lib.rs'])
        self.assertEqual(ordinary['src/proof.rs'],changed['src/proof.rs'].replace(b'frame.next += 2;',b'frame.next += 1;',1))

    def test_unchecked_helper_rejected_after_reseal(self):
        with tempfile.TemporaryDirectory() as name:
            root=Path(name)
            for f in subject.PROOFS.iterdir():(root/f.name).write_bytes(f.read_bytes())
            path=root/'composition.rs';path.write_text(path.read_text()+'\n#[trusted]\nfn extra(){}\n')
            cfg=deepcopy(subject.pin());cfg['proof_files']['composition.rs']=subject.kani.sha(path)
            with patch.object(subject,'PROOFS',root),patch.object(subject,'pin',return_value=cfg),self.assertRaisesRegex(RuntimeError,'unchecked helper'):
                subject.audit_proofs()

    def test_raw_inventory_reconsumption_uses_fresh_report_free_copy(self):
        with tempfile.TemporaryDirectory() as name:
            base=Path(name);out=base/'producer';raw=out/'verif/page_pool_creusot_rlib'
            for key in subject.EXPECTED_ALL():
                f=raw/key.replace('/proof.json','.coma');f.parent.mkdir(parents=True,exist_ok=True);f.write_text('original '+key)
                report=raw/key;report.parent.mkdir(parents=True,exist_ok=True);report.write_text('{}')
            before={p.relative_to(out):p.read_bytes() for p in out.rglob('*') if p.is_file()}
            def consume(root,expected,tool,**kwargs):
                self.assertEqual(root,base/'scratch/translation');self.assertEqual(expected,subject.EXPECTED_ALL())
                self.assertFalse(any(root.rglob('proof.json')))
                self.assertEqual(kwargs['env'],subject.environment(None,out))
                return 'fresh'
            with patch.object(subject.creusot_report,'goal_inventory',side_effect=consume):
                self.assertEqual(subject.inventory(out,scratch=base/'scratch'),'fresh')
            self.assertEqual(before,{p.relative_to(out):p.read_bytes() for p in out.rglob('*') if p.is_file()})

    def test_environment_and_default_prover_caps_are_explicit(self):
        translate,prove=subject.creusot_commands()
        self.assertIn('--erasure-check=error',translate);self.assertIn('--offline',translate)
        self.assertIn('--only=prove',prove);self.assertEqual(prove[prove.index('-j')+1],'4');self.assertEqual(subject.creusot.PIN['version'],'0.14.0')
        import json
        cfg=json.loads((subject.creusot.PROOF_DIR/'why3find.json').read_text())
        self.assertEqual((cfg['time'],cfg['depth']),(5.0,6))
        self.assertEqual(subject.environment('cursor',Path('/tmp/fixture'))['RUSTUP_AUTO_INSTALL'],'0')

    def test_missing_unexpected_and_open_positive_goals_reject(self):
        import json
        expected=subject.EXPECTED_ALL();inventory={k:{v,'vc_extra'} for k,v in expected.items()}
        with tempfile.TemporaryDirectory() as name:
            root=Path(name)
            for k,v in expected.items():
                p=root/k;p.parent.mkdir(parents=True,exist_ok=True)
                p.write_text(json.dumps({'profile':[],'proofs':{'Coma':{g:{'prover':'z3','time':0.1} for g in inventory[k]}}}))
            subject.creusot_report.validate_directory(root,inventory,expected)
            for k,v in expected.items():
                p=root/k;original=p.read_text()
                for change in ('remove','extra','open'):
                    data=json.loads(original);goals=data['proofs']['Coma']
                    if change=='remove':del goals['vc_extra']
                    elif change=='extra':goals['vc_unexpected']={'prover':'z3','time':0.1}
                    else:goals[v]=None
                    p.write_text(json.dumps(data))
                    with self.assertRaises(RuntimeError):subject.creusot_report.validate_directory(root,inventory,expected)
                p.write_text(original)

    def test_complete_cursor_inventory_and_refinements_are_explicit(self):
        expected=subject.EXPECTED_ALL('full-loop')
        self.assertEqual(len(expected),52)
        self.assertEqual(expected['full/impl_Drain_D/new/proof.json'],'vc_new_D')
        self.assertEqual(expected['full/impl_Decoder_for_LeafDecoder/read_encoded__refines/proof.json'],'refines')
        full=subject.full_loop_source()
        self.assertIn('#[erasure(Self::next_source)]',full)
        self.assertIn('Seq::singleton(row).concat(stack_sequence((^self).frames@))',full)
        self.assertIn('let old_remaining=snapshot!',full)
        self.assertIn('fn new_source(source: Source,decoder:D)',full)

    def test_complete_environment_is_deterministic_and_ignores_ambient(self):
        out=Path('/tmp/invocation-fixture');baseline=subject.environment('cursor',out)
        with patch.dict('os.environ',{'PATH':'/evil','LD_PRELOAD':'/evil.so','RUSTC':'/evil/rustc',
                                     'WHY3CONFIG':'/evil/why3.conf','UNRECORDED':'bad'},clear=False):
            self.assertEqual(subject.environment('full-loop',out),baseline)
        self.assertEqual(subject.environment_identity(baseline),baseline)
        self.assertEqual(set(baseline),{'PATH','LC_ALL','LANG','TZ','RUSTUP_AUTO_INSTALL',
            'PYTHONDONTWRITEBYTECODE','CARGO_NET_OFFLINE','CARGO_HOME','CARGO_TARGET_DIR',
            'XDG_CACHE_HOME','XDG_CONFIG_HOME'})
        self.assertEqual(baseline['PATH'],str(subject.creusot.TOOL/'bin')+':/run/current-system/sw/bin:/usr/bin:/bin')
        self.assertEqual((baseline['LC_ALL'],baseline['LANG'],baseline['TZ']),('C','C','UTC'))

    def test_resealed_declaration_env_argv_cwd_and_timeout_drift_reject(self):
        out=Path('/tmp/canonical-invocation');original=subject.declaration('cursor',out)
        subject.verify_declaration(original,'cursor',out)
        for key in ('environment','command','proof_command','cwd','execution_profile'):
            changed=deepcopy(original)
            if key=='environment':changed[key]['UNRECORDED']='injected'
            elif key in ('command','proof_command'):changed[key].append('--injected')
            elif key=='cwd':changed[key]+='/elsewhere'
            else:changed[key]['outer_timeout_seconds']=90
            with self.subTest(key=key),self.assertRaisesRegex(RuntimeError,'canonical invocation declaration changed'):
                subject.verify_declaration(changed,'cursor',out)

    def test_resealed_actual_process_env_argv_cwd_timeout_and_exit_shape_reject(self):
        out=Path('/tmp/canonical-process');decl=subject.declaration('cursor',out)
        for label,key in (('run','command'),('prove','proof_command')):
            original={'command':decl[key],'cwd':str(out),'environment':decl['environment'],
                      'timeout':None,'returncode':0}
            subject.verify_process(original,label,'cursor',out)
            for field in ('command','cwd','environment','timeout','returncode','extra'):
                changed=deepcopy(original)
                if field=='command':changed[field].append('--injected')
                elif field=='environment':changed[field]['LD_PRELOAD']='/injected.so'
                elif field=='cwd':changed[field]+='/other'
                elif field=='timeout':changed[field]=30
                elif field=='returncode':changed[field]=True
                else:changed[field]='unexpected'
                with self.subTest(label=label,field=field),self.assertRaisesRegex(RuntimeError,'canonical actual process changed'):
                    subject.verify_process(changed,label,'cursor',out)

    def test_resealed_extra_stage_inputs_and_parent_symlink_reject(self):
        for name in ('build.rs','.cargo/config.toml','src/extra.rs'):
            with self.subTest(name=name),tempfile.TemporaryDirectory() as value:
                out=Path(value);subject.stage(out,'cursor');extra=out/name
                extra.parent.mkdir(parents=True,exist_ok=True);extra.write_text('// resealed extra input')
                with self.assertRaisesRegex(RuntimeError,'canonical stage changed'):subject.verify_stage(out,'cursor')
        with tempfile.TemporaryDirectory() as value:
            out=Path(value);subject.stage(out,'cursor');(out/'src').rename(out/'real-src');(out/'src').symlink_to(out/'real-src',target_is_directory=True)
            with self.assertRaisesRegex(RuntimeError,'canonical stage changed'):subject.verify_stage(out,'cursor')

    def test_induction_not_fixed_tree_unrolling(self):
        text=(subject.PROOFS/'composition.rs').read_text()
        self.assertIn('#[variant(prefix.len())]',text)
        self.assertIn('flatten_append(prefix.tail(), suffix)',text)
        self.assertIn('child_frames: Seq<Seq<u64>>',text)
        self.assertNotIn('kani::assume',text)

if __name__=='__main__':unittest.main()
