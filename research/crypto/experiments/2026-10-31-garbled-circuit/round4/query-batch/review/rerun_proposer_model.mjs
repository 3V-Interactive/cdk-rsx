// Executable source-coupled vector-lane model; not a compiled-Wasm claim.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import crypto from 'node:crypto';
import { blake3 } from '/srv/shared/code/newstack/rrt/bench/fourcans-rsx/node_modules/@noble/hashes/blake3.js';

const root = '/srv/shared/code/newstack';
const scratch = '/dev/shm/gc-blake3-query-batch-20261031';
const rel = 'crypto/algo/hash/vendor/blake3/src/';
const src = fs.readFileSync(`${scratch}/candidate/${rel}wasm32_simd.rs`, 'utf8');
const kernel = fs.readFileSync(`${scratch}/candidate/${rel}wasm32_simd/prepared_query_batch.rs`, 'utf8');
const hazmat = fs.readFileSync(`${scratch}/candidate/${rel}hazmat.rs`, 'utf8');
const lib = fs.readFileSync(`${root}/${rel}lib.rs`, 'utf8');
const baseline = JSON.parse(fs.readFileSync(`${scratch}/baseline-sha256.json`));
const sha = x => crypto.createHash('sha256').update(x).digest('hex');
assert.equal(sha(lib), baseline[`${rel}lib.rs`]);
const noblePackage = JSON.parse(fs.readFileSync(`${root}/rrt/bench/fourcans-rsx/node_modules/@noble/hashes/package.json`));
assert.equal(noblePackage.version, '1.8.0');

const MSG_SCHEDULE = JSON.parse(lib.match(/const MSG_SCHEDULE:[\s\S]*?= (\[[\s\S]*?\n\]);/)[1].replace(/,\s*]/g, ']'));
const IV = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
const CHUNK_START=1, CHUNK_END=2, ROOT=8, DERIVE_KEY_CONTEXT=32, DERIVE_KEY_MATERIAL=64;
const MAX=(1n<<64n)-1n;
const context=Buffer.from('p2p-gc-bench/v1/private-rng');
const splat=x=>[x>>>0,x>>>0,x>>>0,x>>>0];
const add=(a,b)=>a.map((x,i)=>(x+b[i])>>>0);
const xor=(a,b)=>a.map((x,i)=>(x^b[i])>>>0);
const rotr=(x,n)=>((x>>>n)|(x<<(32-n)))>>>0;
const rot=n=>a=>a.map(x=>rotr(x,n));
// Execute the exact existing vector4 round body, rather than a rewritten G.
const body=src.match(/fn round\([^]*?\) \{([^]*?)\n\}/)[1].replaceAll(' as usize','');
const sourceRound = new Function('v','m','r','MSG_SCHEDULE','add','xor','rot16','rot12','rot8','rot7',body);
const round=(v,m,r)=>sourceRound(v,m,r,MSG_SCHEDULE,add,xor,rot(16),rot(12),rot(8),rot(7));
const rounds=[...kernel.matchAll(/round\(&mut scratch.state, &scratch.message, ([0-9]+)\)/g)].map(x=>+x[1]);
assert.deepEqual(rounds,[0,1,2,3,4,5,6]);
for (const text of [
  'scratch.message[2] = set1(purpose as u32);',
  'scratch.message[0] = set4(query as u32, q1 as u32, q2 as u32, q3 as u32);',
  'scratch.state[..8].copy_from_slice(&scratch.cv);',
  'scratch.state[12] = set1(0);','scratch.state[13] = set1(0);',
  'scratch.state[14] = set1(9);',
  '(crate::DERIVE_KEY_MATERIAL | crate::CHUNK_END | crate::ROOT) as u32',
  'scratch.state[i] = xor(scratch.state[i], scratch.state[i + 8]);',
  'storeu(scratch.state[lane], output.as_mut_ptr());',
  'storeu(scratch.state[DEGREE + lane], output.as_mut_ptr().add(16));',
  'zeroize::Zeroize::zeroize(bytes);',
]) assert(kernel.includes(text),text);
for (let i=0;i<4;i++) assert(kernel.includes(`scratch.state[${i+8}] = set1(IV[${i}]);`));
for (const lane of [1,2,3]) assert(kernel.includes(`let q${lane} = query + core::cmp::min(${lane}, group.len() - 1) as u64;`));
assert(hazmat.indexOf('first_query.checked_add(last_offset)')<hazmat.indexOf('crate::wasm32_simd::fill_query_secrets'));
assert(hazmat.includes('zeroize::Zeroize::zeroize(&mut reader);'));
assert(!kernel.includes('hash_many('));

// Separately written scalar G for context-key / prepared-prefix construction.
function compress(cv, bytes, len, flags) {
 const m=Array.from({length:16},(_,i)=>Buffer.from(bytes).readUInt32LE(i*4));
 const v=[...cv,...IV.slice(0,4),0,0,len,flags];
 function g(a,b,c,d,x,y){
  v[a]=(v[a]+v[b]+x)>>>0;v[d]=rotr(v[d]^v[a],16);v[c]=(v[c]+v[d])>>>0;v[b]=rotr(v[b]^v[c],12);
  v[a]=(v[a]+v[b]+y)>>>0;v[d]=rotr(v[d]^v[a],8);v[c]=(v[c]+v[d])>>>0;v[b]=rotr(v[b]^v[c],7);
 }
 for(const s of MSG_SCHEDULE){
  g(0,4,8,12,m[s[0]],m[s[1]]);g(1,5,9,13,m[s[2]],m[s[3]]);g(2,6,10,14,m[s[4]],m[s[5]]);g(3,7,11,15,m[s[6]],m[s[7]]);
  g(0,5,10,15,m[s[8]],m[s[9]]);g(1,6,11,12,m[s[10]],m[s[11]]);g(2,7,8,13,m[s[12]],m[s[13]]);g(3,4,9,14,m[s[14]],m[s[15]]);
 }
 return Array.from({length:8},(_,i)=>(v[i]^v[i+8])>>>0);
}
const contextBlock=Buffer.alloc(64);context.copy(contextBlock);
const contextKey=compress(IV,contextBlock,context.length,DERIVE_KEY_CONTEXT|CHUNK_START|CHUNK_END|ROOT);
let vectorGroups=0, comparedOutputs=0, batches=0, rejects=0, empty=0;
function cohort(seed,session){
 const prefix=Buffer.concat([seed,session]);
 const cv=compress(contextKey,prefix,64,DERIVE_KEY_MATERIAL|CHUNK_START);
 const vectorCache=new Map(),referenceCache=new Map();
 function ref(q,p){
  const key=`${q}/${p}`;if(referenceCache.has(key))return referenceCache.get(key);
  const suffix=Buffer.alloc(9);suffix.writeBigUInt64LE(q);suffix[8]=p;
  const output=Buffer.from(blake3(Buffer.concat([prefix,suffix]),{context,dkLen:32}));
  referenceCache.set(key,output);return output;
 }
 function group(q,p,n){
  const key=`${q}/${p}/${n}`;if(vectorCache.has(key))return vectorCache.get(key);
  const qs=Array.from({length:4},(_,i)=>q+BigInt(Math.min(i,n-1)));
  assert(qs.every(x=>x>=0n&&x<=MAX));
  const m=Array.from({length:16},()=>splat(0));
  m[0]=qs.map(x=>Number(x&0xffffffffn));m[1]=qs.map(x=>Number(x>>32n));m[2]=splat(p);
  const v=[...cv.map(splat),...IV.slice(0,4).map(splat),splat(0),splat(0),splat(9),splat(DERIVE_KEY_MATERIAL|CHUNK_END|ROOT)];
  for(const r of rounds)round(v,m,r);
  for(let i=0;i<8;i++)v[i]=xor(v[i],v[i+8]);
  // Equivalent mathematical transpose: [word][lane] -> [lane][word].
  const output=qs.map((_,lane)=>{const b=Buffer.alloc(32);for(let i=0;i<8;i++)b.writeUInt32LE(v[i][lane],i*4);return b;});
  vectorGroups++;vectorCache.set(key,output);return output;
 }
 function fill(first,p,out){
  if(!out.length){empty++;return true;}
  if(first+BigInt(out.length-1)>MAX){rejects++;return false;}
  for(let off=0;off<out.length;off+=4){
   const n=Math.min(4,out.length-off),values=group(first+BigInt(off),p,n);
   for(let lane=0;lane<n;lane++)values[lane].copy(out[off+lane]);
  }
  return true;
 }
 function check(first,p,len){
  const out=Array.from({length:len},()=>Buffer.alloc(32,0xa5));
  const valid=!len||first+BigInt(len-1)<=MAX;
  assert.equal(fill(first,p,out),valid);batches++;
  if(valid)for(let i=0;i<len;i++){assert(out[i].equals(ref(first+BigInt(i),p)),`q=${first+BigInt(i)} p=${p} len=${len}`);comparedOutputs++;}
  else assert(out.every(x=>x.every(b=>b===0xa5)));
 }
 return {check};
}
const domains=[
 [Buffer.alloc(32),Buffer.alloc(32)],
 [Buffer.alloc(32,0xff),Buffer.alloc(32,0x80)],
 [Buffer.from(Array.from({length:32},(_,i)=>i)),Buffer.from(Array.from({length:32},(_,i)=>255-i))],
];
for(const [seed,session]of domains){
 const c=cohort(seed,session);
 for(let p=0;p<3;p++){
  for(let len=0;len<=1000;len++)c.check(0n,p,len);
  for(const first of [1n,255n,256n,(1n<<32n)-4n,(1n<<32n)-1n,1n<<32n,(1n<<63n)-1n,1n<<63n,0x0807060504030201n,MAX-8n,MAX-3n,MAX-2n,MAX-1n,MAX]){
   for(const len of [0,1,2,3,4,5,6,7,8,9,15,16,17,31,32,33,63,64,65,999,1000])c.check(first,p,len);
  }
  for(const len of [1,2,3,4,5,7,8,9,999,1000]){c.check(MAX-BigInt(len-1),p,len);if(len>1)c.check(MAX-BigInt(len-2),p,len);}
 }
}
const result={kind:'source-coupled mathematical model, not compiled Wasm',nobleVersion:noblePackage.version,nobleBlake3Sha256:sha(fs.readFileSync(`${root}/rrt/bench/fourcans-rsx/node_modules/@noble/hashes/blake3.js`)),kernelSha256:sha(kernel),existingRoundSha256:sha(body),frozenVendorLibSha256:sha(lib),domains:domains.length,purposes:[0,1,2],batchSweep:[0,1000],vectorGroups,comparedOutputs,batches,rejects,empty,pass:true};
fs.writeFileSync('/dev/shm/gc-blake3-query-review-20261031/model-rerun.json',JSON.stringify(result,null,2)+'\n');
console.log(JSON.stringify(result,null,2));
