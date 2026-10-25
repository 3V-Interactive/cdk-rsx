import assert from 'node:assert/strict';
import {counterPositions} from '../minima/sketches.mjs';
export const SAMPLES=32;
export const BUSINESS_FIELDS=['checksum','items','verified','estimate'];
export const PHYSICAL_FIELDS=['work','reserved_blocks','body_instructions'];
export function checkReplyFields(reply){
  assert.deepEqual(Object.keys(reply).sort(),[...BUSINESS_FIELDS,...PHYSICAL_FIELDS].sort(),'exact known reply fields');
}
export const FAMILIES=['FixedVec','SlotArena','BitmapSet','FrozenHashMap','FrozenHashSet','FrozenSortedMap','FrozenPrefixSums','BlockedBloomFilter','MinimaHll','CountMinSketch','BlockedCountingBloom','CuckooFilter','FrozenBinaryFuse','FrozenRibbon','RatelessIBLT','MementoFilter','SetSketch','BreadcrumbFilter','QSketch','OmniSketch','DDSketch','ExaLogLog','FrozenZor','AerisFilter','ExternalGraphSketch','FrozenPhobic'];
const NAMES=['push-set-pop','allocate-set-remove-reuse','insert-duplicate-remove','build-replace','build-replace','build-replace','build-replace','insert','observe-merge-clear','add-merge','insert-remove','insert-remove','build-replace','build-replace','import-encode-feed-complete','insert-remove','observe-merge-clear','insert-remove','observe-merge-clear','append-merge-disjoint-clear','add-merge-clear','observe-merge-clear','build-replace','insert-remove-refine','path-ingest-flush-delete-flush','build-replace'];
const BATCH=new Set([0,2,7,8,9,10,15,16,18,20,21,23,24]);
const WORK={9:'merge logical destination pages written',12:'replacement builder attempts',13:'replacement builder reductions',14:'encoder/decoder work units (imports excluded)',22:'replacement auxiliary entries',23:'confirmed refinements',24:'ingested endpoints plus flush group visits',25:'replacement builder key checks'};
export const STARTS=Array.from({length:SAMPLES},(_,i)=>BigInt((17+i*7919)%1_000_000));
export const WARM_START=999_731n;
export function matrix(counts=[1,32,256,1024], modes=null) {
  if(modes!==null){assert.ok(modes.length&&new Set(modes).size===modes.length);for(const mode of modes)assert.ok(mode===0||mode===1);}
  assert.ok(counts.length&&new Set(counts).size===counts.length);
  for(const count of counts)assert.ok(Number.isInteger(count)&&count>=1&&count<=1024);
  return FAMILIES.flatMap((family,kind)=>counts.flatMap(count=>(modes??[0,...(BATCH.has(kind)?[1]:[])]).map(mode=>({family,kind,count,mode,
    label:`${family.toLowerCase()}-${mode===1?(kind===24?'star-ingest-flush-delete-flush':kind===7?'from-keys':NAMES[kind]+'-batch'):NAMES[kind]}-${count}-prepare-verify-drop`,workUnits:WORK[kind]??'uncollected (zero does not mean no work)',
    scope:'Temporary complete write pipeline: construction, input preparation, verification and retirement included. This does not isolate the mutation API.'}))));
}
export function expected(row,start){
  const n=BigInt(row.count),first=2n*start+2n;
  return {checksum:n*first+n*(n-1n),items:n,verified:n};
}
export function check(reply,row,start,{native=false}={}) {
  checkReplyFields(reply);
  const model=expected(row,start);
  for(const [key,value] of Object.entries(model))assert.equal(BigInt(reply[key]),value,`${row.label}: ${key}`);
  assert.ok(BigInt(reply.reserved_blocks)>=(row.kind===25?0n:1n),`${row.label}: reserved owner blocks`);
  assert.ok(BigInt(reply.work)>=0n);
  assert.ok(Number.isFinite(reply.estimate)&&reply.estimate>=0);
  if(row.kind===9){
    const counts=new BigUint64Array(8192),keys=Array.from({length:row.count},(_,i)=>2n*(start+BigInt(i))+2n);
    for(const [i,key] of keys.entries())for(const at of counterPositions(key))counts[at]+=BigInt(i%17+1);
    let total=0n;for(const key of keys)total+=counterPositions(key).map(at=>counts[at]).reduce((a,b)=>a<b?a:b);
    assert.equal(reply.estimate,Number(total),'independent complete Count-Min matrix');
  }
  if([8,16,18,21].includes(row.kind))assert.ok(reply.estimate>0,'nonempty approximate estimate');
  if(row.kind===20){
    const observations=Array.from({length:row.count},(_,i)=>({value:i+1,weight:i%3+1})),total=observations.reduce((n,x)=>n+x.weight,0);
    let trueSum=0;for(let i=0;i<=16;i++){const rank=Math.floor((total-1)*i/16);let cumulative=0;for(const x of observations){cumulative+=x.weight;if(cumulative>rank){trueSum+=x.value;break;}}}
    assert.ok(Math.abs(reply.estimate-trueSum)<=trueSum*.0100000001,'independent weighted quantile sum bound');
  }
  if([14,24].includes(row.kind))assert.ok(BigInt(reply.work)>0n,'complete progress work');
  if(!native)assert.ok(BigInt(reply.body_instructions)>0n,'body Counter0');
  return model;
}
export function selfTest(){
  const rows=matrix();assert.equal(rows.length,156);assert.equal(new Set(rows.map(r=>r.family)).size,26);assert.equal(new Set(rows.map(r=>r.label)).size,rows.length);
  for(const row of rows)for(const start of [0n,...STARTS,WARM_START]){
    const e=expected(row,start);let sum=0n;for(let i=0;i<row.count;i++)sum+=2n*(start+BigInt(i))+2n;assert.equal(e.checksum,sum);
  }
  assert.throws(()=>matrix([0]));assert.throws(()=>matrix([32,32]));assert.throws(()=>matrix([1025]));
  return {status:'PASS',families:FAMILIES.length,rows:rows.length,samples:SAMPLES,expectedCalls:rows.length*SAMPLES};
}
