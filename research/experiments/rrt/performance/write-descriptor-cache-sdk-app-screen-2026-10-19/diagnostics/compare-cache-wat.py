import hashlib,json,pathlib,re
root=pathlib.Path.cwd();names=['16','64'];paths={n:root/f'rrt/tmp/cache-heap{n}.wat' for n in names}
def funcs(p):
 f={};name=None
 for line in p.read_text().splitlines():
  if line.startswith('  ('):
   name=None
   if line.startswith('  (func '):name=line.split()[1];f[name]=[]
  if name:f[name].append(line)
 return {n:'\n'.join(l) for n,l in f.items()}
a,b=[funcs(paths[n]) for n in names];roots=[n for n in a if n.startswith('$canister_update_') or n.startswith('$canister_query_')];seen=set();todo=list(roots)
while todo:
 n=todo.pop()
 if n in seen or n not in a:continue
 seen.add(n);todo.extend(re.findall(r'\b(?:return_call|call) (\$[^\s()]+)',a[n]))
changed=[n for n in sorted(seen) if a[n]!=b.get(n)]
report={'tool':'WABT wasm2wat1.0.36 --enable-memory64 --enable-all','scope':'Text comparison of decoded existing16/64heapartifacts; directcallclosure doesnotprove complete dynamiccallees nor trace accessedaddresses.','inputs':{n:{'wasm_sha256':hashlib.sha256((root/('rrt/tmp/descriptor-sdk-app-cap16/inputs/rsx-heap.original.wasm' if n=='16' else 'rrt/tmp/descriptor-sdk-app/inputs/rsx-heap.original.wasm')).read_bytes()).hexdigest(),'wat_sha256':hashlib.sha256(p.read_bytes()).hexdigest()} for n,p in paths.items()},'globals':{n:[l for l in p.read_text().splitlines() if l.startswith('  (global')] for n,p in paths.items()},'root_functions_identical':{n:a[n]==b.get(n) for n in roots},'direct_defined_call_closure_functions':len(seen),'direct_call_closure_changed':changed,'indirect_call_operators_in_closure':sum(len(re.findall(r'\b(?:return_call_indirect|call_indirect)\b',a[n])) for n in seen),'element_text_identical':[l for l in paths['16'].read_text().splitlines() if l.startswith('  (elem')]==[l for l in paths['64'].read_text().splitlines() if l.startswith('  (elem')]}
(root/'rrt/tmp/cache-capacity-wat-comparison.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({k:v for k,v in report.items() if k not in ['inputs','direct_call_closure_changed']},indent=2));print('changedclosurefunctions',len(changed));print('changednames',changed[:12])
