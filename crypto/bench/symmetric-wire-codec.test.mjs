import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {encodeWireArgs,decodeWireResponse} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {createPayloadCodec} from '../../cdk-rsx/ver1/crates/cdk-rsx-ic-wire/src/typescript/runtime.mjs';
import {population,request,validate} from './symmetric-wire-vectors.mjs';
// The fixture is native-derived DTO reflection. IDs17/18 are test identities,
// never installed IDs: actual runs always load the canonical artifact interface.
const iface=JSON.parse(await readFile(new URL('./symmetric-wire-codec.fixture.json',import.meta.url)));
test('Actual byte schemas admit500×2048 ciphertexts with bounded traversal',()=>{
  const corpus=population(0,500,2048,false);
  for(const packed of [false,true]){
    const method=packed?'fresh_open_symmetric_packed':'fresh_open_symmetric';
    const bytes=encodeWireArgs(iface,method,[request(corpus,{packed})]);
    assert.ok(bytes.length>1_000_000&&bytes.length<2*1024*1024);
    const meta=iface.methods.find(m=>m.name===method),codec=createPayloadCodec(meta,iface.types);
    const [decoded]=codec.decodeRequest(bytes);
    assert.deepEqual(Buffer.from(decoded.keys),request(corpus,{packed}).keys);
    if(packed)assert.equal(decoded.bodies.length,500*2048);else assert.equal(decoded.records[499].body.length,2048);
    assert.throws(()=>codec.decodeRequest(Uint8Array.from([...bytes,0])));
  }
});
test('Returned byte schemas preserve every plaintext and complete invalid wipe',()=>{
  const corpus=population(0,100,32,true),pattern='mixed';
  for(const packed of [false,true]){
    const method=packed?'fresh_open_symmetric_packed':'fresh_open_symmetric',meta=iface.methods.find(m=>m.name===method),codec=createPayloadCodec(meta,iface.types);
    const stats={ok:true,error:'',config:{algorithm:0,backend:1,buffer_mode:0,control:false},logical_operations:100,key_contexts_built:1,key_contexts_dropped:1,within_call_key_reuses:99,
      cohort_calls:0,cohort_key_inputs:0,cohort_workspace_allocations:0,cohort_workspace_bytes:0n,cohort_uniform_groups:0,scratch_allocations:0,scratch_bytes:0n,copied_body_bytes:0n,ciphertext_bytes:3200n,aad_bytes:3200n,body_instructions:1n};
    const bodies=corpus.rows.map((r,i)=>i%2?Buffer.alloc(32):Buffer.from(r.plain,'hex'));
    const value=packed?{stats,authenticated:Uint8Array.from(corpus.rows.map((_,i)=>i%2?0:1)),body_lengths:Array(100).fill(32),plaintext:Buffer.concat(bodies)}:{stats,outputs:bodies.map((body,i)=>({authenticated:i%2===0,body}))};
    const reply=decodeWireResponse(iface,method,codec.encodeResponse(value));validate(reply,corpus,{pattern,packed});
    if(packed)reply.plaintext[3199]^=1;else reply.outputs[99].body[31]^=1;
    assert.throws(()=>validate(reply,corpus,{pattern,packed}));
  }
});
