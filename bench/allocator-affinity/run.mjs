#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createSession, traceCall, inspectCanister, json} from '../minima/measurement.mjs';
import {profileDetails} from '../minima/run.mjs';
import {createWireActor, encodeWireInit} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {verifyBuild} from '../../tests/pocketic/verify-build.mjs';

const here=dirname(fileURLToPath(import.meta.url));
const option=name=>process.argv.find(v=>v.startsWith(`--${name}=`))?.slice(name.length+3);
const required=name=>{const value=option(name); assert.ok(value,`Missing --${name}=`); return resolve(value)};
const output=required('out'), binary=required('pocket-ic');
const N=512, W=24, SAMPLES=16;
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const save=(name,value)=>writeFile(join(output,name),JSON.stringify(value,json,2)+'\n',{flag:'wx'});
const keys=(start,count)=>Array.from({length:count},(_,i)=>(start+i*97)%N);
const sum=a=>a.reduce((s,v)=>s+v,0n);
const initial=()=>Array.from({length:N},(_,i)=>Array.from({length:W},(_,j)=>BigInt(i*37+j*13+11)));
const model=()=>({hot:initial(),cold:initial(),cacheHot:initial(),cacheCold:initial(),revision:0n});
const scratch=()=>[17,73,200,1300,4096,17000,65536].reduce((s,n)=>s+BigInt(Math.floor(n/2)*49),0n);
function snapshot(m) {return {hot:sum(m.hot.map(sum)),cold:sum(m.cold.map(sum)),cache_hot:sum(m.cacheHot.map(sum)),cache_cold:sum(m.cacheCold.map(sum)),rows:BigInt(N),revision:m.revision}}
function expected(m,method,args) {
  const [start,count,pressure]=args;
  if(method==='read'||method==='query_read')return sum(keys(start,count).map(k=>sum(m.hot[k])+sum(m.cold[k])+(m.cacheHot.length?sum(m.cacheHot[k])+sum(m.cacheCold[k]):0n)));
  if(method==='clone_rows')return sum(keys(start,count).map(k=>sum(m.cold[k])));
  if(method==='mixed') {
    let total=0n;
    for(const k of keys(start,count)) {m.hot[k][0]++;total+=sum(m.cold[k]); if(m.cacheHot.length){m.cacheHot[k][0]++;total+=sum(m.cacheCold[k]);}}
    m.revision++;
    return total+(pressure?scratch():0n);
  }
  if(method==='churn') {
    let total=0n;
    for(let i=0;i<start;i++){const k=i*98%N;m.hot[k][0]++;total+=sum(m.hot[k]);}
    m.revision++;return total+scratch();
  }
  throw Error('unknown model '+method);
}
function stats(values) {
  const a=values.map(Number).sort((a,b)=>a-b), total=a.reduce((s,v)=>s+v,0);
  return {samples:a.length,total,min:a[0],max:a.at(-1),mean:total/a.length,p50:a[Math.floor((a.length-1)*0.5)],p95:a[Math.ceil((a.length-1)*0.95)]};
}
const hostPaths=[fileURLToPath(import.meta.url),join(here,'../minima/measurement.mjs'),join(here,'../minima/pic-http.mjs'),join(here,'../minima/run.mjs'),join(here,'../../cdk-rsx/ver1/tools/wire-client.mjs'),join(here,'../../tests/pocketic/verify-build.mjs'),process.execPath,binary];
const hostHashes=async()=>Object.fromEntries(await Promise.all(hostPaths.map(async p=>[resolve(p),sha(await readFile(p))])));
await mkdir(output,{recursive:false});
const hostBefore=await hostHashes();
const receipts=[], rows=[], checks=[], profiles=[];
let session;
try {
  session=await createSession({outputDir:output,binaryPath:binary});
  const loadedBefore=sha(await readFile(`/proc/${session.receipt.serverPid}/exe`));
  assert.equal(loadedBefore,session.receipt.binarySha256);
  await save('host-before.json',{node:process.version,argv:process.argv,hashes:hostBefore,loadedServerSha256:loadedBefore,scope:'One owned server/instance; two placement intents on one exact canonical artifact. Global policy unchanged; hints select Nyxus small slabs only.'});
  for(const policy of ['default','hinted']) {
    const hot=policy==='default'?128:0, cold=policy==='default'?128:255;
    const stem=required('artifact'), manifestPath=stem+'.manifest.json';
    const before=await verifyBuild(manifestPath);
    const wasm=await readFile(stem+'.wasm'), iface=JSON.parse(await readFile(stem+'.wire.json','utf8'));
    assert.equal(sha(wasm),before.manifest.wasmSha256);
    const id=await session.pic.createCanister({cycles:1_000_000_000_000_000n});
    const init=encodeWireInit(iface,[]);
    await session.pic.installCode({canisterId:id,wasm:gzipSync(wasm),arg:init});
    const actor=createWireActor({pic:session.pic,canisterId:id,interface:iface});
    await actor.seed(N,W,hot,cold); await actor.refill_cache(N,W);
    const m=model();
    assert.deepEqual(await actor.snapshot(),snapshot(m));
    assert.equal(await actor.priority(),128);
    await save(`layout-${policy}-seeded.json`,await actor.layout());
    const pagesBefore=await actor.pages();
    await inspectCanister(session,id,{label:policy+'-seeded'});
    async function batch(label,method,parameters,samples=SAMPLES,{profile=false}={}) {
      // One preceding warmup, accounted for in the state model, then consecutive
      // measured calls. No warmups occur between calls in a batch.
      const warm=parameters(0); assert.equal(BigInt(await actor[method](...warm)),expected(m,method,warm));
      let companion=null;
      if(profile) {
        const args=parameters(1), wanted=expected(m,method,args);
        const reference=await traceCall(session,{canisterId:id,label:policy+'-'+label+'-reference',expectedCalls:1,invoke:async()=>{
          const result=await actor[method](...args);assert.equal(BigInt(result),wanted);return result;
        }});
        assert.equal(reference.summary.memoryDetailsComplete,true);
        assert.equal(reference.summary.observedExecutions,1);
        companion={tracePath:reference.tracePath,execution:reference.summary.rows.find(r=>r.category!=='inspection')};
      }
      const replies=[], times=[];
      const capture=await traceCall(session,{canisterId:id,label:policy+'-'+label,profile,expectedCalls:samples,invoke:async()=>{
        for(let i=0;i<samples;i++) {
          const args=parameters(i+1), wanted=expected(m,method,args), begin=performance.now();
          const result=await actor[method](...args);times.push(performance.now()-begin);
          assert.equal(BigInt(result),wanted,policy+' '+method+' reply '+i);replies.push(result);
        }
        return replies;
      }});
      assert.equal(capture.summary.observedExecutions,samples,'one actual execution per measured call');
      assert.equal(capture.summary.memoryDetailsComplete,true);
      const executions=capture.summary.rows.filter(r=>r.category!=='inspection');
      for(const row of executions){assert.equal(row.attempt.status,'completed');assert.equal(row.moduleHash,sha(wasm));}
      const result={policy,label,method,samples,instructions:stats(executions.map(r=>r.instructions)),heapPageFees:stats(executions.map(r=>r.pageAccessInstructions)),accessed64KiBRegions:stats(executions.map(r=>r.accessedPages)),dirtyTrackingAvailable:capture.trace.executions.filter(e=>!e.api_type.toLowerCase().includes('inspect')).every(e=>e.dirty_pages_tracked),dirty64KiBRegions:capture.trace.executions.filter(e=>!e.api_type.toLowerCase().includes('inspect')).every(e=>e.dirty_pages_tracked)?stats(executions.map(r=>r.dirtyPages)):null,hostLatencyMillis:stats(times),tracePath:capture.tracePath,replies,cycleDebit:capture.metadata.cycleDebit,profile};
      rows.push(result); await save(`row-${policy}-${label}.json`,result);
      if(profile){const detail=profileDetails(capture);profiles.push({policy,label,...detail,unprofiledCompanion:companion,observerInstructionDelta:BigInt(detail.instructions)-BigInt(companion.execution.instructions)});}
      assert.deepEqual(await actor.snapshot(),snapshot(m));
      return result;
    }
    const params=i=>[(17+i*7919)%N,32];
    await batch('read','read',params);
    await batch('query','query_read',params,8);
    await batch('mixed','mixed',i=>[...params(i),false]);
    await batch('pressure','mixed',i=>[...params(i),true]);
    await batch('clones','clone_rows',i=>[...params(i),cold]);
    await batch('churn','churn',()=>[4,cold,hot],8);
    await batch('read-after-churn','read',params);
    await batch('profile-read','read',()=>[123,32],1,{profile:true});
    await batch('profile-mixed','mixed',()=>[123,32,false],1,{profile:true});
    // Full pressure work remains measured above; its old diagnostic profile
    // truncated stack details, so only complete read/mixed profiles qualify.
    const rollbackBefore=await actor.snapshot();
    await assert.rejects(()=>actor.trap_after_churn(),/affinity rollback probe/);
    assert.deepEqual(await actor.snapshot(),rollbackBefore);
    assert.equal(await actor.priority(),128,'trap restores scoped priority control');
    checks.push(policy+': actual trap restores retained collections, allocator metadata and transient cache writes');
    const beforeKeep=snapshot(m);
    await session.pic.upgradeCanister({canisterId:id,wasm:gzipSync(wasm),arg:init,upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
    m.cacheHot=[];m.cacheCold=[];
    assert.equal(await actor.priority(),128,'KEEP initializes default priority');
    assert.deepEqual(await actor.snapshot(),snapshot(m));
    assert.equal(snapshot(m).hot,beforeKeep.hot);assert.equal(snapshot(m).cold,beforeKeep.cold);
    assert.equal(snapshot(m).cache_hot,0n);
    await actor.refill_cache(N,W);m.cacheHot=initial();m.cacheCold=initial();
    assert.deepEqual(await actor.snapshot(),snapshot(m));
    await batch('read-after-keep','read',params,8);
    await batch('mixed-after-keep','mixed',i=>[...params(i),false],8);
    checks.push(policy+': exact-artifact KEEP drains Global cache, preserves retained collections and permits fresh read/write/allocate');
    await save(`layout-${policy}-final.json`,await actor.layout());
    const pagesAfter=await actor.pages();
    const inspection=await inspectCanister(session,id,{label:policy+'-final'});
    const after=await verifyBuild(manifestPath);
    assert.equal(after.manifest.wasmSha256,before.manifest.wasmSha256);
    receipts.push({policy,canisterId:id.toText(),manifestPath,wasmSha256:sha(wasm),filesChecked:after.filesChecked,pagesBefore,pagesAfter,finalSnapshot:snapshot(m),memory:inspection.status.memory_metrics});
  }
  const hostAfter=await hostHashes(); assert.deepEqual(hostAfter,hostBefore);
  const loadedAfter=sha(await readFile(`/proc/${session.receipt.serverPid}/exe`)); assert.equal(loadedAfter,session.receipt.binarySha256);
  await save('profiles.json',profiles);
  await save('result.json',{status:'PASS',checks,artifacts:receipts,rows,hostBefore,hostAfter,loadedServerBefore:loadedBefore,loadedServerAfter:loadedAfter,server:session.receipt,workload:{rows:N,width:W,samples:SAMPLES},limitations:['Dedicated mixed placement fixture; not a full RRT/Heavy16 latency/recovery qualification.','Priority0/255 supplied only around allocations (default128 skips fixture scope entry); no priority scope on ordinary reads.','Global allocations ignore priority; their buffers remain an unchanged algorithm/control workload.','Host latencies include PocketIC HTTP overhead and concurrent machine work.','Query dirty unions are unavailable when dirty_pages_tracked=false.','Full pressure instruction/page counters are measured; no complete pressure stack-origin claim.'],scope:'Complete generated endpoint instructions, actual64KiB accessed/dirty region unions, exact replies/state, allocation/reallocation/free pressure, queries, clones, rollback and drained exact-artifact KEEP. No instruction subtraction.'});
  console.log('PASS both placement intents; '+rows.length+' measured rows');
} catch(error) {
  await save('failure.json',{error:String(error.stack??error),checks,artifacts:receipts,rows,profiles});throw error;
} finally {if(session)await session.shutdown()}
