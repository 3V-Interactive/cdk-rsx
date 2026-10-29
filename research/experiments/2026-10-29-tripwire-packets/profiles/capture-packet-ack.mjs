import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir, readdir, access} from 'node:fs/promises';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {setTimeout as delay} from 'node:timers/promises';

const source='/srv/shared/code/newstack/playground/tripwire-packets-20261029/transport';
const artifacts='/dev/shm/tripwire-packets-20261029/packet-artifacts';
const output='/srv/shared/code/newstack/playground/segments/tripwire-packets-20261029/packet-ack';
const stateRoot='/tmp/tpktprof-20261029';
const expectedFactory='4f60af6a7cae5ae68aab0ac7b1db33059c474760';
const expectedSdk='09e68c714fa7966704d2d776df4d7e89a9091efc';
const expectedWasm='b0b376ffede2583af3415664d3e807fabebbb3fa24c5f0d047d70d17035d912c';
const expectedServer='6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6';
const sha=data=>createHash('sha256').update(data).digest('hex');
const git=(directory,...args)=>execFileSync('git',['-C',directory,...args],{encoding:'utf8'}).trim();
assert.equal(git(source,'rev-parse','HEAD'),expectedFactory);
assert.equal(git(`${source}/cdk-rsx`,'rev-parse','HEAD'),expectedSdk);
assert.equal(git(source,'status','--short'),'');
await assert.rejects(()=>access(stateRoot),{code:'ENOENT'});
delete process.env.RRT_PIC_SERVER_URL;
process.env.POCKET_IC_INSTRUCTION_PROFILE_MAX_ORIGIN_RANGES='1048576';
process.env.POCKET_IC_MEMORY_ACCESS_TRACE_LIMIT_MIB='512';
process.env.TAKT_BUILD_DIR=artifacts;
process.env.RRT_PIC_STATE_DIR=stateRoot;
process.argv.push(`--build-dir=${artifacts}`);

const {verifyBuild}=await import(`${source}/tests/pocketic/verify-build.mjs`);
const {manifest,filesChecked}=await verifyBuild(`${artifacts}/manifest.json`);
assert.equal(manifest.commit,expectedFactory);
assert.equal(manifest.wasmSha256,expectedWasm);
assert.equal(manifest.server.sha256,expectedServer);
assert.equal(sha(await readFile(`${artifacts}/reactor_cell.wasm`)),expectedWasm);
const {createSession}=await import(`${source}/tests/pocketic/session.mjs`);
const {group,args,variant}=await import(`${source}/rrt/bench/fourcans-rsx/bench/support.mjs`);
const {readRawTrace}=await import(`${source}/tests/pocketic/native-memory-trace.mjs`);
await mkdir(output,{recursive:false});
const receipt={
  format:'tripwire-packets-bounded-profile-v1',
  source_root:source,source_commit:expectedFactory,sdk_commit:expectedSdk,
  artifacts,wasm_sha256:expectedWasm,server:manifest.server,verified_build_files_before:filesChecked,
  capture_script_sha256:sha(await readFile(import.meta.filename)),
  pattern:'/srv/shared/code/newstack/playground/tripwire-round2-20261029/profiling/capture-c-ack.mjs',
  scope:'Two bounded diagnostic windows only. Exact installed release guest; no rebuild, throughput cohort, or read/write masks.',
  profile_limits:[1,8],max_windows:2,max_origin_ranges:1048576,trace_limit_mib:512,
  read_masks:false,write_masks:false,roots:16,workflow:'Fanout',canisters:4,
  group:{batchItems:1024,budget:'500000000',concurrency:4096,batchBytes:1900000,callbacks:40,subnets:1},
  windows:[],server_closed:false,state_root:stateRoot,external_server_url_unset:true,
};
const save=()=>writeFile(`${output}/receipt.json`,JSON.stringify(receipt,null,2)+'\n');
await save();
console.log('Exact packet guest and frozen inputs verified',filesChecked);
const session=await createSession({binary:manifest.server.path,subnets:1});
const pic=session.pic;
async function operation(path,value){
  const server=pic.client.serverClient;
  let response=await server.request({method:'POST',path:pic.client.instancePath+path,
    headers:{'Content-Type':'application/json'},body:new TextEncoder().encode(JSON.stringify(value))});
  if(response.status===200)return response.json();
  assert.equal(response.status,202);
  const accepted=await response.json(),limit=Date.now()+120000;
  while(Date.now()<limit){
    response=await server.request({method:'GET',path:`/read_graph/${accepted.state_label}/${accepted.op_id}`});
    if(response.status===200)return response.json();
    assert.equal(response.status,404);await delay(20);
  }
  throw new Error('Accepted profile operation timed out without replay');
}
const body=cell=>({canister_id:Buffer.from(cell.canisterId.toUint8Array()).toString('base64')});
try{
  const own=[];
  for(const pid of await readdir('/proc')){
    if(!/^\d+$/.test(pid))continue;
    let cmd;
    try{cmd=(await readFile(`/proc/${pid}/cmdline`,'utf8')).split('\0').filter(Boolean);}catch{continue;}
    if(cmd[0]!==manifest.server.path||!cmd.includes('--port-file'))continue;
    const portFile=cmd[cmd.indexOf('--port-file')+1];
    if(!portFile.startsWith(stateRoot+'/'))continue;
    own.push({pid:Number(pid),command:cmd,port:Number(await readFile(portFile,'utf8'))});
  }
  assert.equal(own.length,1);
  receipt.owned_server=own[0];receipt.owned_instance=pic.client.instancePath;
  const cells=await group(pic,{canisters:4,batchItems:1024,budget:500000000n,concurrency:4096,batchBytes:1900000,callbacks:40});
  receipt.canister_ids=cells.map(c=>c.canisterId.toText());
  const target=cells[0];
  receipt.profiled_canister=target.canisterId.toText();
  console.log('Four canisters installed; profiling only',receipt.profiled_canister);
  for(let round=0;round<2;round++){
    const limit=round===0?1:8;
    await operation('/update/start_instruction_profiling',{...body(target),max_executions:limit,read_mask:false,write_mask:false});
    if(round===0)for(let i=0;i<16;i++)await cells[i%4].submit(variant('Fanout'),args(cells,i%4,i));
    await pic.advanceTime(600);await pic.tick();
    await operation('/update/stop_memory_access_tracing',body(target));
    const {raw,trace}=await readRawTrace(pic,target.canisterId);
    const file=`round${round+1}-${target.canisterId.toText()}.json.gz`;
    const compressed=gzipSync(raw,{mtime:0});
    await writeFile(`${output}/${file}`,compressed,{flag:'wx'});
    const executions=trace.executions.map(e=>({sequence:e.sequence_number,function:e.function,api_type:e.api_type,
      instructions:e.instructions,page_access_instructions:e.page_access_instructions,
      module_hash:e.module_hash,profile:Boolean(e.instruction_profile),
      detail_truncated:e.detail_truncated,attempt:e.attempt,disposition:e.disposition,
      profile_flags:e.instruction_profile?Object.fromEntries(['truncated','module_origin_map_truncated',
        'module_origin_map_unavailable','stack_details_truncated','page_details_truncated'].map(k=>[k,e.instruction_profile[k]])):null,
      ledger:e.instruction_profile?.ledger??null}));
    const trace_flags=Object.fromEntries(['truncated','dropped_executions','dropped_instructions',
      'dropped_instructions_incomplete','recorded_bytes','runtime_costs_truncated','subnet_runtime_costs_truncated',
      'runtime_cost_totals_incomplete','subnet_runtime_cost_totals_incomplete'].map(k=>[k,trace[k]]));
    receipt.windows.push({round:round+1,profile_limit:limit,file,raw_sha256:sha(raw),gzip_sha256:sha(compressed),
      trace_flags,server_generation:trace.server_generation,trace_generation:trace.trace_generation,
      profiled_executions:executions.filter(e=>e.profile).length,executions});
    await save();
    assert.equal(trace.server_binary_hash,expectedServer);
    assert.equal(trace.truncated,false);
    assert.equal(BigInt(trace.dropped_executions),0n);
    assert.equal(BigInt(trace.dropped_instructions),0n);
    assert.ok(executions.filter(e=>e.profile).length<=limit);
    for(const e of executions)assert.equal(e.module_hash,expectedWasm);
    const last=trace.executions.at(-1);
    await operation('/update/clear_memory_access_trace',{...body(target),
      expected_server_generation:trace.server_generation,expected_trace_generation:trace.trace_generation,
      expected_last_sequence_number:last?.sequence_number??null,
      expected_last_runtime_cost_sequence_number:trace.last_runtime_cost_sequence_number});
    console.log('Window',round+1,'profiled',executions.filter(e=>e.profile).map(e=>e.function));
  }
  const verified=await verifyBuild(`${artifacts}/manifest.json`);
  receipt.verified_build_files_after=verified.filesChecked;
  assert.equal(git(source,'rev-parse','HEAD'),expectedFactory);
  assert.equal(git(`${source}/cdk-rsx`,'rev-parse','HEAD'),expectedSdk);
  assert.equal(git(source,'status','--short'),'');
  receipt.frozen_source_clean_after=true;
}catch(error){
  receipt.failure={message:String(error),stack:error.stack};
  throw error;
}finally{
  await session.shutdown();
  receipt.server_closed=true;
  if(receipt.owned_server){
    try{await access(`/proc/${receipt.owned_server.pid}`);receipt.owned_server.pid_gone=false;}
    catch(error){if(error.code!=='ENOENT')throw error;receipt.owned_server.pid_gone=true;}
  }
  receipt.state_children_removed=(await readdir(stateRoot)).length===0;
  await save();
}
assert.equal(receipt.owned_server.pid_gone,true);
assert.equal(receipt.state_children_removed,true);
console.log(output);
