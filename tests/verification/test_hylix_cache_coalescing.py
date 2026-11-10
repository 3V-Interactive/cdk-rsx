"""Admission tests only; synthetic reports supply no runtime proof evidence."""
from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import copy, tempfile, unittest
import hylix_cache_coalescing as h


class CacheCoalescingAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(h.kani, "environment", return_value=synthetic_kani_environment(h.kani)))
        self.enterContext(patch.dict(h.kani.EXPECTED_HARNESSES));self.enterContext(patch.dict(h.kani.NEGATIVE_CONTROLS));h.register()
        self.temp=tempfile.TemporaryDirectory(dir=h.kani.TEMP);self.addCleanup(self.temp.cleanup);self.out=Path(self.temp.name)

    def report(self,suite):
        rows=h.kani.kani_obligations.required('hylix-cache-coalescing-'+suite,h.SUITES[suite][1],manifest=h.manifest())
        negative=suite=='negative';results=[]
        for name,items in rows.items():
            checks=[o.check() for o in items]
            if negative:next(c for c in checks if h.NEGATIVE in c['description'])['status']='Failure'
            results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
        return {'tools':{'kani':h.kani.PIN['version'],'rustc':h.kani.PIN['rustc_version'],'cbmc':h.kani.PIN['cbmc_version']+' pinned'},
            'metadata':{'target':h.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,
            'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}}

    def test_exact_actual_kernels_and_owning_image_are_selected(self):
        parts=h.selected();text=h.sources('prefix')['arena.rs'].decode()
        for marker in h.METHODS:
            self.assertEqual(text.count(parts['release-prefix'].replace('fn release_slab(', 'fn release_invalidation_prefix(') if marker=='fn release_slab(' else parts[marker]),1)
        for marker in h.OWNER_ITEMS:self.assertEqual(text.count(parts['owner:'+marker]),1)
        self.assertIn('pub struct Arena<M: Memory>',text);self.assertIn('DESCRIPTOR_CACHE_ENTRIES: usize = 16;',text)
        self.assertIn('bytes: Box<[u8;8192]>',text);self.assertNotIn('struct Graph',text)

    def test_canonical_resealed_collision_change_is_refused(self):
        h.stage(self.out,'prefix');p=self.out/'arena.rs';text=p.read_text();self.assertEqual(text.count('self.flush_slab(slot);'),1)
        p.write_text(text.replace('self.flush_slab(slot);','let _ = slot;'))
        with self.assertRaisesRegex(RuntimeError,'canonical source differs'):h.verify_stage(self.out,'prefix')

    def test_unlisted_build_input_is_refused(self):
        for name in ('extra.rs','build.rs','.cargo/config.toml'):
            with self.subTest(name=name),tempfile.TemporaryDirectory(dir=h.kani.TEMP) as directory:
                out=Path(directory);h.stage(out,'prefix');p=out/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_text('// unlisted\n')
                with self.assertRaisesRegex(RuntimeError,'unlisted authored'):h.verify_stage(out,'prefix')

    def test_complete_inventory_and_meaningful_semantic_checks(self):
        for suite in h.SUITES:
            report=self.report(suite);h.validate_report(report,suite,int(suite=='negative'))
            checks=report['verification_results']['results'][0]['checks']
            for i in range(len(checks)):
                changed=copy.deepcopy(report);changed['verification_results']['results'][0]['checks'].pop(i)
                with self.subTest(suite=suite,i=i),self.assertRaises(RuntimeError):h.validate_report(changed,suite,int(suite=='negative'))

    def test_positive_assertions_are_reachable_and_covers_satisfied(self):
        report=self.report('prefix')
        for i,c in enumerate(report['verification_results']['results'][0]['checks']):
            changed=copy.deepcopy(report);changed['verification_results']['results'][0]['checks'][i]['status']='Unsatisfiable' if c['category']=='cover' else 'Unreachable'
            with self.subTest(i=i),self.assertRaises(RuntimeError):h.validate_report(changed,'prefix',0)

    def test_negative_failure_cannot_move_or_hide_safety_failure(self):
        for mutation in ('line','safety'):
            report=self.report('negative');checks=report['verification_results']['results'][0]['checks']
            if mutation=='line':next(c for c in checks if c['status']=='Failure')['location']['line']='1'
            else:checks.append({'category':'pointer','status':'Failure','description':'bad pointer'})
            with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):h.validate_report(report,'negative',1)

    def test_fixed_proof_declaration_is_reconsumed(self):
        original={'command':h.command(self.out,'prefix'),'environment':h.prior.proof_environment(self.out)[1],
            'cwd':str(self.out),'scope':h.SCOPE,'manifest_sha256':h.kani.sha(h.PIN),'helper_environment':h.prior.BASE_ENVIRONMENT,'budgets':{'harness':90,'outer':180}}
        h.validate_declaration(original,self.out,'prefix')
        for mutation in ('cwd','scope','environment','checks','budget'):
            m=copy.deepcopy(original)
            if mutation=='cwd':m['cwd']=str(h.ROOT)
            if mutation=='scope':m['scope']='all histories'
            if mutation=='environment':m['environment']['LD_PRELOAD']='foreign'
            if mutation=='checks':m['command'].append('--no-default-checks')
            if mutation=='budget':m['budgets']['harness']=180
            with self.subTest(mutation=mutation),self.assertRaisesRegex(RuntimeError,'declaration|differs'):h.validate_declaration(m,self.out,'prefix')

    def test_dirty_checkout_refused_before_tools(self):
        with patch.object(h.run_receipt,'checkout',side_effect=RuntimeError('dirty checkout')),patch.object(h.kani.kani_install,'capture') as capture:
            with self.assertRaisesRegex(RuntimeError,'dirty checkout'):h.run('prefix')
            capture.assert_not_called()

    def test_no_assumptions_or_safety_suppression(self):
        for p in h.PROOFS.glob('*.rs'):self.assertNotIn('kani::assume',p.read_text())
        command=h.command(self.out,'prefix');self.assertEqual(command[command.index('--harness-timeout')+1],'90s')
        self.assertNotIn('--no-unwinding-checks',command)

    def test_source_closure_captures_all_imports(self):
        files=h.inputs()
        for p in (Path(h.__file__),h.PIN,h.OWNER,h.prior.ARENA,Path(h.prior.__file__),Path(h.native_sdk.__file__),Path(h.native_witness.__file__)):
            self.assertIn(p,files)
        for p in h.PROOFS.glob('*.rs'):self.assertIn(p,files)

    def test_exact_positive_negative_twins_and_cover_order(self):
        positive=(h.PROOFS/'positive.rs').read_text();negative=(h.PROOFS/'negative.rs').read_text()
        positive=positive.replace('actual_one_write_invalidation_refuses_old_token_while_backing_is_live', 'twin')
        negative=negative.replace('unpublished_release_invalidation_cannot_admit_old_token', 'twin')
        positive=positive.replace('is_err(),"ACTUAL_UNPUBLISHED_INVALIDATION_REFUSES_OLD_TOKEN"', 'is_ok(),"NEGATIVE_UNPUBLISHED_INVALIDATION_ADMITS_OLD_TOKEN"')
        self.assertEqual(positive,negative)
        self.assertLess(negative.index('kani::cover!'),negative.index('"NEGATIVE_UNPUBLISHED_INVALIDATION_ADMITS_OLD_TOKEN"'))
        self.assertLess(negative.index('SOURCE_TOKEN_IS_ACTUALLY_ADMITTED_BEFORE_INVALIDATION'),negative.index('arena.release_invalidation_prefix'))

    def test_experimental_frontiers_are_separate_from_default_qualification(self):
        self.assertEqual(set(h.QUALIFICATION_SUITES),{'prefix','negative'})
        self.assertEqual(set(h.FRONTIERS),{'wide-prefix-research','byte-frame-research'})
        self.assertFalse(set(h.QUALIFICATION_SUITES)&set(h.FRONTIERS))

    def test_successful_frontier_reports_retain_shared_unqualified_status(self):
        for suite in h.FRONTIERS:
            report=self.report(suite);summary=h.validate_report(report,suite,0)
            self.assertEqual(summary['status'],'completed')
            self.assertEqual(h.proof_qualification(suite,summary),{
                'suite':suite,'status':'EXPERIMENTAL_UNQUALIFIED','summary':summary})


if __name__=='__main__':unittest.main()
