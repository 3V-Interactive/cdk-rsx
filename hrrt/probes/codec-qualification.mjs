import assert from 'node:assert/strict';
import {mkdir, writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {session} from '../../rrt/bench/fourcans-rsx/bench/session.mjs';
import {group, options, json} from '../../rrt/bench/fourcans-rsx/bench/support.mjs';
const output=resolve(process.argv[process.argv.indexOf('--output')+1]);
assert.ok(output.includes('/rrt/tmp/hrrt/'));
await mkdir(output,{recursive:false});
const receipt={build:process.env.TAKT_BUILD_DIR,checks:[]};
const active=await session(options(false,4));
try {
  const cells=await group(active.pic);const actor=cells[0].actor;
  const bytes=Uint8Array.from({length:128},(_,i)=>i);
  const smallSum=8128n;
  assert.equal(await actor.codec_clear(),true);
  assert.deepEqual(await actor.codec_hold(bytes),[128n,smallSum,true]);
  const filled=await actor.codec_fill();assert.ok(filled[0]>0n&&filled[1]>0n);
  assert.deepEqual(await actor.codec_held(),[128n,smallSum,true]);
  receipt.checks.push({check:'decoded bytes escape scope and survive full pool with System fallback',filled});
  assert.deepEqual(await actor.codec_resize(100000n),[100000n,smallSum+(100000n-128n)*90n,false]);
  assert.equal(await actor.codec_clear(),true);
  assert.equal(await actor.codec_nested(),true);
  receipt.checks.push({check:'realloc migrates to System, preserves bytes, drops by origin; nested selection restores'});
  assert.deepEqual(await actor.codec_hold(bytes),[128n,smallSum,true]);
  await actor.codec_fill();
  const before=await actor.codec_pool_profile();
  let rejection;try{await actor.codec_trap();assert.fail('trap must reject');}catch(error){rejection=String(error);assert.match(rejection,/intentional codec rollback qualification/);}
  assert.deepEqual(await actor.codec_held(),[128n,smallSum,true]);
  assert.deepEqual(await actor.codec_pool_profile(),before);
  assert.equal(await actor.codec_clear(),true);
  assert.equal(await actor.codec_nested(),true);
  receipt.checks.push({check:'IC trap restores held values, allocator metadata/counters and selection',before,rejection});
  const awaiting=await actor.codec_await(bytes);
  assert.deepEqual(awaiting,[100000n,smallSum+(100000n-128n)*90n,true,false]);
  receipt.checks.push({check:'decoded owned Vec survives actual self-call await and intervening codec pool work',awaiting});
  const large=Uint8Array.from({length:100000},(_,i)=>i&255);
  const largeSum=BigInt(large.reduce((a,b)=>a+b,0));
  assert.deepEqual(await actor.codec_hold(large),[100000n,largeSum,false]);
  assert.deepEqual(await actor.codec_held(),[100000n,largeSum,false]);
  assert.equal(await actor.codec_clear(),true);
  receipt.checks.push({check:'large Candid-owned decoded buffer falls back to System and drops normally'});
  receipt.finalPool=await actor.codec_pool_profile();receipt.passed=true;
}catch(error){receipt.failure=String(error.stack??error);throw error;}
finally{await writeFile(resolve(output,'result.json'),JSON.stringify(receipt,json,2)+'\n');await active.shutdown();}
console.log(JSON.stringify(receipt,json));
