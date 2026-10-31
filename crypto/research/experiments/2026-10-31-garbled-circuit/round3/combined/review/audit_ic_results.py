#!/usr/bin/env python3
"""Read-only IC result audit with explicit input paths; writes only --out."""
import argparse,base64,collections,csv,gzip,hashlib,importlib.util,json,sys
from pathlib import Path
sys.dont_write_bytecode=True
P=argparse.ArgumentParser()
P.add_argument('--root',type=Path,default=Path('/srv/shared/code/newstack'))
P.add_argument('--run',type=Path,required=True)
P.add_argument('--results',default='results')
P.add_argument('--reference',type=Path,required=True)
P.add_argument('--reference-receipt',type=Path,required=True)
P.add_argument('--features',required=True)
P.add_argument('--source-review',type=Path)
P.add_argument('--baseline',type=Path,action='append',default=[])
P.add_argument('--expected-populations',type=int,default=79)
P.add_argument('--out',type=Path,required=True)
a=P.parse_args();a.root=a.root.resolve();a.run=a.run.resolve();directory=a.run/a.results
helper=a.root/'crypto/research/experiments/2026-10-31-garbled-circuit/review/audit_round2.py'
spec=importlib.util.spec_from_file_location('gc_round2_evidence_helpers',helper)
h=importlib.util.module_from_spec(spec);spec.loader.exec_module(h);h.ROOT=a.root;h.NOBLE=a.root/'tests/pocketic/node_modules/@noble/hashes/blake3.js'
features=sorted(a.features.split(','));assert 'instrumentation' not in features
artifact,archive=h.audit_artifact(a.run,a.results,features)
session=h.audit_session(directory)
traces,trace_summary=h.audit_traces(directory,artifact['wasm_sha256'])
reference_bytes=a.reference.read_bytes();reference=json.loads(reference_bytes);rr=h.read(a.reference_receipt)
assert h.sha(reference_bytes)==rr['reference_sha256']
assert rr['portable_aes'] and '--cfg aes_force_soft' in rr['rustflags']
assert rr['sdk_commit']=='d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b'
assert reference['schema']=='gc-gate-only-native-reference-v1' and reference['instrumentation'] is False
assert reference['native_exhaustive_pairs']==65536
# Historical reference is intentionally a byte-contract control; do not claim
# that its old source receipt equals the newly built optimization source.
host=h.read(directory/'host-receipt.json')
assert host['pocket_ic_sha256']==h.PINNED_PIC
assert host['reference']['sha256']==h.sha(reference_bytes)
assert host['reference']['receipt']==rr
assert host['source']['sdk_commit']==rr['sdk_commit']
reviewed=[]
if a.source_review:
 review=h.read(a.source_review)
 for item in review['source_files']:
  saved=archive[item['path']]
  assert saved['sha256']==item['sha256'] and saved['bytes']==item['bytes'],item['path']
  reviewed.append(item['path'])
r=h.read(directory/'results.json');plan=h.read(directory/'plan.json');correct=h.read(directory/'correctness.json')
assert r['status']=='PASS' and r['profiled_cases']==[]
assert correct['native_reference_sha256']==h.sha(reference_bytes)
expected={(x['case_id'],x['batch'],x['prg_bytes']):x for x in reference['rows']}
planned={(x['case_id'],x['batch'],x['prg_bytes']):x for x in plan['measured']}
assert len(planned)==len(plan['measured'])==a.expected_populations and set(planned)<=set(expected)
rows=r['rows'];assert [json.loads(s) for s in (directory/'rows.jsonl').read_text().splitlines()]==rows
measured=[x for x in rows if x['status']=='MEASURED'];blocked=[x for x in rows if x['status']=='BLOCKED']
assert len(measured)==2*len(planned) and len(blocked)==len(plan['blocked'])==52
assert len(rows)==len(measured)+len(blocked) and len(r['details'])==len(planned)
seen=set();covered=set();checksum_items=0;differences=[];bodies={}
for row in measured:
 control=row['benchmark'].endswith('.empty-harness');case=row['benchmark'].removesuffix('.empty-harness')
 key=(case,row['batch'],row['prg_bytes']);assert key in planned
 assert (key,control) not in seen;seen.add((key,control))
 h.audit_profile(row,expected[key],r,reference)
 assert row['sample_count']==len(row['samples'])==2
 assert row['artifact_hash']==artifact['wasm_sha256'] and row['source_commit']==artifact['commit']
 assert sorted(row['artifact_features'])==features
 assert row['meter_unit']=='IC instructions' and row['runtime']=='PocketIC normal13; actual prepared wasm64 typed-root'
 for name in ['logical_ot_count','generated_ot_count','check_ot_count','base_ot_count']:assert row[name]==0
 for name in ['sent_payload_bytes','received_payload_bytes','sent_framing_bytes','received_framing_bytes','rounds','peak_heap_bytes','wall_time_median_ns','wall_time_p95_ns']:assert row[name] is None
 for sample in row['samples']:
  h.compare_capture(sample,traces,'run');covered.add(sample['endpoint']['tracePath'])
  q=sample['reply'];assert q['control']==control and q['batch']==row['batch']
  assert q['checked_outputs']==(0 if control else row['batch']) and len(q['checksums'])==row['batch']
  if not control:
   assert q['checksum']==expected[key]['checksum'] and q['checksums']==expected[key]['checksums'];checksum_items+=len(q['checksums'])
  assert sum(int(q[k]) for k in ['prelude_instructions','body_instructions','check_instructions'])<=int(sample['endpoint']['instructions'])
  assert int(sample['wasm_pages'])*65536==int(sample['heap_capacity_bytes'])
 assert row['raw_cost']==h.middle(s['reply']['body_instructions'] for s in row['samples'])
 assert row['whole_message_cost']==h.middle(s['endpoint']['instructions'] for s in row['samples'])
 assert row['page_fee_cost']==h.middle(s['endpoint']['pageAccessInstructions'] for s in row['samples'])
 assert row['cost_per_operation']=={'numerator':row['raw_cost'],'denominator':str(row['batch'])}
 assert row['whole_message_cost_per_operation']=={'numerator':row['whole_message_cost'],'denominator':str(row['batch'])}
 if row['scenario']=='aes128-general-key':
  width={'aes32-block':1,'aes32-pair':2,'aes32-four':4}[case]
  assert row['blocks_per_invocation']==width and row['logical_block_count']==width*row['batch']
  assert row['cost_per_block']=={'numerator':row['raw_cost'],'denominator':str(width*row['batch'])}
 if row['scenario'] in ['equality8-gate-only','application-prg']:
  assert row['query_count']==row['batch'] and row['cost_per_query']==row['cost_per_operation']
  if row['scenario']=='equality8-gate-only':
   assert row['logical_garbling_bytes']==(None if control else 352*row['batch'])
   assert row['logical_return_label_bytes']==(None if control else 16*row['batch'])
 else:assert row['query_count']==0 and row['cost_per_query'] is None
 if control:assert row['harness_cost'] is None and row['adjusted_cost'] is None
 else:
  ctl=next(x for x in measured if x['benchmark']==case+'.empty-harness' and (x['batch'],x['prg_bytes'])==key[1:])
  assert row['harness_cost']==ctl['raw_cost'] and int(row['adjusted_cost'])==int(row['raw_cost'])-int(ctl['raw_cost'])
  bodies[key]=row
 dif={k:[s['endpoint'][k] for s in row['samples']] for k in ['instructions','pageAccessInstructions']}
 dif.update({k:[s['reply'][k] for s in row['samples']] for k in ['prelude_instructions','body_instructions','check_instructions']})
 dif={k:v for k,v in dif.items() if v[0]!=v[1]}
 if dif:
  # The only admitted sample difference is the verified one-byte request
  # varint transition; no body/page/prelude/check variance is hidden.
  assert set(dif)=={'instructions'} and abs(int(dif['instructions'][0])-int(dif['instructions'][1]))==45
  assert sorted(s['benchmark_request_bytes'] for s in row['samples'])==[2,3]
  differences.append({'key':key,'control':control,'difference':dif,'explanation':'Fixture request varint byte transition; retained body/page/prelude/check match.'})
assert len(bodies)==len(planned) and checksum_items==2*sum(x[1] for x in planned)
for detail in r['details']:
 assert len(detail['staging'])==4
 ids=set()
 for cap in detail['staging']:
  h.compare_capture(cap,traces,'setup');covered.add(cap['endpoint']['tracePath']);ids.add(cap['reply']['fixture_id'])
 assert len(ids)==4
for row in blocked:
 assert row['sample_count']==0
 for name in ['raw_cost','harness_cost','adjusted_cost','cost_per_query','generated_ot_count','check_ot_count','base_ot_count','sent_payload_bytes','received_payload_bytes','sent_framing_bytes','received_framing_bytes','rounds','wasm_pages','peak_heap_bytes','wall_time_median_ns','wall_time_p95_ns']:assert row[name] is None
assert correct['native_exhaustive_pairs']==65536 and correct['wasm_bounded_pairs']==1024
probe=correct['probe'];h.compare_capture(probe,traces,'probe_equality');covered.add(probe['endpoint']['tracePath'])
assert probe['reply']['answers']==reference['probe']['answers']==[x['alice']==x['bob'] for x in reference['probe']['pairs']]
assert probe['reply']['label_checksums']==reference['probe']['label_checksums']
xof=h.audit_xof(correct,reference,traces)
for c in correct['xof']:covered.add(c['capture']['endpoint']['tracePath'])
# Independently anchor game reference using JS BLAKE3 + Python ChaCha.
master=h.fixture_bytes(int(reference['seed'])^0x47414d455f505247)
sid=h.fixture_bytes(int(reference['seed'])^0x47435f42454e4348)
js="import{blake3}from'"+h.NOBLE.as_uri()+"';import{readFileSync}from'node:fs';const a=JSON.parse(readFileSync(0,'utf8'));process.stdout.write(JSON.stringify(a.contexts.map(context=>Buffer.from(blake3(Buffer.from(a.material,'hex'),{context:new TextEncoder().encode(context),dkLen:32})).toString('hex'))))"
keys=[bytes.fromhex(k) for k in h.node_json(js,{'contexts':h.PROFILE_CONTEXTS,'material':(master+sid).hex()})]
assert len(set(keys))==3
kat_path=a.root/'crypto/algo/prg/fixtures/ietf-vectors.tsv'
assert h.sha(kat_path.read_bytes())=='86068e190fbe3bb9e124bf079c672b2624ae4fee600bd5ff77dcaa924cc521b8'
kat_rows=list(csv.DictReader(kat_path.open(),delimiter='\t'));assert len(kat_rows)==88
for kat in kat_rows:
 value=h.chacha_bytes(bytes.fromhex(kat['key_hex']),bytes.fromhex(kat['nonce_hex']),int(kat['position_decimal']),len(kat['keystream_hex'])//2,int(kat['rounds']))
 assert value.hex()==kat['keystream_hex']
cases=reference['game_prg_probe']['cases'];wanted=reference['game_prg_probe']['expected']
assert len(cases)==len(wanted)==correct['game_prg_bytewise_cases']
for c,e in zip(cases,wanted):
 pos=int(c['position']);n=c['output_len'];accept=pos+n<=h.MAX_GAME_BYTES
 assert e['accepted']==accept and int(e['end_position'])==(pos+n if accept else pos)
 nonce=int(c['query']).to_bytes(8,'little')+bytes([c['purpose'],0,0,0])
 value=h.chacha_bytes(keys[c['profile']],nonce,pos,n,[8,12,20][c['profile']]) if accept else bytes([0xa5])*n
 assert value==bytes(e['output'])
seen_game=[];game_bytes=0;reject=0
for cohort in correct['game']:
 cap=cohort['capture'];h.compare_capture(cap,traces,'probe_game_prg');covered.add(cap['endpoint']['tracePath'])
 assert len(cap['reply']['records'])==len(cohort['case_indices'])
 for i,actual in zip(cohort['case_indices'],cap['reply']['records']):
  expect=wanted[i];value=h.exact_bytes(actual['output'])
  assert value==bytes(expect['output']) and actual['accepted']==expect['accepted']
  assert int(actual['end_position'])==int(expect['end_position']) and actual['canaries_ok'] is True
  seen_game.append(i);game_bytes+=len(value);reject+=not actual['accepted']
assert seen_game==list(range(len(cases))) and reject==3
for profile in range(3):
 for pos,n in [(h.MAX_GAME_BYTES-257,257),(h.MAX_GAME_BYTES-256,256),(h.MAX_GAME_BYTES-64,64),(h.MAX_GAME_BYTES-1,1),(h.MAX_GAME_BYTES,0),(h.MAX_GAME_BYTES,1)]:
  assert any(c['profile']==profile and int(c['position'])==pos and c['output_len']==n for c in cases)
cap=correct['aes32'];h.compare_capture(cap,traces,'probe_aes32');covered.add(cap['endpoint']['tracePath'])
aes=[h.exact_bytes(x) for x in cap['reply']['outputs']]
assert len(aes)==correct['aes32_bytewise_cases']==32 and aes==[bytes(x) for x in reference['aes32_probe']['expected']]
openssl=h.node_json("import{createCipheriv}from'node:crypto';import{readFileSync}from'node:fs';const a=JSON.parse(readFileSync(0,'utf8'));process.stdout.write(JSON.stringify({openssl:process.versions.openssl,outputs:a.map(x=>{const c=createCipheriv('aes-128-ecb',Buffer.from(x.key),null);c.setAutoPadding(false);return [...Buffer.concat([c.update(Buffer.from(x.input.slice(0,x.blocks).flat())),c.final()])];})}))",reference['aes32_probe']['cases'])
assert aes==[bytes(x) for x in openssl['outputs']]
assert aes[0].hex()=='69c4e0d86a7b0430d8cdb78070b4c55a'
noops=h.read(directory/'noop.json');assert len(noops)==2
for cap in noops:h.compare_capture(cap,traces,'noop');covered.add(cap['endpoint']['tracePath'])
assert covered==set(traces)
csv.field_size_limit(10000000);table=list(csv.DictReader((directory/'results.csv').open()));assert len(table)==len(rows)
for observed,wanted in zip(table,rows):
 for k,v in wanted.items():
  field=observed[k]
  if v is None:assert field==''
  elif isinstance(v,(dict,list)):assert json.loads(field)==v
  elif isinstance(v,bool):assert field==str(v).lower()
  else:assert field==str(v)
comparisons=[]
for bp in a.baseline:
 old=h.read(bp);assert old['gc_suite_id']==r['gc_suite_id'] and old['standalone_profiles']==r['standalone_profiles']
 for prior in old['rows']:
  key=(prior['benchmark'],prior.get('batch'),prior.get('prg_bytes'))
  if prior['status']!='MEASURED' or key not in bodies:continue
  now=bodies[key]
  assert prior['runtime']==now['runtime'] and prior['meter_unit']==now['meter_unit']
  assert prior['profile_id']==now['profile_id'] and prior['key_context']==now['key_context']
  assert prior['query_count']==now['query_count'] and prior['logical_block_count']==now['logical_block_count']
  assert all(s['reply']['checksums']==now['samples'][0]['reply']['checksums'] for s in prior['samples'])
  comparisons.append({'baseline':str(bp),'key':key,'baseline_features':prior['artifact_features'],'candidate_features':now['artifact_features'],**{k:{'before':prior[k],'after':now[k],'delta':str(int(now[k])-int(prior[k]))} for k in ['raw_cost','whole_message_cost','page_fee_cost']}})
record={'schema':'gc-r3-independent-ic-audit-v1','status':'PASS','run':str(a.run),'results':a.results,'artifact':artifact,'session':session,'result_sha256':h.sha((directory/'results.json').read_bytes()),'helper_sha256':h.sha(helper.read_bytes()),'native_reference_sha256':h.sha(reference_bytes),'native_reference_scope':'Historical exact-byte control, not source-equivalent rebuilt code or a fresh native run. Actual installed target checksums and independent game-byte oracle checked.','reviewed_sources_matched_in_archive':reviewed,'populations':{'body_rows':len(bodies),'harness_rows':len(measured)-len(bodies),'blocked_rows':len(blocked),'body_samples':2*len(bodies),'harness_samples':2*len(bodies),'setup_samples':4*len(bodies),'native_checksum_items_compared':checksum_items,'wasm_equality_pairs':1024,'xof_cases':64,'game_cases':len(cases),'game_bytes_compared':game_bytes,'game_rejections':reject,'aes_cases':32,'python_chacha_kats':len(kat_rows),'independent_aes_openssl':openssl['openssl']},'traces':trace_summary,'sample_differences':differences,'xof':xof,'comparisons':comparisons,'scope':'All retained normal13 trace ledgers, sample checksums, immutable artifacts and exact reviewed source identity audited. Logical paired-hash/gate counts are source/oracle facts; no dynamic instruction profile or full-protocol OT claim.'}
a.out.parent.mkdir(parents=True,exist_ok=True);a.out.write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps({'status':'PASS','out':str(a.out),'populations':record['populations'],'trace_count':trace_summary['trace_count'],'sample_differences':differences,'wasm_sha256':artifact['wasm_sha256']},indent=2))
