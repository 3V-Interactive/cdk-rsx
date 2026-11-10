#!/usr/bin/env node
// Scratch-only: measure existing canonical binaries; never builds or edits code.
import assert from 'node:assert/strict';
import {appendFile,mkdir,readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {dirname,join,resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';

const ROOT='/srv/shared/code/newstack';
const HELP='Usage: node sweep.mjs --control-results COMPLETED_DIR --selected-results COMPLETED_DIR --out FRESH_DIR --pocket-ic QUALIFIED_BINARY';
const json=(_,v)=>typeof v==='bigint'?v.toString():v;
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const save=(path,value)=>writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});
const unwrap=v=>v===null?null:v?.some??v;
const batches=[...Array.from({length:16},(_,i)=>i+1),32];
const median=values=>{
 const a=values.map(BigInt).sort((x,y)=>x<y?-1:x>y?1:0),i=a.length>>1;
 return (a.length%2?a[i]:(a[i-1]+a[i])/2n).toString();
};
const mask=(1n<<64n)-1n;
const aggregate=checksums=>checksums.reduce((v,x)=>(((v<<11n)|(v>>53n))&mask)^BigInt(x),0n).toString();

async function completedResult(path,variant){
 path=resolve(path);
 const [artifactRecord,codec,previous,host]=await Promise.all(['artifact.json','host-codec.json','results.json','host-receipt.json'].map(async name=>JSON.parse(await readFile(join(path,name)))));
 assert.equal(previous.status,'PASS',`${variant} source result must be complete`);
 const generated=join(path,'.generated');
 const helperChecks={};
 for(const [name,expected]of Object.entries(codec)){
  if(name.endsWith('.mjs')){
   const bytes=await readFile(join(generated,name));assert.equal(sha(bytes),expected,`${variant} ${name}`);helperChecks[name]=sha(bytes);
  }
 }
 for(const [name,key]of [['wire-client.mjs','adapter_sha256'],['artifacts.mjs','artifact_helper_local_sha256']]){
  const bytes=await readFile(join(generated,name));assert.equal(sha(bytes),codec[key],`${variant} ${name}`);helperChecks[name]=sha(bytes);
 }
 const [artifacts,wire]=await Promise.all(['artifacts.mjs','wire-client.mjs'].map(name=>import(pathToFileURL(join(generated,name)).href)));
 const artifact=await artifacts.loadArtifact(artifactRecord.wasmPath,`short-batch-${variant}`,iface=>{
  assert.deepEqual(iface.methods.map(m=>m.name).sort(),['setup','run','clear','noop','footprint','probe_equality','probe_xof','probe_game_prg','probe_aes','probe_secret_batch'].sort());
 });
 for(const key of ['manifestSha256','wasmSha256','interfaceSha256'])assert.equal(artifact.receipt[key],artifactRecord[key],`${variant} ${key}`);
 assert.deepEqual(artifact.receipt.features,artifactRecord.features);
 assert.equal(artifact.receipt.features.includes('instrumentation'),false);
 assert.equal(artifact.receipt.features.includes('prg-query-batch'),variant==='selected');
 const manifest=JSON.parse(await readFile(artifact.receipt.manifestPath));
 assert.equal(manifest.canonicalBuild.target,'wasm64-unknown-unknown');
 assert.equal(manifest.canonicalBuild.runtime,'typed-root');
 const referenceBytes=await readFile(host.reference.path);
 assert.equal(sha(referenceBytes),host.reference.sha256);
 const reference=JSON.parse(referenceBytes);
 assert.equal(reference.instrumentation,false);
 assert.equal(reference.native_exhaustive_pairs,65536);
 assert.equal(reference.suite_id,previous.gc_suite_id);
 const ordinary=reference.rows.find(row=>row.case_id==='prg-secret32'&&row.batch===1000&&row.prg_bytes===0);
 assert(ordinary);assert.equal(ordinary.checksums.length,1000);
 const priorBatch=reference.rows.find(row=>row.case_id==='prg-batch-secret32'&&row.batch===1000&&row.prg_bytes===0);
 assert(priorBatch);assert.deepEqual(priorBatch.checksums,ordinary.checksums);
 assert.equal(priorBatch.checksum,ordinary.checksum);
 return {artifact,wire,reference,ordinary,path,receipt:{completed_results:path,artifact:artifact.receipt,
  helpers:helperChecks,reference_path:host.reference.path,reference_sha256:sha(referenceBytes)}};
}

async function main(argv){
 if(argv.length===1&&argv[0]==='--help'){console.log(HELP);return;}
 const options={};
 for(let i=0;i<argv.length;i+=2){
  assert(['--control-results','--selected-results','--out','--pocket-ic'].includes(argv[i]),HELP);
  assert(i+1<argv.length,HELP);assert(!(argv[i]in options),`Repeated ${argv[i]}`);options[argv[i]]=argv[i+1];
 }
 for(const key of ['--control-results','--selected-results','--out','--pocket-ic'])assert(options[key],HELP);
 const output=resolve(options['--out']);await mkdir(dirname(output),{recursive:true});await mkdir(output);
 const script=await readFile(new URL(import.meta.url));
 await save(join(output,'invocation.json'),{argv,script: new URL(import.meta.url).pathname,script_sha256:sha(script),node:process.version,
  source_root:ROOT,batches,samples:2,case_id:'prg-batch-secret32',scope:'Actual existing-binary diagnostic; no projected or extrapolated costs. Every sample has fresh setup. Full-byte cold Prg expectations execute in setup and are checked by each run.'});
 const [{createSession,traceCall,inspectCanister,PINNED_POCKET_IC_SHA256},{execution}]=await Promise.all([
  import(pathToFileURL(join(ROOT,'bench/minima-graph/measurement.mjs')).href),
  import(pathToFileURL(join(ROOT,'crypto/bench/profile.mjs')).href),
 ]);
 const variants=[];let activeSession=null;
 try{
  // Verify both complete artifacts and their result-local helpers before any server.
  const control=await completedResult(options['--control-results'],'control');
  const selected=await completedResult(options['--selected-results'],'selected');
  assert.equal(control.reference.seed,selected.reference.seed);
  assert.deepEqual(control.ordinary.checksums,selected.ordinary.checksums);
  const seed=BigInt(control.reference.seed);
  await save(join(output,'inputs.json'),{seed:String(seed),pocket_ic_sha256:PINNED_POCKET_IC_SHA256,control:control.receipt,selected:selected.receipt});
  for(const [variant,input]of [['control',control],['selected',selected]]){
   const dir=join(output,variant);await mkdir(dir);const rows=[],captures=[];
   const variantResult={variant,artifact:input.artifact.receipt,rows};variants.push(variantResult);
   await writeFile(join(dir,'rows.jsonl'),'',{flag:'wx'});
   const session=await createSession({outputDir:dir,binaryPath:resolve(options['--pocket-ic'])});activeSession=session;
   try{
    const id=await session.pic.createCanister({cycles:10_000_000_000_000_000n});
    const submitted=gzipSync(input.artifact.wasm,{mtime:0});
    await save(join(dir,'installation.json'),{canonical_wasm_sha256:sha(input.artifact.wasm),transport:'gzip',transport_sha256:sha(submitted),transport_bytes:submitted.length});
    await session.pic.installCode({canisterId:id,wasm:submitted,arg:input.artifact.init});
    const actor=input.wire.createWireActor({pic:session.pic,canisterId:id,interface:input.artifact.iface});
    const status=await inspectCanister(session,id,{label:'installed'});
    assert.equal(Buffer.from(status.status.module_hash[0]).toString('hex'),sha(submitted));
    assert.equal((await actor.footprint()).instrumentation,false);
    async function capture(label,method,invoke){
     try{
      const measured=await traceCall(session,{canisterId:id,label,invoke,expectedCalls:1});
      const endpoint=execution(measured,method);
      const result={label,method,ok:true,reply:measured.value,endpoint:{instructions:endpoint.instructions,pageAccessInstructions:endpoint.page_access_instructions,
       executionAccounting:endpoint.executionAccounting,tracePath:measured.tracePath,hostMillis:measured.hostMillis,cycleDebit:measured.metadata.cycleDebit,
       memoryDetailsAvailable:endpoint.attempt.memory_details_available&&!endpoint.detail_truncated,accessedHeapRegions:endpoint.accessed_pages,dirtyHeapRegions:endpoint.dirty_pages}};
      captures.push(result);await save(join(dir,`${label}.capture.json`),result);return result;
     }catch(error){
      await save(join(dir,`${label}.failure.json`),{label,method,error:String(error.stack??error),measurement:error.measurement??null});throw error;
     }
    }
    for(const batch of batches){
     const bodies=[],harnesses=[];
     const expected=input.ordinary.checksums.slice(0,batch),checksum=aggregate(expected);
     for(let sample=0;sample<2;sample++)for(const isControl of [true,false]){
      await actor.clear();assert.equal((await actor.footprint()).active_fixture,false);
      const label=`n${String(batch).padStart(2,'0')}-s${sample}-${isControl?'harness':'body'}`;
      const setup=await capture(`${label}-setup`,'setup',()=>actor.setup('prg-batch-secret32',batch,0,seed));
      assert.equal(setup.reply.ok,true,setup.reply.error);
      const run=await capture(label,'run',()=>actor.run(setup.reply.fixture_id,isControl));
      assert.equal(run.reply.ok,true,run.reply.error);assert.equal(run.reply.control,isControl);assert.equal(run.reply.batch,batch);
      assert.equal(run.reply.checked_outputs,isControl?0:batch);assert.equal(run.reply.checksums.length,batch);
      if(!isControl){assert.deepEqual(run.reply.checksums.map(String),expected);assert.equal(String(run.reply.checksum),checksum);}
      const footprint=await actor.footprint();run.wasm_pages=unwrap(footprint.wasm_pages);run.heap_capacity_bytes=unwrap(footprint.heap_capacity_bytes);
      run.benchmark_request_bytes=input.wire.encodeWireArgs(input.artifact.iface,'run',[setup.reply.fixture_id,isControl]).length;
      (isControl?harnesses:bodies).push(run);
      await actor.clear();assert.equal((await actor.footprint()).active_fixture,false);
     }
     const summarize=samples=>({body_instructions:median(samples.map(x=>x.reply.body_instructions)),whole_message_instructions:median(samples.map(x=>x.endpoint.instructions)),
      page_access_instructions:median(samples.map(x=>x.endpoint.pageAccessInstructions)),samples});
     const row={variant,case_id:'prg-batch-secret32',batch,prg_bytes:0,samples:2,body:summarize(bodies),empty_harness:summarize(harnesses),
      byte_check:'Fixture::check compares every output byte with a cold per-query Prg::new expectation staged before timing.',
      checksum_check:'Every query checksum and aggregate equals the corresponding prefix of the frozen ordinary prg-secret32 N1000 reference; no costs are projected.',status:'MEASURED'};
     rows.push(row);await appendFile(join(dir,'rows.jsonl'),JSON.stringify(row,json)+'\n');
     console.log(`${variant} N${batch}: body ${row.body.body_instructions}; whole ${row.body.whole_message_instructions}; pages ${row.body.page_access_instructions}`);
    }
    await inspectCanister(session,id,{label:'finished'});
    await save(join(dir,'results.json'),{status:'PASS',variant,seed:String(seed),artifact:input.artifact.receipt,rows,captures});
   }finally{await session.shutdown();activeSession=null;}
  }
  const comparisons=batches.map(batch=>{
   const a=variants[0].rows.find(x=>x.batch===batch),b=variants[1].rows.find(x=>x.batch===batch);
   return {batch,control_body:a.body.body_instructions,selected_body:b.body.body_instructions,
    control_whole:a.body.whole_message_instructions,selected_whole:b.body.whole_message_instructions,
    control_page_access:a.body.page_access_instructions,selected_page_access:b.body.page_access_instructions,
    selected_body_lower:BigInt(b.body.body_instructions)<BigInt(a.body.body_instructions)};
  });
  await save(join(output,'results.json'),{status:'PASS',batches,samples:2,variants,comparisons,
   scope:'Actual canonical binaries, fresh independently staged calls, no page or harness subtraction, no measured population replaced by an estimate. Select cutoff from observations rather than this script.'});
 }catch(error){await save(join(output,'failure.json'),{status:'PARTIAL',error:String(error.stack??error),variants});throw error;}
 finally{if(activeSession)await activeSession.shutdown();}
}
main(process.argv.slice(2)).catch(error=>{console.error(error.stack??error);process.exitCode=1;});
