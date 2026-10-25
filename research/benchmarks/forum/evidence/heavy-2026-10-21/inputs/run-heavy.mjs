import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir,readdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve,join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {gzipSync} from 'node:zlib';
import {performance} from 'node:perf_hooks';
import {createSession,createForumActor,inspectCanister,traceCall,IDL,json} from './measurement/client.mjs';
import {controller,anon,userPrincipal,SMALL,LARGE,populate,verifyPopulation,hash,ok} from './conformance.mjs';
import {createRsxActor} from './rsx-client.mjs';
import {setupHeavy,validateHeavy,benchmarkHeavy} from './heavy-scenarios.mjs';
const root=dirname(fileURLToPath(import.meta.url));
const option=(name,fallback)=>process.argv.find(x=>x.startsWith(`--${name}=`))?.slice(name.length+3)??fallback;
const arm=option('arm','heap'),fixture=option('fixture','small'),samples=Number(option('samples','16'));
assert.ok(['heap','stable','rsx','motoko'].includes(arm));assert.ok(['small','large'].includes(fixture));assert.ok(Number.isInteger(samples)&&samples>=2&&samples<=32);
const out=resolve(option('output',join(root,'results',`${arm}-heavy-${fixture}-${Date.now()}`)));await mkdir(out,{recursive:false});
const config=fixture==='large'?LARGE:SMALL,wasmPath=join(root,arm,'canister.wasm'),wasm=await readFile(wasmPath);
const sha=b=>createHash('sha256').update(b).digest('hex'),save=(n,d)=>writeFile(join(out,n),JSON.stringify(d,json,2)+'\n');
const log=data=>console.log(JSON.stringify({arm,fixture,...data},json));
async function freeze(){const files={};const walk=async dir=>{for(const e of await readdir(dir,{withFileTypes:true})){
 if(['target','artifacts','logs','baseline','.mops','core','vendor','node_modules'].includes(e.name)||e.name.startsWith('diagnostics-'))continue;
 const p=join(dir,e.name);if(e.isDirectory())await walk(p);else if(e.isFile()&&/\.(rs|mo|did|toml|lock|sh)$/.test(e.name))files[p.slice(root.length+1)]=sha(await readFile(p));
 }};await walk(join(root,arm));for(const n of ['spec/SPEC.md','spec/HEAVY.md','spec/forum.did','run-heavy.mjs','heavy-model.mjs','heavy-scenarios.mjs','conformance.mjs','rsx-client.mjs','measurement/client.mjs','measurement/forum.idl.mjs','measurement/pic-http.mjs'])files[n]=sha(await readFile(join(root,n)));return files}
const before=await freeze();await save('source-before.json',before);
const result={arm,mode:'heavy',fixture,config,samples,wasmPath,wasmSha256:sha(wasm),wasmBytes:wasm.length,gzipBytes:gzipSync(wasm).length,started:new Date().toISOString()};
const start=performance.now();let session;
try{
 session=await createSession({outputDir:out});result.session=session.receipt;const pic=session.pic;
 const id=await pic.createCanister({sender:controller,controllers:[controller],cycles:100_000_000_000_000_000n});result.canisterId=id.toText();
 const arg=arm==='rsx'?new Uint8Array():IDL.encode([],[]);await pic.installCode({canisterId:id,sender:controller,wasm:gzipSync(wasm),arg});
 const iface=arm==='rsx'?JSON.parse(await readFile(join(root,'rsx/artifacts/harbor-forum-rsx.wire.json'),'utf8')):null;
 const actors=new Map(),as=sender=>{const key=sender.toText();if(!actors.has(key))actors.set(key,arm==='rsx'?createRsxActor(pic,id,sender,iface):createForumActor(pic,id,sender));return actors.get(key)};
 result.installed=await inspectCanister(session,id,{sender:controller,label:'installed'});
 result.population=await populate(as(controller),config,data=>log({phase:'population',...data}));
 result.populated=await inspectCanister(session,id,{sender:controller,label:'populated'});
 result.populationVerification=await verifyPopulation(as,config,{full:false});
 log({phase:'population-verified'});
 const model=await setupHeavy(as,config);result.conformance=await validateHeavy(as,model);
 result.ready=await inspectCanister(session,id,{sender:controller,label:'ready'});await save('partial.json',result);
 log({phase:'heavy-conformance-passed',...result.conformance});
 result.benchmark=await benchmarkHeavy(session,id,as,model,{samples,progress:log,save:rows=>save('phases.json',rows)});
 result.beforeUpgrade=await inspectCanister(session,id,{sender:controller,label:'before-upgrade'});
 const stats=await as(anon).stats();
 // Save expected maintenance snapshots before replacement. Their previous-row
 // checksums prove these extra maps survive, beyond ordinary row counts.
 const topicExpected=model.reconcile(0n,3),authorExpected=model.rollup(0n,3);
 const upgrade=await traceCall(session,{canisterId:id,label:'same-code-upgrade',invoke:()=>pic.upgradeCanister({canisterId:id,sender:controller,wasm:gzipSync(wasm),arg,
  ...(['rsx','motoko'].includes(arm)?{upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}}:{})})});
 const after=await as(anon).stats();
 if(arm==='heap')assert.equal(after.users+after.topics+after.posts+after.likes+after.sequence,0n);
 else{
  assert.deepEqual(after,stats);
  const moderator=as(userPrincipal(1n));assert.deepEqual(ok(await moderator.reconcile_topics(0n,3)),topicExpected);
  assert.deepEqual(ok(await moderator.rollup_authors(0n,3)),authorExpected);
  assert.deepEqual(ok(await moderator.audit_content(0n,32)),model.audit(0n,32));
  assert.equal((await as(anon).stats()).sequence,model.sequence);
 }
 result.upgrade={expectedPersistence:arm!=='heap',statePreserved:hash(after)===hash(stats),summaryStateVerified:arm!=='heap',before:stats,after,instructions:upgrade.summary.groups.replicated.instructions,trace:upgrade.tracePath};
 result.afterUpgrade=await inspectCanister(session,id,{sender:controller,label:'after-upgrade'});
 const afterSources=await freeze();await save('source-after.json',afterSources);assert.deepEqual(afterSources,before,'app/harness source changed during run');assert.equal(sha(await readFile(wasmPath)),result.wasmSha256);
 result.status='PASS';result.hostMillis=performance.now()-start;await save('result.json',result);log({phase:'PASS',out,hostMillis:result.hostMillis});
}catch(error){result.status='FAIL';result.error=String(error.stack??error);result.hostMillis=performance.now()-start;await save('failure.json',result);log({phase:'FAIL',error:result.error});process.exitCode=1}
finally{if(session)await session.shutdown()}
