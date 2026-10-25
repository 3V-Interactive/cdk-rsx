import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {resolve, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {createRequire} from 'node:module';
import assert from 'node:assert/strict';

const args = Object.fromEntries(process.argv.slice(2).map(a => {
  const at = a.indexOf('='); assert.ok(at > 2); return [a.slice(2, at), a.slice(at + 1)];
}));
const root = resolve(args.repository), output = resolve(args.output);
assert.ok(output.startsWith('/srv/shared/code/icrustmem/rrt/tmp/page-profile/'));
await mkdir(output, {recursive: false});
const {createSession} = await import(pathToFileURL(join(root, 'rrt/bench/chat-rsx/bench/session.mjs')));
const {owner} = await import(pathToFileURL(join(root, 'rrt/bench/chat-rsx/bench/support.mjs')));
const require = createRequire(join(root, 'rrt/bench/chat-rsx/package.json'));
const {IDL} = require('@icp-sdk/core/candid');
const {Principal} = require('@icp-sdk/core/principal');
const json = x => JSON.stringify(x, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const hash = b => createHash('sha256').update(b).digest('hex');
const startedAt=new Date().toISOString(),runnerStart=hash(await readFile(process.argv[1]));
const serverStart=hash(await readFile(resolve(args['pocket-ic'])));
const row = (...v) => [...v.map(BigInt), ...Array(14 - v.length).fill(0n)];
const zero = () => row();
const add = (a, b) => a.map((n, i) => n + b[i]);
const minus = (a, b) => a.map((n, i) => n - b[i]);

// Independent hand-derived page sets. Heap page0 is only the reply buffer;
// read targets16/17 share64KiB region1, target32 is region2.
const expectations = [
  {method: 'noop', checksum: 0n, entries: 1, total: row(1,1,1,1,1,1),
    exclusive: {0: row(1,1,1,1,1,1)}, ancestors: {}},
  {method: 'direct_no_reset', checksum: 0n, entries: 1, total: row(3,3,1,2,2,1),
    exclusive: {0: row(1,1,1,1,1,1),32: row(1,1,0,1,1,0),33: row(1,1,0)},
    ancestors: {32: row(2,2,0,1,1,0),33: row(1,1,0)}},
  {method: 'nested_write_read', checksum: 7n, entries: 1, total: row(4,4,2,3,3,2),
    exclusive: {0: row(1,1,1,1,1,1),32: row(2,2,1,1,1,1),33: row(1,1,0,1,1,0)},
    ancestors: {32: row(3,3,1,2,2,1),33: row(1,1,0,1,1,0)}},
  {method: 'direct_callback_no_reset', checksum: 14n, entries: 1, total: row(3,3,1,2,2,1),
    exclusive: {32: row(2,2,1,2,2,1),35: row(1,1,0)},
    ancestors: {32: row(3,3,1,2,2,1),35: row(1,1,0)}},
  {method: 'begin_callback', checksum: 28n, entries: 3, total: row(5,5,3,5,5,3),
    exclusive: {0: row(2,2,2,2,2,2),34: row(2,2,1,2,2,1),35: row(1,1,0,1,1,0)},
    ancestors: {34: row(2,2,1,2,2,1),35: row(1,1,0,1,1,0)}},
  {method: 'host_arg', payload: [123], checksum: 28n, entries: 1, total: row(1,2,2,1,2,2),
    exclusive: {0: row(1,1,1,1,1,1),40: row(0,1,1,0,1,1)}, ancestors: {40: row(0,1,1,0,1,1)}},
  {method: 'host_reply', prefix: 123, checksum: 28n, entries: 1, total: row(2,2,1,2,2,1),
    exclusive: {0: row(1,1,1,1,1,1),41: row(1,1,0,1,1,0)}, ancestors: {41: row(1,1,0,1,1,0)}},
];
const work = (op,a,n=1,b=0) => [op,a,n,b].map(BigInt);
const read = (a,n=1) => work(0,a,n), copy = (a,b,n) => work(2,a,n,b);
const stableRead = (a,n=1) => work(4,a,n,65536), stableWrite = (a,n=1) => work(5,a,n,65536);
const pairs = (a,b,c) => [a,a,b,b,c,c];
// Manual page-set oracles, not imported from the transform. Stable model rows
// distinguish all-new helper reads from later mapped reads in the SAME entry.
const operations = [
  {name:'scalar_read8_split_4K_64K', work:pairs(work(6,69628),work(6,73724),work(6,131068)), total:row(6,6,1,3,3,1)},
  {name:'scalar_write8_split_4K_64K', work:pairs(work(7,69628),work(7,73724),work(7,131068)), total:row(1,6,6,1,3,3)},
  {name:'zero_length_bulk',work:pairs(copy(65536,131072,0),work(1,196608,0),work(3,262144,0)),total:row(1,1,1,1,1,1)},
  {name:'read_zero_one_4096',work:pairs(read(65536,0),read(65536),read(65536,4096)),total:row(2,2,1,2,2,1)},
  {name:'copy_distinct',work:pairs(copy(65536,196608,4096),copy(69632,200704,4096),copy(131072,262144,4096)),total:row(4,7,4,3,5,3)},
  {name:'copy_identical',work:pairs(copy(65536,65536,4096),copy(69632,69632,4096),copy(131072,131072,4096)),total:row(4,4,4,3,3,3)},
  {name:'copy_overlap',work:pairs(copy(65536,65537,4096),copy(73728,73729,4096),copy(131072,131073,4096)),total:row(4,7,7,3,3,3)},
  {name:'passive_init_offset4096',work:Array(6).fill(work(3,65536,1,4096)),total:row(1,2,2,1,2,2)},
  {name:'stable_all_new',warm:65536,work:[0,4096,65536,69632,131072,135168].map(a=>stableRead(a)),total:row(1,2,2,1,2,2,6,6,0,3,3,0,0,0)},
  {name:'stable_repeat',warm:65536,work:pairs(stableRead(0),stableRead(4096),stableRead(65536)),total:row(1,2,2,1,2,2,3,3,0,2,2,0,2,0)},
  {name:'stable_write_first',warm:65536,work:pairs(stableWrite(0),stableWrite(4096),stableWrite(65536)),total:row(2,2,2,2,2,2,0,3,3,0,2,2,2,2)},
  {name:'stable_read_then_write',warm:65536,work:[stableRead(0),stableRead(0),stableWrite(0),stableWrite(0),stableRead(0),stableRead(0)],total:row(2,2,2,2,2,2,1,1,1,1,1,1,1,1)},
  {name:'stable_mixed_cross64K',warm:65536,work:[stableRead(65532),stableRead(65532,8),stableRead(65532,8),stableRead(0),stableRead(0,8),stableRead(0,8)],total:row(1,2,2,1,2,2,3,3,0,2,2,0,2,0)},
  {name:'stable_all_new_cross64K',warm:65536,work:[stableRead(65532,8),...Array(5).fill(stableRead(0,0))],total:row(1,2,2,1,2,2,2,2,0,2,2,0,0,0)},
  {name:'read_above4GiB',high:true,work:pairs(read(65536),read(4295032832n),read(4295036928n)),total:row(4,4,1,3,3,1)},
  {name:'write_above4GiB',high:true,work:pairs(work(1,65536),work(1,4295032832n),work(1,4295036928n)),total:row(1,4,4,1,3,3)},
];
function decode(raw, expectedFlags=0n) {
  const view = new DataView(raw.buffer, raw.byteOffset, raw.byteLength);
  const words = Array.from({length: raw.length / 8}, (_, i) => view.getBigUint64(i * 8, true));
  assert.equal(words[0], 0x3150465058535243n); assert.equal(words[1], 1n);
  assert.equal(words[2], expectedFlags, 'Unexpected sticky invalidity flags');
  assert.equal(words[5], 64n); assert.equal(words[6], 14n); assert.equal(words[7], 3n);
  assert.equal(words[11], 14n); assert.equal(words.length, 12 + Number(words[4]) * 1835);
  const total = zero(), exclusive = Array.from({length:64},zero), ancestors = Array.from({length:64},zero);
  let completed = 0n;
  for (let e = 0; e < Number(words[4]); e++) {
    const p = 12 + e * 1835; completed += words[p];
    for (let m = 0; m < 14; m++) total[m] += words[p + 29 + m];
    for (let label = 0; label < 64; label++) for (let m = 0; m < 14; m++) {
      exclusive[label][m] += words[p + 43 + label * 14 + m];
      ancestors[label][m] += words[p + 43 + 64 * 14 + label * 14 + m];
    }
  }
  assert.equal(completed, words[3]);
  assert.deepEqual(exclusive.reduce(add,zero()),total,'Exclusive first owners partition global events');
  return {completed,total,exclusive,ancestors,flags:words[2]};
}
function delta(a,b) {return {completed:b.completed-a.completed,total:minus(b.total,a.total),
  exclusive:b.exclusive.map((v,i)=>minus(v,a.exclusive[i])),ancestors:b.ancestors.map((v,i)=>minus(v,a.ancestors[i]))};}

const session = await createSession({binary:resolve(args['pocket-ic']),subnets:1});
const results=[];
try {
  const pic=session.pic, subnet=(await pic.getTopology()).find(x=>x.type==='Application');
  const wasm=await readFile(resolve(args.artifact));
  const original=await readFile(resolve(args.original));
  const install=async bytes=>{
    const canisterId=await pic.createCanister({sender:owner,controllers:[owner],cycles:1_000_000_000_000_000_000n,targetSubnetId:subnet.id});
    const type=IDL.Record({canister_id:IDL.Principal,settings:IDL.Record({wasm_memory_limit:IDL.Opt(IDL.Nat)})});
    await pic.client.updateCall({canisterId:Principal.managementCanister(),sender:owner,effectivePrincipal:{canisterId},method:'update_settings',
      payload:new Uint8Array(IDL.encode([type],[{canister_id:canisterId,settings:{wasm_memory_limit:[6442450944n]}}]))});
    await pic.installCode({sender:owner,canisterId,wasm:new Uint8Array(bytes),arg:new Uint8Array(),targetSubnetId:subnet.id});
    return canisterId;
  };
  const canisterId=await install(wasm), originalId=await install(original);
  const update=(id,method,payload=new Uint8Array())=>pic.client.updateCall({canisterId:id,sender:owner,method,payload});
  const runBoth=async (method,payload=new Uint8Array())=>{
    const base=await update(originalId,method,payload),profile=await update(canisterId,method,payload);
    assert.equal(profile.body.length,base.body.length,method+' unchanged reply length');
    // Counter0 spans include instrumentation work; checksum/memory size and
    // direct host reply bytes must preserve the original program's result.
    // The six old timing slots remain in heap0 after measure(), including in
    // replies from later methods. Only prefix/checksum/memory are semantic.
    const count=method==='host_reply'?17:16;
    assert.deepEqual(profile.body.slice(0,count),base.body.slice(0,count),method+' unchanged result');
    return {base,profile};
  };
  let sequence=0;
  const snapshot=async (label,id=canisterId,flags=0n)=>{
    const r=await pic.client.queryCall({canisterId:id,sender:owner,method:'__cdk_rsx_page_profile',payload:new Uint8Array()});
    await writeFile(join(output,`${sequence++}-${label}.raw.gz`),gzipSync(r.body));
    return {raw:r.body,decoded:decode(r.body,flags)};
  };
  let before=await snapshot('initial');
  const again=await snapshot('initial-repeat'); assert.deepEqual(again.raw,before.raw,'Query must not mutate/reset counters');
  const verify=async expected=>{
    const after=await snapshot(expected.method),actual=delta(before.decoded,after.decoded);
    results.push({method:expected.method,actual,expected});
    await writeFile(join(output,'progress.json'),json(results));
    assert.equal(actual.completed,BigInt(expected.entries),expected.method+' physical entry count');
    assert.deepEqual(actual.total,expected.total,expected.method+' global coverage');
    for(const name of ['exclusive','ancestors']) for(let label=0;label<64;label++)
      assert.deepEqual(actual[name][label],expected[name][label]??zero(),`${expected.method} ${name} label ${label}`);
    const repeated=await snapshot(expected.method+'-query-repeat');assert.deepEqual(repeated.raw,after.raw);
    before=after;console.log(expected.method+' PASS');
  };
  for (const expected of expectations) {
    const {profile:r}=await runBoth(expected.method,new Uint8Array(expected.payload??[]));
    const offset=expected.prefix===undefined?0:1;
    assert.equal(r.body.length,64+offset); if(offset) assert.equal(r.body[0],expected.prefix);
    const view=new DataView(r.body.buffer,r.body.byteOffset,r.body.byteLength);
    assert.equal(view.getBigUint64(offset,true),expected.checksum,'Original program checksum');
    await verify(expected);
  }
  let trapped=false;
  try {await pic.client.updateCall({canisterId,sender:owner,method:'trap_after',payload:new Uint8Array()});}
  catch(error){trapped=true;await writeFile(join(output,'trap.txt'),String(error)+'\n');}
  assert.ok(trapped,'Probe must trap');const afterTrap=await snapshot('after-trap');
  assert.deepEqual(afterTrap.raw,before.raw,'Trapped source/profile mutations must roll back');
  const {profile:postTrap}=await runBoth('direct_no_reset');
  assert.equal(new DataView(postTrap.body.buffer,postTrap.body.byteOffset).getBigUint64(0,true),151n,'Heap and global changes rolled back');
  await verify({...expectations[1],checksum:151n});
  const sentinel=async id=>(await pic.client.queryCall({canisterId:id,sender:owner,method:'output_sentinel',payload:new Uint8Array()})).body;
  const sentinelBefore=await sentinel(canisterId);
  assert.deepEqual(sentinelBefore,await sentinel(originalId));
  assert.deepEqual((await snapshot('after-sentinel-query')).raw,before.raw,'Ordinary query host reads do not record');
  for(const [method,label] of [['cost_unknown_curve',42],['cost_unknown_key',43]]){
    const r=await runBoth(method);
    assert.notEqual(new DataView(r.profile.body.buffer,r.profile.body.byteOffset).getBigUint64(0,true),0n,'Expected nonzero host status');
    assert.deepEqual(await sentinel(canisterId),sentinelBefore,'Nonzero host status leaves output bytes unchanged');
    await verify({method,entries:1,total:row(2,2,1,2,2,1),exclusive:{0:row(1,1,1,1,1,1),[label]:row(1,1,0,1,1,0)},ancestors:{[label]:row(1,1,0,1,1,0)}});
  }
  await runBoth('cost_output');
  assert.deepEqual(await sentinel(canisterId),await sentinel(originalId),'Successful cost output preserves exact returned value');
  assert.notDeepEqual(await sentinel(canisterId),sentinelBefore,'Successful host call wrote its output');
  await verify({method:'cost_output',entries:1,total:row(1,2,2,1,2,2),exclusive:{0:row(1,1,1,1,1,1),45:row(0,1,1,0,1,1)},ancestors:{45:row(0,1,1,0,1,1)}});
  let grown=false;
  for(const item of operations){
    if(item.high&&!grown){await runBoth('grow_high');await verify({method:'grow_high',entries:1,total:row(1,1,1,1,1,1),exclusive:{0:row(1,1,1,1,1,1)},ancestors:{}});grown=true;}
    const data=new Uint8Array(200),view=new DataView(data.buffer);
    [BigInt(item.warm??0),...item.work.flat()].forEach((n,i)=>view.setBigUint64(i*8,n,true));
    const reply=await runBoth('measure',data);
    const spans=bytes=>Array.from({length:6},(_,i)=>new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength).getBigUint64(16+i*8,true));
    const expected={method:item.name,entries:1,total:item.total,exclusive:{0:item.total},ancestors:{},work:item.work,warm:item.warm??0,
      bodyInstructions:{original:spans(reply.base.body),profiled:spans(reply.profile.body)}};
    await verify(expected);
  }
  const cleanupOriginalId=await install(original),cleanupId=await install(wasm);
  const cleanupBefore=await snapshot('cleanup-initial',cleanupId);
  for(const [name,id] of [['original',cleanupOriginalId],['profiled',cleanupId]]){
    let rejected=false;
    try{await update(id,'begin_cleanup');}catch(error){rejected=true;await writeFile(join(output,'cleanup-'+name+'-reject.txt'),String(error)+'\n');}
    assert.ok(rejected,'Trapping callback must reject original request after cleanup');
  }
  const cleanupAfter=await snapshot('cleanup-after',cleanupId),cleanupActual=delta(cleanupBefore.decoded,cleanupAfter.decoded);
  const cleanupExpected={completed:3n,total:row(4,5,3,4,5,3),
    exclusive:{0:row(1,1,1,1,1,1),34:row(2,2,1,2,2,1),46:row(1,2,1,1,2,1)},
    ancestors:{34:row(2,2,1,2,2,1),46:row(1,2,1,1,2,1)}};
  assert.equal(cleanupActual.completed,cleanupExpected.completed);
  assert.deepEqual(cleanupActual.total,cleanupExpected.total);
  for(const name of ['exclusive','ancestors'])for(let label=0;label<64;label++)
    assert.deepEqual(cleanupActual[name][label],cleanupExpected[name][label]??zero(),'cleanup '+name+' '+label);
  const state=async id=>(await pic.client.queryCall({canisterId:id,sender:owner,method:'state_snapshot',payload:new Uint8Array()})).body;
  const cleanupState=await state(cleanupId);assert.deepEqual(cleanupState,await state(cleanupOriginalId));
  assert.equal(new DataView(cleanupState.buffer,cleanupState.byteOffset).getBigUint64(0,true),555n);
  assert.deepEqual([...cleanupState.slice(8)],[17,0],'Cleanup committed; trapped callback write rolled back');
  assert.deepEqual((await snapshot('cleanup-after-state-query',cleanupId)).raw,cleanupAfter.raw);
  const cleanup={actual:cleanupActual,expected:cleanupExpected,programState:[...cleanupState]};
  console.log('trapping callback / fresh cleanup epoch PASS');
  const incomplete=[];
  for(const method of ['debug_large','debug_invalid']){
    const originalDebugId=await install(original),profileDebugId=await install(wasm);
    const initial=await snapshot(method+'-initial',profileDebugId);
    const base=await update(originalDebugId,method),profile=await update(profileDebugId,method);
    assert.deepEqual(profile.body,base.body,'Debug policy must not change normally returned program result');
    const after=await snapshot(method+'-incomplete',profileDebugId,64n);
    assert.equal(after.decoded.completed-initial.decoded.completed,1n);
    assert.deepEqual((await snapshot(method+'-query-repeat',profileDebugId,64n)).raw,after.raw);
    incomplete.push({method,flags:after.decoded.flags,completed:after.decoded.completed,exactCoverageClaim:false});
    console.log(method+' expected incomplete PASS');
  }
  assert.equal(hash(await readFile(process.argv[1])),runnerStart,'Runner source unchanged through execution');
  assert.equal(hash(await readFile(resolve(args['pocket-ic']))),serverStart,'Server unchanged through execution');
  assert.equal(hash(await readFile(resolve(args.artifact))),hash(wasm),'Instrumented artifact unchanged through execution');
  assert.equal(hash(await readFile(resolve(args.original))),hash(original),'Original artifact unchanged through execution');
  await writeFile(join(output,'results.json'),json({artifact:{path:resolve(args.artifact),sha256:hash(wasm)},
    original:{path:resolve(args.original),sha256:hash(original)},server:{path:resolve(args['pocket-ic']),sha256:hash(await readFile(resolve(args['pocket-ic'])))},
    runner:{path:process.argv[1],sha256:hash(await readFile(process.argv[1]))},command:process.argv,
    startedAt,finishedAt:new Date().toISOString(),beforeAfterInputsUnchanged:true,
    results,cleanup,incomplete,queryReadoutUnchanged:true,trapRollback:true,programResultsUnchanged:true,
    scope:'Successful logical coverage and separately modeled stable64 transitions. Modeled tracking fees are not actual Counter0 measurements. Counter0 spans retain full instrumentation overhead. Queries and failed attempts are excluded.'}));
} finally {await session.shutdown();}
await writeFile(join(output,'process.json'),json({exit:0,finishedAt:new Date().toISOString(),serversReaped:true}));
