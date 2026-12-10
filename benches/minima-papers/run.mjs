#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile,mkdir,readFile,readdir,stat,writeFile} from 'node:fs/promises';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {N,SAMPLES,KINDS,STARTS,Oracle,checkDifference,checkGraphCandidate,matrix,selfTest} from './oracles.mjs';
import {extractPaperProfile} from './profile.mjs';
const HERE=dirname(fileURLToPath(import.meta.url));
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const json=(_,value)=>typeof value==='bigint'?value.toString():value;
const save=(path,value)=>writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});
const semantic=r=>({checksum:r.checksum,found:r.found,estimate:r.estimate,auxiliary:r.auxiliary,work:r.work,state:r.state});

export function checkInterface(iface) {
  assert.equal(iface.format,'cdk-rsx-wire-v1');assert.equal(iface.encoding,'postcard');
  const modes={noop:'update',seed:'update',freeze:'update',measure:'update',status:'query',rateless_reset:'update',rateless_difference:'query',graph_flush:'update',mutate:'update',rebuild_static:'update',phobic_indices:'query',refine_probe:'update',probe_status:'query',delete_roundtrip:'update',reject_build:'update'};
  const applicationMethods=iface.methods.filter(m=>m.name!=='set_dispatch_paused');
  assert.deepEqual(applicationMethods.map(x=>x.name).sort(),Object.keys(modes).sort());
  for(const method of applicationMethods) {
    assert.equal(method.mode,modes[method.name]);
    assert.ok(method.requestBytes<=128);assert.ok(method.responseBytes<=8192);
    assert.ok(method.requestNodes<=32);assert.ok(method.responseNodes<=1024);
  }
}
export async function loadArtifact(path,label,validateInterface=checkInterface) {
  path=resolve(path);let manifest;
  if((await stat(path)).isDirectory()) {const names=(await readdir(path)).filter(x=>x.endsWith('.manifest.json'));assert.equal(names.length,1);manifest=join(path,names[0]);}
  else {assert.ok(path.endsWith('.wasm'));manifest=path.slice(0,-5)+'.manifest.json';}
  const stem=manifest.slice(0,-'.manifest.json'.length),wasmPath=stem+'.wasm',ifacePath=stem+'.wire.json';
  const parsed=JSON.parse(await readFile(manifest,'utf8'));
  assert.equal(parsed.format,'cdk-rsx-typed-root-artifacts-v1');assert.equal(parsed.sourceUnchangedDuringBuild,true);
  const {verifyBuild}=await import('../../tests/pocketic/verify-build.mjs');
  const checked=await verifyBuild(manifest),wasm=await readFile(wasmPath),wireBytes=await readFile(ifacePath),iface=JSON.parse(wireBytes);
  assert.equal(sha(wasm),parsed.wasmSha256);assert.ok(parsed.outputs.some(x=>resolve(x.path)===ifacePath&&x.sha256===sha(wireBytes)));
  validateInterface(iface);
  const {encodeWireInit}=await import('../../tests/pocketic/wire-client.mjs');
  return {wasm,iface,init:encodeWireInit(iface,[]),receipt:{label,manifestPath:manifest,manifestSha256:sha(await readFile(manifest)),wasmPath,wasmSha256:sha(wasm),interfacePath:ifacePath,interfaceSha256:sha(wireBytes),filesChecked:checked.filesChecked,commit:parsed.commit,features:parsed.features}};
}
async function sourceReceipt() {
  const names=['run.mjs','oracles.mjs','oracles.test.mjs','profile.mjs','profile.test.mjs','README.md','../minima/measurement.mjs','../minima/run.mjs','../minima/pic-http.mjs','../../tests/pocketic/wire-client.mjs','../../tests/pocketic/wire-runtime.mjs', '../../tests/pocketic/.generated/wire-runtime.mjs', '../../tests/pocketic/.generated/wire-codec.mjs','../../tests/pocketic/verify-build.mjs','../../tests/pocketic/package-lock.json'];
  return Object.fromEntries(await Promise.all(names.map(async name=>{const path=resolve(HERE,name),bytes=await readFile(path);return[name,{path,bytes:bytes.length,sha256:sha(bytes)}];})));
}
function checkInstalled(info,artifact) {
  assert.equal(info.status.module_hash.length,1);
  assert.equal(Buffer.from(info.status.module_hash[0]).toString('hex'),artifact.receipt.wasmSha256,'Installed module differs from the verified prepared artifact');
}
function checkLayout(s) {
  assert.equal(s.seeded,N);assert.equal(s.frozen,true);assert.equal(s.blocks.length,13);
  const blocks=s.blocks.map(BigInt);assert.ok(blocks.every(x=>x>0n));assert.equal(blocks.reduce((a,b)=>a+b,0n),BigInt(s.total_blocks));
  return {collections:Object.fromEntries(KINDS.map((name,i)=>[name,{blocks:blocks[i],reservedPayloadBytes:blocks[i]*65536n}])),totalPayloadBytes:BigInt(s.total_blocks)*65536n,scope:'Live whole owner blocks; excludes physical block zero, free stable high-water capacity, retained descriptors and allocator directories. SetSketch includes its overlap peer; Aeris includes its rooted adaptive probe; Rateless includes both encoders and decoder.'};
}
async function drain(actor,groups=4) {
  for(let i=0;i<64;i++){const p=await actor.graph_flush(groups);assert.ok(Number(p.work)<=groups);if(Number(p.state)===1)return;}
  assert.fail('Bounded graph drain did not finish');
}
async function finishRateless(actor) {
  for(let i=0;i<1024;i++){const s=await actor.status();if(s.rateless_state===2)return checkDifference(await actor.rateless_difference());assert.ok(s.rateless_state<=1);await actor.measure(1,0,0n,4096);}
  assert.fail('Bounded rateless session did not finish');
}
async function phobicBijection(actor) {
  const out=[];for(let start=0;start<N;start+=128)out.push(...(await actor.phobic_indices(start,128)).map(Number));
  assert.deepEqual(out.slice().sort((a,b)=>a-b),Array.from({length:N},(_,i)=>i));
  return {members:N,unique:new Set(out).size,min:Math.min(...out),max:Math.max(...out),indexSha256:sha(JSON.stringify(out)),indices:out,scope:'Known build keys only; unknown-key membership is not asserted'};
}
async function snapshot(actor,{extra=false,epoch=0n}={}) {
  const phobic=await phobicBijection(actor),oracle=new Oracle({extra,epoch,phobic:phobic.indices}),readings=[];
  for(let kind=0;kind<13;kind++) {
    if(kind===1)continue;
    for(const start of [17n,7919n]) {
      const row={kind,mode:0,count:1,label:`lifecycle-${KINDS[kind]}`},r=await actor.measure(kind,0,start,1);
      if(kind===11)checkGraphCandidate(r,start,{extra});else oracle.check(r,row,start);
      readings.push({kind,start,result:semantic(r)});
    }
  }
  return {state:await actor.status(),readings,probe:await actor.probe_status(),phobic};
}
function argumentsOf(argv) {
  const args={};for(let i=0;i<argv.length;i++){const match=/^--([a-z-]+)$/.exec(argv[i]);assert.ok(match,`Unexpected argument ${argv[i]}`);const name=match[1];assert.ok(['artifact','reject-artifact','io-artifact','out','pocket-ic','self-test','help'].includes(name));if(['self-test','help'].includes(name))args[name]=true;else{assert.ok(argv[i+1]&&!argv[i+1].startsWith('--'));args[name]=argv[++i];}}
  return args;
}
export async function main(argv=process.argv.slice(2)) {
  const args=argumentsOf(argv);
  if(args.help){console.log('node benches/minima-papers/run.mjs --artifact NORMAL --reject-artifact REJECT --io-artifact IO --out NEW_DIR [--pocket-ic BINARY]\nnode benches/minima-papers/run.mjs --self-test');return;}
  if(args['self-test']){console.log(JSON.stringify(selfTest(),json,2));return;}
  for(const name of ['artifact','reject-artifact','io-artifact','out'])assert.ok(args[name],`Missing --${name}`);
  const output=resolve(args.out);await mkdir(output);const rows=[],profiles=[],diagnostic=[],lifecycle=[],setup=[];
  let session,normal,rejected,io,provenance;
  const {createSession,traceCall,inspectCanister}=await import('../minima/measurement.mjs');
  const {stats,executionRows}=await import('../minima/run.mjs');
  const {createWireActor}=await import('../../tests/pocketic/wire-client.mjs');
  try {
    provenance=await sourceReceipt();await save(join(output,'sources.json'),provenance);
    [normal,rejected,io]=await Promise.all([loadArtifact(args.artifact,'primary'),loadArtifact(args['reject-artifact'],'reject-contract'),loadArtifact(args['io-artifact'],'io-counts')]);
    assert.notEqual(normal.receipt.wasmSha256,rejected.receipt.wasmSha256);assert.notEqual(normal.receipt.wasmSha256,io.receipt.wasmSha256);
    assert.ok(!normal.receipt.features.includes('io-counts'));assert.ok(io.receipt.features.includes('io-counts'));assert.ok(rejected.receipt.features.includes('reject-contract'));
    await save(join(output,'artifacts.json'),{normal:normal.receipt,rejected:rejected.receipt,io:io.receipt});
    session=await createSession({outputDir:output,...(args['pocket-ic']?{binaryPath:args['pocket-ic']}:{})});
    const id=await session.pic.createCanister({cycles:100_000_000_000_000_000n});
    await session.pic.installCode({canisterId:id,wasm:normal.wasm,arg:normal.init});
    const actor=createWireActor({pic:session.pic,canisterId:id,interface:normal.iface});
    const upgrade=async artifact=>{await session.pic.upgradeCanister({canisterId:id,wasm:artifact.wasm,arg:artifact.init,upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});checkInstalled(await inspectCanister(session,id),artifact);};
    const empty=await inspectCanister(session,id,{label:'empty'});checkInstalled(empty,normal);setup.push(empty);
    for(let start=0;start<N;start+=32) {const r=await actor.seed(start,32);assert.equal(r.found,32);assert.equal(BigInt(r.checksum),BigInt(start+32));}
    const built=await traceCall(session,{canisterId:id,label:'setup-static-build-graph-and-probe',invoke:()=>actor.freeze(),expectedCalls:1});
    executionRows(built,'freeze',1);
    setup.push({label:'static-build-plus-initial-graph-and-aeris-probe-setup',measurement:built.value,summary:built.summary});
    // Persist pending vertex updates and a nonterminal decoder through KEEP.
    const partial=await actor.graph_flush(1);assert.equal(partial.state,0);assert.ok(BigInt(partial.checksum)>0n);
    await actor.rateless_reset();
    for(let i=0;i<64;i++){let s=await actor.status();if(s.rateless_state===1&&s.rateless_received>=1)break;await actor.measure(1,0,0n,s.rateless_state===1?1:32);}
    const pending=await actor.status();assert.equal(pending.rateless_state,1);assert.ok(pending.rateless_received>=1);assert.ok(pending.graph_pending>0);
    await assert.rejects(()=>actor.measure(11,0,17n,1),/Graph updates must be flushed/);
    await upgrade(normal);assert.deepEqual(await actor.status(),pending);
    await drain(actor);const recovered=await finishRateless(actor);
    lifecycle.push({name:'pending-decoder-and-graph-flush-keep',status:'PASS',before:pending,after:await actor.status(),recovered});
    const baseline=await snapshot(actor),oracle=new Oracle({phobic:baseline.phobic.indices});const layout=checkLayout(baseline.state);
    setup.push(await inspectCanister(session,id,{label:'populated'}));
    await save(join(output,'baseline.json'),baseline);await save(join(output,'layout.json'),layout);
    const cases=matrix();
    for(const row of cases) {
      if(row.kind===1)await actor.rateless_reset();
      const warm=await actor.measure(row.kind,row.mode,STARTS[0],row.count);oracle.check(warm,row,STARTS[0]);
      if(row.kind===1)await actor.rateless_reset();
      const replies=[],models=[];
      const measurement=await traceCall(session,{canisterId:id,label:`primary-${row.label}`,expectedCalls:SAMPLES,invoke:async()=>{
        for(const start of STARTS){const r=await actor.measure(row.kind,row.mode,start,row.count);replies.push(r);models.push(oracle.check(r,row,start));}return replies;
      }});
      const executions=executionRows(measurement,'measure',SAMPLES);
      const result={...row,samples:SAMPLES,starts:STARTS,operationsPerCall:row.kind===1?null:row.count,budgetPerCall:row.kind===1?row.count:undefined,actualWork:row.kind===1?stats(replies.map(x=>x.work)):undefined,instructions:stats(executions.map(x=>x.instructions)),bodyCounter0:stats(replies.map(x=>x.body_instructions)),heapPageAccessInstructions:stats(executions.map(x=>x.pageAccessInstructions)),accessedHeapRegions:stats(executions.map(x=>x.accessedPages)),dirtyHeapRegions:stats(executions.map(x=>x.dirtyPages)),cycleDebit:measurement.metadata.cycleDebit,hostWindowMillis:measurement.hostMillis,hostTimeScope:'Diagnostic client-window elapsed including transport, Node reply checks and serialization; not per-call IC execution latency or throughput',models,replies,tracePath:measurement.tracePath,scope:row.kind===1?'Complete update executions along a retained rateless progress trajectory; preserve each reply/work/status. Software IO counters disabled; body Counter0 separate, no no-op subtraction.':'Complete update endpoint including Wire/cleanup/page charges; software IO counters disabled and IO fields uncollected zeros. Body Counter0 separate; no no-op subtraction.'};
      rows.push(result);await appendFile(join(output,'rows.ndjson'),JSON.stringify(result,json)+'\n');
      if(row.kind===1)checkDifference(await (async()=>{await finishRateless(actor);return actor.rateless_difference();})());
    }
    // One bounded instruction profile per family, each paired with an ordinary
    // capture of the same logical input/phase on the primary artifact.
    for(let kind=0;kind<13;kind++) {
      const row=cases.find(r=>r.kind===kind),start=17n;
      if(kind===1)await actor.rateless_reset();
      const before=await traceCall(session,{canisterId:id,label:`profile-control-${KINDS[kind]}`,expectedCalls:1,invoke:()=>actor.measure(kind,row.mode,start,1)});
      if(kind===1)await actor.rateless_reset();
      const after=await traceCall(session,{canisterId:id,label:`profile-${KINDS[kind]}`,profile:true,expectedCalls:1,invoke:()=>actor.measure(kind,row.mode,start,1)});
      executionRows(before,'measure',1);executionRows(after,'measure',1);
      oracle.check(before.value,{...row,count:1},start);oracle.check(after.value,{...row,count:1},start);
      assert.deepEqual(semantic(after.value),semantic(before.value));
      profiles.push({kind,name:KINDS[kind],profile:extractPaperProfile(after),control:before.summary,profiled:after.summary,controlTracePath:before.tracePath,profileTracePath:after.tracePath,observerInstructionDelta:BigInt(after.summary.groups.replicated.instructions)-BigInt(before.summary.groups.replicated.instructions),controlReply:before.value,profileReply:after.value,scope:'Paired logical work with explicit Rateless reset outside each window. Complete reconciled instruction/block/API/page ledger; bounded physical stack attribution is explicitly partial when its observation limit is reached. Observed observer/artifact delta includes layout effects, is diagnostic and is never subtracted from primary totals'});
    }
    await finishRateless(actor);
    // Same Data and application work, with collection-provider counters compiled
    // in. This artifact's costs are never combined with primary instructions.
    await upgrade(io);
    for(const row of cases) {
      if(row.kind===1)await actor.rateless_reset();
      const captured=await traceCall(session,{canisterId:id,label:`diagnostic-${row.label}`,expectedCalls:1,invoke:()=>actor.measure(row.kind,row.mode,STARTS[0],row.count)});
      executionRows(captured,'measure',1);const r=captured.value;oracle.check(r,row,STARTS[0],{io:true});
      diagnostic.push({...row,start:STARTS[0],result:r,completeEndpoint:captured.summary,cycleDebit:captured.metadata.cycleDebit,tracePath:captured.tracePath,scope:'Instrumented companion. Counts collection-provider payload spans/calls only, excluding allocation/growth/initialization through allocate. These are not exhaustive IC API counts.'});
    }
    await upgrade(normal);await finishRateless(actor);
    const afterMeasurements=await snapshot(actor);assert.deepEqual(afterMeasurements.state.blocks,baseline.state.blocks);
    assert.deepEqual(afterMeasurements.readings,baseline.readings);assert.deepEqual(afterMeasurements.probe,baseline.probe);
    await assert.rejects(()=>upgrade(rejected),/root catalog rejected[\s\S]*CanisterCalledTrap/);
    assert.deepEqual((await snapshot(actor)).readings,baseline.readings);
    lifecycle.push({name:'wrong-contract-rejected-before-open',status:'PASS'});
    const rejectedBefore=await snapshot(actor);assert.deepEqual((await actor.reject_build()).map(BigInt),[1n,1n,1n]);assert.deepEqual(await snapshot(actor),rejectedBefore);
    lifecycle.push({name:'all-three-static-builder-rejections-preserve-owner',status:'PASS'});
    const deletion=await actor.delete_roundtrip();assert.deepEqual(deletion.map(BigInt),[1n,1n,1n,BigInt(N),BigInt(N),BigInt(N)]);
    assert.deepEqual((await snapshot(actor)).readings,baseline.readings);
    lifecycle.push({name:'authorized-memento-breadcrumb-aeris-delete-and-reinsert',status:'PASS',deletion});
    await assert.rejects(()=>actor.rebuild_static(true),/paper static rebuild rollback/);
    assert.deepEqual(await snapshot(actor),rejectedBefore);
    lifecycle.push({name:'static-rebuild-trap-rolls-back-payload-ownership-and-epoch',status:'PASS'});
    await assert.rejects(()=>actor.mutate(true),/paper collection mutation rollback/);
    assert.deepEqual(await snapshot(actor),rejectedBefore);
    lifecycle.push({name:'mutable-payload-trap-rollback',status:'PASS'});
    assert.equal(BigInt((await actor.probe_status())[1]),1n);const refined=await actor.refine_probe();assert.deepEqual(refined.map(BigInt),[277n,1n,0n,1n]);
    const probe=await actor.probe_status();assert.deepEqual(probe.map(BigInt),[277n,0n,1n,1n,1n,1n]);await upgrade(normal);assert.deepEqual(await actor.probe_status(),probe);
    lifecycle.push({name:'confirmed-aeris-false-positive-refinement-keep',status:'PASS',probe});
    await actor.rebuild_static(false);const rebuilt=await snapshot(actor,{epoch:1n});await upgrade(normal);assert.deepEqual(await snapshot(actor,{epoch:1n}),rebuilt);
    lifecycle.push({name:'committed-static-replacement-keep',status:'PASS',epoch:1});
    await actor.mutate(false);const changed=await actor.status();assert.equal(changed.extra_live,true);assert.equal(BigInt(changed.omni_count),BigInt(N+1));assert.equal(BigInt(changed.dd_count),BigInt(N+1));
    assert.ok(changed.graph_pending>0);const partialExtra=await actor.graph_flush(1);assert.equal(partialExtra.state,0);const extraPending=await actor.status();
    await upgrade(normal);assert.deepEqual(await actor.status(),extraPending);await drain(actor);
    const final=await snapshot(actor,{extra:true,epoch:1n});await upgrade(normal);assert.deepEqual(await snapshot(actor,{extra:true,epoch:1n}),final);
    lifecycle.push({name:'committed-fresh-record-and-edge-progress-keep',status:'PASS',after:final.state});
    const memory=await inspectCanister(session,id,{label:'final'});await save(join(output,'final.json'),final);
    const finalProvenance=await sourceReceipt();assert.deepEqual(finalProvenance,provenance,'Harness changed during the run');
    const result={status:'PASS',population:N,samples:SAMPLES,primaryArtifact:normal.receipt,diagnosticArtifact:io.receipt,rejectedArtifact:rejected.receipt,setup,layout,memory,rows,profiles,diagnostic,lifecycle,provenance,scope:'Fixed supported variants, observed native/IC qualification only. No published asymptotic cost inheritance or complete-inventory cost claim.'};
    await save(join(output,'result.json'),result);console.log(JSON.stringify({status:'PASS',rows:rows.length,primaryCalls:rows.length*SAMPLES,profiles:profiles.length,lifecycle:lifecycle.length},json,2));
  } catch(error) {
    await save(join(output,'failure.json'),{status:'FAIL',error:String(error),stack:error.stack,rows,profiles,diagnostic,lifecycle,setup,artifacts:{normal:normal?.receipt,rejected:rejected?.receipt,io:io?.receipt}});throw error;
  } finally {if(session)await session.shutdown();}
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)await main();
