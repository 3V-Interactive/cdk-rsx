from pathlib import Path
import hashlib,json,re,subprocess,sys
record=lambda p:{'path':str(p),'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}
def sections(path):
 data=path.read_bytes();text=subprocess.check_output(['wasm-objdump','-h',str(path)],text=True);rows=[]
 for line in text.splitlines():
  m=re.match(r'\s*(\w+) start=0x([0-9a-f]+) end=0x([0-9a-f]+) \(size=0x([0-9a-f]+)\)(.*)',line)
  if not m:continue
  name,start,end,size,extra=m.groups();start,end,size=int(start,16),int(end,16),int(size,16);assert end-start==size
  rows.append({'name':name,'detail':extra.strip(),'bytes':size,'sha256':hashlib.sha256(data[start:end]).hexdigest()})
 assert rows and any(r['name']=='Code' for r in rows) and any(r['name']=='Data' for r in rows)
 return rows
control,candidate=map(Path,sys.argv[1:3]);old,new=sections(control),sections(candidate);std=lambda rows:[r for r in rows if r['name']!='Custom'];o,n=std(old),std(new)
result={'method':'WABT wasm-objdump section payload offsets; SHA256 raw payloads. Standard sections include types, imports, function indices, table, memory, globals, exports, elements, code and data. Custom metadata compared separately. No Wasm rewriting or handwritten binary parser.','control':record(control),'candidate':record(candidate),'control_sections':old,'candidate_sections':new,'standard_sections_identical':o==n,'code_identical':[r for r in o if r['name']=='Code']==[r for r in n if r['name']=='Code'],'data_identical':[r for r in o if r['name']=='Data']==[r for r in n if r['name']=='Data']}
print(json.dumps(result,indent=2))
