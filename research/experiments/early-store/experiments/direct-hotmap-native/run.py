from pathlib import Path
import hashlib,json,statistics,subprocess,time
out=Path(__file__).resolve().parent;binary=out/'hotmap';dest=out/'matched';dest.mkdir(exist_ok=False);sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();models=['cells','native-map','arena','heap'];records=[];pairs=5;started=time.monotonic()
cases=[(n,64,b,i) for n in [1,16,128] for b,i in [(0,0),(32,8),(198,0),(198,8)]]+[(n,16,65537,8) for n in [1,16,128]]+[(n,4,2000000,2) for n in [1,16]]
for case in cases:
 for pair in range(pairs):
  ordered=models[pair%4:]+models[:pair%4]
  for model in ordered:
   label='-'.join(map(str,case))+f'-{pair}-{model}';cmd=[str(binary),model,*map(str,case)];t=time.monotonic();r=subprocess.run(cmd,text=True,capture_output=True);wall=time.monotonic()-t;(dest/(label+'.out')).write_text(r.stdout);(dest/(label+'.err')).write_text(r.stderr)
   assert r.returncode==0,(cmd,r.returncode,r.stderr)
   row=json.loads(r.stdout);row.update(pair=pair,arguments=cmd,host_process_wall_seconds=wall);assert row['total_ns']==sum(row[k] for k in ['setup_ns','work_ns','verify_ns','cleanup_ns']);records.append(row)
 for pair in range(pairs):
  selected=[r for r in records if (r['count'],r['steps'],r['body_bytes'],r['replace_every'],r['pair'])==(*case,pair)];assert len(selected)==4
  assert len({r['checksum'] for r in selected})==1
  assert len({r['queries'] for r in selected})==1
  assert len({r['tree_comparisons'] for r in selected if r['model']!='store-native-map'})==1
  for r in selected:
   if r['model'].startswith('store-'):assert r['final_live_resources']==r['baseline_live_resources']
   else:assert r['final_live_objects']==0
 summary=[]
 for c in cases:
  selected=[r for r in records if (r['count'],r['steps'],r['body_bytes'],r['replace_every'])==c]
  if len(selected)!=pairs*4:continue
  item=dict(zip(['count','steps','body_bytes','replace_every'],c));item['medians']={model:{k:statistics.median(r[k] for r in selected if r['model']==model) for k in ['setup_ns','work_ns','verify_ns','cleanup_ns','total_ns','host_process_wall_seconds']} for model in ['store-cell-tree','store-native-map','arena-tree','heap-tree']};item['arena_to_native_map_total']=item['medians']['arena-tree']['total_ns']/item['medians']['store-native-map']['total_ns'];item['arena_to_native_map_work']=item['medians']['arena-tree']['work_ns']/item['medians']['store-native-map']['work_ns'];item['arena_to_cell_total']=item['medians']['arena-tree']['total_ns']/item['medians']['store-cell-tree']['total_ns'];item['arena_to_heap_total']=item['medians']['arena-tree']['total_ns']/item['medians']['heap-tree']['total_ns'];summary.append(item)
 (dest/'rows.json').write_text(json.dumps(records,indent=2)+'\n');(dest/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
 print(json.dumps(summary[-1]),flush=True)
receipt={'binary_sha256':sha(binary),'runner_sha256':sha(Path(__file__)),'cases':len(cases),'pairs':pairs,'processes':len(records),'wall_seconds':time.monotonic()-started,'all_checksums_queries_and_tree_comparisons_exact':True,'all_final_cleanup_assertions_passed':True,'primary_total':'setup+work+exact final verification+complete cleanup; diagnostic stats and process startup/teardown separately in host_process_wall_seconds','scope':'Native-only mechanism; persistent typed arena search tree has no std BTreeMap backing. Cell tree same logical search shape but owns nodes through durable registry. NativeMap alternative has its own different index. No IC/stable64/KEEP/upgrade or complete safe business publication claim.'};(dest/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt),flush=True)
