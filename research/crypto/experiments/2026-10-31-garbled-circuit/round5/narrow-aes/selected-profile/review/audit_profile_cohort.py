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
P.add_argument('--historical-reference',type=Path)
P.add_argument('--expected-populations',type=int,default=91)
P.add_argument('--aes-method',choices=['probe_aes','probe_aes32'],default='probe_aes')
P.add_argument('--expected-secret-batch-cases',type=int,default=68)
P.add_argument('--structural',action='store_true')
P.add_argument('--out',type=Path,required=True)
a=P.parse_args();a.root=a.root.resolve();a.run=a.run.resolve();directory=a.run/a.results
helper=a.root/'crypto/research/experiments/2026-10-31-garbled-circuit/review/audit_round2.py'
spec=importlib.util.spec_from_file_location('gc_round2_evidence_helpers',helper)
h=importlib.util.module_from_spec(spec);spec.loader.exec_module(h);h.ROOT=a.root;h.NOBLE=a.root/'tests/pocketic/node_modules/@noble/hashes/blake3.js'
def audit_profile(row,native,results,reference):
 assert results['gc_suite_id']==reference['suite_id']
 profiles=[{'gc_suite_compatible':False,'profile_id':name,'key_context':context} for name,context in zip(h.PROFILE_IDS,h.PROFILE_CONTEXTS)]
 assert results['standalone_profiles']==reference['standalone_profiles']==profiles
 if 'profile_id' in native:
  assert row['profile_id']==native['profile_id'] and row['suite_id'] is None and row['suite_name'] is None
  assert row['gc_suite_compatible'] is False
  if row['profile_id'] in h.PROFILE_IDS:
   index=h.PROFILE_IDS.index(row['profile_id'])
   assert row['key_context']==native['key_context']==h.PROFILE_CONTEXTS[index]
   assert row['scenario']=='application-prg'
  else:
   assert row['profile_id']==h.AES32_PROFILE and row['key_context'] is None and row['scenario']=='aes128-general-key'
 else:
  assert row['suite_id']==row['profile_id']==reference['suite_id'] and row['gc_suite_compatible'] is True and row['key_context'] is None
 ordinary_scope='Counter0 body includes per-query temporary stream/helper drops; retained-output checks, checksum and retained-owner drops follow the counter. Whole-message cost remains authoritative.'
 batch_scope='Counter0 body includes exactly one Session::fill_secrets call for the actual independent query domains, output writes and all helper drops. Scalar fallback loops ordinary streams; SIMD batches queries. Retained-output verification and checksums follow the counter; whole-message cost remains authoritative.'
 gc_batch_scope='Counter0 body includes exactly one frozen-BLAKE3 PrgSession::fill_secrets call for the actual independent query domains, output writes and batch scratch cleanup. Cold per-query Prg::new byte verification and checksums are staged or follow the counter; whole-message cost remains authoritative.'
 case=row['benchmark'].removesuffix('.empty-harness')
 assert row['raw_cost_scope']==(gc_batch_scope if case=='prg-batch-secret32' else batch_scope if case.endswith('.batch-secret32') else ordinary_scope)

# Preserve every primary ledger/hash check, explicitly admitting diagnostic
# profiles only when the trace records that same request mode.
import inspect
profile_trace_code=inspect.getsource(h.audit_traces)
assert profile_trace_code.count('assert receipt["profile"] is False')==1
profile_trace_code=profile_trace_code.replace('assert receipt["profile"] is False','assert isinstance(receipt["profile"],bool)')
assert profile_trace_code.count('assert "instruction_profile" not in e')==1
profile_trace_code=profile_trace_code.replace('assert "instruction_profile" not in e','assert ("instruction_profile" in e)==receipt["profile"]')
profile_trace_code=profile_trace_code.replace('flags["profile_false"] += 1','flags["profile_true" if receipt["profile"] else "profile_false"] += 1')
exec(profile_trace_code,h.__dict__)
features=sorted(a.features.split(','));assert ('instrumentation' in features)==a.structural
artifact,archive=h.audit_artifact(a.run,a.results,features)
session=h.audit_session(directory)
traces,trace_summary=h.audit_traces(directory,artifact['wasm_sha256'])
reference_bytes=a.reference.read_bytes();reference=json.loads(reference_bytes);rr=h.read(a.reference_receipt)
assert h.sha(reference_bytes)==rr['reference_sha256']
assert rr['portable_aes'] and '--cfg aes_force_soft' in rr['rustflags']
assert rr['sdk_commit']=='d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b'
assert reference['schema']=='gc-gate-only-native-reference-v1' and reference['instrumentation'] is False
assert reference['native_exhaustive_pairs']==65536
# Fresh portable native reference is independently checked against retained history.
assert h.sha(Path('/dev/shm/gc-aes-four-review-20261031/actual/verified-native-reference-binary').read_bytes())==rr['binary_sha256']
historical_scope=None
if a.historical_reference:
 prior=h.read(a.historical_reference)
 assert reference['rows'][:len(prior['rows'])]==prior['rows']
 assert reference['secret_batch_probe']['cases'][:len(prior['secret_batch_probe']['cases'])]==prior['secret_batch_probe']['cases']
 assert reference['secret_batch_probe']['expected'][:len(prior['secret_batch_probe']['expected'])]==prior['secret_batch_probe']['expected']
 assert {k:v for k,v in reference.items() if k not in ['rows','secret_batch_probe']}=={k:v for k,v in prior.items() if k not in ['rows','secret_batch_probe']}
 historical_scope={'reference':str(a.historical_reference),'sha256':h.sha(a.historical_reference.read_bytes()),'unchanged_rows':len(prior['rows']),'unchanged_secret_batch_cases':len(prior['secret_batch_probe']['cases']),'all_other_fields_unchanged':True}
 # New batch populations retain the old exact independent-stream transcript.
 for item in reference['rows'][len(prior['rows']):]:
  assert item['case_id']=='prg-batch-secret32'
  old=next(x for x in prior['rows'] if x['case_id']=='prg-secret32' and x['batch']==item['batch'])
  assert {k:v for k,v in item.items() if k!='case_id'}=={k:v for k,v in old.items() if k!='case_id'}
host=h.read(directory/'host-receipt.json')
assert host['pocket_ic_sha256']==h.PINNED_PIC
assert host['reference']['sha256']==h.sha(reference_bytes)
assert host['reference']['receipt']==rr
assert host['source']['sdk_commit']==rr['sdk_commit']
assert str(reference['seed'])==host['options']['seed']
reviewed=[];reviewed_host=[]
host_map={item['path']:item for item in host['source']['files'].values()}
if a.source_review:
 review=h.read(a.source_review)
 for item in review['source_files']:
  if item['path'] in archive:
   saved=archive[item['path']]
   assert saved['sha256']==item['sha256'] and saved['bytes']==item['bytes'],item['path']
   reviewed.append(item['path'])
  else:
   # Host runner/matrix code is a separate owner, not a compiler input.
   # Require its exact host receipt and preserve its bytes in this audit.
   saved=host_map[item['path']]
   assert saved['sha256']==item['sha256'] and saved['bytes']==item['bytes'],item['path']
   data=Path(item['path']).read_bytes()
   assert h.sha(data)==item['sha256'] and len(data)==item['bytes']
   reviewed_host.append({**item,'contents_base64':base64.b64encode(data).decode(),'scope':'Exact reviewed host source matches host receipt; not a compiler source input.'})
r=h.read(directory/'results.json');plan=h.read(directory/'plan.json');correct=h.read(directory/'correctness.json')
assert r['status']=='PASS' and sorted(r.get('profiled_cases',[]))==['eq8-evaluate-gate-only']
assert plan['public_fixture_seed']==str(reference['seed'])
assert correct['native_reference_sha256']==h.sha(reference_bytes)
expected={(x['case_id'],x['batch'],x['prg_bytes']):x for x in reference['rows']}
planned={(x['case_id'],x['batch'],x['prg_bytes']):x for x in plan['measured']}
assert len(planned)==len(plan['measured'])==a.expected_populations and set(planned)<=set(expected)
if a.structural:
 assert r['rows']==[] and r['instrumented'] is True
 rows=[];measured=[];blocked=[];bodies={};differences=[];covered=set();checksum_items=0
else:
 rows=r['rows'];assert [json.loads(s) for s in (directory/'rows.jsonl').read_text().splitlines()]==rows
 measured=[x for x in rows if x['status']=='MEASURED'];blocked=[x for x in rows if x['status']=='BLOCKED']
 assert len(measured)==2*len(planned) and len(blocked)==len(plan['blocked'])==52
 assert len(rows)==len(measured)+len(blocked) and len(r['details'])==len(planned)
 seen=set();covered=set();checksum_items=0;differences=[];bodies={}
 for row in measured:
  control=row['benchmark'].endswith('.empty-harness');case=row['benchmark'].removesuffix('.empty-harness')
  key=(case,row['batch'],row['prg_bytes']);assert key in planned
  assert (key,control) not in seen;seen.add((key,control))
  audit_profile(row,expected[key],r,reference)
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
structural=probe['reply']['structural_counts']
if a.structural:
 if isinstance(structural,dict) and 'some' in structural:structural=structural['some']
 n=len(reference['probe']['pairs'])
 assert int(structural['alice_hashes'])==28*n and int(structural['bob_hashes'])==14*n
 for key in ['alice_ands','bob_ands']:assert int(structural[key])==7*n
 for key in ['alice_xors','bob_xors','alice_nots','bob_nots']:assert int(structural[key])==8*n
else:assert structural is None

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
# New API: complete query-range failures reject before all writes, and
# accepted output i equals ordinary stream(first+i,purpose)'s first32 bytes.
batch_cases=reference['secret_batch_probe']['cases'];batch_expected=reference['secret_batch_probe']['expected']
assert len(batch_cases)==len(batch_expected)==correct['secret_batch_bytewise_cases']==a.expected_secret_batch_cases
U=(1<<64)-1
# Independent Noble derives the entire frozen73-byte material for profile3.
gc_seed=h.fixture_bytes(int(reference['seed'])^0x53454544)
gc_records=[]
for c in batch_cases:
 if c['profile']==3 and (c['count']==0 or int(c['first_query'])+c['count']-1<=U):
  assert 0<=c['purpose']<=2
  gc_records.append({'first':c['first_query'],'purpose':c['purpose'],'count':c['count']})
b3_js="import{blake3}from'"+h.NOBLE.as_uri()+"';import{readFileSync}from'node:fs';const a=JSON.parse(readFileSync(0,'utf8'));const prefix=Buffer.from(a.prefix,'hex'),context=new TextEncoder().encode('p2p-gc-bench/v1/private-rng');process.stdout.write(JSON.stringify(a.records.map(c=>{const outputs=[];for(let i=0;i<c.count;i++){const suffix=Buffer.alloc(9);suffix.writeBigUInt64LE(BigInt(c.first)+BigInt(i));suffix[8]=c.purpose;outputs.push(Buffer.from(blake3(Buffer.concat([prefix,suffix]),{context,dkLen:32})));}return Buffer.concat(outputs).toString('hex');})))"
gc_values=iter(bytes.fromhex(x) for x in h.node_json(b3_js,{'prefix':(gc_seed+sid).hex(),'records':gc_records}))
for c,e in zip(batch_cases,batch_expected):
 assert isinstance(c['first_query'],str) and 0<=int(c['first_query'])<=U
 first=int(c['first_query']);n=c['count'];accept=n==0 or first+n-1<=U
 assert e['accepted']==accept and 0<=n<=128 and 0<=c['output_offset']<=31
 if accept:
  expected_bytes=next(gc_values) if c['profile']==3 else b''.join(h.chacha_bytes(keys[c['profile']],(first+i).to_bytes(8,'little')+bytes([c['purpose'],0,0,0]),0,32,[8,12,20][c['profile']]) for i in range(n))
 else:expected_bytes=bytes([0xa5])*(n*32)
 assert bytes(e['output'])==expected_bytes
seen_batch=[];batch_bytes=0;batch_rejections=0
for cohort in correct['secret_batch']:
 cap=cohort['capture'];h.compare_capture(cap,traces,'probe_secret_batch');covered.add(cap['endpoint']['tracePath'])
 records=cap['reply']['records'];assert len(records)==len(cohort['case_indices'])<=64
 cohort_bytes=0
 for i,actual in zip(cohort['case_indices'],records):
  expected_record=batch_expected[i];value=h.exact_bytes(actual['output'])
  assert value==bytes(expected_record['output']) and len(value)==batch_cases[i]['count']*32
  assert actual['accepted']==expected_record['accepted'] and actual['canaries_ok'] is True
  seen_batch.append(i);batch_bytes+=len(value);cohort_bytes+=len(value);batch_rejections+=not actual['accepted']
 assert cohort_bytes<=24*1024
assert next(gc_values,None) is None
assert seen_batch==list(range(len(batch_cases))) and batch_rejections==(12 if a.expected_secret_batch_cases==68 else 9)
assert len([c for c in batch_cases if c['profile']==3])==(17 if a.expected_secret_batch_cases==68 else 0)
for profile in range(4 if a.expected_secret_batch_cases==68 else 3):
 selected=[c for c in batch_cases if c['profile']==profile]
 assert {c['count'] for c in selected}>={0,1,2,3,4,5,7,8,9,15,16,17,128}
 assert any(int(c['first_query'])==U and c['count']==0 for c in selected)
 assert any(int(c['first_query'])==U and c['count']==1 for c in selected)
 assert any(int(c['first_query'])==(1<<32)-1 and c['count']==2 for c in selected)
# Performance populations compute identical independent-secret bytes. Batching
# changes invocation/retirement geometry, not profiles or denominators.
for key,row in bodies.items():
 if key[0]=='prg-batch-secret32' or key[0].endswith('.batch-secret32'):
  ordinary=('prg-secret32' if key[0]=='prg-batch-secret32' else key[0].replace('.batch-secret32','.secret32'),key[1],key[2]);assert ordinary in bodies
  assert row['profile_id']==bodies[ordinary]['profile_id']
  for sample in row['samples']:assert sample['reply']['checksums']==bodies[ordinary]['samples'][0]['reply']['checksums']

# Expanded unchanged-schema probe executes every changed generic narrow API.
aes_cases=reference['aes32_probe']['cases'];assert len(aes_cases)==32
assert 'aes-simd' in features
distinct=set()
for case in aes_cases:
 for i in range(8):
  block=bytes(case['input'][i%4][j] ^ (0 if i<4 else ((i*29+j)&255)) for j in range(16))
  distinct.add((bytes(case['key']),block))
assert len(distinct)==256 and len({x[0] for x in distinct})==32
aes_api_coverage={'keys':32,'distinct_key_input_pairs':len(distinct),'wide_encrypt_eight_blocks':256,'borrowed_encrypt_block_results':256,'in_place_encrypt_block_results':256,'borrowed_encrypt_two_results':256,'in_place_encrypt_two_results':256,'borrowed_encrypt_four_results':256,'in_place_encrypt_four_results':256,'total_checked_block_results':1792,'optional_narrow_algorithm_block_results':1536 if 'aes-narrow' in features else 0,'scope':'Source-pinned internal comparisons against AES32; repeated API executions cover256 distinct key/input pairs. Published32 AES case outputs separately match OpenSSL.'}
cap=correct['aes32'];h.compare_capture(cap,traces,a.aes_method);covered.add(cap['endpoint']['tracePath'])
aes=[h.exact_bytes(x) for x in cap['reply']['outputs']]
assert len(aes)==correct['aes32_bytewise_cases']==32 and aes==[bytes(x) for x in reference['aes32_probe']['expected']]
openssl=h.node_json("import{createCipheriv}from'node:crypto';import{readFileSync}from'node:fs';const a=JSON.parse(readFileSync(0,'utf8'));process.stdout.write(JSON.stringify({openssl:process.versions.openssl,outputs:a.map(x=>{const c=createCipheriv('aes-128-ecb',Buffer.from(x.key),null);c.setAutoPadding(false);return [...Buffer.concat([c.update(Buffer.from(x.input.slice(0,x.blocks).flat())),c.final()])];})}))",reference['aes32_probe']['cases'])
assert aes==[bytes(x) for x in openssl['outputs']]
assert aes[0].hex()=='69c4e0d86a7b0430d8cdb78070b4c55a'
noops=[] if a.structural else h.read(directory/'noop.json')
assert len(noops)==(0 if a.structural else 2)
for cap in noops:h.compare_capture(cap,traces,'noop');covered.add(cap['endpoint']['tracePath'])
assert covered==set(traces)
if not a.structural:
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
record={'schema':'gc-round5-diagnostic-profile-cohort-audit-v1','status':'PASS','kind':'diagnostic-profile-cohort','structural_counts':structural,'aes_generic_api_coverage':aes_api_coverage,'constant_time_execution_scope':'Optional aes-narrow assumes actual-engine hardware SIMD register-swizzle lowering. Source chain recorded separately; functional/metering audits do not prove universal host CT.','run':str(a.run),'results':a.results,'artifact':artifact,'session':session,'result_sha256':h.sha((directory/'results.json').read_bytes()),'helper_sha256':h.sha(helper.read_bytes()),'audit_utility_sha256':h.sha(Path(__file__).read_bytes()),'native_reference_sha256':h.sha(reference_bytes),'native_reference_scope':'Fresh portable native reference, receipt/binary hash checked; prior byte contract comparison recorded separately. Actual installed-target outputs anchored by independent Noble BLAKE3, Python ChaCha and OpenSSL AES.', 'historical_reference_comparison':historical_scope,'reviewed_sources_matched_in_archive':reviewed,'reviewed_host_sources':reviewed_host,'populations':{'body_rows':len(bodies),'harness_rows':len(measured)-len(bodies),'blocked_rows':len(blocked),'body_samples':2*len(bodies),'harness_samples':2*len(bodies),'setup_samples':4*len(bodies),'native_checksum_items_compared':checksum_items,'wasm_equality_pairs':1024,'xof_cases':64,'game_cases':len(cases),'game_bytes_compared':game_bytes,'game_rejections':reject,'aes_cases':32,'aes_probe_method':a.aes_method,'secret_batch_cases':len(batch_cases),'secret_batch_bytes_compared':batch_bytes,'secret_batch_rejections':batch_rejections,'python_chacha_kats':len(kat_rows),'independent_aes_openssl':openssl['openssl']},'traces':trace_summary,'dynamic_profile_ledger_count':trace_summary['flags'].get('profile_true',0),'sample_differences':differences,'xof':xof,'comparisons':comparisons,'scope':('Separate instrumented structural image: exact28/14 hashes,7 ANDs,8 XORs/NOTs per party verified in actual target replies. No primary performance rows.' if a.structural else 'All retained normal13 trace ledgers, sample checksums, immutable artifacts and exact reviewed source identity audited. No dynamic instruction profile or full-protocol OT claim.')}
assert trace_summary['flags'].get('profile_true')==1
trace_summary['scope']='Complete guest,page,cycle and scheduler ledgers; one separately validated diagnostic profile. No primary cost replacement.'
a.out.parent.mkdir(parents=True,exist_ok=True);a.out.write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps({'status':'PASS','out':str(a.out),'populations':record['populations'],'trace_count':trace_summary['trace_count'],'sample_differences':differences,'wasm_sha256':artifact['wasm_sha256']},indent=2))
