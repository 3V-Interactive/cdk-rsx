import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir,readdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve,join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {gzipSync} from 'node:zlib';
import {performance} from 'node:perf_hooks';
import {createSession,createForumActor,inspectCanister,traceCall,IDL,json} from './measurement/client.mjs';
import {controller,anon,SMALL,LARGE,populate,preflightSeed,verifyPopulation,verifyBehavior,hash} from './conformance.mjs';
import {benchmark} from './scenarios.mjs';
import {createRsxActor} from './rsx-client.mjs';
const root=dirname(fileURLToPath(import.meta.url));
const option=(name,fallback)=>process.argv.find(x=>x.startsWith(`--${name}=`))?.slice(name.length+3)??fallback;
const arm=option('arm','heap'),mode=option('mode','conformance'),fixture=option('fixture','small');
assert.ok(['heap','stable','rsx','motoko'].includes(arm));assert.ok(['conformance','benchmark'].includes(mode));assert.ok(['small','large'].includes(fixture));
const samples=Number(option('samples','64'));assert.ok(Number.isInteger(samples)&&samples>=2&&samples<=100);
const out=resolve(option('output',join(root,'results',`${arm}-${mode}-${fixture}-${Date.now()}`)));
await mkdir(out,{recursive:false});
const config=fixture==='large'?LARGE:SMALL;
const wasmPath=join(root,arm,'canister.wasm'),wasm=await readFile(wasmPath),wasmSha256=createHash('sha256').update(wasm).digest('hex');
const save=(name,data)=>writeFile(join(out,name),JSON.stringify(data,json,2)+'\n');
const log=data=>console.log(JSON.stringify({arm,mode,fixture,...data},json));
const started=performance.now();
let session;
const result={arm,mode,fixture,config,samples,wasmPath,wasmSha256,wasmBytes:wasm.length,gzipBytes:gzipSync(wasm).length,started:new Date().toISOString()};
async function freezeSources(){const files={};const walk=async dir=>{for(const e of await readdir(dir,{withFileTypes:true})){
 if(['target','artifacts','logs','.mops','core','vendor','node_modules'].includes(e.name))continue;
 const path=join(dir,e.name);if(e.isDirectory())await walk(path);else if(e.isFile()&&/\.(rs|mo|did|toml|lock|sh)$/.test(e.name))files[path.slice(root.length+1)]=createHash('sha256').update(await readFile(path)).digest('hex');
 }};await walk(join(root,arm));for(const file of ['spec/SPEC.md','spec/forum.did','conformance.mjs','scenarios.mjs','run.mjs','rsx-client.mjs','measurement/client.mjs','measurement/forum.idl.mjs','measurement/pic-http.mjs'])files[file]=createHash('sha256').update(await readFile(join(root,file))).digest('hex');return files}
const sourceBefore=await freezeSources();await save('source-before.json',sourceBefore);
try {
 session=await createSession({outputDir:out});result.session=session.receipt;
 const pic=session.pic;const id=await pic.createCanister({sender:controller,controllers:[controller],cycles:100_000_000_000_000_000n});result.canisterId=id.toText();
 const arg=arm==='rsx'?new Uint8Array():IDL.encode([],[]);
 await pic.installCode({canisterId:id,sender:controller,wasm:gzipSync(wasm),arg});log({phase:'installed',canisterId:result.canisterId});
 const wire=arm==='rsx'?JSON.parse(await readFile(join(root,'rsx/artifacts/harbor-forum-rsx.wire.json'),'utf8')):null;
 const actors=new Map();const as=sender=>{const key=sender.toText();if(!actors.has(key))actors.set(key,arm==='rsx'?createRsxActor(pic,id,sender,wire):createForumActor(pic,id,sender));return actors.get(key)};
 result.installed=await inspectCanister(session,id,{sender:controller,label:'installed'});
 const initialUsers=mode==='conformance'?await preflightSeed(as,config):0n;
 const popStart=performance.now();result.population=await populate(as(controller),config,data=>log({phase:'population',...data}),initialUsers);result.population.hostMillis=performance.now()-popStart;
 result.populated=await inspectCanister(session,id,{sender:controller,label:'populated'});await save('partial.json',result);
 result.populationVerification=await verifyPopulation(as,config,{full:mode==='conformance'});log({phase:'population-verified',...result.populationVerification});
 if(mode==='conformance'){
  result.behavior=await verifyBehavior(as,config);log({phase:'behavior-verified',digest:result.behavior.stateDigest});
 }else{
  result.benchmark=await benchmark(session,id,as,config,{samples,progress:log,save:rows=>save('phases.json',rows)});log({phase:'benchmark-complete',mixed:result.benchmark.mixed.meanInstructions});
 }
 result.beforeUpgrade=await inspectCanister(session,id,{sender:controller,label:'before-upgrade'});
 const before=await as(anon).stats();const postBefore=await as(controller).get_post(config.posts);const upgradeStart=performance.now();
 const upgraded=await traceCall(session,{canisterId:id,label:'same-code-upgrade',invoke:()=>pic.upgradeCanister({canisterId:id,sender:controller,wasm:gzipSync(wasm),arg,
  ...(['rsx','motoko'].includes(arm)?{upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}}:{})})});
 const after=await as(anon).stats();
 if(arm==='heap')assert.deepEqual(after,{users:0n,categories:0n,topics:0n,posts:0n,likes:0n,watches:0n,read_positions:0n,next_user:1n,next_category:1n,next_topic:1n,next_post:1n,sequence:0n});
 else {assert.deepEqual(after,before);assert.deepEqual(await as(controller).get_post(config.posts),postBefore);}
 result.upgrade={expectedPersistence:arm!=='heap',statePreserved:hash(after)===hash(before),before,after,hostMillis:performance.now()-upgradeStart,instructions:upgraded.summary.groups.replicated.instructions,trace:upgraded.tracePath};
 result.afterUpgrade=await inspectCanister(session,id,{sender:controller,label:'after-upgrade'});
 const sourceAfter=await freezeSources();await save('source-after.json',sourceAfter);assert.deepEqual(sourceAfter,sourceBefore,'Source changed during actual IC run');assert.equal(createHash('sha256').update(await readFile(wasmPath)).digest('hex'),wasmSha256,'Wasm changed during run');
 result.status='PASS';result.hostMillis=performance.now()-started;await save('result.json',result);log({phase:'PASS',out,hostMillis:result.hostMillis});
}catch(error){result.status='FAIL';result.error=String(error.stack??error);result.hostMillis=performance.now()-started;await save('failure.json',result);log({phase:'FAIL',error:result.error});process.exitCode=1;
}finally{if(session)await session.shutdown()}
