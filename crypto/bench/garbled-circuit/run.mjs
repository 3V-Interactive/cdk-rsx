#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {appendFile,mkdir,readFile,readdir,stat,writeFile} from 'node:fs/promises';
import {basename,dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {SUITE,SUITE_NAME,REQUIRED_FIELDS,blockedRows,csv,median,options,p95,selectedRows,xofCohorts,secretBatchCohorts,rowProfile} from './matrix.mjs';

const HERE=dirname(fileURLToPath(import.meta.url)), ROOT=resolve(HERE,'../../..');
const json=(_,value)=>typeof value==='bigint'?value.toString():value;
const save=(path,value)=>writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const HELP=`Usage: node crypto/bench/garbled-circuit/run.mjs --artifact DIR --reference JSON --reference-receipt JSON --out NEW_DIR --pocket-ic BINARY
  --samples 2|3      Freshly staged independent update samples (default2)
  --seed U64         Must match native reference (default1, public benchmark seed)
  --cases ID,ID      Select exact function cases; default complete matrix
  --profile-case IDS Profile the first N1000 body for selected IDs; source-attribution diagnostic
  --dry-run          Print measured and explicitly blocked protocol matrix
  --correctness-only --instrumented  Separate counter image; no performance rows
  --help
The pinned portable OT reference is not integrated into this IC suite. Local
label selection is only for gate checks, never an OT measurement. No costs extrapolated.
`;
function commit(path) {
  const result=spawnSync('git',['-C',path,'rev-parse','HEAD'],{encoding:'utf8'});
  assert.equal(result.status,0,result.stderr);return result.stdout.trim();
}
async function sources() {
  const files=['run.mjs','matrix.mjs','run.sh','canister/Cargo.toml','canister/src/fixture.rs','canister/src/xof.rs','canister/src/game_prg.rs','canister/src/secret_batch.rs','canister/src/api.rs','canister/src/lib.rs','canister/src/aes32.rs','canister/src/bin/reference.rs',
    '../../../crypto/Cargo.lock','../../../tests/pocketic/wire-client.mjs',
    '../../../tests/pocketic/package-lock.json','../../../bench/minima-graph/measurement.mjs',
    '../../../bench/minima-graph/artifacts.mjs','../../../bench/minima/measurement.mjs',
    '../../../bench/minima/pic-http.mjs','../../../crypto/bench/profile.mjs'];
  return {factory_commit:commit(ROOT),sdk_commit:commit(join(ROOT,'cdk-rsx')),
    files:Object.fromEntries(await Promise.all(files.map(async name=>{
      const path=resolve(HERE,name),bytes=await readFile(path);
      return [name,{path,bytes:bytes.length,sha256:sha(bytes)}];
    })))};
}
const unwrap=value=>value===null?null:value?.some??value;
async function localTools(output,path) {
  path=resolve(path);
  let manifestPath;
  if ((await stat(path)).isDirectory()) {
    const names=(await readdir(path)).filter(name=>name.endsWith('.manifest.json'));
    assert.equal(names.length,1);manifestPath=join(path,names[0]);
  } else manifestPath=path.endsWith('.manifest.json')?path:path.replace(/\.wasm$/,'.manifest.json');
  const manifest=JSON.parse(await readFile(manifestPath,'utf8'));
  const stem=manifestPath.slice(0,-'.manifest.json'.length);
  const generated=join(output,'.generated');await mkdir(generated);
  const hashes={};
  // Bootstrap only the two recorded SDK codec outputs, checking their exact
  // manifest hashes before importing. The factory verifier then checks every
  // output and archived source using its unchanged implementation.
  // The generated runtime imports its original artifact-specific codec name.
  // Retain that exact name instead of rewriting either verified SDK output.
  for (const [suffix,name] of [['.wire.runtime.mjs','wire-runtime.mjs'],['.wire.codec.mjs',basename(stem)+'.wire.codec.mjs']]) {
    const path=stem+suffix,record=manifest.outputs.find(record=>record.path===path);
    assert.ok(record,`Missing canonical ${suffix}`);
    const bytes=await readFile(path);assert.equal(bytes.length,record.bytes);assert.equal(sha(bytes),record.sha256);
    await writeFile(join(generated,name),bytes,{flag:'wx'});hashes[name]=sha(bytes);
  }
  const adapter=await readFile(join(ROOT,'tests/pocketic/wire-client.mjs'));
  await writeFile(join(generated,'wire-client.mjs'),adapter,{flag:'wx'});hashes.adapter_sha256=sha(adapter);
  const original=await readFile(join(ROOT,'bench/minima-graph/artifacts.mjs'),'utf8');
  const from="from '../../tests/pocketic/wire-client.mjs'",to="from './wire-client.mjs'";
  assert.equal(original.split(from).length,2);
  const adapted=original.replace(from,to);
  await writeFile(join(generated,'artifacts.mjs'),adapted,{flag:'wx'});
  hashes.artifact_helper_original_sha256=sha(original);hashes.artifact_helper_local_sha256=sha(adapted);
  hashes.artifact_helper_change='Only Wire adapter import path remapped to result-local unmodified factory adapter.';
  await save(join(output,'host-codec.json'),hashes);
  const [artifacts,wire]=await Promise.all(['artifacts.mjs','wire-client.mjs'].map(name=>import(pathToFileURL(join(generated,name)).href)));
  return {...artifacts,...wire,artifactPath:stem+'.wasm'};
}
function identity(artifact) {
  const features=[...artifact.receipt.features].sort();
  const prgVariant=features.includes('prg-xof4')?'prg-xof4':features.includes('prg-simd')?'prg-simd':'portable-scalar';
  const queryBatch=features.includes('prg-query-batch');
  const variant=(queryBatch&&prgVariant==='portable-scalar'?'prg-query-batch':prgVariant+(queryBatch?'+prg-query-batch':''))+(features.includes('batched-aes')?'+batched-aes':'')+(features.includes('game-prg-simd')?'+game-prg-simd':'')+(features.includes('aes-simd')?'+aes-simd':'')+(features.includes('aes-narrow')?'+aes-narrow':'');
  return {suite_id:SUITE,suite_name:SUITE_NAME,source_commit:artifact.receipt.commit,artifact_hash:artifact.receipt.wasmSha256,
    runtime:'PocketIC normal13; actual prepared wasm64 typed-root',meter_unit:'IC instructions',
    build_profile:{profile:'canonical-release',features},variant,artifact_features:features,peak_heap_bytes:null,
    sent_payload_bytes:null,received_payload_bytes:null,sent_framing_bytes:null,
    received_framing_bytes:null,rounds:null};
}
function unavailable(artifact,row) {
  return {...Object.fromEntries(REQUIRED_FIELDS.map(key=>[key,null])),...identity(artifact),...row,
    status:'BLOCKED',blocked_reason:'The pinned malicious OT reference is not integrated into IC Wasm64; full private equality protocol cannot be measured.',
    generated_ot_count:null,check_ot_count:null,base_ot_count:null,sample_count:0};
}
function summarize(artifact,row,samples,controls,{control=false}={}) {
  const successful=samples.filter(s=>s.ok && s.reply?.ok);
  const raw=median(successful.map(s=>s.reply.body_instructions));
  const harness=control?null:median(controls.filter(s=>s.ok&&s.reply?.ok).map(s=>s.reply.body_instructions));
  const whole=median(successful.map(s=>s.endpoint.instructions));
  const equality=row.scenario==='equality8-gate-only';
  const queries=equality||row.scenario==='application-prg'?row.batch:0;
  const ns=successful.map(s=>BigInt(Math.round(s.endpoint.hostMillis*1e6)).toString());
  return {...Object.fromEntries(REQUIRED_FIELDS.map(key=>[key,null])),...identity(artifact),...rowProfile(row),key_context:row.key_context??null,
    scenario:row.scenario,benchmark:row.case_id+(control?'.empty-harness':''),party:row.party,
    stage:control?'empty-harness':row.stage,query_count:queries,
    logical_ot_count:0,generated_ot_count:0,check_ot_count:0,base_ot_count:0,
    raw_cost:raw,harness_cost:harness,adjusted_cost:raw!==null&&harness!==null?(BigInt(raw)-BigInt(harness)).toString():null,
    cost_per_query:queries&&raw!==null?{numerator:raw,denominator:String(queries)}:null,
    cost_per_operation:raw!==null?{numerator:raw,denominator:String(row.batch)}:null,
    whole_message_cost:whole,whole_message_cost_per_operation:whole!==null?{numerator:whole,denominator:String(row.batch)}:null,
    page_fee_cost:median(successful.map(s=>s.endpoint.pageAccessInstructions)),
    wasm_pages:successful.length?successful.at(-1).wasm_pages:null,
    heap_capacity_bytes:successful.length?successful.at(-1).heap_capacity_bytes:null,
    sample_count:successful.length,wall_time_median_ns:null,wall_time_p95_ns:null,
    diagnostic_host_invocation_median_ns:median(ns),diagnostic_host_invocation_p95_ns:p95(ns),
    wall_time_scope:'Unmeasured: two/three traced IC samples do not qualify >=30-sample separate runtime timing. Diagnostic host actor durations include ingress polling and tracing.',
    status:successful.length===samples.length?'MEASURED':'FAILED',batch:row.batch,prg_bytes:row.prg_bytes,
    blocks_per_invocation:row.blocks_per_invocation??null,logical_block_count:row.blocks_per_invocation?row.batch*row.blocks_per_invocation:null,
    cost_per_block:row.blocks_per_invocation&&raw!==null?{numerator:raw,denominator:String(row.batch*row.blocks_per_invocation)}:null,
    logical_garbling_bytes:equality&&!control?352*row.batch:null,
    logical_return_label_bytes:equality&&!control?16*row.batch:null,
    logical_payload_direction:equality?{garbling:'Alice to Bob',return_label:'Bob to Alice'}:null,
    payload_scope:'Only exact logical GC value sizes are listed; no network transport or framing was executed.',
    raw_cost_scope:row.case_id==='prg-batch-secret32'?'Counter0 body includes exactly one frozen-BLAKE3 PrgSession::fill_secrets call for the actual independent query domains, output writes and batch scratch cleanup. Cold per-query Prg::new byte verification and checksums are staged or follow the counter; whole-message cost remains authoritative.':row.case_id.endsWith('.batch-secret32')?'Counter0 body includes exactly one Session::fill_secrets call for the actual independent query domains, output writes and all helper drops. Scalar fallback loops ordinary streams; SIMD batches queries. Retained-output verification and checksums follow the counter; whole-message cost remains authoritative.':'Counter0 body includes per-query temporary stream/helper drops; retained-output checks, checksum and retained-owner drops follow the counter. Whole-message cost remains authoritative.',
    adjusted_cost_scope:'Diagnostic raw body minus separately measured empty-harness median. Never replaces raw or whole-message instructions.',
    samples};
}

export async function main(argv=process.argv.slice(2)) {
  const opt=options(argv),plan=selectedRows(opt);
  const profiledCases=new Set((opt['profile-case']??'').split(',').filter(Boolean));
  for (const name of profiledCases) assert.ok(plan.some(row=>row.case_id===name&&row.batch===1000),`No N1000 population selected for profile ${name}`);
  if (opt.help) {console.log(HELP);return;}
  if (opt['dry-run']) {console.log(JSON.stringify({gc_suite_id:SUITE,measured:plan.map(row=>({...row,...rowProfile(row)})),blocked:blockedRows()},null,2));return;}
  for (const name of ['artifact','reference','reference-receipt','out','pocket-ic']) assert.ok(opt[name],HELP);
  const [{createSession,traceCall,inspectCanister,PINNED_POCKET_IC_SHA256},{execution,profile,symbolize}]=await Promise.all([
    import('../../../bench/minima-graph/measurement.mjs'),
    import('../profile.mjs')]);
  const output=resolve(opt.out);await mkdir(dirname(output),{recursive:true});await mkdir(output);
  const referenceBytes=await readFile(resolve(opt.reference)),reference=JSON.parse(referenceBytes);
  const referenceReceiptBytes=await readFile(resolve(opt['reference-receipt'])),referenceReceipt=JSON.parse(referenceReceiptBytes);
  assert.equal(reference.schema,'gc-gate-only-native-reference-v1');
  assert.equal(reference.suite_id,SUITE,'Native reference must use the frozen core suite bytes');
  assert.equal(String(reference.seed),opt.seed);assert.equal(reference.instrumentation,false);
  assert.equal(reference.native_exhaustive_pairs,65536);
  assert.equal(referenceReceipt.reference_sha256,sha(referenceBytes));
  assert.equal(referenceReceipt.portable_aes,true,'Native reference requires portable AES build receipt');
  const expected=new Map(reference.rows.map(row=>[`${row.case_id}:${row.batch}:${row.prg_bytes}`,row]));
  const rows=[],details=[];let artifact,session;
  try {
    const {loadArtifact,createWireActor,encodeWireArgs,artifactPath}=await localTools(output,opt.artifact);
    artifact=await loadArtifact(artifactPath,'garbled-circuit',iface=>{
      assert.deepEqual(iface.methods.map(m=>m.name).sort(),['setup','run','clear','noop','footprint','probe_equality','probe_xof','probe_game_prg','probe_aes','probe_secret_batch'].sort());
      for (const method of iface.methods) assert.equal(method.mode,method.name==='footprint'?'query':'update');
    });
    const manifest=JSON.parse(await readFile(artifact.receipt.manifestPath,'utf8'));
    assert.equal(manifest.canonicalBuild.target,'wasm64-unknown-unknown');
    assert.equal(manifest.canonicalBuild.runtime,'typed-root');
    assert.equal(manifest.features.includes('instrumentation'),!!opt.instrumented,
      'Only separate --correctness-only --instrumented runs accept counter images');
    await save(join(output,'artifact.json'),artifact.receipt);
    await save(join(output,'host-receipt.json'),{started:new Date().toISOString(),argv,options:opt,
      source:await sources(),node:process.version,pocket_ic_sha256:PINNED_POCKET_IC_SHA256,
      reference:{path:resolve(opt.reference),sha256:sha(referenceBytes),receipt:referenceReceipt},
      native_scope:'GC checks use target differential plus independent core fixtures. New application PRG and generic AES rows additionally check every native performance checksum and full-byte Wasm probes against separate maintained RustCrypto framing/core-block or software64 AES oracle paths.'});
    await save(join(output,'plan.json'),{gc_suite_id:SUITE,standalone_profiles:reference.standalone_profiles,public_fixture_seed:opt.seed,measured:plan.map(row=>({...row,...rowProfile(row)})),blocked:blockedRows()});
    session=await createSession({outputDir:output,binaryPath:resolve(opt['pocket-ic'])});
    const id=await session.pic.createCanister({cycles:10_000_000_000_000_000n});
    const installed=gzipSync(artifact.wasm,{mtime:0});
    await save(join(output,'installation.json'),{transport:'gzip',transport_sha256:sha(installed),
      canonical_wasm_sha256:sha(artifact.wasm),transport_bytes:installed.length});
    await session.pic.installCode({canisterId:id,wasm:installed,arg:artifact.init});
    const actor=createWireActor({pic:session.pic,canisterId:id,interface:artifact.iface});
    const status=await inspectCanister(session,id,{label:'installed'});
    assert.equal(Buffer.from(status.status.module_hash[0]).toString('hex'),sha(installed));
    assert.equal((await actor.footprint()).instrumentation,!!opt.instrumented);
    async function capture(label,method,invoke,withProfile=false) {
      try {
        const measured=await traceCall(session,{canisterId:id,label,invoke,profile:withProfile,expectedCalls:1});
        const entry=execution(measured,method);
        if (withProfile) {
          const summary=profile(measured);
          await save(join(output,`${label}.profile.json`),summary);
          const debugArtifact={...artifact,manifestPath:artifact.receipt.manifestPath,receipt:{...artifact.receipt,debugArtifacts:manifest.outputs.some(row=>row.path.endsWith('.origin.json'))&&manifest.outputs.some(row=>row.path.endsWith('.debug-sources.json.gz'))}};
          const source=await symbolize(debugArtifact,measured.tracePath,join(output,`${label}.source.json`),'auto');
          await save(join(output,`${label}.symbolization.json`),source);
        }
        return {ok:true,reply:measured.value,endpoint:{instructions:entry.instructions,
          pageAccessInstructions:entry.page_access_instructions,executionAccounting:entry.executionAccounting,
          tracePath:measured.tracePath,hostMillis:measured.hostMillis,cycleDebit:measured.metadata.cycleDebit,
          memoryDetailsAvailable:entry.attempt.memory_details_available&&!entry.detail_truncated,
          accessedHeapRegions:entry.accessed_pages,dirtyHeapRegions:entry.dirty_pages}};
      } catch (error) {
        const measured=error.measurement;
        if (!measured?.summary.instructionTotalsComplete) throw error;
        return {ok:false,error:String(error.stack??error),reply:null,endpoint:{tracePath:measured.tracePath,summary:measured.summary}};
      }
    }
    const probe=await capture('correctness-probe','probe_equality',()=>actor.probe_equality(reference.probe.pairs,BigInt(opt.seed)));
    assert.ok(probe.ok&&probe.reply.ok,probe.error??probe.reply?.error);
    assert.deepEqual(probe.reply.answers,reference.probe.answers);
    assert.deepEqual(probe.reply.label_checksums.map(String),reference.probe.label_checksums);
    reference.probe.pairs.forEach((pair,i)=>assert.equal(probe.reply.answers[i],pair.alice===pair.bob));
    if (opt.instrumented) {
      const counts=unwrap(probe.reply.structural_counts), n=BigInt(reference.probe.pairs.length);
      assert.equal(BigInt(counts.alice_hashes),28n*n);assert.equal(BigInt(counts.bob_hashes),14n*n);
      for (const key of ['alice_ands','bob_ands']) assert.equal(BigInt(counts[key]),7n*n);
      for (const key of ['alice_xors','bob_xors','alice_nots','bob_nots']) assert.equal(BigInt(counts[key]),8n*n);
    } else assert.equal(probe.reply.structural_counts,null);
    assert.equal(reference.xof_probe.cases.length,64);
    assert.equal(reference.xof_probe.expected.length,64);
    const xof=[];
    for (const [cohortIndex,cohort] of xofCohorts(reference.xof_probe.cases).entries()) {
      const request=cohort.map(({record})=>({...record,position:BigInt(record.position)}));
      const captured=await capture(`xof-bytewise-${cohortIndex}`,'probe_xof',()=>actor.probe_xof(request,BigInt(opt.seed)));
      assert.ok(captured.ok&&captured.reply.ok,captured.error??captured.reply?.error);
      assert.equal(captured.reply.records.length,cohort.length);
      captured.reply.records.forEach((record,i)=>{
        const expected=reference.xof_probe.expected[cohort[i].index];
        assert.equal(record.canaries_ok,true,'XOF output canary changed');
        assert.equal(String(record.end_position),expected.end_position,'XOF reader position mismatch');
        assert.deepEqual(Buffer.from(record.output),Buffer.from(expected.output),`XOF bytes mismatch at native case${cohort[i].index}`);
      });
      xof.push({case_indices:cohort.map(item=>item.index),capture:captured});
    }
    const game=[];
    for (const [cohortIndex,cohort] of xofCohorts(reference.game_prg_probe.cases).entries()) {
      const request=cohort.map(({record})=>({...record,position:BigInt(record.position),query:BigInt(record.query)}));
      const captured=await capture(`game-prg-bytewise-${cohortIndex}`,'probe_game_prg',()=>actor.probe_game_prg(request,BigInt(opt.seed)));
      assert.ok(captured.ok&&captured.reply.ok,captured.error??captured.reply?.error);assert.equal(captured.reply.records.length,cohort.length);
      captured.reply.records.forEach((record,i)=>{
        const expected=reference.game_prg_probe.expected[cohort[i].index];
        assert.equal(record.canaries_ok,true);assert.equal(record.accepted,expected.accepted);
        assert.equal(String(record.end_position),expected.end_position);
        assert.deepEqual(Buffer.from(record.output),Buffer.from(expected.output),'Independent RustCrypto game PRG byte mismatch');
      });game.push({case_indices:cohort.map(item=>item.index),capture:captured});
    }
    const secret_batch=[];
    assert.equal(reference.secret_batch_probe.cases.length,reference.secret_batch_probe.expected.length);
    assert.equal(reference.secret_batch_probe.cases.length,68);
    assert.deepEqual(reference.secret_batch_probe.cases.slice(51).map(record=>record.profile),Array(17).fill(3));
    for (const [cohortIndex,cohort] of secretBatchCohorts(reference.secret_batch_probe.cases).entries()) {
      const request=cohort.map(({record})=>({...record,first_query:BigInt(record.first_query)}));
      const captured=await capture(`secret-batch-bytewise-${cohortIndex}`,'probe_secret_batch',()=>actor.probe_secret_batch(request,BigInt(opt.seed)));
      assert.ok(captured.ok&&captured.reply.ok,captured.error??captured.reply?.error);
      assert.equal(captured.reply.records.length,cohort.length);
      captured.reply.records.forEach((record,i)=>{
        const expected=reference.secret_batch_probe.expected[cohort[i].index];
        assert.equal(record.canaries_ok,true,'Secret batch canary changed');
        assert.equal(record.accepted,expected.accepted,'Secret batch query-range verdict mismatch');
        assert.deepEqual(Buffer.from(record.output),Buffer.from(expected.output),'Independent per-query batch-secret32 byte mismatch');
      });
      secret_batch.push({case_indices:cohort.map(item=>item.index),capture:captured});
    }
    const aes32=await capture('aes32-bytewise','probe_aes',()=>actor.probe_aes(reference.aes32_probe.cases));
    assert.ok(aes32.ok&&aes32.reply.ok,aes32.error??aes32.reply?.error);
    assert.equal(aes32.reply.outputs.length,reference.aes32_probe.expected.length);
    aes32.reply.outputs.forEach((bytes,i)=>assert.deepEqual(Buffer.from(bytes),Buffer.from(reference.aes32_probe.expected[i]),'Independent RustCrypto AES byte mismatch'));
    await save(join(output,'correctness.json'),{native_exhaustive_pairs:65536,
      wasm_bounded_pairs:reference.probe.pairs.length,native_reference_sha256:sha(referenceBytes),probe,
      xof_bytewise_cases:64,xof,game_prg_bytewise_cases:reference.game_prg_probe.cases.length,game,aes32_bytewise_cases:reference.aes32_probe.cases.length,aes32,
      secret_batch_bytewise_cases:reference.secret_batch_probe.cases.length,secret_batch,
      scope:'Actual installed Wasm values match native checksums and independent cleartext equality for every bounded pair.'});
    if (opt['correctness-only']) {
      await save(join(output,'results.json'),{status:'PASS',gc_suite_id:SUITE,standalone_profiles:reference.standalone_profiles,instrumented:!!opt.instrumented,
        rows:[],scope:'Correctness and structural counters only; no primary performance measurements.'});
      return;
    }
    await writeFile(join(output,'rows.jsonl'),'',{flag:'wx'});
    for (const row of plan) {
      const samples=[],controls=[],rowDetails={plan:row,staging:[]};
      const native=expected.get(`${row.case_id}:${row.batch}:${row.prg_bytes}`);assert.ok(native,'Native reference row missing');
      if (row.profile_id) assert.equal(native.profile_id,row.profile_id,'Different primitive profile reference cannot be reused');
      row.key_context=native.key_context??null;
      for (let sample=0;sample<opt.samples;sample++) for (const control of [true,false]) {
        await actor.clear();
        const label=`${row.label}-s${sample}-${control?'harness':'body'}`;
        const args=[row.case_id,row.batch,row.prg_bytes,BigInt(opt.seed)];
        const staged=await capture(`${label}-setup`,'setup',()=>actor.setup(...args));
        rowDetails.staging.push({label,...staged});
        if (!staged.ok||!staged.reply.ok) {
          (control?controls:samples).push({ok:false,reply:null,error:staged.error??staged.reply.error});continue;
        }
        const reply=await capture(label,'run',()=>actor.run(staged.reply.fixture_id,control),!control&&sample===0&&row.batch===1000&&profiledCases.has(row.case_id));
        const footprint=await actor.footprint();
        reply.wasm_pages=unwrap(footprint.wasm_pages);reply.heap_capacity_bytes=unwrap(footprint.heap_capacity_bytes);
        reply.benchmark_request_bytes=encodeWireArgs(artifact.iface,'run',[staged.reply.fixture_id,control]).length;
        if (reply.ok&&reply.reply.ok) {
          assert.equal(reply.reply.control,control);assert.equal(reply.reply.batch,row.batch);
          assert.equal(reply.reply.checked_outputs,control?0:row.batch);
          assert.equal(reply.reply.checksums.length,row.batch);
          if (!control) {
            assert.equal(String(reply.reply.checksum),native.checksum,'Native/Wasm checksum mismatch');
            assert.deepEqual(reply.reply.checksums.map(String),native.checksums,'Native/Wasm output mismatch');
          }
        }
        (control?controls:samples).push(reply);
      }
      await actor.clear();assert.equal((await actor.footprint()).active_fixture,false);
      for (const value of [summarize(artifact,row,controls,[],{control:true}),summarize(artifact,row,samples,controls)]) {
        rows.push(value);await appendFile(join(output,'rows.jsonl'),JSON.stringify(value,json)+'\n');
      }
      details.push(rowDetails);console.log(`${row.label} ${row.case_id} N${row.batch} ${row.prg_bytes}B: ${rows.at(-1).status}`);
    }
    for (const blocked of blockedRows()) {
      const value=unavailable(artifact,blocked);rows.push(value);await appendFile(join(output,'rows.jsonl'),JSON.stringify(value,json)+'\n');
    }
    const noops=[];
    for (let sample=0;sample<opt.samples;sample++) noops.push(await capture(`noop-s${sample}`,'noop',()=>actor.noop()));
    await save(join(output,'noop.json'),noops);
    await inspectCanister(session,id,{label:'finished'});
    const complete=rows.every(row=>row.status==='MEASURED'||row.status==='BLOCKED');
    await save(join(output,'results.json'),{status:complete?'PASS':'PARTIAL',gc_suite_id:SUITE,standalone_profiles:reference.standalone_profiles,rows,details,
      protocol_status:'BLOCKED: IC Wasm64 OT integration and full private protocol unavailable; gate-only measurements only.',
      profiled_cases:[...profiledCases],scope:'Raw body, separate harness and complete whole-message/page instructions retained. Optional source profiles are diagnostics. No network or full protocol cost claim.'});
    await writeFile(join(output,'results.csv'),csv(rows),{flag:'wx'});
    if (!complete) process.exitCode=1;
  } catch(error) {
    await save(join(output,'failure.json'),{error:String(error.stack??error),artifact:artifact?.receipt,rows,details});
    throw error;
  } finally {if (session) await session.shutdown();}
}
if (process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url) {
  main().catch(error=>{console.error(error.stack??error);process.exitCode=1;});
}
