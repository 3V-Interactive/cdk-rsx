// Fresh-generation schema evolution, real DTS and matched sustained CRUD/batches.
import assert from 'node:assert/strict';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve,join,relative,isAbsolute} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
const option=n=>process.argv.find(v=>v.startsWith(`--${n}=`))?.slice(n.length+3);
const source=resolve(option('source-root')??fileURLToPath(new URL('../../',import.meta.url)));
const output=resolve(option('output')??'');assert.ok(option('output'));
const rel=relative(join(source,'tests/tmp'),output);assert.ok(rel&&!rel.startsWith('..')&&!isAbsolute(rel));
const load=p=>import(pathToFileURL(join(source,p)));
const {verifyBuild}=await load('tests/pocketic/verify-build.mjs');
const {createWireActor,encodeWireInit}=await load('tests/pocketic/wire-client.mjs');
const {createSession,traceCall,inspectCanister,PINNED_POCKET_IC_SHA256}=await load('benches/minima-graph/measurement.mjs');
const sha=b=>createHash('sha256').update(b).digest('hex');
const json=(_,v)=>typeof v==='bigint'?v.toString():v;
const save=(name,value)=>writeFile(join(output,name),JSON.stringify(value,json,2)+'\n',{flag:'wx'});
const compare=(a,b)=>a<b?-1:a>b?1:0;
const triples=(a,b)=>compare(a[0],b[0])||compare(a[1],b[1])||compare(a[2],b[2]);
const row=(a,b,score,name)=>({a:BigInt(a),b:BigInt(b),score:BigInt(score),name:BigInt(name)});
const optional=value=>value===null?null:{some:value};
const small=Number(option('rows')??32),large=Number(option('large-rows')??50_000);
const scaleOnly=process.argv.includes('--scale-only');
assert.ok(Number.isInteger(small)&&small>=2&&small<=1000);
assert.ok(Number.isInteger(large)&&large>=small&&large<=200_000);
const artifacts={},checks=[],measurements=[],migrations=[],integrityCases=[],quotaRetries=[],failures=[];
const pass=x=>{checks.push(x);console.log(x);};
await mkdir(output,{recursive:false});
async function artifact(name){
 const stem=option(name);if(!stem)return null;
 const path=resolve(stem),{manifest,filesChecked}=await verifyBuild(path+'.manifest.json');
 assert.equal(manifest.package,'ashroot-probe-canister');assert.equal(manifest.sourceUnchangedDuringBuild,true);
 assert.equal(manifest.canonicalBuild.target,'wasm64-unknown-unknown');
 const bytes=await readFile(path+'.wasm');assert.equal(sha(bytes),manifest.wasmSha256);
 const iface=JSON.parse(await readFile(path+'.wire.json','utf8'));
 for(const method of ['page','index_page','seed_range','upsert','batch','batch_then_trap','remove_effects','remove_then_trap'])assert.ok(iface.methods.some(x=>x.name===method));
 return {path,manifest,filesChecked,iface,gzip:gzipSync(bytes,{mtime:0})};
}
function initial(count){const maps=Array.from({length:6},()=>new Map());for(let n=1n;n<=BigInt(count);n++){
 maps[0].set(n,row(20n+n%70n,n%7n,n%97n,n));maps[1].set(10_000n+n,row(n,0,n*3n,10_000n+n));
 maps[2].set(20_000n+n,row(n,10_000n+n,n*5n,20_000n+n));maps[3].set(30_000n+n,row(20_000n+n,0,n*7n,30_000n+n));}return maps;}
function converted(maps){return maps.map((map,table)=>table===3?new Map():new Map([...map].map(([id,r])=>[id,table===1?row(1,r.a,r.score,r.name):{...r}])));}
function indexes(maps,version){const out=new Map();const add=(t,i,values,desc=false)=>out.set(`${t}:${i}`,values.sort(desc?(a,b)=>compare(b[0],a[0])||compare(a[2],b[2]):triples));
 const values=(t,project)=>[...maps[t]].flatMap(([id,r])=>{const key=project(r);return key===null?[]:[[key[0],key[1]??0n,id]];});
 add(0,0,values(0,r=>[version===3?r.score/10n:r.score]),true);add(0,1,values(0,r=>[r.name]));
 if(version!==3)add(0,2,values(0,r=>[r.b,r.score]));if(version>=2)add(0,3,values(0,r=>[r.a]));
 add(1,0,values(1,r=>version===3?(r.a===1n?[r.b]:null):[r.a]));add(2,1,values(2,r=>[r.b]));
 if(version!==3){add(2,0,values(2,r=>[r.a]));add(3,0,values(3,r=>[r.a]));}
 else{add(1,1,values(1,r=>[r.a===1n?r.name:0n]));add(4,0,values(4,r=>[r.a]));add(4,1,values(4,r=>r.b===0n?null:[r.b]));add(4,2,values(4,r=>[r.name]));add(5,0,values(5,r=>[r.a]));add(5,1,values(5,r=>r.b===0n?null:[r.b]));}return out;
}
let session,ordinal=0;
const appFor=(id,a)=>createWireActor({pic:session.pic,canisterId:id,interface:a.iface});
const stable=async id=>Buffer.from(await session.pic.getStableMemory(id));
async function verify(app,maps,version,pageSize=256){
 assert.equal(await app.version(),BigInt(version));
 for(const table of version===3?[0,1,2,4,5]:[0,1,2,3]){let after=null,found=[];
  for(;;){const part=await app.page(table,optional(after),pageSize);assert.ok(part.length<=pageSize);if(!part.length)break;
   for(const [id]of part){assert.ok(after===null||id>after);after=id;}found.push(...part);}
  assert.deepEqual(found,[...maps[table]].sort((a,b)=>compare(a[0],b[0])),`primary ${table}`);
 }
 for(const [key,expected]of indexes(maps,version)){const [t,i]=key.split(':').map(Number);let after=null,found=[];
  for(;;){const part=await app.index_page(t,i,optional(after),pageSize);assert.ok(part.length<=pageSize);if(!part.length)break;
   assert.ok(after===null||JSON.stringify(part[0],json)!==JSON.stringify(after,json));found.push(...part);after=part.at(-1);assert.ok(found.length<=expected.length);}
  assert.deepEqual(found,expected,`index ${key}`);
 }
}
async function fresh(a,count){const id=await session.pic.createCanister({cycles:1_000_000_000_000_000n});await session.pic.installCode({canisterId:id,wasm:a.gzip,arg:encodeWireInit(a.iface,[])});const app=appFor(id,a);
 for(let start=1;start<=count;start+=256)await app.seed_range(start,Math.min(256,count-start+1));return{id,app};}
const upgrade=(id,a)=>session.pic.upgradeCanister({canisterId:id,wasm:a.gzip,arg:encodeWireInit(a.iface,[]),upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
async function quota(label,call){for(let attempt=0;;attempt++){try{return await call(attempt);}catch(error){if(!String(error).includes('CanisterInstallCodeRateLimited')||attempt>=3)throw error;quotaRetries.push({label,attempt:attempt+1,rounds:100,error:String(error),trace:error.measurement?.tracePath??null});await session.pic.tick(100);}}}
async function reject(label,pattern,call){let message;try{await call();}catch(error){message=String(error);}assert.ok(message,`${label}: succeeded`);assert.match(message,pattern);failures.push({label,message});}
async function capture(id,label,call){const r=await traceCall(session,{canisterId:id,label:`evolution.${ordinal++}.${label}`,invoke:call,expectedCalls:1});assert.equal(r.summary.memoryDetailsComplete,true);measurements.push({label,result:r.value,bodyInstructions:r.value?.body_instructions??null,instructions:r.summary.groups.replicated.instructions,includedPages:r.summary.groups.replicated.pageAccessInstructions,cycleDebit:r.metadata.cycleDebit,hostMillis:r.hostMillis,summary:r.summary,trace:r.tracePath});return r.value;}
async function measuredUpgrade(id,target,label,{requireDts=false,lateTrap=false}={}){return quota(label,async attempt=>{
 let r;
 try {
  r=await traceCall(session,{canisterId:id,label:`evolution.${ordinal++}.${label}.attempt${attempt}`,invoke:()=>upgrade(id,target),expectedCalls:null});
  assert.ok(!lateTrap,'The late-trap upgrade unexpectedly succeeded');
 } catch(error) {
  if(!lateTrap||!error.measurement||!String(error).includes('intentional Ashroot three-engine update rollback'))throw error;
  failures.push({label,message:String(error)});
  r=error.measurement;
 }
 assert.equal(r.trace.server_binary_hash,PINNED_POCKET_IC_SHA256);assert.equal(r.summary.memoryDetailsComplete,true);
 assert.equal(r.trace.runtime_cost_totals_incomplete,false);assert.equal(r.trace.runtime_costs_truncated,false);
 const post=r.trace.executions.filter(x=>x.function==='canister_post_upgrade');assert.ok(post.length);
 assert.equal(post.at(-1).disposition.state,lateTrap?'discarded':'committed');
 assert.ok(post.every(x=>x.attempt.slice_details_truncated===false));
 const slices=post.reduce((n,x)=>n+BigInt(x.attempt.slice_count),0n);
 if(requireDts)assert.ok(post.some(x=>BigInt(x.attempt.slice_count)>1n),`Real migration did not cross DTS in one attempt: ${slices} slices`);
 const configuration=Object.values(r.trace.runtime_configurations)[0];
 assert.equal(configuration['scheduler.max_instructions_per_install_code'],'300000000000');
 assert.equal(configuration['scheduler.max_instructions_per_install_code_slice'],'2000000000');
 const nonWasm=r.trace.runtime_cost_totals.filter(x=>x.unit==='execution_instructions'&&x.kind==='debit');
 const total=BigInt(r.summary.groups.replicated.instructions)+nonWasm.reduce((n,x)=>n+BigInt(x.amount),0n);
 const result={label,trace:r.tracePath,wholeWasmInstructions:r.summary.groups.replicated.instructions,nonWasmInstructionDebits:nonWasm,totalExecutionInstructions:total,postUpgradeSlices:slices,cycleDebit:r.metadata.cycleDebit,hostMillis:r.hostMillis,configuration,postUpgradeAttempts:post.map(x=>({attempt:x.attempt,disposition:x.disposition,instructions:x.instructions})),sourceGeneration:'Fresh source generation; no frozen02 admission claim'};
 result.outcome=lateTrap?'late-trap':'success';
 // Dirty coverage includes discarded writes. Count a page once per execution.
 assert.ok(post.every(x=>x.stable_pages_tracked&&x.dirty_pages_tracked));
 const highest=values=>values.reduce((a,b)=>a>b?a:b,0n);
 result.postUpgradeMemory={
  pageBytes:r.trace.wasm_page_size,
  maxReportedHeapPages:highest(post.map(x=>BigInt(x.wasm_memory_size))),
  maxReportedStablePages:highest(post.map(x=>BigInt(x.stable_memory_size))),
  highestHeapPageEndExclusive:highest(post.flatMap(x=>x.accessed_pages).map(([,end])=>BigInt(end))),
  stableDirtyPages:post.flatMap(x=>x.stable_dirty_pages).reduce((n,[start,end])=>n+BigInt(end)-BigInt(start),0n),
 };
 migrations.push(result);return result;
 });}
async function matchedScale(){
 // Reserve the final slot in every table for the largest u64. Give the
 // shared parent and car reverse links that span a page of index results.
 const max=(1n<<64n)-1n,fanout=Math.min(large,257);
 const {id,app}=await fresh(artifacts.mixed,large-1),before=initial(large-1);
 for(let table=0;table<4;table++){
  const value=row(max,max,max,max);
  assert.equal((await app.insert(table,max,value)).code,0);
  before[table].set(max,value);
 }
 for(let i=1n;i<BigInt(fanout);i++){
  for(const [table,key] of [[1,10_000n+i],[2,20_000n+i]]){
   const value={...before[table].get(key),a:max,b:max};
   assert.equal((await app.replace(table,key,value)).code,0);
   before[table].set(key,value);
  }
 }
 await verify(app,before,1);
 const beforeImage=await stable(id),sourceInfo=await inspectCanister(session,id,{label:'large-v1'});
 assert.equal(sourceInfo.status.module_hash.length,1);
 const rejected=await measuredUpgrade(id,artifacts['mixed-v3-trap'],`mixed.large-${large}.late-trap`,{requireDts:true,lateTrap:true});
 await verify(app,before,1);
 assert.deepEqual(await stable(id),beforeImage);
 const restored=await inspectCanister(session,id,{label:'large-v1-restored'});
 assert.deepEqual(restored.status.module_hash,sourceInfo.status.module_hash);
 for(const field of ['wasm_memory_size','stable_memory_size'])assert.equal(restored.status.memory_metrics[field],sourceInfo.status.memory_metrics[field]);
 // Prove the old client can still change a retained row and its index. Put
 // the original values back before running the matching successful upgrade.
 const person=before[0].get(max);
 for(const score of [max-1n,max]){
  const value={...person,score};
  assert.equal((await app.replace(0,max,value)).code,0);
  assert.deepEqual(await app.page(0,optional(max-1n),1),[[max,value]]);
  assert.deepEqual(await app.index_page(0,0,null,1),[[score,0n,max]]);
 }
 assert.deepEqual(await stable(id),beforeImage);
 const target=artifacts['mixed-v3'],result=await measuredUpgrade(id,target,`mixed.large-${large}`,{requireDts:true});
 const targetImage=await stable(id);
 await verify(appFor(id,target),converted(before),3);
 assert.deepEqual(await stable(id),targetImage);
 const sourceStableSha256=sha(beforeImage);
 for(const run of [rejected,result]){
  Object.assign(run,{rowsPerSourceTable:large,sourceRows:4*large,fanout,sourceStableSha256});
  assert.ok(run.postUpgradeMemory.stableDirtyPages>0n);
 }
 rejected.resources=restored;
 Object.assign(result,{preservedTargetRows:3*large,retiredSourceRows:large,newEmptyTables:2,resources:await inspectCanister(session,id,{label:'large-v3-final'})});
 pass(`mixed ${large} rows/table: late trap and migration crossed DTS, V1 restored and writable, V3 rows and indexes exact`);
}
try{
 const required=scaleOnly?['mixed','mixed-v3','mixed-v3-trap']:['native','mixed','manual-native','native-v2','mixed-v2','native-v3','mixed-v3','mixed-v3-hylix-car','native-v3-missing-parent','mixed-v3-missing-parent','native-v3-trap','mixed-v3-trap'];
 for(const name of required){artifacts[name]=await artifact(name);assert.ok(artifacts[name],`Missing --${name}=artifact`);}
 const iface=artifacts.mixed.iface;for(const a of Object.values(artifacts))assert.deepEqual(a.iface,iface);
 session=await createSession({outputDir:output,binaryPath:resolve(option('pocket-ic'))});
 await matchedScale();
 if(!scaleOnly){
 for(const variant of ['native','mixed',...(artifacts['mixed-v3-hylix-car']?['mixed-hylix-car']:[])]){
  const sourceVariant=variant==='mixed-hylix-car'?'mixed':variant;
  const normal=artifacts[sourceVariant],target=artifacts[variant==='mixed-hylix-car'?'mixed-v3-hylix-car':`${variant}-v3`];
  for(const image of [target,artifacts[`${variant}-v3-missing-parent`],artifacts[`${variant}-v3-trap`]].filter(Boolean)){
   const freshTarget=await fresh(image,2);await verify(freshTarget.app,converted(initial(2)),3);
  }
  for(const predecessor of [normal,...(variant==='mixed-hylix-car'?[]:[artifacts[`${variant}-v2`]])].filter(Boolean)){
   const {id,app}=await fresh(predecessor,small),version=Number(await app.version()),before=initial(small);await verify(app,before,version);
   const image=await stable(id),bad=artifacts[`${variant}-v3-missing-parent`],trap=artifacts[`${variant}-v3-trap`];
   if(bad){await reject(`${variant}: final target FK refuses`,/Ashroot migration validate failed \(target table 3\): MissingParent \{ table: 1 \}/,()=>quota('missing-parent',()=>upgrade(id,bad)));await verify(app,before,version);assert.deepEqual(await stable(id),image);}
   if(trap){await reject(`${variant}: late target trap`,/intentional Ashroot three-engine update rollback/,()=>quota('late-target-trap',()=>upgrade(id,trap)));await verify(app,before,version);assert.deepEqual(await stable(id),image);}
   await measuredUpgrade(id,target,`${variant}.v${version}-v3`);const next=appFor(id,target),model=converted(before);await verify(next,model,3,17);
   await quota('target-KEEP',()=>upgrade(id,target));await verify(appFor(id,target),model,3);
   const limits=[1_000_000,10_000_000,64<<20];
   const extra=900_000n,extraCar=row(1,1,123,extra);assert.equal((await next.insert(1,extra,extraCar)).code,0);model[1].set(extra,extraCar);
   const unchanged=await stable(id);let result=await next.remove_effects(0,1n,...limits);assert.equal(result.code,3);assert.equal(result.deleted,0n);assert.equal(result.nullified,0n);await verify(next,model,3);assert.deepEqual(await stable(id),unchanged);
   result=await next.remove_effects(1,extra,...limits);assert.equal(result.code,0);assert.equal(result.deleted,1n);model[1].delete(extra);
   const beforeNullTrap=await stable(id);await reject(`${variant}: SetNull update trap`,/intentional Ashroot nullification rollback/,()=>next.remove_then_trap(0,1n,...limits));await verify(next,model,3);assert.deepEqual(await stable(id),beforeNullTrap);
   result=await next.remove_effects(0,1n,...limits);assert.equal(result.code,0);assert.equal(result.deleted,1n);assert.equal(result.nullified,1n);model[0].delete(1n);model[1].set(10_001n,{...model[1].get(10_001n),a:0n,b:0n});await verify(next,model,3);
   result=await next.remove_effects(0,2n,...limits);assert.equal(result.code,3);await verify(next,model,3);
   const tag=40_001n,receipt=50_001n;let value=row(10_001,0,8,tag);assert.equal((await next.insert(4,tag,value)).code,0);model[4].set(tag,value);
   value=row(20_001,tag,9,receipt);assert.equal((await next.insert(5,receipt,value)).code,0);model[5].set(receipt,value);
   value={...model[4].get(tag),b:receipt};assert.equal((await next.replace(4,tag,value)).code,0);model[4].set(tag,value);await verify(next,model,3);
   const cycleStable=await stable(id);result=await next.remove_effects(1,10_001n,3,10_000_000,64<<20);assert.equal(result.code,6);await verify(next,model,3);assert.deepEqual(await stable(id),cycleStable);
   result=await next.remove_effects(1,10_001n,...limits);assert.equal(result.code,0);assert.equal(result.deleted,4n);assert.equal(result.nullified,0n);model[1].delete(10_001n);model[2].delete(20_001n);model[4].delete(tag);model[5].delete(receipt);await verify(next,model,3);
   integrityCases.push({variant,predecessorVersion:version,targetVersion:3,finalFkRejection:bad?'PASS':'NOT_RUN: no companion',lateRollback:trap?'PASS':'NOT_RUN: no companion',setNullCrossRowUnique:'PASS',setNullUnaffectedUnique:'PASS',setNullEffects:'PASS',setNullTrapRollback:'PASS',cascadeCycle:'PASS',bounds:'PASS',completePagedOracle:'PASS',repeatedKeep:'PASS'});
   pass(`${variant} V${version}→V3: table/row/index/FK/policy evolution, SetNull overlays and cyclic cascade exact`);
  }
 }
 // Equal scalar CRUD stream and true bounded-prefix batch APIs, including the
 // handwritten gate-once control. Lifecycle work is outside these cost windows.
 for(const variant of ['native','mixed','manual-native']){const a=artifacts[variant],{id,app}=await fresh(a,small),model=initial(small);
  for(let n=0;n<30;n++){const existing=1n+BigInt(n%small),newId=1_000_000n+BigInt(n);let value=row(30,n%7,100+n,2_000_000n+existing);
   let reply=await capture(id,`${variant}.stream.upsert.${n}`,()=>app.upsert(0,existing,value));assert.equal(reply.code,0);model[0].set(existing,value);
   const carId=10_000n+existing;value={...model[1].get(carId),a:1n+BigInt((n+1)%small),score:2_000n+BigInt(n)};reply=await capture(id,`${variant}.stream.car.${n}`,()=>app.replace(1,carId,value));assert.equal(reply.code,0);model[1].set(carId,value);
   const passId=20_000n+existing;value={...model[2].get(passId),a:1n+BigInt((n+2)%small),b:10_001n+BigInt((n+1)%small),score:3_000n+BigInt(n)};reply=await capture(id,`${variant}.stream.pass.${n}`,()=>app.replace(2,passId,value));assert.equal(reply.code,0);model[2].set(passId,value);
   value=row(31,1,n%11,3_000_000n+newId);reply=await capture(id,`${variant}.stream.insert.${n}`,()=>app.insert(0,newId,value));assert.equal(reply.code,0);model[0].set(newId,value);
   value={...value,score:value.score+1000n};reply=await capture(id,`${variant}.stream.replace.${n}`,()=>app.replace(0,newId,value));assert.equal(reply.code,0);model[0].set(newId,value);
   reply=await capture(id,`${variant}.stream.remove.${n}`,()=>app.remove(0,newId,100_000,1_000_000,16<<20));assert.equal(reply.code,0);assert.equal(reply.changed,1n);model[0].delete(newId);
   if(n%10===9)await verify(app,model,1);
  }
  for(const size of [1,16,100]){const rows=Array.from({length:size},(_,n)=>{const key=4_000_000n+BigInt(size*1000+n);return[key,row(32,2,n%7,8_000_000n+key)];});const result=await capture(id,`${variant}.batch.upsert.${size}`,()=>app.batch(2,rows,size));assert.equal(result.code,0);assert.equal(result.inserted,BigInt(size));assert.equal(result.replaced,0n);for(const[key,value]of rows)model[0].set(key,value);await verify(app,model,1);}
  for(const failed of [0,7,15]){const rows=Array.from({length:16},(_,n)=>[n===failed?9_999_999n:1n+BigInt(n%small),row(33,3,400+n,9_000_000n+BigInt(n))]);const result=await capture(id,`${variant}.batch.failure.${failed}`,()=>app.batch(1,rows,16));assert.equal(result.code,2);assert.equal(result.replaced,BigInt(failed));assert.equal(result.inserted,0n);assert.deepEqual(result.failed_key,{some:9_999_999n});for(const[key,value]of rows.slice(0,failed))model[0].set(key,value);await verify(app,model,1);}
  const rows=Array.from({length:16},(_,n)=>[1n+BigInt(n%small),row(34,4,500+n,10_000_000n+BigInt(n))]);let result=await capture(id,`${variant}.batch.bound`,()=>app.batch(1,rows,7));assert.equal(result.replaced,7n);for(const[key,value]of rows.slice(0,7))model[0].set(key,value);await verify(app,model,1);
  const image=await stable(id);result=await capture(id,`${variant}.batch.zero`,()=>app.batch(1,rows,0));assert.equal(result.replaced,0n);assert.deepEqual(await stable(id),image);
  await reject(`${variant}: batch trap`,/intentional Ashroot batch rollback/,()=>app.batch_then_trap(2,rows,16));await verify(app,model,1);assert.deepEqual(await stable(id),image);
  assert.deepEqual(await app.index_page(0,0,null,100),indexes(model,1).get('0:0').slice(0,100));
  await save(`${variant}-stream-state.json`,model.map(x=>[...x].sort((a,b)=>compare(a[0],b[0]))));await save(`${variant}-stream-resources.json`,await inspectCanister(session,id,{label:`${variant}-stream-final`}));
  pass(`${variant}: 180 scalar CRUD operations plus N1/N16/N100 batches, first/mid/last failures, bounded suffix and trap rollback exact`);
 }
 const paired=variant=>measurements.filter(x=>x.label.startsWith(`${variant}.`)).map(x=>({label:x.label.slice(variant.length+1),result:Object.fromEntries(Object.entries(x.result).filter(([k])=>k!=='body_instructions'))}));
 assert.deepEqual(paired('native'),paired('manual-native'),'Native/manual completed work or outcomes differ');
 assert.deepEqual(JSON.parse(await readFile(join(output,'native-stream-state.json'),'utf8')),JSON.parse(await readFile(join(output,'manual-native-stream-state.json'),'utf8')));
 }
 await save('result.json',{status:'PASS',mode:scaleOnly?'scale-only':'full',smallRows:scaleOnly?null:small,largeRows:large,checks,measurements,migrations,integrityCases,quotaRetries,failures,artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,a])=>[name,{wasmSha256:a.manifest.wasmSha256,features:a.manifest.features,filesChecked:a.filesChecked}])),runnerSha256:sha(await readFile(fileURLToPath(import.meta.url))),scope:'Fresh local generation. Whole execution charges, touched heap pages and dirty stable pages. No allocator peak, frozen02 compatibility or mainnet throughput claim.'});
}catch(error){await save('failure.json',{checks,measurements,migrations,integrityCases,quotaRetries,failures,error:String(error.stack??error)});throw error;}finally{if(session)await session.shutdown();}
