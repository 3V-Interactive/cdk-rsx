from pathlib import Path
import copy,json,re,tempfile,tomllib,unittest
from unittest.mock import patch
import startup_admission as s

class StartupAdmission(unittest.TestCase):
    def test_ic_cannot_reuse_an_ambient_server_or_other_state(self):
        with tempfile.TemporaryDirectory() as name:
            out=Path(name);env={'RRT_PIC_SERVER_URL':'http://other-user-server','RRT_PIC_STATE_DIR':'/other/state'}
            settings=s.isolate_pic_state(env,out);state=Path(settings['RRT_PIC_STATE_DIR'])
            try:
                self.assertIsNone(settings['RRT_PIC_SERVER_URL']);self.assertNotIn('RRT_PIC_SERVER_URL',env)
                self.assertEqual(env['RRT_PIC_STATE_DIR'],str(state));self.assertTrue(str(state).startswith('/tmp/rsx-pic-'))
                self.assertLess(len(str(state)),50);self.assertEqual(state.stat().st_mode & 0o777,0o700)
                self.assertFalse(list(state.iterdir()));self.assertTrue((out/'pocketic-state.json').is_file())
            finally:state.rmdir()

    def test_selected_pic_runtime_library_changes_are_refused(self):
        with tempfile.TemporaryDirectory() as name:
            file=Path(name)/'libunwind.so.8';file.write_bytes(b'authored library identity fixture')
            files={str(file):s.kani.sha(file)};s.verify_runtime_files(files)
            file.write_bytes(b'changed')
            with self.assertRaisesRegex(RuntimeError,'runtime files'):s.verify_runtime_files(files)
            file.unlink()
            with self.assertRaisesRegex(RuntimeError,'runtime files'):s.verify_runtime_files(files)

    def test_generated_host_inventory_rejects_missing_or_modified_inputs(self):
        with tempfile.TemporaryDirectory() as name:
            folder=Path(name)
            for file in s.HOST_FILES:(folder/file).write_text('authored fixture '+file)
            expected=s.host_runtime_snapshot(folder);s.verify_host_runtime(folder,expected)
            file=folder/'wire-runtime.mjs';original=file.read_bytes();file.unlink()
            with self.assertRaisesRegex(RuntimeError,'file inventory'):s.verify_host_runtime(folder,expected)
            file.write_bytes(original+b'changed')
            with self.assertRaisesRegex(RuntimeError,'host bytes'):s.verify_host_runtime(folder,expected)

    def test_generated_host_runtime_belongs_to_the_run_and_is_reverified(self):
        with tempfile.TemporaryDirectory() as name:
            out = Path(name)
            node, tool = out / 'node', out / 'v1.wasm-tool'
            for executable in (node, tool):
                executable.write_bytes(b'authored executable identity fixture')
                executable.chmod(0o700)
            directory = out / 'wire-runtime'
            runtime = str(directory / 'wire-runtime.mjs')
            env = {'CDK_RSX_WIRE_RUNTIME': '/other/run/wire-runtime.mjs'}
            unchanged = []

            def launch(command, *, cwd, env, stdout, stderr, timeout):
                self.assertEqual(command, [str(tool), 'wire-runtime-js', str(directory), '--node', str(node)])
                for file in s.HOST_FILES:
                    (directory / file).write_text('authored fixture ' + file)
                json.dump({'node': {'path': str(node), 'sha256': s.kani.sha(node)},
                           'outputs': [runtime, str(directory / 'wire-codec.mjs')]}, stdout)
                return s.subprocess.CompletedProcess(command, 0)

            with patch.object(s.subprocess, 'run', side_effect=launch):
                record, verify = s.prepare_host_runtime(out, env, lambda: unchanged.append(True), node, tool)
            self.assertEqual(unchanged, [True])
            self.assertEqual(env['CDK_RSX_WIRE_RUNTIME'], runtime)
            self.assertEqual(record['directory'], str(directory))
            verify()
            env['CDK_RSX_WIRE_RUNTIME'] = '/other/run/wire-runtime.mjs'
            with self.assertRaisesRegex(RuntimeError, 'runtime selection'):
                verify()
            env['CDK_RSX_WIRE_RUNTIME'] = runtime
            node.write_bytes(b'changed node identity')
            with self.assertRaisesRegex(RuntimeError, 'executable changed'):
                verify()

    def test_node_hooks_are_removed_and_their_effective_absence_is_recorded(self):
        env={key:'unapproved hook' for key in s.NODE_SETTINGS};env['CARGO_BUILD_JOBS']='2'
        self.assertEqual(s.clear_node_options(env),{key:None for key in s.NODE_SETTINGS})
        self.assertEqual(env,{'CARGO_BUILD_JOBS':'2'})

    def test_wrapper_inventory_rejects_missing_replaced_or_wrong_outcome_cases(self):
        cases=[{'width':width,'name':name,'trace':trace,'trapped':trap} for width in (32,64) for name,trace,trap in s.WRAPPER_CASES]
        s.validate_wrapper_result({'cases':cases})
        for mode in ('missing','replaced','outcome','type'):
            changed=copy.deepcopy(cases)
            if mode=='missing':changed.pop()
            if mode=='replaced':changed[-1]=changed[0]
            if mode=='outcome':changed[-1]['trace']=134
            if mode=='type':changed[-1]['trapped']=1
            with self.subTest(mode=mode),self.assertRaises(RuntimeError):s.validate_wrapper_result({'cases':changed})

    def test_ic_inventory_matches_lifecycle_producer_and_rejects_drift(self):
        # Read each producer call in order, independently of the validator's
        # expected inventory. Dynamic IDs would silently hide cases here.
        driver=(s.ROOT/'tests/pocketic/root-authoring-lifecycle.mjs').read_text()
        def case_ids(call):
            arguments=re.findall(r'\b'+call+r'\s*\(\s*([^,]*)',driver)
            self.assertTrue(arguments)
            for value in arguments:
                self.assertRegex(value,r"^'[a-z0-9-]+'$")
            self.assertEqual(len(arguments),len(set(arguments)))
            return [value[1:-1] for value in arguments]
        record={'status':'PASS','checks':case_ids('pass'),
            'failures':[{'name':name,'message':'recorded rejection'} for name in case_ids(r'await\s+rejected')],
            'server':{},'ownedInstance':'recorded instance','artifacts':{},'runner_sha256':'recorded digest'}
        s.validate_ic_result(record)
        for field in ('checks','failures'):
            for mode in ('missing','extra','replaced','reordered'):
                changed=copy.deepcopy(record)
                cases=changed[field]
                if mode=='missing':cases.pop()
                if mode=='extra':cases.append(cases[0])
                if mode=='replaced':cases[-1]=cases[0]
                if mode=='reordered':cases.reverse()
                with self.subTest(field=field,mode=mode),self.assertRaises(RuntimeError):s.validate_ic_result(changed)
        for message in ('','  ',None):
            changed=copy.deepcopy(record)
            changed['failures'][-1]['message']=message
            with self.subTest(message=message),self.assertRaises(RuntimeError):s.validate_ic_result(changed)

    def test_native_stage_preserves_every_source_except_exact_sdk_relocation(self):
        with tempfile.TemporaryDirectory() as name:
            out=Path(name);project=s.native_stage(out)
            for source in (s.PROOFS/'native').iterdir():
                if source.is_file():
                    actual=(project/source.name).read_text()
                    if source.name in ('Cargo.toml','generate.rs'):actual=actual.replace(str(s.ROOT/'cdk-rsx')+'/','../../../../cdk-rsx/')
                    self.assertEqual(actual,source.read_text())

    def test_generated_decision_body_control_changes_only_gate_assignment(self):
        with tempfile.TemporaryDirectory() as name:
            folder=Path(name);source='fn generated() { __CDK_RSX_ADMITTED . set (accepted) ; }'
            (folder/'admission.rs').write_text(source)
            positive=s.kani_source(folder,'positive');body=s.kani_source(folder,'body')
            self.assertEqual(body.replace('set (true)','set (accepted)'),positive)
            self.assertEqual(s.kani_source(folder,'semantic'),positive)
            (folder/'admission.rs').write_text('fn changed() {}')
            with self.assertRaisesRegex(RuntimeError,'body-control anchor'):s.kani_source(folder,'body')

    def test_source_declared_assertion_and_cover_inventories_are_complete(self):
        manifest=tomllib.loads(s.MANIFEST.read_text())
        for suite,harness in [('decision',s.HARNESS),('body',s.HARNESS),('semantic',s.NEGATIVE)]:
            required=s.kani.kani_obligations.required('startup-admission-'+suite,{harness},manifest=manifest)
            obligations=required[harness]
            self.assertEqual(sum(o.category=='assertion' for o in obligations),3)
            self.assertEqual(sum(o.category=='cover' for o in obligations),0 if suite=='semantic' else 5)

    def test_generator_calls_actual_root_expander_and_actual_transform(self):
        source=(s.PROOFS/'native/generate.rs').read_text()
        self.assertIn('crates/cdk-rsx-macros/src/root.rs',source)
        self.assertIn('root::expand(',source)
        wrapper=(s.PROOFS/'native/wrappers.rs').read_text()
        self.assertIn('cdk_rsx_wasm::transform(&raw,None)',wrapper)
        self.assertIn('parse_core_module',wrapper)
        self.assertIn('validate_all(&bytes)',wrapper)

    def test_no_formal_assumptions_or_safety_options_are_added(self):
        proof=(s.PROOFS/'kani/admission.rs').read_text()
        self.assertNotIn('kani::assume',proof)
        source=Path(s.__file__).read_text()
        self.assertIn("'--harness-timeout','90s'",source)
        for flag in ('--no-pointer-checks','--no-unwinding-checks','--no-overflow-checks'):
            self.assertNotIn(flag,source)

if __name__=='__main__':unittest.main()
