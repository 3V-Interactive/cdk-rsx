#!/usr/bin/env python3
"""Independent, read-only frozen source/patch/provenance audit."""
from pathlib import Path
import hashlib,json,re,subprocess,datetime
R=Path(__file__).resolve().parent;F=R/'final';P=F/'proposal';B=F/'baseline';S=Path('/dev/shm/gc-aes-round4-20261031')
sha=lambda b:hashlib.sha256(b).hexdigest()
receipt=json.loads((F/'source-receipt.json').read_text());patch=(F/'narrow-vpaes.patch').read_text()
assert sha(patch.encode())==receipt['patch_sha256']=='79e49dd4f3c39f4594372c28b70add41a0d36f88b7a4ff8dca4c170e68e8bb3c'
assert (F/'narrow-vpaes.patch').read_bytes()==(S/'narrow-vpaes.patch').read_bytes()
files=[]
for section in re.split(r'(?m)^diff --git ',patch)[1:]:
 lines=section.splitlines(keepends=True);i=next(i for i,x in enumerate(lines) if x.startswith('--- '));old=lines[i][4:].strip();new=lines[i+1][4:].strip();i+=2;assert new.startswith('b/');rel=new[2:]
 source=[] if old=='/dev/null' else (B/old[2:]).read_text().splitlines(keepends=True);result=[];pos=0
 while i<len(lines):
  match=re.fullmatch(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@[^\n]*\n?',lines[i]);assert match,lines[i]
  target=int(match[1])-1 if int(match[1]) else 0;result.extend(source[pos:target]);pos=target;i+=1
  while i<len(lines) and not lines[i].startswith('@@'):
   line=lines[i];i+=1
   if line.startswith(' '):assert source[pos]==line[1:];result.append(line[1:]);pos+=1
   elif line.startswith('-'):assert source[pos]==line[1:];pos+=1
   elif line.startswith('+'):result.append(line[1:])
   else:raise AssertionError(line)
 result.extend(source[pos:]);data=''.join(result).encode()
 assert data==(P/rel).read_bytes()==(S/'proposal'/rel).read_bytes(),rel
 files.append({'path':rel,'sha256':sha(data),'bytes':len(data),'base_sha256':None if old=='/dev/null' else sha((B/rel).read_bytes())})
assert [x['path'] for x in files]==receipt['source_changes']
assert len(files)==13
core=(P/'crypto/algo/aes/src/simd128.rs').read_text();baseline=(B/'crypto/algo/aes/src/simd128.rs').read_text()
def body(text,name):
 start=text.index('fn '+name);start=text.index('{',start);end=start+1;depth=1
 while depth:depth+=(text[end]=='{')-(text[end]=='}');end+=1
 return text[start+1:end-1]
for name in ['encrypt_state','encrypt_round','mix_columns','sub_word','orthogonalize','swapmove','output_from_state']:assert body(core,name)==body(baseline,name),name
assert core[core.index('impl Aes128 {'):core.index('macro_rules!')]==baseline[baseline.index('impl Aes128 {'):baseline.index('macro_rules!')]
assert core[core.index('impl Drop for Aes128'):core.index('#[inline(always)]\nfn output_from_state')]==baseline[baseline.index('impl Drop for Aes128'):baseline.index('#[inline(always)]\nfn output_from_state')]
for rel in ['src/simd128/sbox.rs','src/simd128/zero_keys.rs','src/simd128/tests.rs','src/lib.rs']:
 assert (P/'crypto/algo/aes'/rel).read_bytes()==(B/'crypto/algo/aes'/rel).read_bytes(),rel
# Exact feature dependency chain and cfg-selected narrow module/helpers.
features={}
for rel,needle in [
 ('crypto/algo/aes/Cargo.toml','simd128-vpaes = ["simd128"]'),
 ('crypto/algo/garbled-circuit/Cargo.toml','aes-narrow = ["aes-simd", "aes-kernels/simd128-vpaes"]'),
 ('crypto/bench/garbled-circuit/canister/Cargo.toml','aes-narrow = ["aes-simd", "cdk-rsx-crypto-garbled-circuit/aes-narrow"]')]:
 assert needle in (P/rel).read_text();features[rel]=needle
assert '#[cfg(feature = "simd128-vpaes")]\nmod narrow;' in core
assert '#[cfg(not(feature = "simd128-vpaes"))]\npub const PROFILE_ID: &str = "rustcrypto-aes128-simd128-byte-fixslice-v1";' in core
assert core.count('if N <= 2 {')==2
narrow=(P/'crypto/algo/aes/src/simd128/narrow.rs').read_text();vector=(P/'crypto/algo/aes/src/simd128/vector.rs').read_text()
assert 'unsafe' not in narrow and 'unsafe' not in vector
assert 'Zeroizing::new(core::array::from_fn' in narrow and 'Zeroizing::new(keys.narrow_round_key(0))' in narrow
assert '0x80..0x8f' in narrow and 'software fallback may index memory with secrets' in narrow
meta=json.loads((P/'crypto/algo/aes/SIMD128-PROVENANCE.json').read_text())
for rel,x in meta['source_files'].items():
 p=P/'crypto/algo/aes'/rel
 assert sha(p.read_bytes())==x['sha256'] and p.stat().st_size==x['bytes'],rel
up=json.loads((P/'crypto/algo/aes/vendor/vpaes/UPSTREAM.json').read_text())
for name,local in [('vpaes-x86_64.pl','vpaes-x86_64.pl'),('LICENSE.txt','LICENSE-APACHE2')]:
 p=P/'crypto/algo/aes/vendor/vpaes'/local
 assert sha(p.read_bytes())==up['files'][name]['sha256']
 assert p.stat().st_size==up['files'][name]['bytes']
model=json.loads((F/'research/hybrid-model-results.json').read_text())
assert model['status']=='PASS' and model['narrow_AES_real_blocks']==8010
for rel,h in model['source_sha256'].items():
 p=F/rel;assert sha(p.read_bytes())==h,rel
algebra=json.loads((F/'local-algebra-results.json').read_text());assert algebra['status']=='PASS'
result={'schema':'gc-aes-narrow-independent-source-review-v1','status':'PASS_SOURCE_AND_MODEL_PENDING_TARGET','reviewed_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'newstack_head_at_receipt':subprocess.check_output(['git','rev-parse','HEAD'],cwd='/srv/shared/code/newstack',text=True).strip(),'patch_sha256':receipt['patch_sha256'],'candidate_core_sha256':receipt['candidate_core_sha256'],'source_files':files,'features':features,'functional_findings':[],'resolved_findings':['Document swizzle zero range as0x80..0x8f.','State actual engine/hardware SIMD lowering assumption; optional feature leaves baseline unchanged.','Distinguish local swizzle1 tariff from shuffle3;24-unit source subtotal is not measured cost.','Document separate1408-byte wide and176-byte narrow public schedules with unchanged ZST owner.'],'model':{k:v for k,v in model.items() if k!='source_sha256'},'local_algebra':algebra,'runtime_boundary_receipt':str(R/'runtime-source-boundary.json'),'primary_source_verification':str(R/'primary-source-verification.json'),'scope':'No Cargo/compiler/PocketIC/main edits by reviewer. Actual target, generic narrow wrapper execution, installed performance and code-size qualification remain root-owned.'}
(R/'source-review.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'status':result['status'],'patch_files':len(files),'patch_sha256':receipt['patch_sha256'],'candidate_core_sha256':receipt['candidate_core_sha256'],'narrow_model_blocks':8010,'resolved_findings':len(result['resolved_findings'])},indent=2))
