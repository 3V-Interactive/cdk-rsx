from pathlib import Path
src=Path('/dev/shm/gc-ot-ic-r3-20261031/final-source-review/audit_ic_results.py').read_text()
def replace(old,new):
 global src
 assert src.count(old)==1, old[:90]
 src=src.replace(old,new)
replace("P.add_argument('--baseline',type=Path,action='append',default=[])","P.add_argument('--baseline',type=Path,action='append',default=[])\nP.add_argument('--historical-reference',type=Path)")
replace("default=88)","default=91)")
replace("default=51)","default=68)")
replace(" is_batch=row['benchmark'].removesuffix('.empty-harness').endswith('.batch-secret32')\n assert row['raw_cost_scope']==(batch_scope if is_batch else ordinary_scope)"," gc_batch_scope='Counter0 body includes exactly one frozen-BLAKE3 PrgSession::fill_secrets call for the actual independent query domains, output writes and batch scratch cleanup. Cold per-query Prg::new byte verification and checksums are staged or follow the counter; whole-message cost remains authoritative.'\n case=row['benchmark'].removesuffix('.empty-harness')\n assert row['raw_cost_scope']==(gc_batch_scope if case=='prg-batch-secret32' else batch_scope if case.endswith('.batch-secret32') else ordinary_scope)")
replace("# Historical reference is intentionally a byte-contract control; do not claim\n# that its old source receipt equals the newly built optimization source.","""# Fresh portable native reference is independently checked against retained history.
assert h.sha(Path(rr['binary']).read_bytes())==rr['binary_sha256']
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
  assert {k:v for k,v in item.items() if k!='case_id'}=={k:v for k,v in old.items() if k!='case_id'}""")
replace("U=(1<<64)-1\nfor c,e in zip(batch_cases,batch_expected):", """U=(1<<64)-1
# Independent Noble derives the entire frozen73-byte material for profile3.
gc_seed=h.fixture_bytes(int(reference['seed'])^0x53454544)
gc_records=[]
for c in batch_cases:
 if c['profile']==3 and (c['count']==0 or int(c['first_query'])+c['count']-1<=U):
  assert 0<=c['purpose']<=2
  gc_records.append({'first':c['first_query'],'purpose':c['purpose'],'count':c['count']})
b3_js=\"import{blake3}from'\"+h.NOBLE.as_uri()+\"';import{readFileSync}from'node:fs';const a=JSON.parse(readFileSync(0,'utf8'));const prefix=Buffer.from(a.prefix,'hex'),context=new TextEncoder().encode('p2p-gc-bench/v1/private-rng');process.stdout.write(JSON.stringify(a.records.map(c=>{const outputs=[];for(let i=0;i<c.count;i++){const suffix=Buffer.alloc(9);suffix.writeBigUInt64LE(BigInt(c.first)+BigInt(i));suffix[8]=c.purpose;outputs.push(Buffer.from(blake3(Buffer.concat([prefix,suffix]),{context,dkLen:32})));}return Buffer.concat(outputs).toString('hex');})))\"
gc_values=iter(bytes.fromhex(x) for x in h.node_json(b3_js,{'prefix':(gc_seed+sid).hex(),'records':gc_records}))
for c,e in zip(batch_cases,batch_expected):""")
replace("  expected_bytes=b''.join(h.chacha_bytes(keys[c['profile']],(first+i).to_bytes(8,'little')+bytes([c['purpose'],0,0,0]),0,32,[8,12,20][c['profile']]) for i in range(n))", "  expected_bytes=next(gc_values) if c['profile']==3 else b''.join(h.chacha_bytes(keys[c['profile']],(first+i).to_bytes(8,'little')+bytes([c['purpose'],0,0,0]),0,32,[8,12,20][c['profile']]) for i in range(n))")
replace("assert seen_batch==list(range(len(batch_cases))) and batch_rejections==9\nfor profile in range(3):", "assert next(gc_values,None) is None\nassert seen_batch==list(range(len(batch_cases))) and batch_rejections==(12 if a.expected_secret_batch_cases==68 else 9)\nassert len([c for c in batch_cases if c['profile']==3])==(17 if a.expected_secret_batch_cases==68 else 0)\nfor profile in range(4 if a.expected_secret_batch_cases==68 else 3):")
replace(" if key[0].endswith('.batch-secret32'):\n  ordinary=(key[0].replace('.batch-secret32','.secret32'),key[1],key[2]);assert ordinary in bodies", " if key[0]=='prg-batch-secret32' or key[0].endswith('.batch-secret32'):\n  ordinary=('prg-secret32' if key[0]=='prg-batch-secret32' else key[0].replace('.batch-secret32','.secret32'),key[1],key[2]);assert ordinary in bodies")
replace("'schema':'gc-r3-final-independent-ic-audit-v1'", "'schema':'gc-r4-query-batch-independent-ic-audit-v1'")
replace("'native_reference_scope':'Historical exact-byte control, not source-equivalent rebuilt code or a fresh native run. Actual installed target checksums and independent game-byte oracle checked.'", "'native_reference_scope':'Fresh portable native reference, receipt/binary hash checked; prior byte contract comparison recorded separately. Actual installed-target outputs anchored by independent Noble BLAKE3, Python ChaCha and OpenSSL AES.', 'historical_reference_comparison':historical_scope")
Path('/dev/shm/gc-blake3-query-review-20261031/audit_ic_results.py').write_text(src)
print('Prepared read-only round4 audit utility')
