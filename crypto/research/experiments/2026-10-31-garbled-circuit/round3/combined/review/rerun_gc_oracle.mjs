// SPDX-License-Identifier: MIT
// Independent source-level composition oracle. Uses Node/OpenSSL AES, no Rust.
import assert from 'node:assert/strict';
import {createCipheriv, createHash} from 'node:crypto';
import {readFileSync, writeFileSync} from 'node:fs';
const root='/dev/shm/gc-compose-r3-20261031';
const vectorPath='/srv/shared/code/newstack/crypto/algo/garbled-circuit/fixtures/reference-vectors.json';
const vectors=JSON.parse(readFileSync(vectorPath));
const zero=()=>Buffer.alloc(16);
const xor=(...xs)=>Buffer.from(Array.from({length:16},(_,i)=>xs.reduce((v,x)=>v^x[i],0)));
const pick=(bit,x)=>bit?x:zero();
const mask=bit=>(0-bit)&255;
const le128=n=>{const out=zero();for(let i=0;i<16;i++){out[i]=Number(n&255n);n>>=8n;}assert.equal(n,0n);return out;};
const double=x=>{const out=zero();let carry=0;for(let i=0;i<16;i++){out[i]=((x[i]<<1)|carry)&255;carry=x[i]>>>7;}out[0]^=carry*0x87;return out;};
const aes=input=>{const c=createCipheriv('aes-128-ecb',zero(),null);c.setAutoPadding(false);return Buffer.concat([c.update(input),c.final()]);};
assert.equal(aes(zero()).toString('hex'),'66e94bd4ef8a2c3b884cfa59ca342b2e');
const h=(x,t)=>{const input=xor(double(x),le128(t));return xor(aes(input),input);};
const four=(labels,tweaks)=>{
  const inputs=labels.map((x,i)=>xor(double(x),le128(tweaks[i])));
  const encrypted=aes(Buffer.concat(inputs));
  return inputs.map((x,i)=>xor(encrypted.subarray(16*i,16*i+16),x));
};
const refFinish=(ha,hb,a,b,table)=>xor(xor(ha,pick(a[0]&1,table.tg)),xor(hb,pick(b[0]&1,xor(table.te,a))));
const fusedFinish=(ha,hb,a,b,table)=>{
  const ma=mask(a[0]&1),mb=mask(b[0]&1);
  return Buffer.from(Array.from({length:16},(_,i)=>ha[i]^hb[i]^(table.tg[i]&ma)^((table.te[i]^a[i])&mb)));
};
const evalOne=(gate,a,b,table)=>refFinish(h(a,2n*gate),h(b,2n*gate+1n),a,b,table);
const evalPair=(gates,inputs,tables,fused=true)=>{
  const tweaks=[2n*gates[0],2n*gates[0]+1n,2n*gates[1],2n*gates[1]+1n];
  const hashes=four(inputs.flat(),tweaks);
  return inputs.map(([a,b],i)=>(fused?fusedFinish:refFinish)(hashes[2*i],hashes[2*i+1],a,b,tables[i]));
};
const garble=(gate,a,b,delta,fused=false)=>{
  const a1=xor(a,delta),b1=xor(b,delta),t=2n*gate;
  const [ha0,ha1,hb0,hb1]=fused?four([a,a1,b,b1],[t,t,t+1n,t+1n]):[h(a,t),h(a1,t),h(b,t+1n),h(b1,t+1n)];
  const tg=xor(ha0,ha1,pick(b[0]&1,delta)),te=xor(hb0,hb1,a);
  const c0=fused?Buffer.from(Array.from({length:16},(_,i)=>ha0[i]^hb0[i]^(tg[i]&mask(a[0]&1))^((hb0[i]^hb1[i])&mask(b[0]&1)))):
    xor(xor(ha0,pick(a[0]&1,tg)),xor(hb0,pick(b[0]&1,xor(te,a))));
  return {c0,table:{tg,te}};
};
let frozenChecks=0;
for(const row of vectors.half_gate_vectors){
  const delta=Buffer.from(row.delta_hex,'hex'),a=Buffer.from(row.a0_hex,'hex'),b=Buffer.from(row.b0_hex,'hex'),g=BigInt(row.gate_index_decimal);
  for(const fused of [false,true]){
    const got=garble(g,a,b,delta,fused);
    assert.equal(got.c0.toString('hex'),row.c0_hex);assert.equal(got.table.tg.toString('hex'),row.tg_hex);assert.equal(got.table.te.toString('hex'),row.te_hex);
    for(const e of row.evaluations){
      const wa=Buffer.from(e.a_label_hex,'hex'),wb=Buffer.from(e.b_label_hex,'hex');
      const pair=evalPair([g,g],[[wa,wb],[wa,wb]],[got.table,got.table],fused);
      for(const value of pair){assert.equal(value.toString('hex'),e.output_label_hex);frozenChecks++;}
    }
  }
}
const freshDraw=query=>{
  const pieces=[];let length=0;
  for(let block=0;length<272;block++){
    const digest=createHash('sha256').update('gc-compose-r3 independent oracle fixture\0').update(le128(BigInt(query))).update(le128(BigInt(block))).digest();
    pieces.push(digest);length+=digest.length;
  }
  const bytes=Buffer.concat(pieces).subarray(0,272);bytes[0]|=1;
  return Array.from({length:17},(_,i)=>bytes.subarray(16*i,16*i+16));
};
const compose=(query,a,fused)=>{
  const draw=freshDraw(query),delta=draw[0],alice=draw.slice(1,9),bob=draw.slice(9,17);
  const xnor=alice.map((x,i)=>fused?xor(xor(x,delta),bob[i]):xor(x,bob[i],delta));
  const first=xnor.filter((_,i)=>i%2===0).map((x,i)=>garble(BigInt(i),x,xnor[i*2+1],delta,fused));
  const second=[0,1].map(i=>garble(BigInt(i+4),first[i*2].c0,first[i*2+1].c0,delta,fused));
  const last=garble(6n,second[0].c0,second[1].c0,delta,fused);
  const tables=[...first.map(x=>x.table),...second.map(x=>x.table),last.table];
  return {delta,alice,bob,output:last.c0,tables,aliceActive:alice.map((x,i)=>xor(x,pick((a>>i)&1,delta)))};
};
const evaluate=(c,b,paired,fused)=>{
  const selected=c.bob.map((x,i)=>xor(x,pick((b>>i)&1,c.delta)));
  const xnor=selected.map((x,i)=>xor(c.aliceActive[i],x));
  let first,second;
  if(paired){
    first=[...evalPair([0n,1n],[[xnor[0],xnor[1]],[xnor[2],xnor[3]]],c.tables.slice(0,2),fused),
      ...evalPair([2n,3n],[[xnor[4],xnor[5]],[xnor[6],xnor[7]]],c.tables.slice(2,4),fused)];
    second=evalPair([4n,5n],[[first[0],first[1]],[first[2],first[3]]],c.tables.slice(4,6),fused);
  }else{
    first=[0,1,2,3].map(i=>evalOne(BigInt(i),xnor[2*i],xnor[2*i+1],c.tables[i]));
    second=[0,1].map(i=>evalOne(BigInt(i+4),first[2*i],first[2*i+1],c.tables[i+4]));
  }
  return fused?fusedFinish(h(second[0],12n),h(second[1],13n),second[0],second[1],c.tables[6]):evalOne(6n,second[0],second[1],c.tables[6]);
};
let equalityChecks=0;
for(let query=0;query<1024;query++){
  const a=query&255,b=((query>>>2)^query)&255;
  const ref=compose(query,a,false),candidate=compose(query,a,true);
  assert.deepEqual(candidate,ref);
  const baseline=evaluate(ref,b,false,false);
  assert.deepEqual(evaluate(candidate,b,true,false),baseline);
  assert.deepEqual(evaluate(candidate,b,true,true),baseline);
  assert.deepEqual(baseline,xor(ref.output,pick(a===b,ref.delta)));
  assert.equal(Buffer.concat(candidate.tables.flatMap(t=>[t.tg,t.te])).length,224);
  assert.equal(Buffer.concat(candidate.aliceActive).length,128);
  assert.equal(baseline.length,16);
  equalityChecks++;
}
let truthPairs=0;
for(let a=0;a<256;a++)for(let b=0;b<256;b++){
  const xnor=Array.from({length:8},(_,i)=>1^((a>>>i)&1)^((b>>>i)&1));
  const first=[0,1,2,3].map(i=>xnor[2*i]&xnor[2*i+1]);
  const second=[first[0]&first[1],first[2]&first[3]];
  assert.equal(Boolean(second[0]&second[1]),a===b);truthPairs++;
}
const result={status:'PASS',scope:'independent source-level math/oracle only; no Rust compile or IC measurement',frozen_half_gate_rows:8,frozen_evaluation_checks:frozenChecks,fresh_full_equality_byte_comparisons:equalityChecks,fused_xnor_label_pair_comparisons:equalityChecks*8,exhaustive_boolean_pairs:truthPairs,logical_hashes:{garbler:28,evaluator:14},ands:7,equality_aes64_batches:{reference:7,paired:4},logical_payload_bytes:{tables:224,alice_labels:128,returned_label:16},node:process.version,openssl:process.versions.openssl,oracle_sha256:createHash('sha256').update(readFileSync(new URL(import.meta.url))).digest('hex'),vector_sha256:createHash('sha256').update(readFileSync(vectorPath)).digest('hex')};
writeFileSync(`/dev/shm/gc-ot-ic-r3-20261031/source-review/gc-proposer-oracle-rerun.json`,JSON.stringify(result,null,2)+'\n');
console.log(JSON.stringify(result,null,2));
