import assert from 'node:assert/strict';
import test from 'node:test';
import {blake3} from '@noble/hashes/blake3';
import {formatV3, bindRechainInterface, bodyCommitment, hashBlock} from '../support/rechain-client.mjs';

const record = fields => ({k:'record',fields:Object.entries(fields).map(([name,value])=>({name,value}))});
const integer = bits => ({k:'u',bits});
const hash = {k:'array',max:32,item:integer(8)};
// This pure fixture checks generated-schema traversal and codec host conversion.
// Actual history checks register the selected Wasm's generated Wire metadata.
const headerSchema = record({format:integer(16),context:record({
  source:{k:'principal'},genesis:hash,chain:integer(8),index:integer(64),phash:{k:'option',item:hash},
  committed_at_ns:integer(64),contract:record({schema_id:hash,record_hook_id:hash,read_hook_id:hash,
    commitment:{k:'enum',variants:[{id:0,name:'Public',value:{k:'unit'}},{id:1,name:'Blinded',value:{k:'unit'}}]}}),
  blinding_epoch:integer(64)}),read_policy:{k:'bytes'}});
function fixtureInterface() {
  return {format:'cdk-rsx-wire-v1',encoding:'postcard',types:{Header:headerSchema},methods:[{
    name:'get_blocks',response:{k:'result',ok:record({blocks:{k:'list',item:record({block:record({header:{k:'ref',name:'Header'}})})}}),err:{k:'unit'}}}]};
}
function fixture() {
  const header = {format:3,context:{source:Uint8Array.of(4),genesis:new Uint8Array(32).fill(7),chain:0,index:0n,
    phash:null,committed_at_ns:10n,contract:{schema_id:new Uint8Array(32).fill(1),record_hook_id:new Uint8Array(32).fill(2),
      read_hook_id:new Uint8Array(32).fill(3),commitment:{tag:'Public',value:null}},blinding_epoch:0n},read_policy:new Uint8Array()};
  const payload=Uint8Array.of(1,2,3),opening=new Uint8Array(32);
  return {header,payload_commitment:bodyCommitment(payload,opening),disclosure:{tag:'Original',value:{payload,opening}}};
}
const codec=()=>bindRechainInterface({},fixtureInterface());
const hex=value=>Buffer.from(value).toString('hex');

test('Rechain advertises the V3 header/body commitment contract',()=>{
  assert.equal(formatV3.version,3n);
  assert.equal(formatV3.block_hash,'blake3-header-body-v3');
});

test('canonical header/body framing matches the independent byte vector',()=>{
  const block=fixture(),before=structuredClone(block),encodeHeader=codec();
  // Independent framing: all fixed hash arrays are raw bytes, all chosen
  // integer/length values fit one canonical unsigned LEB128 byte.
  const headerBytes=Uint8Array.from([3,1,4,...new Array(32).fill(7),0,0,0,10,
    ...new Array(32).fill(1),...new Array(32).fill(2),...new Array(32).fill(3),0,0,0]);
  assert.deepEqual(encodeHeader(block.header),headerBytes);
  const length=Buffer.alloc(8);length.writeBigUInt64LE(3n);
  const commitment=blake3(Buffer.concat([Buffer.from('rechain/body-commitment/v3\0'),Buffer.alloc(32),length,Buffer.from([1,2,3])]));
  const expected=blake3(Buffer.concat([Buffer.from('rechain/header-chain/v3\0'),headerBytes,commitment]));
  assert.equal(hex(block.payload_commitment),hex(commitment));
  assert.equal(hex(hashBlock(block,encodeHeader)),hex(expected));
  assert.deepEqual(block,before,'verification must preserve stored bytes');
});

test('restricted and redacted views verify the same public hash but cannot substitute bodies',()=>{
  const original=fixture(),encodeHeader=codec(),expected=hashBlock(original,encodeHeader);
  const restricted={...original,disclosure:{tag:'Restricted',value:null}};
  const redacted={...original,disclosure:{tag:'Redacted',value:{payload:Uint8Array.of(9)}}};
  assert.deepEqual(hashBlock(restricted,encodeHeader),expected);
  assert.deepEqual(hashBlock(redacted,encodeHeader),expected);
  const fake=structuredClone(original);fake.disclosure.value.payload[0]^=1;
  assert.throws(()=>hashBlock(fake,encodeHeader),/commitment mismatch/);
  assert.throws(()=>hashBlock({...restricted,disclosure:{tag:'Restricted',value:{payload:[]}}},encodeHeader));
  assert.throws(()=>hashBlock({...redacted,disclosure:{tag:'Redacted',value:{payload:[],opening:[]}}},encodeHeader));
});

test('header metadata, parent digest size and exact opening are enforced',()=>{
  const original=fixture(),encodeHeader=codec(),expected=hashBlock(original,encodeHeader);
  const changed=structuredClone(original);changed.header.context.committed_at_ns++;
  assert.notDeepEqual(hashBlock(changed,encodeHeader),expected);
  const next=structuredClone(original);next.header.context.index=1n;next.header.context.phash={some:new Uint8Array(31)};
  assert.throws(()=>hashBlock(next,encodeHeader));
  const opened=structuredClone(original);opened.disclosure.value.opening[0]=1;
  assert.throws(()=>hashBlock(opened,encodeHeader),/commitment mismatch/);
  assert.throws(()=>hashBlock(original),/generated Wire header codec/);
  assert.throws(()=>bindRechainInterface({}, {format:'cdk-rsx-wire-v1',methods:[],types:{}}),/get_blocks/);
});
