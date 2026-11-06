import copy, tempfile, tomllib, unittest
from pathlib import Path
import migration_commit as m
class MigrationCommit(unittest.TestCase):
    def test_body_guard_requires_complete_exact_inventory_and_content(self):
        actual=m.source_fragments();m.validate_guards(actual)
        for name in actual:
            changed=dict(actual);changed[name]+=' changed'
            with self.subTest(name=name),self.assertRaisesRegex(RuntimeError,'body guard'):m.validate_guards(changed)
        changed=dict(actual);changed.pop(next(iter(changed)))
        with self.assertRaisesRegex(RuntimeError,'inventory'):m.validate_guards(changed)
    def test_formal_body_control_changes_only_actual_callback_propagation(self):
        with tempfile.TemporaryDirectory() as temporary:
            output=Path(temporary);(output/'lifecycle.rs').write_text('fn restore() { reopen () ? ; publish(); }')
            positive=m.kani_source(output,'positive');body=m.kani_source(output,'body')
            self.assertEqual(body.replace('let _ = reopen () ;','reopen () ? ;'),positive)
            self.assertEqual(m.kani_source(output,'semantic'),positive)
            (output/'lifecycle.rs').write_text('fn missing() {}')
            with self.assertRaisesRegex(RuntimeError,'body anchor'):m.kani_source(output,'body')
    def test_formal_source_inventory_is_complete_and_nonvacuous(self):
        manifest=tomllib.loads(m.MANIFEST.read_text())
        for suite,harness,assertions,covers in [('positive',m.HARNESS,4,2),('semantic',m.NEGATIVE,2,0),('body',m.BODY,2,0)]:
            obligations=m.kani.kani_obligations.required('migration-commit-'+suite,{harness},manifest=manifest)[harness]
            self.assertEqual(sum(o.category=='assertion' for o in obligations),assertions)
            self.assertEqual(sum(o.category=='cover' for o in obligations),covers)
    def test_installed_inventory_rejects_missing_replaced_empty_cases(self):
        original={'status':'PASS','checks':list(m.IC_CHECKS),'failures':[{'name':n,'message':'recorded rejection'} for n in m.IC_REFUSALS],
            'snapshots':[{'phase':n} for n in ('old-populated','converted','fresh-work')],
            'boundary':'bound','stable':{},'server':{},'ownedInstance':'owned','artifacts':{},'runner_sha256':'hash'}
        m.validate_ic_result(original)
        for mode in ('check','refusal','empty','snapshot','extra'):
            bad=copy.deepcopy(original)
            if mode=='check':bad['checks'][-1]=bad['checks'][0]
            if mode=='refusal':bad['failures'].pop()
            if mode=='empty':bad['failures'][0]['message']=''
            if mode=='snapshot':bad['snapshots'].pop()
            if mode=='extra':bad['unlisted']=True
            with self.subTest(mode=mode),self.assertRaises(RuntimeError):m.validate_ic_result(bad)
    def test_producer_selects_actual_generated_lifecycle_and_actual_frame_source(self):
        generator=(m.PROOFS/'native/generate.rs').read_text()
        self.assertIn('cdk-rsx-macros/src/root.rs',generator);self.assertIn('root::expand(',generator)
        self.assertIn('selected.matches(cfg).count(), 1',generator)
        source=Path(m.__file__).read_text()
        for name in ['store-finish','store-write','provider-using','provider-working','provider-discard']:
            self.assertIn("fragments['"+name+"']",source)
        for flag in ['--no-pointer-checks','--no-overflow-checks','--no-unwinding-checks','kani::assume']:
            self.assertNotIn(flag,source)
if __name__=='__main__':unittest.main()
