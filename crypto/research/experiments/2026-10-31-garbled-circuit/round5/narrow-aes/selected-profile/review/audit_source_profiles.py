from pathlib import Path
import base64,collections,concurrent.futures,gzip,hashlib,json,os,subprocess
R=Path(__file__).resolve().parent;RUN=Path('/srv/shared/code/newstack/playground/gc-20261031/round5-four-aes-001');D=RUN/'selected-profile';ROOT=Path('/srv/shared/code/newstack');sha=lambda b:hashlib.sha256(b).hexdigest()
cohort=json.loads((R/'cohort-audit.json').read_text());assert cohort['status']=='PASS' and cohort['dynamic_profile_ledger_count']==1
artifact=json.loads((D/'artifact.json').read_text());manifest_path=Path(artifact['manifestPath']);manifest=json.loads(manifest_path.read_text());tool=ROOT/'cdk-rsx/ver1/tools/wasm-symbolize.py'
primary=json.loads((RUN/'selected-results/results.json').read_text());diagnostic=json.loads((D/'results.json').read_text())
# Diagnostic samples use the identical prepared image and retain primary costs.
primary_rows={(x['benchmark'],x.get('batch'),x.get('prg_bytes')):x for x in primary['rows'] if x['status']=='MEASURED'}
request_varint_differences=[]
for row in diagnostic['rows']:
 if row['status']=='MEASURED':
  old=primary_rows[(row['benchmark'],row['batch'],row['prg_bytes'])]
  assert (row['raw_cost'],row['page_fee_cost'])==(old['raw_cost'],old['page_fee_cost'])
  if row['whole_message_cost']!=old['whole_message_cost']:
   assert int(row['whole_message_cost'])==int(old['whole_message_cost'])-45
   assert {x['benchmark_request_bytes'] for x in row['samples']}=={2}
   assert {x['benchmark_request_bytes'] for x in old['samples']}=={3}
   for label in ['prelude_instructions','body_instructions','check_instructions']:
    assert {x['reply'][label] for x in row['samples']}=={x['reply'][label] for x in old['samples']}
   request_varint_differences.append({'benchmark':row['benchmark'],'batch':row['batch'],'whole_before':old['whole_message_cost'],'diagnostic_whole':row['whole_message_cost'],'delta':-45,'reason':'Earlier fixture IDs encode in2request bytes versus3in full primary cohort; raw body/page/prelude/check match.'})
(R/'tmp').mkdir(exist_ok=True)
labels=['g045-s0-body']
def check(label):
 tdir=D/'traces'/label;trace_path=tdir/'trace.json.gz';compressed=trace_path.read_bytes();raw=gzip.decompress(compressed);trace=json.loads(raw)
 assert len(trace['executions'])==1;e=trace['executions'][0];ip=e['instruction_profile'];ledger=ip['ledger']
 for k in ['truncated','page_details_truncated','module_origin_map_truncated','module_origin_map_unavailable']:assert ip[k] is False
 assert ledger['reconciled'] is True and int(ledger['unexplained_instructions'])==int(ledger['adjustment'])==0
 assert int(ledger['raw_instructions'])==int(ledger['reported_instructions'])==int(e['instructions'])
 assert sum(int(ledger[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(e['instructions'])
 assert sum(int(x['instructions']) for x in ip['blocks'])==int(ledger['static_instructions'])
 assert all(int(x['instructions'])==int(x['weight'])*int(x['hits']) for x in ip['blocks'])
 assert sum(int(x['instructions']) for x in ip['dynamic_charges'])==int(ledger['dynamic_instructions'])
 assert sum(int(x[k]) for x in ip['api_calls'] for k in ['base_instructions','byte_instructions','direct_instructions'])==int(ledger['api_instructions'])
 assert sum(int(x['instructions']) for x in ip['page_charges'])==int(ledger['heap_page_instructions'])
 assert sum(int(x['instructions']) for x in ip['rules'])==int(e['instructions'])
 flat=json.loads((D/(label+'.profile.json')).read_text());source=json.loads((D/(label+'.source.json')).read_text());symbolized=json.loads((D/(label+'.symbolization.json')).read_text())
 assert ip['stack_details_truncated'] is True and flat['stackDetailsTruncated'] is True and flat['stackAttribution']=='partial'
 assert flat['moduleHash']==source['installed_sha256']==manifest['wasmSha256']==artifact['wasmSha256']
 assert flat['sequence']==e['sequence_number'] and int(flat['instructions'])==int(e['instructions'])
 for k,v in [('blocks','blocks'),('dynamicCharges','dynamic_charges'),('apiCalls','api_calls'),('rules','rules'),('pageCharges','page_charges'),('ledger','ledger')]:assert flat[k]==ip[v]
 assert source['trace_sha256']==sha(compressed) and source['server_binary_hash']==cohort['session']['binary_sha256']
 assert source['analyzer_sha256']==sha(tool.read_bytes())
 assert source['recorded_blocks']==len(ip['blocks']) and source['symbolized_blocks']==len(source['blocks'])==200
 assert source['recorded_dynamic_sites']==len(source['dynamic_sites'])==len(ip['dynamic_charges'])
 assert symbolized['status']=='resolved' and symbolized['sourceCoverage']==source['source_coverage'] and symbolized['attribution']==source['source_attribution']
 for info in [source['symbolizer'],*source['physical_name_tools']]:assert sha(Path(info['path']).read_bytes())==info['sha256']
 env=os.environ.copy();env['TMPDIR']=str(R/'tmp');env['PYTHONDONTWRITEBYTECODE']='1'
 env['PATH']=':'.join([str(Path(info['path']).parent) for info in source['physical_name_tools']])+':'+env['PATH']
 output=R/(label+'.source-rerun.json')
 subprocess.run(['python3',str(tool),'--artifact',str(manifest_path),'--trace',str(trace_path),'--llvm-symbolizer',source['symbolizer']['path'],'--top-blocks','200','--output',str(output)],check=True,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 assert json.loads(output.read_text())==source,'Exact DWARF/origin/source reanalysis differs'
 matched=[]
 for block in source['blocks']:
  if any(frame.get('file','') and frame['file'].endswith('/simd128/narrow.rs') for point in block['source_points'] for frame in point['inline_frames']):
   matched.append({'function_index':block['function_index'],'body_offset':block['body_offset'],'hits':block['hits'],'instructions':block['instructions'],'frames':sorted({frame['function'] for point in block['source_points'] for frame in point['inline_frames'] if frame.get('function') and ('encrypt' in frame['function'])})})
 assert matched,'No executed block has narrow-source boundary evidence'
 return {'label':label,'trace_gzip_sha256':sha(compressed),'profile_json_sha256':sha((D/(label+'.profile.json')).read_bytes()),'source_json_sha256':sha((D/(label+'.source.json')).read_bytes()),'exact_source_reanalysis_pass':True,'complete_profile_ledger':ledger,'recorded_static_blocks':source['recorded_blocks'],'symbolized_top_blocks':200,'source_coverage':source['source_coverage'],'stack_attribution':flat['stackAttribution'],'stack_details_truncated':ip['stack_details_truncated'],'narrow_source_boundary_blocks':matched,'scope':'Executed prepaid charge blocks with narrow inline-frame boundaries. Top200 static blocks symbolized; this is not per-line/per-operator cost or host JIT proof.'}
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:rows=list(pool.map(check,labels))
result={'schema':'gc-round5-four-aes-diagnostic-source-profile-review-v1','status':'PASS','prepared_image':manifest['wasmSha256'],'cohort_audit_sha256':sha((R/'cohort-audit.json').read_bytes()),'profile_cases':rows,'primary_raw_body_and_page_costs_unchanged':True,'request_varint_whole_differences':request_varint_differences,'limits':'Diagnostic profiles remain separate from primaries. Source attribution is bounded to block boundaries and incomplete inline-source coverage; physical stacks are partial. Does not prove actual host hardware lowering/constant-time.'}
(R/'source-profile-audit.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'status':'PASS','profiles':len(rows),'narrow_boundary_block_counts':[len(x['narrow_source_boundary_blocks']) for x in rows],'source_coverage':[x['source_coverage'] for x in rows]},indent=2))
