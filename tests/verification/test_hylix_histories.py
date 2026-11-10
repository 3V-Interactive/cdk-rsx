from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import unittest
import hylix_histories as subject


class HylixGraphAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self,suite):
        manifest=subject.manifest()
        rows=subject.kani.kani_obligations.required('hylix-histories-'+suite,subject.SUITES[suite][1],manifest=manifest)
        negative=suite in subject.NEGATIVES;results=[]
        for name,items in rows.items():
            checks=[item.check() for item in items]
            if negative:next(c for c in checks if subject.NEGATIVES[suite][1] in c['description'])['status']='Failure'
            results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
        return {'tools':{'kani':subject.kani.PIN['version'],'rustc':subject.kani.PIN['rustc_version'],'cbmc':subject.kani.PIN['cbmc_version']+' pinned'},
            'metadata':{'target':subject.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,
            'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}},manifest

    def test_all_selected_actual_source_bodies_and_layouts_remain(self):
        body,fragments=subject.selected_arena();source=subject.ARENA.read_text()
        for marker in subject.DECLARATIONS+subject.METHODS:
            original=subject.complete_item(source,marker)
            self.assertIn(original,body)
            self.assertEqual(fragments[marker],subject.hashlib.sha256(original.encode()).hexdigest())
        self.assertIn('DESCRIPTOR_CACHE_ENTRIES: usize = 16;',body)
        self.assertIn('allocator.descriptor_cursor += DESCRIPTOR_BYTES;',body)

    def test_canonical_staging_refuses_resealed_source_mutation(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);files,_=subject.stage(output,'graph');subject.verify_stage(output,'graph')
            path=output/'arena.rs';source=path.read_text()
            self.assertEqual(source.count('after.before = at;'),1)
            path.write_text(source.replace('after.before = at;','after.before = slab.before;'))
            files['arena.rs']=subject.kani.sha(path);subject.run_receipt.verify_staged(output,files)
            with self.assertRaisesRegex(RuntimeError,'canonical source changed'):subject.verify_stage(output,'graph')

    def test_every_source_assertion_and_cover_is_required(self):
        for suite in subject.SUITES:
            report,manifest=self.report(suite);code=int(suite in subject.NEGATIVES)
            subject.validate_report(report,suite,code,manifest)
            for index in range(len(report['verification_results']['results'][0]['checks'])):
                changed=copy.deepcopy(report);changed['verification_results']['results'][0]['checks'].pop(index)
                with self.subTest(suite=suite,index=index),self.assertRaises(RuntimeError):subject.validate_report(changed,suite,code,manifest)

    def test_positive_assertions_and_covers_are_reachable(self):
        report,manifest=self.report('graph')
        for index,check in enumerate(report['verification_results']['results'][0]['checks']):
            changed=copy.deepcopy(report);changed['verification_results']['results'][0]['checks'][index]['status']='Unsatisfiable' if check['category']=='cover' else 'Unreachable'
            with self.subTest(index=index),self.assertRaises(RuntimeError):subject.validate_report(changed,'graph',0,manifest)

    def test_negative_is_one_exact_semantic_failure(self):
        report,manifest=self.report('edge-negative')
        for mutation in ('line','safety'):
            changed=copy.deepcopy(report);checks=changed['verification_results']['results'][0]['checks']
            if mutation=='line':next(c for c in checks if c['status']=='Failure')['location']['line']='1'
            else:checks.append({'category':'pointer','status':'Failure','description':'bad pointer'})
            with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):subject.validate_report(changed,'edge-negative',1,manifest)

    def test_one_real_image_and_protected_descriptor_namespace_are_explicit(self):
        source=(subject.PROOFS/'kani/support.rs').read_text()
        self.assertIn('bytes: Box<[u8;8192]>',source)
        self.assertNotIn('Clone for Image',source)
        self.assertNotIn('kani::assume',source)
        self.assertIn('const ISLAND_END:u64=4608;',source)
        self.assertIn('descriptor_cursor:FRESH,descriptor_limit:ISLAND_END',source)
        self.assertIn('base:4608,span:512',source)
        self.assertIn('base:5120,span:512',source)
        self.assertIn('base:5632,span:512',source)
        self.assertIn('not actual WorkingSet',subject.SCOPE)

    def test_full_environment_command_cwd_target_and_budget_are_canonical(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);_,env=subject.proof_environment(output)
            original={'command':subject.proof_command(output,'graph'),'environment':env,'cwd':str(subject.ROOT),
                'manifest_sha256':subject.kani.sha(subject.MANIFEST),'scope':subject.SCOPE,'target':subject.kani.PIN['target'],
                'harness_timeout_seconds':90,'helper_environment':dict(subject.BASE_ENVIRONMENT)}
            subject.validate_proof_declaration(original,output,'graph')
            for mutation in ('cwd','scope','target','env','cap','checks'):
                metadata=copy.deepcopy(original)
                if mutation=='cwd':metadata['cwd']=str(output)
                if mutation=='scope':metadata['scope']='whole allocator'
                if mutation=='target':metadata['target']='other'
                if mutation=='env':metadata['environment']['LD_PRELOAD']='foreign'
                if mutation=='cap':metadata['command'][metadata['command'].index('90s')]='180s'
                if mutation=='checks':metadata['command'].append('--no-default-checks')
                with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):subject.validate_proof_declaration(metadata,output,'graph')

    def test_source_closure_and_dirty_refusal_precede_authentication(self):
        paths=subject.inputs()
        for path in (Path(subject.__file__),subject.MANIFEST,subject.ARENA,subject.LIB,*subject.MEMORY):self.assertIn(path,paths)
        for path in subject.PROOFS.rglob('*'):
            if path.is_file():self.assertIn(path,paths)
        with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty checkout')),patch.object(subject.kani.kani_install,'capture') as capture:
            with self.assertRaisesRegex(RuntimeError,'dirty checkout'):subject.run('graph')
            capture.assert_not_called()

class DeductiveAdmission(unittest.TestCase):
    def metadata(self,output,control=None):
        return {'control':control,'scope':subject.DEDUCTIVE_SCOPE,'cwd':str(output),'target':subject.kani.PIN['target'],
            'environment':subject.deductive_environment(output),'helper_environment':dict(subject.BASE_ENVIRONMENT),
            'commands':subject.deductive_commands(output,control),'budgets':{'translate':180,'prove':240,'why3_seconds':5,'why3_depth':6},
            'expected':dict(subject.DEDUCTIVE_EXPECTED),'sourceFragments':subject.selected_arena()[1],
            'staged':{n:subject.hashlib.sha256(v).hexdigest() for n,v in subject.deductive_files(control).items()}}

    def stage(self,output):
        files=subject.deductive_files()
        for name,data in files.items():
            p=output/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
        return files

    def reseal(self,output,metadata):
        identity={'factory':'a'*40,'sdk':'b'*40,'factory_status':'','sdk_status':''}
        record={**identity,**metadata,'binaries':{},'staged':{p.relative_to(output).as_posix():subject.kani.sha(p)
            for p in output.rglob('*') if p.is_file() and p.name not in ('inputs.json','checkpoint-seal.json')}}
        with patch.object(subject.run_receipt,'checkout',return_value=identity):
            receipt=subject.run_receipt.write(subject.ROOT,output,record);receipt.verify()
            seal=subject.checkpoint_seal.capture(output,kind='test-owner-resealed',qualification={})
            subject.checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools={})
        return record

    def test_strict_source_body_and_narrow_std_tcb_are_pinned(self):
        subject.manifest();files=subject.deductive_files()
        expected=subject.creusot.function_body(subject.complete_item(subject.ARENA.read_text(),'fn link_extent('),'link_extent')
        actual=subject.creusot.function_body(files['src/checked.rs'].decode(),'link_extent_proof')
        self.assertEqual(subject.re.sub(r'\s+','',expected),subject.re.sub(r'\s+','',actual))
        self.assertIn(b'#[erasure(Graph::link_extent)]',files['src/checked.rs'])
        self.assertEqual(files['src/stdlib.rs'].count(b'#[trusted]'),3)
        for n in ('src/checked.rs','src/model.rs','src/witness.rs'):self.assertNotIn(b'#[trusted]',files[n])
        self.assertIn(b'graph.link_extent_proof(at,pending);',files['src/checked.rs'])
        self.assertIn(b'graph.save_slab(at,pending);',files['src/checked.rs'])

    def test_fully_resealed_unlisted_authored_source_build_and_config_are_rejected(self):
        for extra in ('src/extra.rs','build.rs','.cargo/config.toml'):
            with self.subTest(extra=extra),tempfile.TemporaryDirectory() as name:
                output=Path(name);self.stage(output);p=output/extra;p.parent.mkdir(exist_ok=True);p.write_text('// unlisted authored input\n')
                self.reseal(output,{'control':extra})
                with self.assertRaisesRegex(RuntimeError,'Unlisted authored source'):
                    subject.verify_deductive_stage(output,None)

    def test_symlinked_authored_parent_is_rejected(self):
        with tempfile.TemporaryDirectory() as name,tempfile.TemporaryDirectory() as other:
            output=Path(name);files=self.stage(output);subject.verify_deductive_stage(output,None)
            for p in (output/'src').iterdir():p.unlink()
            (output/'src').rmdir();(output/'src').symlink_to(other,target_is_directory=True)
            for n,data in files.items():
                if n.startswith('src/'):(Path(other)/Path(n).name).write_bytes(data)
            with self.assertRaisesRegex(RuntimeError,'Unlisted authored source directory|nonregular'):
                subject.verify_deductive_stage(output,None)

    def test_resealed_declaration_drift_rejected_by_independent_canonical_recipe(self):
        for field in ('cwd','scope','environment','commands','target','expected','budgets','staged','helper_environment'):
            with self.subTest(field=field),tempfile.TemporaryDirectory() as name:
                output=Path(name);self.stage(output);data=self.metadata(output)
                if isinstance(data[field],dict):data[field]['owner_extra']='foreign'
                elif isinstance(data[field],list):data[field][0].append('--foreign')
                else:data[field]='foreign'
                self.reseal(output,data)
                with self.assertRaisesRegex(RuntimeError,'deductive declaration'):
                    subject.validate_deductive_declaration(data,output,None)

    def test_actual_child_receives_exact_complete_environment_and_cwd(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);env=dict(subject.BASE_ENVIRONMENT);command=['/usr/bin/env']
            code,capped=subject.process(output,'probe',command,env,10)
            self.assertEqual((code,capped),(0,False))
            actual=dict(line.split('=',1) for line in (output/'probe.stdout').read_text().splitlines())
            self.assertEqual(actual,env)
            subject.process_record(output,'probe',command,env,10)
            for field,value in (('cwd','foreign'),('environment',{'PATH':'foreign'}),('command',['false']),('timeout_seconds',90),('returncode',True)):
                record=subject.json.loads((output/'probe.process.json').read_text());record[field]=value
                (output/'probe.process.json').write_text(subject.json.dumps(record))
                with self.subTest(field=field),self.assertRaises(RuntimeError):subject.process_record(output,'probe',command,env,10)
                record={'command':command,'cwd':str(output),'environment':env,'returncode':0,'capped':False,'timeout_seconds':10}
                (output/'probe.process.json').write_text(subject.json.dumps(record))

    def test_ambient_hooks_do_not_enter_local_full_environment(self):
        with tempfile.TemporaryDirectory() as name,patch.dict(subject.os.environ,{'LD_PRELOAD':'foreign','BASH_ENV':'foreign','CARGO_ENCODED_RUSTFLAGS':'foreign'}):
            out=Path(name);env=subject.deductive_environment(out)
            self.assertNotIn('LD_PRELOAD',env);self.assertNotIn('BASH_ENV',env);self.assertNotIn('CARGO_ENCODED_RUSTFLAGS',env)
            self.assertEqual(env['RUSTUP_AUTO_INSTALL'],'0')
            with patch.object(subject.os,'environ',dict(subject.BASE_ENVIRONMENT)):
                self.assertEqual(subject.deductive_environment(out),env)

    def test_native_full_declaration_and_actual_processes_are_required(self):
        with tempfile.TemporaryDirectory() as name, patch.object(subject,'physical_sdk',
                return_value={'product_rustup':{'path':'/prepared/sdk/.rustup','target':'/pinned/rustup'}}):
            output=Path(name);cargo=Path('/tool/cargo');env={'PATH':'/tool'};sources={'/source':'c'*64}
            commands=subject.native_commands(cargo);(output/'native-tests.json').write_text(subject.json.dumps(subject.NATIVE_CASES))
            data={'metadata_command':commands[0],'build_command':commands[1]}
            original={'commands':list(commands),'environment':env,'environmentSources':sources,'cwd':str(subject.SDK),
                'target':subject.kani.PIN['target'],'scope':subject.NATIVE_SCOPE,'budgets':{'metadata':120,'build':180,'case':30},
                'helper_environment':dict(subject.BASE_ENVIRONMENT),'tests':[list(c) for c in subject.NATIVE_CASES],
                'staged':{'native-tests.json':subject.kani.sha(output/'native-tests.json')},'provisioned':subject.physical_sdk()}
            subject.validate_native_declaration(original,data,cargo,env,sources,output)
            for field in ('cwd','scope','target','budgets','helper_environment','environment','tests','provisioned'):
                changed=copy.deepcopy(original);changed[field]='foreign'
                with self.subTest(field=field),self.assertRaises(RuntimeError):subject.validate_native_declaration(changed,data,cargo,env,sources,output)

    def test_physical_sdk_checks_prepared_link_and_unlisted_authored_inputs(self):
        with tempfile.TemporaryDirectory() as name:
            base=Path(name);root=base/'work';sdk=root/'cdk-rsx'
            sdk.mkdir(parents=True);(sdk/'Cargo.toml').write_text('[workspace]\n')
            factory=base/'factory';destination=factory/'cdk-rsx/.rustup'
            destination.mkdir(parents=True);bridge=sdk/'.rustup'
            bridge.symlink_to(destination,target_is_directory=True)
            with patch.object(subject,'ROOT',root),patch.object(subject,'SDK',sdk), \
                    patch.object(subject.kani,'git',return_value=str(factory/'.git')), \
                    patch.object(subject.subprocess,'check_output',return_value='Cargo.toml\n'), \
                    patch.object(subject,'cargo_configuration') as configuration:
                self.assertEqual(subject.physical_sdk(),{'product_rustup':{
                    'path':str(bridge),'target':str(destination)}})
                configuration.assert_called_once()
                extra=sdk/'build.rs';extra.write_text('fn main() {}\n')
                with self.assertRaisesRegex(RuntimeError,'authored-input population'):
                    subject.physical_sdk()
                extra.unlink()
                source=sdk/'Cargo.toml';source.unlink()
                held=base/'Cargo.toml';held.write_text('[workspace]\n');source.symlink_to(held)
                with self.assertRaises(RuntimeError):subject.physical_sdk()
                source.unlink();source.write_text('[workspace]\n')
                wrong=base/'foreign-rustup';wrong.mkdir();bridge.unlink()
                bridge.symlink_to(wrong,target_is_directory=True)
                with self.assertRaisesRegex(RuntimeError,'Rustup link'):subject.physical_sdk()

    def test_dirty_checkout_stops_deductive_and_native_before_tool_auth(self):
        with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty checkout')),patch.object(subject,'deductive_identity') as tools,patch.object(subject.native_witness,'compiler_identity') as compiler:
            for method in (subject.deductive,subject.native):
                with self.assertRaisesRegex(RuntimeError,'dirty checkout'):method()
            tools.assert_not_called();compiler.assert_not_called()

    def test_body_control_audit_repeats_independent_canonical_rejection(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);files=self.stage(output);p=output/'src/lib.rs'
            p.write_text(p.read_text().replace('after.before = at;','after.before = slab.before;'))
            metadata={'helper_environment':dict(subject.BASE_ENVIRONMENT),'cwd':str(output),
                'control':'resealed wrong successor before key','binaries':{},'staged':{n:subject.kani.sha(output/n) for n in files}}
            record={'qualification':{'status':'EXPECTED_REJECTION'}}
            subject.validate_body_control(output,metadata,record)
            with patch.object(subject,'verify_deductive_stage'),self.assertRaisesRegex(RuntimeError,'admitted mutation'):
                subject.validate_body_control(output,metadata,record)

    def test_native_captures_complete_physical_sdk_authored_population(self):
        actual=set(subject.inputs(native=True))
        names=subject.subprocess.check_output(['git','-C',str(subject.ROOT/'cdk-rsx'),'ls-files','.'],text=True).splitlines()
        self.assertTrue({subject.ROOT/'cdk-rsx'/n for n in names}<=actual)
        self.assertIn(subject.SDK/'compatibility/approved.json',actual)


if __name__=='__main__':unittest.main()
