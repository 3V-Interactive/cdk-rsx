"""Canonical admission tests; no compiler/prover run and no new proof claims."""
from pathlib import Path
import copy
import os
import tempfile
import unittest
from unittest.mock import patch
import tree_publication as p


class PublicationAdmission(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(dir=p.creusot.TEMP);self.addCleanup(self.temp.cleanup)
        self.output=Path(self.temp.name)/'project';self.output.mkdir();p.stage(self.output)
    def refuse(self,call,part):
        with self.assertRaisesRegex(RuntimeError,part):call()
    def test_canonical_stage(self):p.verify_stage(self.output,'proof')
    def test_reversible_generic_source(self):
        for name in p.METHODS:self.assertIn('fn '+name+'(',p.normalized(name,p.source_items()[name]))
    def test_zero_width_remains_admitted(self):
        self.assertIn('layout(1536,0)',p.sources()['src/witness.rs'].decode())
        self.assertIn('self.value_bytes',p.sources()['src/proof.rs'].decode())
    def test_actual_split_is_called_by_owner_join(self):
        text=p.sources()['src/owners.rs'].decode();self.assertIn('layout.split_overflow_checked(storage,block,node)',text)
        self.assertIn('tree.publish_root_checked(storage,layout,Some(promoted),new_len)',text)
    def test_negative_controls_are_exact_additions(self):
        base=p.sources()
        for suite,file,anchor in (('entry-negative','src/witness.rs','#[ensures(result.0==0u8)]\n'),('root-negative','src/witness.rs','#[ensures(result.2==3u64)]\n'),('owner-negative','src/owners.rs','#[ensures((*result.1).1@.contains(11u64))]\n')):
            changed=p.sources(suite);self.assertEqual(set(changed),set(base))
            for name in base:self.assertEqual(changed[name].replace(anchor.encode(),b''),base[name])
    def test_original_targets_stay_unmodified_in_erasures(self):
        for suite in p.ERASURES:self.assertEqual(p.sources(suite)['src/lib.rs'],p.sources()['src/lib.rs'])
    def test_resealed_body_refused(self):
        file=self.output/'src/lib.rs';file.write_bytes(file.read_bytes().replace(b'let middle = self.degree;',b'let middle = self.degree - 1;',1))
        self.refuse(lambda:p.verify_stage(self.output,'proof'),'canonical stage')
    def test_unlisted_auto_test_refused(self):
        file=self.output/'tests/extra.rs';file.parent.mkdir();file.write_text('#[test]fn extra(){}')
        self.refuse(lambda:p.verify_stage(self.output,'proof'),'unlisted physical')
    def test_unlisted_build_refused(self):
        (self.output/'build.rs').write_text('fn main(){}');self.refuse(lambda:p.verify_stage(self.output,'proof'),'unlisted physical')
    def test_unlisted_toolchain_refused(self):
        (self.output/'rust-toolchain').write_text('other');self.refuse(lambda:p.verify_stage(self.output,'proof'),'unlisted physical')
    def test_project_cargo_directory_refused(self):
        (self.output/'.cargo').mkdir();self.refuse(lambda:p.verify_stage(self.output,'proof'),'Cargo config')
    def test_parent_config_refused(self):
        d=self.output.parent/'.cargo';d.mkdir();(d/'config.toml').write_text('')
        self.refuse(lambda:p.verify_stage(self.output,'proof'),'Cargo configuration')
    def test_parent_extensionless_config_refused(self):
        d=self.output.parent/'.cargo';d.mkdir();(d/'config').write_text('')
        self.refuse(lambda:p.verify_stage(self.output,'proof'),'Cargo configuration')
    def test_private_cargo_home_config_refused(self):
        home=self.output.parent/'cargo-home';home.mkdir();(home/'config').write_text('');env=p.environment(self.output);env['CARGO_HOME']=str(home)
        self.refuse(lambda:p.physical_stage(self.output,p.sources(),env),'Cargo configuration')
    def test_symlinked_source_parent_refused(self):
        source=self.output/'src';actual=self.output.parent/'moved';source.rename(actual);source.symlink_to(actual,target_is_directory=True)
        self.refuse(lambda:p.verify_stage(self.output,'proof'),'canonical stage')
    def test_extra_symlink_refused(self):
        (self.output/'other').symlink_to(self.output/'Cargo.toml');self.refuse(lambda:p.verify_stage(self.output,'proof'),'symlinked')
    def test_complete_environment_ignores_ambient(self):
        expected=p.environment(self.output)
        with patch.dict(os.environ,{'PATH':'/poison','RUSTFLAGS':'poison','LD_PRELOAD':'poison','RUSTUP_TOOLCHAIN':'poison'}):self.assertEqual(expected,p.environment(self.output))
        self.assertNotIn('HOME',expected);self.assertEqual(len(expected),11)
    def test_resealed_environment_declaration_refused(self):
        data=p.declaration(self.output);data['environment']['RUSTFLAGS']='poison';self.refuse(lambda:p.verify_declaration(data,self.output),'canonical invocation')
    def test_resealed_argv_declaration_refused(self):
        data=p.declaration(self.output);data['command'].append('--skip');self.refuse(lambda:p.verify_declaration(data,self.output),'canonical invocation')
    def test_resealed_cwd_declaration_refused(self):
        data=p.declaration(self.output);data['cwd']=str(self.output.parent);self.refuse(lambda:p.verify_declaration(data,self.output),'canonical invocation')
    def test_resealed_timeout_declaration_refused(self):
        data=p.declaration(self.output);data['execution_profile']=dict(data['execution_profile'],process_timeout=900);self.refuse(lambda:p.verify_declaration(data,self.output),'canonical invocation')
    def test_resealed_process_drift_refused(self):
        for key,value in (('command',['other']),('cwd','/other'),('environment',{}),('timeout',900),('extra',True)):
            record={'command':p.commands()[0],'cwd':str(self.output),'environment':p.environment(self.output),'timeout':None,'returncode':0};record[key]=value
            self.refuse(lambda:p.verify_process(record,'run',self.output),'canonical actual')
    def test_cargo_config_absence_inventory_complete(self):
        env=p.environment(self.output);paths=p.cargo_configs(self.output,env)
        for parent in (self.output,*self.output.parents):
            for name in ('config','config.toml'):self.assertIn(parent/'.cargo'/name,paths)
        self.assertIn(Path(env['CARGO_HOME'])/'config',paths)
    def test_native_source_canonical(self):
        files=p.native_sources();self.assertEqual(set(files),{'Cargo.toml','Cargo.lock','lib.rs','support_hylix/counting.rs'})
        self.assertEqual(files['lib.rs'].count(b'#[test]'),5)
    def test_native_environment_ignores_unused_toolchain(self):
        # The environment contract uses a prepared-worktree/tool boundary.
        # Keep this synthetic test independent of the checkout's Git layout
        # and any real compiler or preprovisioned Cargo cache.
        private=Path(self.temp.name)/'native-environment'
        (private/'product-cargo-home').mkdir(parents=True)
        tools={name:private/'compiler/bin'/name for name in ('rustc','rustdoc','cargo')}
        with patch.object(p,'native_tools',return_value=(tools,private,private/'rustup')),patch.object(p.creusot,'TEMP',private):
            expected=p.native_environment(self.output)
            with patch.dict(os.environ,{'RUSTUP_TOOLCHAIN':'poison','LD_PRELOAD':'poison','CARGO_BUILD_TARGET':'poison'}):self.assertEqual(expected,p.native_environment(self.output))
        self.assertNotIn('RUSTUP_TOOLCHAIN',expected);self.assertEqual(expected['CARGO_BUILD_FINGERPRINT'],'content')


if __name__=='__main__':unittest.main()
