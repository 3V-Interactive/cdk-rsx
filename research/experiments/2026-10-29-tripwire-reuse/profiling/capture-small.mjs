import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {setTimeout as delay} from 'node:timers/promises';
const source='/srv/shared/code/newstack/playground/tripwire-heavy16-20261029/worktree';
const artifacts='/dev/shm/tripwire-heavy16-20261029/candidate-artifacts';
const output='/srv/shared/code/newstack/playground/tripwire-heavy16-20261029/profiling/candidate-small-05';
process.env.POCKET_IC_INSTRUCTION_PROFILE_MAX_ORIGIN_RANGES='1048576';process.env.POCKET_IC_MEMORY_ACCESS_TRACE_LIMIT_MIB='512';
process.env.TAKT_BUILD_DIR=artifacts;process.env.RRT_PIC_STATE_DIR='/dev/shm/twhprof';
process.argv.push(`--build-dir=${artifacts}`);
const {verifyBuild}=await import(`${source}/tests/pocketic/verify-build.mjs`);
const manifest=JSON.parse(await readFile(`${artifacts}/manifest.json`,'utf8'));
const proof=JSON.parse(await readFile('/srv/shared/code/newstack/playground/tripwire-heavy16-20261029/profiling/baseline-guest-proof.json','utf8'));
for(const record of [...proof.files,...manifest.outputs,manifest.server]){const data=await readFile(record.path);assert.equal(createHash('sha256').update(data).digest('hex'),record.sha256);}
const filesChecked=proof.verified_live_inputs_before_installation;
assert.equal(manifest.commit,'e5a830308f73e76b6d74def7a20195bb839047f9');
assert.equal(manifest.wasmSha256,'04651408df266006f026aaef8f73eb0e7e9ba19963fe08c1183f30fd3fba3071');
const {createSession}=await import(`${source}/tests/pocketic/session.mjs`);
const {group,args,variant}=await import(`${source}/rrt/bench/fourcans-rsx/bench/support.mjs`);
const {readRawTrace}=await import(`${source}/tests/pocketic/native-memory-trace.mjs`);
await mkdir(output,{recursive:false});
const sha=data=>createHash('sha256').update(data).digest('hex');
const receipt={format:'tripwire-heavy16-bounded-profile-v1',source_root:source,source_commit:manifest.commit,wasm_sha256:manifest.wasmSha256,server:manifest.server,verified_build_files:filesChecked,guest_source_proof:'Exact canonical source-before and source-archive, all manifest inputs/outputs verified before installation. The preserved old guest is never rebuilt; this diagnostic does not revalidate subsequently edited live source.',max_executions_per_window:8,max_origin_ranges:1048576,trace_limit_mib:512,read_masks:false,write_masks:false,roots:16,workflow:'Fanout',canisters:4,windows:[],server_closed:false};
await writeFile(`${output}/receipt.json`,JSON.stringify(receipt,null,2)+'\n');
console.log('Old guest and all frozen inputs verified',filesChecked);
const session=await createSession({binary:manifest.server.path,subnets:1});
const pic=session.pic;
async function operation(path,value){
 const server=pic.client.serverClient;
 let response=await server.request({method:'POST',path:pic.client.instancePath+path,headers:{'Content-Type':'application/json'},body:new TextEncoder().encode(JSON.stringify(value))});
 if(response.status===200)return response.json();
 assert.equal(response.status,202);const accepted=await response.json();
 const limit=Date.now()+120000;
 while(Date.now()<limit){
  response=await server.request({method:'GET',path:`/read_graph/${accepted.state_label}/${accepted.op_id}`});
  if(response.status===200)return response.json();
  assert.equal(response.status,404);await delay(20);
 }
 throw new Error('Accepted profile operation timed out without replay');
}
const body=cell=>({canister_id:Buffer.from(cell.canisterId.toUint8Array()).toString('base64')});
let cells;
try{
 cells=await group(pic,{canisters:4,batchItems:1024,budget:500000000n,concurrency:4096,batchBytes:1900000,callbacks:40});
 receipt.canister_ids=cells.map(c=>c.canisterId.toText());
 console.log('Four canisters installed and authorized');
 let found=new Set();
 for(let round=0;round<3;round++){
  const targets=[cells[0]];
  for(const cell of targets)await operation('/update/start_instruction_profiling',{...body(cell),max_executions:round===0?1:8,read_mask:false,write_mask:false});
  if(round===0)for(let i=0;i<16;i++)await cells[i%4].submit(variant('Fanout'),args(cells,i%4,i));
  await pic.advanceTime(600);await pic.tick();
  for(const cell of targets){
   await operation('/update/stop_memory_access_tracing',body(cell));
   const {raw,trace}=await readRawTrace(pic,cell.canisterId);
   const file=`round${round+1}-${cell.canisterId.toText()}.json.gz`,compressed=gzipSync(raw,{mtime:0});
   await writeFile(`${output}/${file}`,compressed);
   assert.equal(BigInt(trace.dropped_executions),0n);
   const executions=trace.executions.map(e=>({sequence:e.sequence_number,function:e.function,api_type:e.api_type,instructions:e.instructions,page_access_instructions:e.page_access_instructions,profile:Boolean(e.instruction_profile),profile_truncated:e.instruction_profile?.truncated??null,module_origin_map_truncated:e.instruction_profile?.module_origin_map_truncated??null,module_origin_map_unavailable:e.instruction_profile?.module_origin_map_unavailable??null,profile_keys:e.instruction_profile?Object.keys(e.instruction_profile):[]}));
   for(const e of executions)if(e.profile)found.add(e.function);
   receipt.windows.push({round:round+1,canister:cell.canisterId.toText(),file,raw_sha256:sha(raw),gzip_sha256:sha(compressed),executions});
   const last=trace.executions.at(-1);
   await operation('/update/clear_memory_access_trace',{...body(cell),expected_server_generation:trace.server_generation,expected_trace_generation:trace.trace_generation,expected_last_sequence_number:last?.sequence_number??null,expected_last_runtime_cost_sequence_number:trace.last_runtime_cost_sequence_number});
  }
  await writeFile(`${output}/receipt.json`,JSON.stringify(receipt,null,2)+'\n');
  console.log('round',round+1,'profiled',Array.from(found));
  if([...found].some(x=>x.includes('start'))&&[...found].some(x=>x.includes('reactor_receive'))&&[...found].some(x=>x.includes('table index 2372'))&&[...found].some(x=>x.includes('timer_executor')))break;
 }
 receipt.profiled_functions=Array.from(found);
}finally{await session.shutdown();receipt.server_closed=true;await writeFile(`${output}/receipt.json`,JSON.stringify(receipt,null,2)+'\n');}
console.log(output);
