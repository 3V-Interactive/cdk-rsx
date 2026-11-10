"""Admission checks use synthetic reports; these are not formal proof evidence."""
from pathlib import Path
from unittest.mock import patch
import copy,json,tempfile,unittest
import ashroot_schema_integrity as subject
class Admission(unittest.TestCase):
 def setUp(self):
  self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES));self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS));subject.register()
 def report(self,suite):
  checks=[o.check() for rows in subject.obligations(suite).values() for o in rows];negative=suite=='negative'
  if negative:next(c for c in checks if subject.NEGATIVE in c['description'])['status']='Failure'
  return {'tools':{'kani':subject.kani.PIN['version'],'rustc':subject.kani.PIN['rustc_version'],'cbmc':subject.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':subject.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,'successful':int(not negative),'failed':int(negative)},'results':[{'harness_id':subject.SUITES[suite],'status':'Failure' if negative else 'Success','checks':checks}]}}
 def test_actual_producer_source_and_inert_erasure(self):
  files,fragments=subject.canonical();index=files['index.rs'].decode();protocol=files['protocol.rs'].decode()
  for marker in ('rebuild','validate_table','Head::incoming','Children::incoming','End::incoming','flatten_indexes','List::METADATA','OrganizationTail::incoming','CountryTail::visit_references'):self.assertIn(marker,fragments)
  for token in ('let visited = Row::visit_rows','if visited != count','Indexes::prepare','Indexes::commit','All::exists','Middle::incoming','EmptyHead::<2>::incoming'):self.assertIn(token,protocol)
  self.assertIn('index - 1',index);self.assertIn('flatten_indexes::<3>(Chain::META)',index)
  self.assertNotIn('type_id',files['context.rs'].decode());self.assertNotIn('TypeId',index)
  for name,path in subject.SOURCES.items():self.assertEqual(files['original/'+name],path.read_bytes())
  erased=[r for r in json.loads(files['specialization.json']) if 'type_id:' in r['old']];self.assertEqual(len(erased),3);self.assertTrue(all(r['new']=='' for r in erased))
 def test_inert_erasure_refuses_new_runtime_type_identity_read(self):
  original=subject.SOURCES['migration.rs'].read_text();selected=subject.complete_item(original,'fn validate_table<D, S, W>(')
  modified=selected.replace('let count = S::Row::len(&state.rows);','let count = S::Row::len(&state.rows); let _ = S::Indexes::METADATA[1].target.unwrap().type_id;')
  with tempfile.TemporaryDirectory() as d:
   path=Path(d)/'migration.rs';path.write_text(original.replace(selected,modified))
   with patch.dict(subject.SOURCES,{'migration.rs':path}),self.assertRaisesRegex(RuntimeError,'erased type identity read'):subject.canonical()
 def test_every_obligation_and_cover_is_required(self):
  for suite in subject.SUITES:
   report=self.report(suite);subject.validate(report,suite,int(suite=='negative'))
   checks=report['verification_results']['results'][0]['checks']
   for i in range(len(checks)):
    for failure in ('missing','unknown','unreachable'):
     changed=copy.deepcopy(report)
     if failure=='missing':changed['verification_results']['results'][0]['checks'].pop(i)
     else:changed['verification_results']['results'][0]['checks'][i]['status']='Unknown' if failure=='unknown' else 'Unreachable'
     with self.assertRaises(RuntimeError):subject.validate(changed,suite,int(suite=='negative'))
 def test_negative_requires_exact_single_failure_location(self):
  for drift in ('location','extra','wrong-exit'):
   report=self.report('negative');code=1
   if drift=='location':next(c for c in report['verification_results']['results'][0]['checks'] if c['status']=='Failure')['location']['column']='999'
   if drift=='extra':report['verification_results']['results'][0]['checks'].append({'category':'pointer','status':'Failure','description':'other'})
   if drift=='wrong-exit':code=0
   with self.assertRaises(RuntimeError):subject.validate(report,'negative',code)
 def test_same_bytes_symlink_extra_source_and_changed_recursive_body_refused(self):
  for kind in ('symlink','extra','changed'):
   with self.subTest(kind=kind),tempfile.TemporaryDirectory() as d:
    out=Path(d);subject.stage(out);subject.verify_stage(out);p=out/'index.rs'
    if kind=='symlink':other=out/'copy';p.rename(other);p.symlink_to(other)
    if kind=='extra':(out/'unexpected.rs').write_text('fn replacement(){}')
    if kind=='changed':p.write_bytes(p.read_bytes().replace(b'index - 1',b'index'))
    with self.assertRaises(RuntimeError):subject.verify_stage(out)
 def test_all_authored_support_pins_and_complete_population_checked(self):
  original=subject.manifest()
  with tempfile.TemporaryDirectory() as d:
   manifest=Path(d)/'pins.toml';text=subject.MANIFEST.read_text();key=original['files']['ashroot-schema-integrity/contracts.rs'];manifest.write_text(text.replace(key,'0'*64))
   with patch.object(subject,'MANIFEST',manifest),self.assertRaisesRegex(RuntimeError,'support pin'):subject.manifest()
  self.assertEqual(set(original['files']),{'ashroot-schema-integrity/'+p.name for p in subject.PROOFS.glob('*.rs')})
 def test_dirty_checkout_refused_before_tools(self):
  with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty')),patch.object(subject.kani.kani_install,'capture') as capture:
   with self.assertRaisesRegex(RuntimeError,'dirty'):subject.run('rebuild')
   capture.assert_not_called()
 def test_fixed_environment_safety_and_native_population(self):
  installed={'KANI_HOME':'/fixture/kani','RUSTUP_HOME':'/fixture/rustup','RUSTUP_AUTO_INSTALL':'0',
   'RUSTC':'/fixture/kani/bin/rustc','CARGO':'/fixture/kani/bin/cargo','RUSTUP_TOOLCHAIN':subject.kani.PIN['rust_toolchain'],
   'PYTHONDONTWRITEBYTECODE':'1','LD_PRELOAD':'hostile.so','RUSTFLAGS':'hostile compiler flags'}
  with tempfile.TemporaryDirectory() as d,patch.object(subject.kani,'environment',return_value=installed):
   out=Path(d);env=subject.environment(out);argv=subject.command(out,'reverse')
   self.assertEqual(env['RUSTUP_AUTO_INSTALL'],'0');self.assertEqual(env['CARGO_NET_OFFLINE'],'true');self.assertNotIn('LD_PRELOAD',env)
   for flag in ('--no-unwinding-checks','--no-assertions','--no-pointer-checks','--no-overflow-checks'):self.assertNotIn(flag,argv)
   self.assertEqual(argv[argv.index('--harness-timeout')+1],'90s')
   self.assertEqual(len(subject.NATIVE_CASES),6)
   source=(subject.ASH/'tests/migrations.rs').read_text()
   for name in subject.NATIVE_CASES:self.assertEqual(source.count('fn '+name+'('),1)
if __name__=='__main__':unittest.main()
