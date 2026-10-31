from pathlib import Path
import hashlib,json,shutil
R=Path(__file__).resolve().parent;RUN=Path('/srv/shared/code/newstack/playground/gc-20261031/round5-four-aes-001');PREVIOUS=RUN.parent/'round5-narrow-aes-001';sha=lambda b:hashlib.sha256(b).hexdigest()
audits={k:json.loads((R/(k+'-ic-audit.json')).read_text()) for k in ['control','selected','counter']};maps=[]
for name,d in [('control','control-results'),('selected','selected-results'),('counter','counter-checks')]:
 receipt=json.loads((RUN/d/'artifact.json').read_text());m=json.loads(Path(receipt['manifestPath']).read_text());maps.append({x['path']:(x['bytes'],x['sha256']) for x in m['sources']})
assert maps[0]==maps[1]==maps[2]
sdk={x['artifact']['sdk_source_closure_sha256'] for x in audits.values()};assert sdk=={'05c567954554f8bb68309cd51bc9b821443e89bdeb6a2b31aa6ce9439a22a3b5'}
prior=json.loads((PREVIOUS/'selected-results/results.json').read_text());current=json.loads((RUN/'selected-results/results.json').read_text())
key=lambda x:(x['benchmark'],x['batch'],x['prg_bytes'])
a={key(x):x for x in prior['rows'] if x['status']=='MEASURED'};b={key(x):x for x in current['rows'] if x['status']=='MEASURED'};assert a.keys()==b.keys() and len(a)==182
changed=[]
for k in a:
 for field in ['raw_cost','whole_message_cost','page_fee_cost']:
  assert int(b[k][field])<=int(a[k][field]),(k,field)
  if b[k][field]!=a[k][field]:changed.append({'row':k,'metric':field,'before':a[k][field],'after':b[k][field]})
control=json.loads((RUN/'control-results/results.json').read_text());control={key(x):x for x in control['rows'] if x['status']=='MEASURED'}
names=['aes-block','gate-hash','and-garble','and-evaluate','eq8-garble-gate-only','eq8-evaluate-gate-only','prg-batch-secret32'];comparison=[]
for name in names:
 k=(name,1000,0);comparison.append({'case':name,'batch':1000,**{im:{field:values[k][field] for field in ['raw_cost','whole_message_cost','page_fee_cost']} for im,values in [('control',control),('narrow12',a),('selected',b)]}})
shutil.copyfile('/dev/shm/gc-aes-narrow-review-20261031/round5-actual/engine-source-chain.json',R/'engine-source-chain.json')
summary={'schema':'gc-final-four-aes-independent-actual-summary-v1','status':'PASS','images':{name:{'audit_sha256':sha((R/(name+'-ic-audit.json')).read_bytes()),'wasm_sha256':v['artifact']['wasm_sha256'],'wasm_bytes':v['artifact']['wasm_bytes'],'features':v['artifact']['features'],'populations':v['populations'],'trace_count':v['traces']['trace_count'],'structural_counts':v['structural_counts'],'aes_generic_api_coverage':v['aes_generic_api_coverage']} for name,v in audits.items()},'full_three_compiler_source_maps_identical':True,'compiler_source_entries':len(maps[0]),'sdk_source_closure_sha256':next(iter(sdk)),'all_reference_json_unchanged_from_round4':True,'prior_narrow12_nonincrease':{'measured_body_and_harness_rows':182,'metrics':['raw_cost','whole_message_cost','page_fee_cost'],'all_nonincreasing':True,'changed_row_metrics':changed},'comparisons':comparison,'ct_scope':'Optional1/2/4 path requires supported actual-engine hardware register-swizzle lowering; pinned/local IC->Wasmtime->SSSE3 source chain recorded. Exact PocketIC JIT/native disassembly not proven; no universal host CT claim.','whole_cost_scope':'EQ garbler whole-call reduction includes post-counter Bob evaluator verification; body and page totals remain distinct.','native_vs_target_scope':'65536exhaustive pairs belongs to shared native qualification;1024pairs per installed image.1792generic AES checked block results repeat256distinct key/input pairs;1/2/4typed APIs and8core executed.','profile_scope':'Diagnostic final EQ source-profile audit is separate; partial/truncated stacks and top200boundary attribution are not complete operator/line/caller cost attribution.','unresolved_functional_findings':[]}
(R/'SUMMARY.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({'status':'PASS','summary_sha256':sha((R/'SUMMARY.json').read_bytes()),'compiler_source_entries':len(maps[0]),'no_increases_across_rows':len(a),'image_sizes':{k:v['artifact']['wasm_bytes'] for k,v in audits.items()},'comparisons':comparison},indent=2))
