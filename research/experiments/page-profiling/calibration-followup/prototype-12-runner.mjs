import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {resolve, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import assert from 'node:assert/strict';

const args = Object.fromEntries(process.argv.slice(2).map(a => {
  const at = a.indexOf('='); assert.ok(at > 2); return [a.slice(2, at), a.slice(at + 1)];
}));
const root = resolve(args.repository), output = resolve(args.output);
assert.ok(output.startsWith('/srv/shared/code/icrustmem/rrt/tmp/page-profile/'));
await mkdir(output, {recursive: false});
const {createSession} = await import(pathToFileURL(join(root, 'rrt/bench/chat-rsx/bench/session.mjs')));
const {owner} = await import(pathToFileURL(join(root, 'rrt/bench/chat-rsx/bench/support.mjs')));
const json = x => JSON.stringify(x, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const hash = b => createHash('sha256').update(b).digest('hex');
const row = (...v) => [...v.map(BigInt), ...Array(12 - v.length).fill(0n)];
const zero = () => row();
const add = (a, b) => a.map((n, i) => n + b[i]);
const minus = (a, b) => a.map((n, i) => n - b[i]);

// Independent hand-derived page sets. Heap page0 is only the reply buffer;
// read targets16/17 share64KiB region1, target32 is region2.
const expectations = [
  {method: 'noop', checksum: 0n, entries: 1, total: row(1,1,1,1,1,1),
    exclusive: {0: row(1,1,1,1,1,1)}, ancestors: {0: row(1,1,1,1,1,1)}},
  {method: 'direct_no_reset', checksum: 0n, entries: 1, total: row(3,3,1,2,2,1),
    exclusive: {0: row(1,1,1,1,1,1),32: row(1,1,0,1,1,0),33: row(1,1,0)},
    ancestors: {0: row(1,1,1,1,1,1),32: row(2,2,0,1,1,0),33: row(1,1,0)}},
  {method: 'nested_write_read', checksum: 7n, entries: 1, total: row(4,4,2,3,3,2),
    exclusive: {0: row(1,1,1,1,1,1),32: row(2,2,1,1,1,1),33: row(1,1,0,1,1,0)},
    ancestors: {0: row(1,1,1,1,1,1),32: row(3,3,1,2,2,1),33: row(1,1,0,1,1,0)}},
  {method: 'direct_callback_no_reset', checksum: 14n, entries: 1, total: row(3,3,1,2,2,1),
    exclusive: {32: row(2,2,1,2,2,1),35: row(1,1,0)},
    ancestors: {32: row(3,3,1,2,2,1),35: row(1,1,0)}},
  {method: 'begin_callback', checksum: 28n, entries: 3, total: row(5,5,3,5,5,3),
    exclusive: {0: row(2,2,2,2,2,2),34: row(2,2,1,2,2,1),35: row(1,1,0,1,1,0)},
    ancestors: {0: row(2,2,2,2,2,2),34: row(2,2,1,2,2,1),35: row(1,1,0,1,1,0)}},
];
function decode(raw) {
  const view = new DataView(raw.buffer, raw.byteOffset, raw.byteLength);
  const words = Array.from({length: raw.length / 8}, (_, i) => view.getBigUint64(i * 8, true));
  assert.equal(words[0], 0x3150465058535243n); assert.equal(words[1], 1n);
  assert.equal(words[2], 0n, 'Sticky flags invalidate exact attribution');
  assert.equal(words[5], 64n); assert.equal(words[6], 12n); assert.equal(words[7], 3n);
  assert.equal(words[11], 12n); assert.equal(words.length, 12 + Number(words[4]) * 1573);
  const total = zero(), exclusive = Array.from({length:64},zero), ancestors = Array.from({length:64},zero);
  let completed = 0n;
  for (let e = 0; e < Number(words[4]); e++) {
    const p = 12 + e * 1573; completed += words[p];
    for (let m = 0; m < 12; m++) total[m] += words[p + 25 + m];
    for (let label = 0; label < 64; label++) for (let m = 0; m < 12; m++) {
      exclusive[label][m] += words[p + 37 + label * 12 + m];
      ancestors[label][m] += words[p + 37 + 64 * 12 + label * 12 + m];
    }
  }
  assert.equal(completed, words[3]);
  assert.deepEqual(exclusive.reduce(add,zero()),total,'Exclusive first owners partition global events');
  return {completed,total,exclusive,ancestors};
}
function delta(a,b) {return {completed:b.completed-a.completed,total:minus(b.total,a.total),
  exclusive:b.exclusive.map((v,i)=>minus(v,a.exclusive[i])),ancestors:b.ancestors.map((v,i)=>minus(v,a.ancestors[i]))};}

const session = await createSession({binary:resolve(args['pocket-ic']),subnets:1});
const results=[];
try {
  const pic=session.pic, subnet=(await pic.getTopology()).find(x=>x.type==='Application');
  const canisterId=await pic.createCanister({sender:owner,controllers:[owner],cycles:1_000_000_000_000_000_000n,targetSubnetId:subnet.id});
  const wasm=await readFile(resolve(args.artifact));
  await pic.installCode({sender:owner,canisterId,wasm:new Uint8Array(wasm),arg:new Uint8Array(),targetSubnetId:subnet.id});
  let sequence=0;
  const snapshot=async label=>{
    const r=await pic.client.queryCall({canisterId,sender:owner,method:'__cdk_rsx_page_profile',payload:new Uint8Array()});
    await writeFile(join(output,`${sequence++}-${label}.raw.gz`),gzipSync(r.body));
    return {raw:r.body,decoded:decode(r.body)};
  };
  let before=await snapshot('initial');
  const again=await snapshot('initial-repeat'); assert.deepEqual(again.raw,before.raw,'Query must not mutate/reset counters');
  for (const expected of expectations) {
    const r=await pic.client.updateCall({canisterId,sender:owner,method:expected.method,payload:new Uint8Array()});
    assert.equal(r.body.length,64); const view=new DataView(r.body.buffer,r.body.byteOffset,r.body.byteLength);
    assert.equal(view.getBigUint64(0,true),expected.checksum,'Original program checksum');
    const after=await snapshot(expected.method), actual=delta(before.decoded,after.decoded);
    const record={method:expected.method,actual,expected}; results.push(record);
    await writeFile(join(output,'progress.json'),json(results));
    assert.equal(actual.completed,BigInt(expected.entries),expected.method+' physical entry count');
    assert.deepEqual(actual.total,expected.total,expected.method+' global coverage');
    for (const name of ['exclusive','ancestors']) for(let label=0;label<64;label++)
      assert.deepEqual(actual[name][label],expected[name][label]??zero(),`${expected.method} ${name} label ${label}`);
    const repeated=await snapshot(expected.method+'-query-repeat'); assert.deepEqual(repeated.raw,after.raw);
    before=after; console.log(expected.method+' PASS');
  }
  let trapped=false;
  try {await pic.client.updateCall({canisterId,sender:owner,method:'trap_after',payload:new Uint8Array()});}
  catch(error){trapped=true;await writeFile(join(output,'trap.txt'),String(error)+'\n');}
  assert.ok(trapped,'Probe must trap');const afterTrap=await snapshot('after-trap');
  assert.deepEqual(afterTrap.raw,before.raw,'Trapped source/profile mutations must roll back');
  await writeFile(join(output,'results.json'),json({artifact:{path:resolve(args.artifact),sha256:hash(wasm)},
    results,queryReadoutUnchanged:true,trapRollback:true,scope:'Successful logical coverage only; not actual tracking fees or failed-attempt cost.'}));
} finally {await session.shutdown();}
