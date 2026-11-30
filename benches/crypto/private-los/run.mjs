#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {appendFile,mkdir,readFile,readdir,writeFile} from 'node:fs/promises';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {localTools} from '../gc-artifacts.mjs';
import {blockedRows,csv,median,options,selectedRows} from './matrix.mjs';
import {visible,proximity} from './oracle.mjs';
import {SUITE as GC_SUITE} from '../garbled-circuit/matrix.mjs';

const HERE=dirname(fileURLToPath(import.meta.url)),ROOT=resolve(HERE,'../../..');
const json=(_,v)=>typeof v==='bigint'?v.toString():v;
const save=(path,v)=>writeFile(path,JSON.stringify(v,json,2)+'\n',{flag:'wx'});
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const unwrap=v=>v===null?null:v?.some??v;
const HELP=`Usage: node benches/crypto/private-los/run.mjs --artifact DIR --reference JSON --reference-receipt JSON --out NEW_DIR --pocket-ic BINARY
  --batches 1,10,100  Actual independent queries; optional explicit 1000
  --samples 1|2|3    Fresh staged cohorts, default 2
  --seed U64         Public fixture seed matching native reference, default 1
  --cases IDs        Select program.stage IDs from --dry-run
  --correctness-only --instrumented  Structural image; no cost rows
  --dry-run          Print additive matrix without a server
No actual IC OT or complete private protocol is measured. No extrapolation.
`;
function commit(path){const r=spawnSync('git',['-C',path,'rev-parse','HEAD'],{encoding:'utf8'});assert.equal(r.status,0,r.stderr);return r.stdout.trim();}
async function sources(){
  const files=[];
  async function visit(path){for(const d of await readdir(path,{withFileTypes:true})){const p=join(path,d.name);if(d.isDirectory())await visit(p);else if(!d.name.endsWith('.pyc'))files.push(p);}}
  await visit(HERE);
  await visit(join(HERE,'../private-proximity'));
  files.push(...[
    'benches/crypto/Cargo.toml','benches/crypto/Cargo.lock','cdk-rsx/Cargo.toml','cdk-rsx/Cargo.lock','benches/crypto/gc-artifacts.mjs','benches/crypto/native-reference-receipt.py',
    'benches/crypto/garbled-circuit/matrix.mjs',
    'tests/pocketic/wire-client.mjs','tests/pocketic/package-lock.json','tests/pocketic/binary.mjs',
    'benches/minima-graph/artifacts.mjs','benches/minima-graph/measurement.mjs','benches/minima/pic-http.mjs',
    'benches/minima-papers/profile.mjs','benches/crypto/profile.mjs',
  ].map(path=>join(ROOT,path)));
  return {factory_commit:commit(ROOT),sdk_commit:commit(join(ROOT,'cdk-rsx')),files:await Promise.all(files.map(async path=>{const b=await readFile(path);return {path,bytes:b.length,sha256:sha(b)};}))};
}
function summarize(artifact,row,program,samples,controls,control){
  const good=samples.filter(s=>s.ok&&s.reply?.ok),raw=median(good.map(s=>s.reply.body_instructions));
  const harness=control?null:median(controls.filter(s=>s.ok&&s.reply?.ok).map(s=>s.reply.body_instructions));
  return {...row,benchmark:row.case_id+(control?'.empty-harness':''),stage:control?'empty-harness':row.stage,
    suite_id:program.suite_id,suite_name:program.runtime_name,gc_primitive_suite_id:GC_SUITE,circuit_contract:program.runtime_name,
    predicate:program.predicate,radius:program.radius,
    source_commit:artifact.receipt.commit,artifact_hash:artifact.receipt.wasmSha256,artifact_features:artifact.receipt.features,
    runtime:'PocketIC normal13; canonical prepared wasm64 typed-root',meter_unit:'IC instructions',
    query_count:control?0:row.batch,declared_alice_bits:program.alice_bits,declared_bob_bits:program.bob_bits,
    live_alice_bits:program.live_alice_bits,live_bob_bits:program.live_bob_bits,
    logical_ot_count:control?0:program.live_bob_bits*row.batch,actual_ot_cost:null,generated_ot_count:null,check_ot_count:null,base_ot_count:null,
    and_count_per_query:program.and_count,xor_count_per_query:program.xor_count,and_depth:program.and_depth,
    raw_cost:raw,harness_cost:harness,adjusted_cost:raw!==null&&harness!==null?(BigInt(raw)-BigInt(harness)).toString():null,
    adjusted_cost_scope:'Diagnostic difference only. Raw body and complete update instructions are authoritative.',
    cost_per_query:control||raw===null?null:{numerator:raw,denominator:String(row.batch)},
    cost_per_operation:raw===null?null:{numerator:raw,denominator:String(row.batch)},
    prelude_cost:median(good.map(s=>s.reply.prelude_instructions)),postcheck_cost:median(good.map(s=>s.reply.check_instructions)),
    whole_message_cost:median(good.map(s=>s.endpoint.instructions)),page_fee_cost:median(good.map(s=>s.endpoint.pageAccessInstructions)),
    request_payload_bytes:control?null:Number(program.request_payload_bytes)*row.batch,reply_payload_bytes:control?null:Number(program.reply_payload_bytes)*row.batch,
    request_framing_bytes:control?null:Number(program.request_framing_bytes)*row.batch,reply_framing_bytes:control?null:Number(program.reply_framing_bytes)*row.batch,
    request_frame_bytes:control?null:(Number(program.request_payload_bytes)+Number(program.request_framing_bytes))*row.batch,
    reply_frame_bytes:control?null:(Number(program.reply_payload_bytes)+Number(program.reply_framing_bytes))*row.batch,
    serialization_scope:'Exact circuit adapter frames actually constructed. Party transport and OT do not execute.',
    sent_payload_bytes:null,received_payload_bytes:null,rounds:null,
    selector_preprocessing:row.program==='selector256'?'Unmeasured: arbitrary synthetic 256-bit Alice input is staged; no LOS mask exists.':null,
    raw_cost_scope:'Inputs, output buffers, workspaces and AES/session owners staged before Counter0. Includes kernel loop, black boxes, real stage work and output writes. Checksums, independent signed-integer predicate oracles, poststage completion and full-byte checks follow the counter.',
    wasm_pages:good.length?good.at(-1).footprint.wasm_pages:null,heap_capacity_bytes:good.length?good.at(-1).footprint.heap_capacity_bytes:null,
    peak_heap_bytes:null,wall_time_median_ns:null,wall_time_p95_ns:null,
    wall_time_scope:'Unmeasured; traced host call durations are diagnostics, not a 30-sample runtime latency measurement.',
    diagnostic_host_invocation_median_ms:good.length?Number(median(good.map(s=>Math.round(s.endpoint.hostMillis*1e6))))/1e6:null,
    status:good.length===samples.length&&good.length>0?'MEASURED':'FAILED',sample_count:good.length,samples};
}
export async function main(argv=process.argv.slice(2)){
  const opt=options(argv),plan=selectedRows(opt);
  if(opt.help){console.log(HELP);return;}
  if(opt['dry-run']){console.log(JSON.stringify({schema:'private-los-bench-plan-v1',rows:plan,ot_status:'BLOCKED: actual IC OT unavailable'},null,2));return;}
  for(const key of ['artifact','reference','reference-receipt','out','pocket-ic'])assert.ok(opt[key],HELP);
  const output=resolve(opt.out);await mkdir(dirname(output),{recursive:true});await mkdir(output);
  const rb=await readFile(resolve(opt.reference)),reference=JSON.parse(rb),rr=JSON.parse(await readFile(resolve(opt['reference-receipt']),'utf8'));
  assert.equal(reference.schema,'private-los-native-reference-v1');assert.equal(reference.seed,opt.seed);assert.equal(reference.instrumentation,false);
  assert.equal(rr.reference_sha256,sha(rb));assert.equal(rr.portable_aes,true,'Native byte reference must use aes_force_soft');
  const expected=new Map(reference.rows.map(r=>[`${r.program}:${r.batch}`,r]));
  const [{createSession,traceCall,inspectCanister,PINNED_POCKET_IC_SHA256},{execution}]=await Promise.all([import('../../minima-graph/measurement.mjs'),import('../profile.mjs')]);
  const rows=[],details=[];let artifact,session;
  try{
    const {loadArtifact,createWireActor,encodeWireArgs,artifactPath}=await localTools(output,opt.artifact);
    artifact=await loadArtifact(artifactPath,'private-los',iface=>{
      const applicationMethods = iface.methods.filter(method => method.name !== 'set_dispatch_paused');
      assert.deepEqual(applicationMethods.map(m=>m.name).sort(),['catalog','setup','run','clear','footprint','probe','noop'].sort());
      for(const m of applicationMethods)assert.equal(m.mode,['catalog','footprint'].includes(m.name)?'query':'update');
    });
    const manifest=JSON.parse(await readFile(artifact.receipt.manifestPath,'utf8'));
    assert.equal(manifest.canonicalBuild.target,'wasm64-unknown-unknown');assert.equal(manifest.canonicalBuild.runtime,'typed-root');
    assert.equal(manifest.features.includes('instrumentation'),!!opt.instrumented,'Separate instrumented correctness images cannot supply performance rows');
    await save(join(output,'artifact.json'),artifact.receipt);
    await save(join(output,'host-receipt.json'),{started:new Date().toISOString(),argv,options:opt,source:await sources(),node:process.version,
      pocket_ic_sha256:PINNED_POCKET_IC_SHA256,reference:{path:resolve(opt.reference),sha256:sha(rb),receipt:rr}});
    await save(join(output,'plan.json'),{schema:'private-los-bench-plan-v1',rows:plan,public_fixture_seed:opt.seed,declared_scope:'Circuit-only; fresh query randomness is deterministic benchmark material, not production entropy.'});
    session=await createSession({outputDir:output,binaryPath:resolve(opt['pocket-ic'])});
    const id=await session.pic.createCanister({cycles:10_000_000_000_000_000n}),installed=gzipSync(artifact.wasm,{mtime:0});
    await save(join(output,'installation.json'),{transport:'gzip',transport_sha256:sha(installed),canonical_wasm_sha256:sha(artifact.wasm),transport_bytes:installed.length});
    await session.pic.installCode({canisterId:id,wasm:installed,arg:artifact.init});
    const actor=createWireActor({pic:session.pic,canisterId:id,interface:artifact.iface});
    const status=await inspectCanister(session,id,{label:'installed'});assert.equal(Buffer.from(status.status.module_hash[0]).toString('hex'),sha(installed));
    async function capture(label,method,invoke){
      try{
        const m=await traceCall(session,{canisterId:id,label,invoke,expectedCalls:1});const e=execution(m,method);
        return {ok:true,reply:m.value,endpoint:{instructions:e.instructions,pageAccessInstructions:e.page_access_instructions,
          executionAccounting:e.executionAccounting,tracePath:m.tracePath,hostMillis:m.hostMillis,cycleDebit:m.metadata.cycleDebit,
          memoryDetailsAvailable:e.attempt.memory_details_available&&!e.detail_truncated,accessedHeapRegions:e.accessed_pages,dirtyHeapRegions:e.dirty_pages}};
      }catch(error){const m=error.measurement;if(!m?.summary.instructionTotalsComplete)throw error;
        return {ok:false,error:String(error.stack??error),reply:null,endpoint:{tracePath:m.tracePath,summary:m.summary}};}
    }
    const catalog=(await actor.catalog()).map(p=>({...p,radius:unwrap(p.radius)}));
    const normalized=JSON.parse(JSON.stringify(catalog,(_,v)=>v instanceof Uint8Array?[...v]:typeof v==='bigint'?Number(v):v));assert.deepEqual(normalized,reference.catalog);
    await save(join(output,'catalog.json'),catalog);assert.equal((await actor.footprint()).instrumentation,!!opt.instrumented);
    const probes=[];
    for(const [i,c] of reference.probe.cases.entries()){
      const caseArgs={...c,query:BigInt(c.query)},p=catalog[c.program];
      const captured=await capture(`byte-probe-${i}`,'probe',()=>actor.probe([caseArgs],BigInt(opt.seed)));
      assert.ok(captured.ok&&captured.reply.ok,captured.error??captured.reply?.error);assert.equal(captured.reply.records.length,1);
      const actual=captured.reply.records[0],expected=reference.probe.records[i];
      assert.deepEqual(Buffer.from(actual.request),Buffer.from(expected.request),`full request bytes ${i}`);
      assert.deepEqual(Buffer.from(actual.reply),Buffer.from(expected.reply),`full reply bytes ${i}`);
      assert.deepEqual(Buffer.from(actual.chosen_bob_labels),Buffer.from(expected.chosen_bob_labels),`all locally chosen Bob labels ${i}`);
      assert.equal(actual.chosen_bob_labels.length,p.live_bob_bits*16,'One chosen label per live Bob input; fixture-only, no OT');
      assert.equal(Buffer.from(actual.request).subarray(2,34).toString('hex'),p.suite_id,'Exact program/predicate/radius descriptor in request header');
      assert.equal(Buffer.from(actual.reply).subarray(2,34).toString('hex'),p.suite_id,'Exact program/predicate/radius descriptor in output header');
      assert.equal(actual.answer,expected.answer);
      assert.equal(actual.request.length,Number(p.request_payload_bytes)+84);assert.equal(actual.reply.length,100);
      if(p.predicate==='private_los_2d')assert.equal(actual.answer,visible(p.walls,c.alice,c.bob));
      if(p.predicate==='equality8')assert.equal(actual.answer,c.alice===c.bob);
      if(p.predicate==='private_proximity_2d'){
        assert.ok([1,2,4].includes(p.radius));assert.equal(p.walls.length,0);
        assert.equal(actual.answer,proximity(c.alice,c.bob,p.radius));
      }
      const counts=unwrap(actual.counts);
      if(opt.instrumented){assert.ok(counts);assert.equal(BigInt(counts.alice_hashes),4n*BigInt(p.and_count));assert.equal(BigInt(counts.bob_hashes),2n*BigInt(p.and_count));
        for(const party of ['alice','bob']){assert.equal(BigInt(counts[party+'_ands']),BigInt(p.and_count));assert.equal(BigInt(counts[party+'_xors']),BigInt(p.xor_count));}}
      else assert.equal(counts,null);
      probes.push({case:c,capture:captured});
    }
    await save(join(output,'correctness.json'),{status:'PASS',full_byte_records:probes.length,probes,
      scope:'Complete target/native frame bytes and locally chosen Bob labels; independent ordinary geometry for LOS and signed axiswise distances for proximity; structural counters only in an instrumented image. Native target differential shares circuit runtime. Local labels are not OT.'});
    if(opt['correctness-only']){await save(join(output,'results.json'),{status:'PASS',performance_rows:[],scope:'Correctness-only image; no performance qualification.'});return;}
    // Exact endpoint Wire byte lengths use the already verified SDK codec.
    const {createMethodCodec}=await import(pathToFileURL(join(output,'.generated/wire-runtime.mjs')).href);
    const runCodec=createMethodCodec(artifact.iface.methods.find(m=>m.name==='run'),artifact.iface.types);
    for(const row of plan){
      const samples=[],controls=[],detail={plan:row,staging:[]},p=catalog[row.program_id],native=expected.get(`${row.program}:${row.batch}`);
      assert.ok(native,`Native N${row.batch} reference missing; regenerate with the actual requested batch`);
      for(let sample=0;sample<opt.samples;sample++)for(const control of [true,false]){
        await actor.clear();const label=`${row.label}-s${sample}-${control?'harness':'body'}`;
        const staged=await capture(`${label}-setup`,'setup',()=>actor.setup(row.program_id,row.stage_id,row.batch,BigInt(opt.seed)));
        detail.staging.push({label,...staged});
        if(!staged.ok||!staged.reply.ok){(control?controls:samples).push({ok:false,reply:null,error:staged.error??staged.reply.error});continue;}
        const measured=await capture(label,'run',()=>actor.run(staged.reply.fixture_id,control));
        const footprint=await actor.footprint();measured.footprint=Object.fromEntries(Object.entries(footprint).map(([k,v])=>[k,unwrap(v)]));
        measured.endpoint_wire_request_bytes=encodeWireArgs(artifact.iface,'run',[staged.reply.fixture_id,control]).length;
        if(measured.ok){measured.endpoint_wire_reply_bytes=runCodec.encodeResponse(measured.reply).length;}
        if(measured.ok&&measured.reply.ok){assert.equal(measured.reply.control,control);assert.equal(measured.reply.batch,row.batch);
          assert.equal(measured.reply.checked_outputs,control?0:row.batch);assert.equal(measured.reply.checksums.length,row.batch);
          if(!control){assert.ok(!native.error,native.error);assert.deepEqual(measured.reply.checksums.map(String),native.checksums,'Target/native complete-frame checksums');}}
        (control?controls:samples).push(measured);
      }
      await actor.clear();assert.equal((await actor.footprint()).active_fixture,false);
      for(const value of [summarize(artifact,row,p,controls,[],true),summarize(artifact,row,p,samples,controls,false)]){rows.push(value);await appendFile(join(output,'rows.jsonl'),JSON.stringify(value,json)+'\n');}
      details.push(detail);console.log(`${row.label}: ${rows.at(-1).status}`);
    }
    for(const blocked of blockedRows(catalog,opt.batches)){rows.push(blocked);await appendFile(join(output,'rows.jsonl'),JSON.stringify(blocked,json)+'\n');}
    const noops=[];for(let s=0;s<opt.samples;s++)noops.push(await capture(`noop-s${s}`,'noop',()=>actor.noop()));await save(join(output,'noop.json'),noops);
    await inspectCanister(session,id,{label:'finished'});
    const complete=rows.every(r=>['MEASURED','BLOCKED'].includes(r.status));
    await save(join(output,'results.json'),{status:complete?'PASS':'PARTIAL',rows,details,protocol_status:'BLOCKED: actual IC OT and full private protocol unavailable',
      scope:'Actual N only; raw body, prelude, postcheck and authoritative whole-message/page ledgers. No extrapolation. Circuit adapter serialization executes; party transport does not.'});
    await writeFile(join(output,'results.csv'),csv(rows),{flag:'wx'});if(!complete)process.exitCode=1;
  }catch(error){await save(join(output,'failure.json'),{error:String(error.stack??error),artifact:artifact?.receipt,rows,details});throw error;}
  finally{if(session)await session.shutdown();}
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)main().catch(error=>{console.error(error.stack??error);process.exitCode=1;});
