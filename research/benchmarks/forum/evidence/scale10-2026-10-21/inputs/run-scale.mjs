import assert from 'node:assert/strict';
import {readFile,writeFile,appendFile,mkdir,readdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve,join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {gzipSync} from 'node:zlib';
import {performance} from 'node:perf_hooks';
import {createSession,createForumActor,inspectCanister,traceCall,IDL,Principal,json} from './measurement/client.mjs';
import {controller,anon,userPrincipal,SMALL,LARGE,PHASES,expectedStats,verifyPopulation,hash,ok} from './conformance.mjs';
import {benchmark} from './scenarios.mjs';
import {createRsxActor} from './rsx-client.mjs';
import {setupHeavy,validateHeavy,benchmarkHeavy} from './heavy-scenarios.mjs';
import {snapshotManager} from './scale-snapshot.mjs';

const root=dirname(fileURLToPath(import.meta.url));
const option=(name,fallback)=>process.argv.find(x=>x.startsWith(`--${name}=`))?.slice(name.length+3)??fallback;
const arm=option('arm','heap'),fixture=option('fixture','scale10');
const ordinarySamples=Number(option('ordinary-samples','64')),heavySamples=Number(option('heavy-samples','16'));
const inspectEvery=Number(option('inspect-every','500'));
const hasWasmLimitOverride=process.argv.some(x=>x.startsWith('--wasm-limit-bytes='));
const wasmLimitBytes=BigInt(option('wasm-limit-bytes','3221225472'));
assert.ok(['heap','stable','rsx','motoko'].includes(arm));assert.ok(['small','large','scale10'].includes(fixture));
assert.ok(wasmLimitBytes>0n&&wasmLimitBytes<=(['heap','stable'].includes(arm)?4294967296n:6442450944n),'Wasm limit exceeds selected artifact address-mode ceiling');
assert.ok(Number.isInteger(ordinarySamples)&&ordinarySamples>=2&&ordinarySamples<=100);
assert.ok(Number.isInteger(heavySamples)&&heavySamples>=2&&heavySamples<=32);
assert.ok(Number.isInteger(inspectEvery)&&inspectEvery>=1&&inspectEvery<=500);
const SCALE10={users:100000n,categories:640n,topics:100000n,posts:1000000n,likes:3000000n};
const config=fixture==='small'?SMALL:fixture==='large'?LARGE:SCALE10;
const expectedWasm={heap:'2f7572233bc74915e732486432b78828fcf45efde5eff4ed7db4a52c356c8937',stable:'ffd3c142a3724b14d83a19f82c69c444e88198ab46134f55d82fbbffec52bf5c',rsx:'9f19d5e4d8a9970cf892680bfe7a589f3e7ee941394471203947aa4c7950fa38',motoko:'74b5022ba83f834b2f7330f8cd2f432be2c778ddcd3b83ea2ddb9b3f5b5cc29c'};
const out=resolve(option('output',join(root,'results',`${arm}-scale-${fixture}-${Date.now()}`)));
await mkdir(out,{recursive:false});await mkdir(join(out,'ordinary'));await mkdir(join(out,'heavy'));
const sha=b=>createHash('sha256').update(b).digest('hex');
const save=(name,data)=>writeFile(join(out,name),JSON.stringify(data,json,2)+'\n');
const log=data=>console.log(JSON.stringify({arm,fixture,...data},json));
const wasmPath=join(root,arm,'canister.wasm'),wasm=await readFile(wasmPath),wasmSha256=sha(wasm);
assert.equal(wasmSha256,expectedWasm[arm],'Selected frozen artifact changed');
const zipped=gzipSync(wasm),arg=arm==='rsx'?new Uint8Array():IDL.encode([],[]);
const started=performance.now();let session,id,as,stage='initialization';
const result={arm,mode:'scale',fixture,config,ordinarySamples,heavySamples,wasmPath,wasmSha256,wasmBytes:wasm.length,gzipBytes:zipped.length,started:new Date().toISOString(),
 sourceFlags:{singlePopulation:true,baselineRestore:'IC management canister snapshot',ordinaryAndHeavyStartFromSameSeed:true,seedBatchMaximum:500,populationTraced:false,normalApplicationInstructionLimits:true,wasmMemoryLimit:wasmLimitBytes,wasmMemoryLimitOverride:hasWasmLimitOverride,instructionProfiling:false,snapshotCallsOutsideCaptures:true},
 population:{batches:0,lastSuccessfulRequest:null,lastSuccessfulStats:null,inspections:[]},snapshots:{calls:[]}};
async function freezeSources() {
 const files={},walk=async dir=>{for(const entry of await readdir(dir,{withFileTypes:true})){
  if(['target','artifacts','logs','baseline','.mops','core','vendor','node_modules'].includes(entry.name)||entry.name.startsWith('diagnostics-'))continue;
  const path=join(dir,entry.name);if(entry.isDirectory())await walk(path);else if(entry.isFile()&&/\.(rs|mo|did|toml|lock|sh)$/.test(entry.name))files[path]=sha(await readFile(path));
 }};
 await walk(join(root,arm));
 for(const name of ['spec/SPEC.md','spec/HEAVY.md','spec/forum.did','run-scale.mjs','scale-snapshot.mjs','scenarios.mjs','heavy-model.mjs','heavy-scenarios.mjs','conformance.mjs','rsx-client.mjs','measurement/client.mjs','measurement/forum.idl.mjs','measurement/pic-http.mjs'])files[join(root,name)]=sha(await readFile(join(root,name)));
 files[wasmPath]=sha(await readFile(wasmPath));
 if(arm==='rsx'){const path=join(root,'rsx/artifacts/harbor-forum-rsx.wire.json');files[path]=sha(await readFile(path))}
 return files;
}
const sourceBefore=await freezeSources();await save('source-before.json',sourceBefore);
async function guard() {const after=await freezeSources();await save('source-after.json',after);assert.deepEqual(after,sourceBefore,'App/artifact/harness source changed during scale run')}
async function inspect(label) {const x=await inspectCanister(session,id,{sender:controller,label});assert.equal(x.status.settings.wasm_memory_limit,wasmLimitBytes);return x}
async function populateOnce() {
 const p=result.population,startTime=performance.now();let inspection=0,lastInspection=startTime;
 async function capacity(reason) {
  const label=`population-${String(++inspection).padStart(4,'0')}`;
  const value=await inspect(label);const row={reason,batches:p.batches,lastSuccessfulRequest:p.lastSuccessfulRequest,hostMillis:performance.now()-startTime,inspection:label,
   wasmBytes:value.status.memory_metrics.wasm_memory_size,stableBytes:value.status.memory_metrics.stable_memory_size,memorySize:value.status.memory_size,snapshotBytes:value.status.memory_metrics.snapshots_size,
   cycles:value.cyclesBeforeStatus,settings:value.status.settings,hostProcessMemory:process.memoryUsage()};
  p.inspections.push(row);p.lastCapacity=value;lastInspection=performance.now();
  await appendFile(join(out,'population.jsonl'),JSON.stringify(row,json)+'\n');await save('population-progress.json',p);log({phase:'population-memory',...row});
 }
 for(const phase of PHASES) {
  const total=config[phase.toLowerCase()];
  for(let start=0n;start<total;start+=500n) {
   const count=Number(total-start<500n?total-start:500n),request={config,phase:{[phase]:null},start,count};assert.ok(count>0&&count<=500);
   p.inFlightRequest=request;
   p.lastSuccessfulStats=ok(await as(controller).seed_batch(request),'seed_batch');
   p.lastSuccessfulRequest=request;p.inFlightRequest=null;p.batches++;
   if(p.batches%50===0){await save('population-progress.json',p);log({phase:'population',seedPhase:phase,start,count,batches:p.batches,stats:p.lastSuccessfulStats})}
   if(p.batches%inspectEvery===0||performance.now()-lastInspection>=30000)await capacity('periodic');
  }
  await capacity(`${phase}-complete`);log({phase:'population-phase-complete',seedPhase:phase,batches:p.batches});
 }
 assert.deepEqual(p.lastSuccessfulStats,expectedStats(config));assert.deepEqual(await as(anon).stats(),expectedStats(config));
 p.hostMillis=performance.now()-startTime;p.status='PASS';await save('population-progress.json',p);
}
async function upgrade(label,{model}={}) {
 const before=await as(anon).stats(),postBefore=await as(controller).get_post(config.posts);
 const expected=model?{topics:model.reconcile(0n,3),authors:model.rollup(0n,3)}:null;
 const begin=performance.now();
 const measured=await traceCall(session,{canisterId:id,label,invoke:()=>session.pic.upgradeCanister({canisterId:id,sender:controller,wasm:zipped,arg,
  ...(['rsx','motoko'].includes(arm)?{upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}}:{})})});
 const after=await as(anon).stats();
 if(arm==='heap')assert.deepEqual(after,{users:0n,categories:0n,topics:0n,posts:0n,likes:0n,watches:0n,read_positions:0n,next_user:1n,next_category:1n,next_topic:1n,next_post:1n,sequence:0n});
 else {
  assert.deepEqual(after,before);assert.deepEqual(await as(controller).get_post(config.posts),postBefore);
  if(model){const mod=as(userPrincipal(1n));assert.deepEqual(ok(await mod.reconcile_topics(0n,3)),expected.topics);assert.deepEqual(ok(await mod.rollup_authors(0n,3)),expected.authors);assert.deepEqual(ok(await mod.audit_content(0n,32)),model.audit(0n,32));assert.equal((await as(anon).stats()).sequence,model.sequence)}
 }
 return {expectedPersistence:arm!=='heap',statePreserved:hash(after)===hash(before),summaryStateVerified:Boolean(model)&&arm!=='heap',before,after,hostMillis:performance.now()-begin,
  instructions:measured.summary.groups.replicated.instructions,pageAccessInstructions:measured.summary.groups.replicated.pageAccessInstructions,trace:measured.tracePath};
}
try {
 stage='install';session=await createSession({outputDir:out});result.session=session.receipt;
 id=await session.pic.createCanister({sender:controller,controllers:[controller],cycles:100_000_000_000_000_000n});result.canisterId=id.toText();
 if(hasWasmLimitOverride){
  stage='configure-wasm-memory-limit';const targetSubnetId=await session.pic.getCanisterSubnetId(id);
  const type=IDL.Record({canister_id:IDL.Principal,settings:IDL.Record({wasm_memory_limit:IDL.Opt(IDL.Nat)}),sender_canister_version:IDL.Opt(IDL.Nat64)});
  const request=IDL.encode([type],[{canister_id:id,settings:{wasm_memory_limit:[wasmLimitBytes]},sender_canister_version:[]}]);
  const t=performance.now(),raw=await session.pic.updateCall({canisterId:Principal.managementCanister(),sender:controller,targetSubnetId,method:'update_settings',arg:request});IDL.decode([],raw);
  result.memoryLimitConfiguration={requested:wasmLimitBytes,hostMillis:performance.now()-t,requestSha256:sha(request),responseSha256:sha(Buffer.from(raw)),responseBase64:Buffer.from(raw).toString('base64'),readback:await inspect('configured-before-install')};
  log({phase:'wasm-memory-limit-configured',requested:wasmLimitBytes,readback:result.memoryLimitConfiguration.readback.status.settings.wasm_memory_limit});
 }
 stage='install';
 await session.pic.installCode({canisterId:id,sender:controller,wasm:zipped,arg});log({phase:'installed',canisterId:result.canisterId});
 const iface=arm==='rsx'?JSON.parse(await readFile(join(root,'rsx/artifacts/harbor-forum-rsx.wire.json'),'utf8')):null;
 const actors=new Map();as=sender=>{const key=sender.toText();if(!actors.has(key))actors.set(key,arm==='rsx'?createRsxActor(session.pic,id,sender,iface):createForumActor(session.pic,id,sender));return actors.get(key)};
 result.installed=await inspect('installed');stage='population';await populateOnce();
 result.populated=await inspect('populated');result.populationVerification=await verifyPopulation(as,config,{full:false});await save('partial.json',result);
 const baselineStats=await as(anon).stats(),baselinePost=await as(controller).get_post(config.posts);assert.deepEqual(baselineStats,expectedStats(config));
 const manager=snapshotManager(session,id,controller,{record:async entry=>{result.snapshots.calls.push(entry);await save('snapshots.json',result.snapshots)}});
 stage='take-baseline-snapshot';const taken=await manager.take();
 result.snapshots.baseline={idHex:Buffer.from(taken.id).toString('hex'),takenAtTimestamp:taken.taken_at_timestamp,totalSize:taken.total_size,statsDigest:hash(baselineStats),lastPostDigest:hash(baselinePost)};
 result.snapshots.afterTake=await inspect('snapshot-taken');await save('snapshots.json',result.snapshots);await guard();
 stage='ordinary';session.outputDir=join(out,'ordinary');
 const ordinary=result.ordinary={arm,mode:'benchmark',fixture,config,samples:ordinarySamples,wasmPath,wasmSha256,baselineStatsDigest:hash(baselineStats)};
 ordinary.ready=await inspect('ready');
 ordinary.benchmark=await benchmark(session,id,as,config,{samples:ordinarySamples,progress:data=>log({suite:'ordinary',...data}),save:rows=>save('ordinary/phases.json',rows)});
 assert.equal(ordinary.benchmark.phases.length,25);ordinary.beforeUpgrade=await inspect('before-upgrade');stage='ordinary-upgrade';
 ordinary.upgrade=await upgrade('same-code-upgrade');ordinary.afterUpgrade=await inspect('after-upgrade');await guard();ordinary.status='PASS';
 await save('ordinary/result.json',ordinary);await save('ordinary.json',ordinary);await save('partial.json',result);log({phase:'ordinary-PASS'});
 stage='restore-baseline-snapshot';session.outputDir=out;await manager.restore(taken);
 assert.deepEqual(await as(anon).stats(),baselineStats);assert.deepEqual(await as(controller).get_post(config.posts),baselinePost);
 result.snapshots.restoredPopulationVerification=await verifyPopulation(as,config,{full:false});
 assert.deepEqual(result.snapshots.restoredPopulationVerification,result.populationVerification);
 result.snapshots.beforeDelete=await inspect('snapshot-restored');await manager.remove(taken);
 result.snapshots.afterDelete=await inspect('snapshot-deleted');assert.equal(result.snapshots.afterDelete.status.memory_metrics.snapshots_size,0n);
 result.snapshots.restoreVerified=true;result.snapshots.deleted=true;await save('snapshots.json',result.snapshots);await save('partial.json',result);await guard();
 stage='heavy-setup';session.outputDir=join(out,'heavy');
 const heavy=result.heavy={arm,mode:'heavy',fixture,config,samples:heavySamples,wasmPath,wasmSha256,baselineStatsDigest:hash(await as(anon).stats())};assert.equal(heavy.baselineStatsDigest,ordinary.baselineStatsDigest);
 const model=await setupHeavy(as,config);heavy.conformance=await validateHeavy(as,model);
 heavy.ready=await inspect('ready');await save('partial.json',result);log({phase:'heavy-conformance-passed',...heavy.conformance});
 stage='heavy';heavy.benchmark=await benchmarkHeavy(session,id,as,model,{samples:heavySamples,progress:data=>log({suite:'heavy',...data}),save:rows=>save('heavy/phases.json',rows)});
 assert.equal(heavy.benchmark.phases.length,3);heavy.beforeUpgrade=await inspect('before-upgrade');stage='heavy-upgrade';
 heavy.upgrade=await upgrade('same-code-upgrade',{model});heavy.afterUpgrade=await inspect('after-upgrade');await guard();heavy.status='PASS';
 await save('heavy/result.json',heavy);await save('heavy.json',heavy);result.status='PASS';result.hostMillis=performance.now()-started;await save('result.json',result);log({phase:'PASS',out,hostMillis:result.hostMillis});
}catch(error) {
 result.status='FAIL';result.failedStage=stage;result.error=String(error.stack??error);result.hostMillis=performance.now()-started;
 if(error.measurement)result.failedCapture={trace:error.measurement.tracePath,summary:error.measurement.summary};
 if(session&&id){session.outputDir=out;try{result.failureInspection=await inspect('failure')}catch(e){result.failureInspectionError=String(e)}try{result.failureStats=await as(anon).stats()}catch(e){result.failureStatsError=String(e)}}
 try{await guard()}catch(e){result.sourceGuardError=String(e)}
 await save('failure.json',result);log({phase:'FAIL',stage,error:result.error});process.exitCode=1;
}finally{if(session)await session.shutdown()}
