import assert from 'node:assert/strict';
import test from 'node:test';
import {blake3} from '@noble/hashes/blake3';
import {formatV2, formatV3, rechainFormat, bindRechainInterface, bodyCommitment, hashBlock, getBlocks, getChainInfo, assertTipMatches, relayMemos} from '../support/rechain-client.mjs';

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
    name:'get_blocks',response:{k:'result',ok:record({blocks:{k:'list',item:record({block:record({header:{k:'ref',name:'Header'},payload_commitment:hash,disclosure:{k:'unit'}})})}}),err:{k:'unit'}}}]};
}
function fixture() {
  const header = {format:3,context:{source:Uint8Array.of(4),genesis:new Uint8Array(32).fill(7),chain:0,index:0n,
    phash:null,committed_at_ns:10n,contract:{schema_id:new Uint8Array(32).fill(1),record_hook_id:new Uint8Array(32).fill(2),
      read_hook_id:new Uint8Array(32).fill(3),commitment:{tag:'Public',value:null}},blinding_epoch:0n},read_policy:new Uint8Array()};
  const payload=Uint8Array.of(1,2,3),opening=new Uint8Array(32);
  return {header,payload_commitment:bodyCommitment(payload,opening),disclosure:{tag:'Original',value:{payload,opening}}};
}
const rrtManifest={app:'fourcans',format:'rrt-typed-root-artifacts-v1',package:'rrt-fourcans-canister',implementation:'cdk-rsx',features:[]};
const rrtsManifest={...rrtManifest,package:'rrts-fourcans-canister'};
const codec=()=>bindRechainInterface({},fixtureInterface(),rrtManifest);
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
  assert.deepEqual(encodeHeader.encodeHeader(block.header),headerBytes);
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
  assert.throws(()=>hashBlock(original),/generated Rechain profile/);
  assert.throws(()=>bindRechainInterface({}, {format:'cdk-rsx-wire-v1',methods:[],types:{}},rrtManifest),/get_blocks/);
});

function v2Interface(payloadKind='bytes') {
  return {format:'cdk-rsx-wire-v1',types:{Block:record({payload:payloadKind==='bytes'?{k:'bytes'}:{k:'list',item:integer(8)},phash:{k:'option',item:hash}})},methods:[{
    name:'get_blocks',response:{k:'result',ok:record({blocks:{k:'list',item:record({block:{k:'ref',name:'Block'}})}}),err:{k:'unit'}}}]};
}
const hrrtManifest={app:'fourcans',format:'hrrt-heap-artifacts-v1',implementation:'hrrt-ordinary-heap',commands:[['cargo','build','--lib','-p','hrrt-fourcans-canister']]};

test('artifact profiles explicitly select current RRT, RRts and HRRT formats',()=>{
  assert.deepEqual(rechainFormat(rrtsManifest),formatV2);
  assert.deepEqual(rechainFormat(hrrtManifest),formatV2);
  assert.deepEqual(rechainFormat(rrtManifest),formatV3);
  const tripwire={...rrtManifest,features:['tripwire','tripwire-workload']};
  assert.equal(rechainFormat(tripwire).block_hash,'blake3-tripwire-header-body-v3');
  assert.throws(()=>bindRechainInterface({},fixtureInterface(),tripwire),/Tripwire header contract/);
  assert.throws(()=>rechainFormat({...rrtsManifest,features:['tripwire']}),/requires its Wire image/);
  assert.throws(()=>rechainFormat({...rrtManifest,package:'unknown-canister'}),/Unknown Rechain artifact package/);
  assert.throws(()=>rechainFormat({...rrtsManifest,implementation:'something-else'}));
  assert.throws(()=>rechainFormat({...hrrtManifest,commands:[['cargo','build','--lib','-p','another-canister']]}),/HRRT Fourcans package/);
  assert.throws(()=>bindRechainInterface({},fixtureInterface(),rrtsManifest));
  assert.throws(()=>bindRechainInterface({},v2Interface(),rrtManifest));
  assert.throws(()=>bindRechainInterface({},v2Interface('list'),rrtsManifest));
  assert.throws(()=>bindRechainInterface({},v2Interface(),hrrtManifest));
});

test('V2 exact parent/payload hash matches frozen Rust vectors and rejects V3 shape',()=>{
  const rrts=bindRechainInterface({},v2Interface(),rrtsManifest);
  const heap=bindRechainInterface({},v2Interface('list'),hrrtManifest);
  for(const [present,length,expected] of [
    [false,0,'14c225197bfe7953d77da389ecfda90fd1c2d168cb447def90420bce49ca7c65'],
    [false,62,'5bb979d23423a4b8dc69181f44574d49a7d61cb71441b4a0397b73bd4428e00e'],
    [false,1022,'f7b9c0fd1e25da2ec04ec7338d063a6a55781c8d584a83753c39fef3ca7bd240'],
    [true,30,'008a5bb3c1c526f9006899f0f9a039dcbd0f8e604c71a40e927de033fb85a057'],
    [true,4097,'9fee898cf90b150d8a10af2032bdd5921c4230320711ff81b855216166713f6c'],
  ]) {
    const value={payload:Uint8Array.from({length},(_,i)=>i%251),phash:present?{some:Uint8Array.from({length:32},(_,i)=>i)}:null};
    const before=structuredClone(value);
    assert.equal(hex(hashBlock(value,rrts)),expected);assert.equal(hex(hashBlock(value,heap)),expected);
    assert.deepEqual(value,before);
    assert.throws(()=>hashBlock(value,codec()));
  }
  assert.throws(()=>hashBlock(fixture(),rrts));
  assert.throws(()=>hashBlock({payload:[],phash:{some:new Uint8Array(31)}},rrts));
  assert.throws(()=>hashBlock({payload:[],phash:null,header:{}},rrts));
});

test('V2 chain and certified tip reject tampering while raw actions reach the typed verifier',async()=>{
  const {mkdtemp,writeFile,rm}=await import('node:fs/promises');
  const {tmpdir}=await import('node:os');const {join}=await import('node:path');
  const directory=await mkdtemp(join(tmpdir(),'rechain-profiles-'));
  const executable=join(directory,'verify');const previous=process.env.RRT_BLOCK_VERIFIER;
  await writeFile(executable,`#!/usr/bin/env node
import assert from 'node:assert/strict';
let text='';for await(const chunk of process.stdin)text+=chunk;
assert.deepEqual(JSON.parse(text),[[1,2,3],[4]]);
console.log(process.argv.includes('--relay-memos')?'[]':'{"checked":2}');
`,{mode:0o755});
  process.env.RRT_BLOCK_VERIFIER=executable;
  try {
    const actor={};const binding=bindRechainInterface(actor,v2Interface(),rrtsManifest);
    const first={payload:Uint8Array.of(1,2,3),phash:null};
    const second={payload:Uint8Array.of(4),phash:{some:hashBlock(first,binding)}};
    const result={chain:0,log_length:2n,blocks:[{id:0n,block:first},{id:1n,block:second}],archived_blocks:[]};
    actor.get_blocks=async()=>({ok:result});actor.get_chain_info=async()=>({ok:{chain:{id:0},format:formatV2}});
    assert.equal(await getBlocks(actor),result);assert.deepEqual(relayMemos(result.blocks.map(item=>item.block)),[]);
    await getChainInfo(actor);
    actor.get_chain_info=async()=>({ok:{chain:{id:0},format:formatV3}});
    await assert.rejects(()=>getChainInfo(actor));
    const certificate={certificate:[1],hash_tree:[1],tips:[{chain:0,tip:{tag:'Tip',value:{index:1n,hash:hashBlock(second)}}}]};
    assertTipMatches(certificate,result);
    second.payload[0]^=1;assert.throws(()=>assertTipMatches(certificate,result));second.payload[0]^=1;
    second.phash.some[0]^=1;await assert.rejects(()=>getBlocks(actor),/parent hash changed/);second.phash.some[0]^=1;
    first.phash={some:new Uint8Array(32)};await assert.rejects(()=>getBlocks(actor));first.phash=null;
    const wrong=bindRechainInterface({},fixtureInterface(),rrtManifest);assert.throws(()=>hashBlock(first,wrong));
  } finally {
    if(previous===undefined)delete process.env.RRT_BLOCK_VERIFIER;else process.env.RRT_BLOCK_VERIFIER=previous;
    await rm(directory,{recursive:true,force:true});
  }
});
