from pathlib import Path
import tempfile
import contextlib
import hashlib
import json
import unittest
from unittest import mock

import slab_tickets as slab


class SlabTicketsSource(unittest.TestCase):
    def test_exact_projection_and_complete_trust_contracts(self):
        proof,fixture=slab.PROOF.read_text(),slab.FIXTURE.read_text()
        slab.audit(proof,fixture)
        for old,new in (
            ('Perm::from_mut(unsafe { &mut *header })','Perm::from_mut(&mut image.header)'),
            ('val_unsized()@.len() == 224','val_unsized()@.len() == 480'),
            ('count < 256usize','count < 512usize')):
            with self.assertRaisesRegex(RuntimeError,'contract/body'):
                slab.audit(proof.replace(old,new),fixture)
        for changed in (fixture.replace('224','480'),fixture.replace('align(256)','align(512)')):
            with self.assertRaisesRegex(RuntimeError,'fixture'):
                slab.audit(proof,changed)

    def test_no_extra_trust_or_unchecked_algorithm_calls(self):
        proof,fixture=slab.PROOF.read_text(),slab.FIXTURE.read_text()
        with self.assertRaisesRegex(RuntimeError,'trust leaf'):
            slab.audit(proof+'\n#[trusted] fn assumed_ownership(){}',fixture)
        for target in ('pop_allocate','bump_allocate','nonfinal_release','link_slab','unlink_slab'):
            with self.assertRaisesRegex(RuntimeError,'unchecked source target'):
                slab.audit(proof+'\nfn bad(){unsafe{Heap::'+target+'();}}',fixture)
        with self.assertRaisesRegex(RuntimeError,'correspondence'):
            slab.audit(proof.replace('#[erasure(super::Heap::bump_allocate)]',''),fixture)

    def test_selected_bump_and_exact_typed_span_staging(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);staged=slab.stage(output)
            text=(output/'src/lib.rs').read_text()
            self.assertEqual(staged['src/slab_embedding.rs'],slab.creusot.sha(slab.PROOF))
            self.assertIn('payload: [core::mem::MaybeUninit<u8>; 224]',text)
            self.assertNotIn('payload: [core::mem::MaybeUninit<u8>; 480]',text)
            bump=slab.complete_item(text,'unsafe fn bump_allocate(')
            self.assertIn('index = (*slab).bump;',bump)
            self.assertIn('(*slab).bump += 1;',bump)
            self.assertIn('(*slab).live += 1;',bump)
            self.assertIn('self.unlink_slab(slab, class);',bump)
            self.assertNotIn('read()',bump)
            self.assertEqual(len(slab.EXPECTED),11)
            self.assertNotIn('impl_AllocatorHeap/link_import/proof.json',slab.EXPECTED)

    def test_consuming_move_and_user_loan_end_precede_release(self):
        proof=slab.PROOF.read_text()
        call=slab.complete_item(proof,'fn owning_tickets_witness(')
        release=call.index('heap.release_checked(p2,')
        for loan in ('user2','token2','r2','pad2'):
            self.assertLess(call.index('drop('+loan+');'),release)
        take=slab.complete_item(proof,"fn take_cell<'a>")
        self.assertIn('owner.cells[index].take().unwrap()',take)
        returned=slab.complete_item(proof,"unsafe fn release_checked<'a>")
        self.assertIn('mut live:Ghost<LiveTicket',returned)
        self.assertLess(returned.index('release_step_checked('),returned.index('return_cell('))
        self.assertIn('live.into_inner()',returned)
        self.assertNotIn('derive(Clone',proof)
        self.assertIn('Some(c2.into_inner())',call)
        self.assertIn('drop(owner)',call)
        self.assertIn('image.payload@.subsequence(40,224)',call)

    def test_semantic_controls_retain_true_claims_and_valid_references(self):
        proof=slab.PROOF.read_text()
        for control in slab.CONTROLS:
            changed=slab.mutate(proof,control)
            self.assertNotEqual(changed,proof)
            if control not in slab.ERASURE:
                self.assertIn('proof_assert!(key(owner.cells[2]) == None);',changed)
                self.assertIn('proof_assert!(encoded(contents(owner.cells[3]),NO_SLOT));',changed)
                self.assertIn('neighbor_view[0]@ == Some(0xa5u8)',changed)
        self.assertIn('key(owner.cells[2]) != None',slab.mutate(proof,'issued-slot'))
        self.assertIn('encoded(contents(owner.cells[3]),0u16)',slab.mutate(proof,'chain-tail'))
        self.assertIn('neighbor_view[0]@ == Some(0u8)',slab.mutate(proof,'neighbor'))
        self.assertIn('ghost!{drop(ticket2.into_inner());};',slab.mutate(proof,'consumed-ticket'))

    def test_body_controls_touch_only_designated_checked_method(self):
        proof=slab.PROOF.read_text()
        for control,name in slab.ERASURE.items():
            changed=slab.mutate(proof,control)
            old=slab.complete_item(proof,'unsafe fn '+name)
            new=slab.complete_item(changed,'unsafe fn '+name)
            self.assertNotEqual(old,new)
            self.assertEqual(proof.replace(old,''),changed.replace(new,''))

    def test_full_sdk_native_complement_keeps_class0_extent_and_live_neighbor(self):
        native=slab.NATIVE.read_text()
        self.assertIn('include!("source.rs")',native)
        self.assertIn('(Some(0),8,28,256)',native)
        self.assertIn('payload:[MaybeUninit::new(fill);224]',native)
        self.assertIn('payload.add(40),184',native)
        self.assertIn('heap.allocate(&mut NoPages',native)
        self.assertIn('heap.release(&mut NoPages',native)
        self.assertIn('for fill in [0u8,0x93,0xff]',native)
        self.assertNotIn('heap.release(&mut NoPages,neighbor',native)


class ApprovedNativeFamily(unittest.TestCase):
    @contextlib.contextmanager
    def fixture(self, alter=None):
        # Synthetic unit family: no ignored production evidence or installed tool required.
        with tempfile.TemporaryDirectory() as directory, contextlib.ExitStack() as stack:
            root=Path(directory);runs=root/'runs';runs.mkdir()
            paths=[]
            for i in range(32):
                p=root/('input'+str(i)+'.rs');p.write_text('source'+str(i));paths.append(p)
            sources={str(p.relative_to(root)):slab.creusot.sha(p) for p in paths}
            tool={'immutable':'tool'};stage={'main.rs':b'fn main() {}\n'}
            def metadata(suite,checkout,tool,hashes,sources):
                return {'suite':suite,'producer':checkout,'tool':tool,'staged':hashes,'sources':sources}
            ticket={'records':{},'sources':sources,'checkout':dict(slab.APPROVED_PRODUCER),'tool':tool}
            for suite in slab.slab_embedding_native.SUITES:
                output=runs/suite;output.mkdir()
                for name,value in stage.items():(output/name).write_bytes(value)
                stagehash={name:slab.creusot.sha(output/name) for name in stage}
                (output/'inputs.json').write_text(json.dumps(metadata(suite,ticket['checkout'],tool,stagehash,sources)))
                (output/'result.json').write_text('native result');(output/'run.log').write_text('native log')
                ticket['records'][suite]={'output':str(output),'exit_code':int(suite.endswith('-negative')),
                    'hashes':{name:slab.creusot.sha(output/name) for name in ('inputs.json','result.json','run.log',*stage)}}
            if alter:alter(ticket,root)
            path=root/'original-family.json';raw=(json.dumps(ticket,indent=2)+'\n').encode();path.write_bytes(raw)
            consumer={'factory':'new-consumer','sdk':ticket['checkout']['sdk'],'factory_status':'','sdk_status':''}
            inventory=mock.Mock();validate=mock.Mock();checktool=mock.Mock()
            replacements=[mock.patch.object(slab,'ROOT',root),mock.patch.object(slab,'APPROVED_PATH',path),
                mock.patch.object(slab,'APPROVED_SHA',hashlib.sha256(raw).hexdigest()),
                mock.patch.object(slab.run_receipt,'checkout',return_value=consumer),
                mock.patch.object(slab.slab_embedding_native,'inputs',return_value=paths),
                mock.patch.object(slab.slab_embedding_native,'capture_manifests',return_value=inventory),
                mock.patch.object(slab.slab_embedding_native,'producer_paths',return_value=paths),
                mock.patch.object(slab.slab_embedding_native,'staging',return_value=(stage,None,None)),
                mock.patch.object(slab.slab_embedding_native,'expected_metadata',side_effect=metadata),
                mock.patch.object(slab.slab_embedding_native,'validate_native',validate),
                mock.patch.object(slab.slab_embedding_native.kani,'TEMP',root),
                mock.patch.object(slab.slab_embedding_native.kani.kani_install,'verify',checktool)]
            for patch in replacements:stack.enter_context(patch)
            yield path,ticket,consumer,validate,checktool,root

    def test_complete_original_family_and_distinct_consumer(self):
        with self.fixture() as (path,ticket,consumer,validate,checktool,root):
            family=slab.approved_imports(path)
            self.assertEqual(family.raw,path.read_bytes())
            self.assertEqual(family.ticket['checkout'],slab.APPROVED_PRODUCER)
            self.assertNotEqual(family.ticket['checkout'],family.consumer)
            self.assertEqual(family.consumer,consumer)
            self.assertEqual(validate.call_count,6);checktool.assert_called_once()
            self.assertEqual({c.args[1]:c.args[2] for c in validate.call_args_list},
                {s:int(s.endswith('-negative')) for s in slab.APPROVED_SUITES})

    def test_missing_replaced_symlinked_or_tampered_original_ticket(self):
        with self.fixture() as (path,*_):
            replacement=path.with_name('replacement.json');replacement.write_bytes(path.read_bytes())
            with self.assertRaisesRegex(RuntimeError,'Only the approved'):slab.approved_imports(replacement)
            path.write_bytes(path.read_bytes()+b' ')
            with self.assertRaisesRegex(RuntimeError,'Unapproved'):slab.approved_imports(path)
            path.unlink()
            with self.assertRaisesRegex(RuntimeError,'Only the approved'):slab.approved_imports(path)
            path.symlink_to(replacement)
            with self.assertRaisesRegex(RuntimeError,'Only the approved'):slab.approved_imports(path)

    def test_reconsume_rejects_current_source_identity_and_artifact_drift(self):
        with self.fixture() as (path,ticket,consumer,validate,checktool,root):
            family=slab.approved_imports(path)
            (root/'input0.rs').write_text('changed source')
            with self.assertRaisesRegex(RuntimeError,'inputs changed'):slab.verify_approved(family)
        with self.fixture() as (path,ticket,consumer,*_):
            family=slab.approved_imports(path);consumer['factory']='changed consumer'
            # Captured identity is a separate value, as real checkout() returns a fresh dict.
            family=slab.ApprovedImports(family.path,family.raw,family.ticket,family.inventories,
                                      {**consumer,'factory':'new-consumer'})
            with self.assertRaisesRegex(RuntimeError,'consumer changed'):slab.verify_approved(family)
        for name in ('result.json','run.log'):
            with self.fixture() as (path,ticket,*_):
                family=slab.approved_imports(path);output=Path(ticket['records']['slab-links']['output'])
                (output/name).write_text('tampered')
                with self.assertRaisesRegex(RuntimeError,'Staged input changed'):slab.verify_approved(family)

    def test_fixed_suites_exits_original_metadata_and_canonical_stages(self):
        mutations=[
            (lambda t,r:t['records'].pop('slab-links-negative'),'suite family'),
            (lambda t,r:t['records']['slab-links-negative'].__setitem__('exit_code',0),'exit identity'),
            (lambda t,r:t['records']['slab-links'].__setitem__('exit_code',False),'exit identity'),
            (lambda t,r:t['checkout'].__setitem__('factory','new-consumer'),'producer identity'),
        ]
        def wrong_metadata(t,r):
            e=t['records']['slab-links'];p=Path(e['output'])/'inputs.json';d=json.loads(p.read_text())
            d['producer']={**d['producer'],'factory':'new-consumer'};p.write_text(json.dumps(d))
            e['hashes']['inputs.json']=slab.creusot.sha(p)
        def wrong_stage(t,r):
            e=t['records']['slab-links'];p=Path(e['output'])/'main.rs';p.write_text('different canonical body')
            e['hashes']['main.rs']=slab.creusot.sha(p)
        mutations += [(wrong_metadata,'original receipt'),(wrong_stage,'canonical stage')]
        for alter,error in mutations:
            with self.subTest(error=error),self.fixture(alter) as (path,*_):
                with self.assertRaisesRegex(RuntimeError,error):slab.approved_imports(path)

    def test_required_native_negative_and_tool_validation_failures_propagate(self):
        with self.fixture() as (path,ticket,consumer,validate,checktool,root):
            def reject(output,suite,*args,**kwargs):
                if suite=='slab-embedding-word-write-negative':raise RuntimeError('wrong negative source identity')
            validate.side_effect=reject
            with self.assertRaisesRegex(RuntimeError,'negative source identity'):slab.approved_imports(path)
        with self.fixture() as (path,ticket,consumer,validate,checktool,root):
            checktool.side_effect=RuntimeError('immutable tool changed')
            with self.assertRaisesRegex(RuntimeError,'immutable tool'):slab.approved_imports(path)

    def test_fresh_default_and_explicit_import_selection(self):
        with tempfile.TemporaryDirectory() as name,mock.patch.object(slab.creusot,'TEMP',Path(name)), \
                mock.patch.object(slab,'approved_imports') as approved,mock.patch.object(slab,'run') as run:
            run.return_value=None
            slab.main(['positive'])
            approved.assert_not_called();run.assert_called_once_with(None,translate_only=False,imports=None)
            run.reset_mock();family=object();approved.return_value=family
            slab.main(['positive','--imports','original.json'])
            approved.assert_called_once_with(Path('original.json'))
            run.assert_called_once_with(None,translate_only=False,imports=family)


if __name__=='__main__':unittest.main()
