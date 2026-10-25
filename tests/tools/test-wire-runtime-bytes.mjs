import test from 'node:test';
import assert from 'node:assert/strict';
import {createPayloadCodec} from '../../cdk-rsx/ver1/crates/cdk-rsx-ic-wire/src/typescript/runtime.mjs';

const u8={k:'u',bits:8};
const codec=(request,limits={},types={},checks={})=>createPayloadCodec({request,response:{k:'unit'},requestBytes:1024,responseBytes:1,requestNodes:4096,responseNodes:1,requestDepth:8,responseDepth:1,...limits},types,checks);
const code=(fn,expected)=>assert.throws(fn,error=>error.code===expected);

test('u8 list and fixed-array paths retain canonical Postcard and owned ordinary arrays',()=>{
 for(const schema of[{k:'list',item:u8},{k:'array',max:256,item:u8}]){
  const c=codec(schema),values=Array.from({length:256},(_,i)=>i),bytes=c.encodeRequest(values),decoded=c.decodeRequest(bytes);
  assert.ok(Array.isArray(decoded));assert.deepEqual(decoded,values);
  assert.deepEqual(bytes,schema.k==='list'?Uint8Array.of(128,2,...values):Uint8Array.from(values));
  bytes[bytes.length-1]=0;assert.equal(decoded[255],255);
 }
 const zero=codec({k:'list',item:u8},{requestNodes:1,requestDepth:1});
 assert.deepEqual(zero.encodeRequest([]),Uint8Array.of(0));assert.deepEqual(zero.decodeRequest(Uint8Array.of(0)),[]);
});

test('byte traversal charges every element and enforces child depth',()=>{
 const schema={k:'list',item:u8};
 const exact=codec(schema,{requestNodes:4,requestDepth:2});assert.deepEqual(exact.encodeRequest([1,2,3]),Uint8Array.of(3,1,2,3));
 code(()=>codec(schema,{requestNodes:3}).encodeRequest([1,2,3]),'limit');
 code(()=>codec(schema,{requestNodes:3}).decodeRequest(Uint8Array.of(3,1,2,3)),'limit');
 code(()=>codec(schema,{requestDepth:1}).encodeRequest([1]),'limit');
 code(()=>codec(schema,{requestDepth:1}).decodeRequest(Uint8Array.of(1,1)),'limit');
});

test('byte arrays reject sparse, inherited, typed and invalid scalar values',()=>{
 const c=codec({k:'list',item:u8});
 for(const value of[[undefined],[NaN],[Infinity],[1.5],['1'],[1n],new Uint8Array([1])])code(()=>c.encodeRequest(value),'value');
 for(const value of[[-1],[256]])code(()=>c.encodeRequest(value),'limit');
 const sparse=Array(2);sparse[1]=2;code(()=>c.encodeRequest(sparse),'value');
 const inherited=Array(1);Object.setPrototypeOf(inherited,Object.assign(Object.create(Array.prototype),{0:1}));code(()=>c.encodeRequest(inherited),'value');
 code(()=>codec({k:'array',max:2,item:u8}).encodeRequest([1]),'limit');
 code(()=>codec({k:'list',max:1,item:u8}).encodeRequest([1,2]),'limit');
});

test('byte bounds, canonical lengths, truncation and complete consumption remain checked',()=>{
 const c=codec({k:'list',item:u8});
 code(()=>c.decodeRequest(Uint8Array.of(128,0)),'malformed');
 code(()=>c.decodeRequest(Uint8Array.of(128)),'malformed');
 code(()=>c.decodeRequest(Uint8Array.of(2,1)),'malformed');
 code(()=>c.decodeRequest(Uint8Array.of(0,1)),'malformed');
 code(()=>codec({k:'list',max:1,item:u8}).decodeRequest(Uint8Array.of(2,1,2)),'limit');
 code(()=>codec({k:'array',max:2,item:u8}).decodeRequest(Uint8Array.of(1)),'malformed');
 code(()=>codec({k:'list',item:u8},{requestBytes:2}).encodeRequest([1,2]),'limit');
});

test('scalar constraints and alias validators are never bypassed by byte paths',()=>{
 const seen=[];
 const checked=codec({k:'list',item:{...u8,check:'octet'}},{},{},{octet:value=>{seen.push(value);if(value===2)throw Error('two');}});
 assert.throws(()=>checked.encodeRequest([1,2]),/two/);assert.deepEqual(seen,[1,2]);seen.length=0;
 assert.throws(()=>checked.decodeRequest(Uint8Array.of(2,1,2)),/wire malformed/);assert.deepEqual(seen,[1,2]);
 const min=codec({k:'list',item:{...u8,min:2,max:3}});code(()=>min.encodeRequest([1]),'value');code(()=>min.decodeRequest(Uint8Array.of(1,1)),'malformed');
 const aliasSeen=[],alias=codec({k:'list',item:{k:'ref',name:'Byte'}},{},{Byte:{...u8,check:'alias'}},{alias:value=>aliasSeen.push(value)});
 alias.encodeRequest([1,2]);alias.decodeRequest(Uint8Array.of(2,1,2));assert.deepEqual(aliasSeen,[1,2,1,2]);
});
