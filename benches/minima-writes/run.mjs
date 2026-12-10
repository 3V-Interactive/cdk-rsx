#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile,mkdir,readFile,writeFile} from 'node:fs/promises';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {createWireActor} from '../../tests/pocketic/wire-client.mjs';
import {createSession,traceCall,inspectCanister,json} from '../minima/measurement.mjs';
import {stats} from '../minima/run.mjs';
import {loadArtifact} from '../minima-papers/run.mjs';
import {SAMPLES,STARTS,WARM_START,check,matrix,selfTest} from './oracles.mjs';
import {logicalExecutions} from './executions.mjs';
const HERE=dirname(fileURLToPath(import.meta.url));
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const save=(path,value)=>writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});
export function checkInterface(iface){
  assert.equal(iface.format,'cdk-rsx-wire-v1');assert.equal(iface.encoding,'postcard');
  const modes={noop:'update',exercise:'update',mark:'update',status:'query'};
  const applicationMethods=iface.methods.filter(m=>m.name!=='set_dispatch_paused');
  assert.deepEqual(applicationMethods.map(x=>x.name).sort(),Object.keys(modes).sort());
  for(const method of applicationMethods){assert.equal(method.mode,modes[method.name]);assert.ok(method.requestBytes<=128&&method.responseBytes<=2048);assert.ok(method.requestNodes<=32&&method.responseNodes<=128);}
}
async function sources(){
  const names=['run.mjs','oracles.mjs','oracles.test.mjs','executions.mjs','executions.test.mjs','compare.mjs','README.md','../minima/measurement.mjs','../minima/run.mjs','../minima/sketches.mjs','../minima/pic-http.mjs','../minima-papers/run.mjs','../../tests/pocketic/wire-client.mjs','../../tests/pocketic/wire-runtime.mjs', '../../tests/pocketic/.generated/wire-runtime.mjs', '../../tests/pocketic/.generated/wire-codec.mjs','../../tests/pocketic/verify-build.mjs','../../tests/pocketic/package-lock.json'];
  return Object.fromEntries(await Promise.all(names.map(async name=>{const path=resolve(HERE,name),bytes=await readFile(path);return [name,{path,bytes:bytes.length,sha256:sha(bytes)}]})));
}
function installed(info,artifact){assert.equal(info.status.module_hash.length,1);assert.equal(Buffer.from(info.status.module_hash[0]).toString('hex'),artifact.receipt.wasmSha256);}
function argsOf(argv){
  const result={};for(let i=0;i<argv.length;i++){assert.match(argv[i],/^--[a-z-]+$/);const key=argv[i].slice(2);assert.ok(['artifact','reject-artifact','out','pocket-ic','counts','families','modes','self-test','help'].includes(key));if(['help','self-test'].includes(key))result[key]=true;else{assert.ok(argv[i+1]&&!argv[i+1].startsWith('--'));result[key]=argv[++i];}}return result;
}
export async function main(argv=process.argv.slice(2)){
  const args=argsOf(argv);
  if(args.help){console.log('node benches/minima-writes/run.mjs --artifact DIR --reject-artifact DIR --out NEW_DIR [--pocket-ic BIN] [--counts 1,32,256,1024] [--families FixedVec,SlotArena] [--modes 0,1]\nnode benches/minima-writes/run.mjs --self-test');return;}
  if(args['self-test']){console.log(JSON.stringify(selfTest(),json,2));return;}
  assert.ok(args.artifact&&args.out,'--artifact and --out are required');
  const selected=args.families?new Set(args.families.split(',')):null;
  const cases=matrix(args.counts?args.counts.split(',').map(Number):undefined,args.modes?args.modes.split(',').map(Number):null).filter(row=>!selected||selected.has(row.family));
  assert.ok(cases.length);if(selected)assert.deepEqual(new Set(cases.map(x=>x.family)),selected);
  const out=resolve(args.out);await mkdir(out);let session,normal,rejected;const rows=[],lifecycle=[];
  try{
    const provenance=await sources();await save(join(out,'sources.json'),provenance);
    normal=await loadArtifact(args.artifact,'writes-primary',checkInterface);
    if(args['reject-artifact'])rejected=await loadArtifact(args['reject-artifact'],'writes-reject',checkInterface);
    if(rejected){assert.notEqual(normal.receipt.wasmSha256,rejected.receipt.wasmSha256);assert.ok(rejected.receipt.features.includes('reject-contract'));}
    await save(join(out,'artifacts.json'),{normal:normal.receipt,rejected:rejected?.receipt});
    session=await createSession({outputDir:out,...(args['pocket-ic']?{binaryPath:args['pocket-ic']}:{})});
    const id=await session.pic.createCanister({cycles:100_000_000_000_000_000n});await session.pic.installCode({canisterId:id,wasm:normal.wasm,arg:normal.init});
    const actor=createWireActor({pic:session.pic,canisterId:id,interface:normal.iface});
    const upgrade=async artifact=>{await session.pic.upgradeCanister({canisterId:id,wasm:artifact.wasm,arg:artifact.init,upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});installed(await inspectCanister(session,id),artifact);};
    const initial=await inspectCanister(session,id,{label:'initial'});installed(initial,normal);
    assert.deepEqual(await actor.status(),{calls:0n,last_checksum:0n,marker:7n,allocated_blocks:1n});
    await actor.mark(123456n,false);let state=await actor.status();assert.equal(BigInt(state.marker),123456n);
    await assert.rejects(()=>actor.mark(987654n,true));assert.deepEqual(await actor.status(),state);lifecycle.push({name:'stable-write-trap-rollback',status:'PASS',state});
    await upgrade(normal);assert.deepEqual(await actor.status(),state);lifecycle.push({name:'same-wasm-keep-stable-marker',status:'PASS',state});
    if(rejected){await assert.rejects(()=>upgrade(rejected));assert.deepEqual(await actor.status(),state);installed(await inspectCanister(session,id),normal);lifecycle.push({name:'contract-rejection-rollback',status:'PASS'});}else lifecycle.push({name:'contract-rejection-rollback',status:'NOT_RUN'});
    await actor.noop();const noop=await traceCall(session,{canisterId:id,label:'noop',expectedCalls:SAMPLES,invoke:async()=>{for(let i=0;i<SAMPLES;i++)await actor.noop();}});
    const noops=logicalExecutions(noop,{method:'noop',calls:SAMPLES,moduleHash:normal.receipt.wasmSha256});
    await save(join(out,'noop.json'),{instructions:stats(noops.perCall.map(x=>x.instructions)),heapPageFees:stats(noops.perCall.map(x=>x.heapPageFees)),attemptAccounting:noops.attemptAccounting,cycleDebit:noop.metadata.cycleDebit});
    for(const row of cases){
      const warm=await actor.exercise(row.kind,row.mode,row.count,WARM_START);
      await appendFile(join(out,'warmups.ndjson'),JSON.stringify({label:row.label,start:WARM_START,reply:warm},json)+'\n');check(warm,row,WARM_START);
      const replies=[],models=[];
      const measurement=await traceCall(session,{canisterId:id,label:row.label,expectedCalls:SAMPLES,invoke:async()=>{
        for(const [sample,start] of STARTS.entries()){
          const reply=await actor.exercise(row.kind,row.mode,row.count,start);
          await appendFile(join(out,'replies.ndjson'),JSON.stringify({label:row.label,sample,start,kind:row.kind,mode:row.mode,count:row.count,reply},json)+'\n');
          replies.push(reply);models.push(check(reply,row,start));
        }
      }});
      const executions=logicalExecutions(measurement,{method:'exercise',calls:SAMPLES,moduleHash:normal.receipt.wasmSha256});
      const completed={...row,samples:SAMPLES,starts:STARTS,replies,models,
        instructions:stats(executions.perCall.map(x=>x.instructions)),bodyCounter0:stats(replies.map(x=>x.body_instructions)),
        heapPageFees:stats(executions.perCall.map(x=>x.heapPageFees)),accessedHeapRegions:stats(executions.perCall.map(x=>x.accessedHeapRegions)),dirtyHeapRegions:stats(executions.perCall.map(x=>x.dirtyHeapRegions)),
        committedInstructions:stats(executions.perCall.map(x=>x.committedInstructions)),abortedInstructions:stats(executions.perCall.map(x=>x.abortedInstructions)),
        committedHeapPageFees:stats(executions.perCall.map(x=>x.committedHeapPageFees)),abortedHeapPageFees:stats(executions.perCall.map(x=>x.abortedHeapPageFees)),attemptCounts:stats(executions.perCall.map(x=>x.attemptCount)),
        executionGroups:executions.perCall,attemptAccounting:executions.attemptAccounting,
        work:stats(replies.map(x=>x.work)),reservedBlocks:stats(replies.map(x=>x.reserved_blocks)),
        cycleDebit:measurement.metadata.cycleDebit,hostMillis:measurement.hostMillis,tracePath:measurement.tracePath};
      rows.push(completed);await appendFile(join(out,'completed-rows.ndjson'),JSON.stringify(completed,json)+'\n');
      state=await actor.status();assert.equal(BigInt(state.allocated_blocks),1n);assert.equal(BigInt(state.calls),BigInt(rows.length*(SAMPLES+1)));assert.equal(BigInt(state.last_checksum),models.at(-1).checksum);
      console.log(JSON.stringify({completed:rows.length,total:cases.length,label:row.label,instructions:completed.instructions.mean},json));
    }
    const before=await actor.status();await upgrade(normal);assert.deepEqual(await actor.status(),before);
    await actor.mark(654321n,false);assert.equal(BigInt((await actor.status()).marker),654321n);await upgrade(normal);assert.equal(BigInt((await actor.status()).marker),654321n);
    lifecycle.push({name:'post-pipelines-keep-and-fresh-stable-write',status:'PASS',state:await actor.status()});
    const final=await inspectCanister(session,id,{label:'final'});assert.deepEqual(await sources(),provenance,'host source changed during run');
    const result={status:'PASS',samples:SAMPLES,rows,lifecycle,initial,final,artifacts:{normal:normal.receipt,rejected:rejected?.receipt},provenance,
      scope:'All selected temporary complete write lifecycles, with guest preparation, independent exact count/checksum oracle, guest representation/behavior checks and retirement. Per-logical-call instruction and known page counters include discarded attempts; accessed/dirty region statistics describe committed attempts, whose memory detail is mandatory. Unavailable discarded ranges remain explicit. Approximate estimates remain approximate; guest scalar/reference merge laws are checked. Reserved blocks are observed live reservations before retirement, not internal allocation peaks. Existing round4 persistent mutation controls are separate.'};
    await save(join(out,'result.json'),result);console.log(JSON.stringify({status:'PASS',rows:rows.length,calls:rows.length*SAMPLES,lifecycle:lifecycle.length},json,2));
  }catch(error){await save(join(out,'failure.json'),{status:'FAIL',error:String(error),stack:error.stack,rows,lifecycle,artifacts:{normal:normal?.receipt,rejected:rejected?.receipt}});throw error;}
  finally{if(session)await session.shutdown();}
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)await main();
