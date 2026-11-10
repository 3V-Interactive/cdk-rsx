import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
export const LENGTHS = Object.freeze([0,32,128,512,4096,32768,262144,1048576]);
export const PROFILES = Object.freeze(['compute','reject','prefix16']);
export const NONCES = Object.freeze([0n,1n,127n,128n,255n,256n,1n<<63n,(1n<<64n)-1n]);
export const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
export const digest = bytes => ({bytes:bytes.length,sha256:sha256(bytes)});
export const pattern = (length,seed)=>Uint8Array.from({length},(_,i)=>(i*17+(i>>8)*29+3+seed)&255);
export function sample(nonce,body,accepted=true) {
  return {accepted,nonce,len:accepted?BigInt(body.length):0n,
    first:accepted?(body[0]??0):0,middle:accepted?(body[Math.floor(body.length/2)]??0):0,last:accepted?(body.at(-1)??0):0};
}
export function scenario(profile,lengthIndex,repetition) {
  assert.ok(PROFILES.includes(profile));assert.ok(lengthIndex>=0&&lengthIndex<LENGTHS.length);
  assert.ok(repetition>=0&&repetition<8);
  const length=LENGTHS[lengthIndex],seed=(lengthIndex*31+PROFILES.indexOf(profile)*17+repetition)&255;
  const input={user_id:profile==='reject'?0n:42n,nonce:NONCES[repetition],body:pattern(length,seed)};
  const selected=profile==='reject'?new Uint8Array():profile==='prefix16'?input.body.subarray(0,16):input.body;
  return {profile,length,lengthIndex,repetition,seed,input,expected:sample(input.nonce,selected,profile!=='reject'),
    expectedBodyCopyBytes:profile==='reject'?0:profile==='prefix16'?Math.min(length,16):length,
    consumerScope:profile==='compute'?'Full body copy/preparation then length plus three selected accesses; no scan/hash':profile==='reject'?'Header business rejection, body unused':'Selected prefix only; no full-body computation claim'};
}
export function validate(test,actual) {
  const plain=Object.fromEntries(Reflect.ownKeys(actual).map(key=>[key,actual[key]]));
  assert.deepEqual(plain,test.expected,`${test.profile}/${test.length}/r${test.repetition}: complete reply mismatch`);
}
