import test from 'node:test';
import assert from 'node:assert/strict';
import {createMethodCodec} from '../pocketic/wire-runtime.mjs';

const ref=name=>({k:'ref',name});
const sparse=(...items)=>({k:'extension-tuple',items,extensions:[]});
function codec(request,types,checks={},limits={}) {
 const c=createMethodCodec({request:sparse(request),response:sparse({k:'unit'}),
   requestBytes:1024,responseBytes:1,requestNodes:1024,responseNodes:2,
   requestDepth:16,responseDepth:2,...limits},types,checks);
 return {encodeRequest:value=>c.encodeRequest([value]),decodeRequest:bytes=>c.decodeRequest(bytes)[0]};
}
const invalid=fn=>assert.throws(fn,error=>error.code==='value');

test('acyclic alias resolution preserves all scalar validators and their order',()=>{
 const seen=[],request={...ref('A'),check:'outer'},types={A:{...ref('B'),check:'alias'},B:{k:'u',bits:32,check:'scalar'}};
 const c=codec(request,types,Object.fromEntries(['outer','alias','scalar'].map(name=>[name,value=>seen.push([name,value])])));
 assert.deepEqual(c.encodeRequest(300),Uint8Array.of(172,2,0));assert.deepEqual(seen,[['outer',300],['alias',300],['scalar',300]]);
 seen.length=0;assert.equal(c.decodeRequest(Uint8Array.of(172,2,0)),300);assert.deepEqual(seen,[['outer',300],['alias',300],['scalar',300]]);
});

test('alias cycles, missing names and inherited or undefined targets are rejected',()=>{
 for(const types of[{A:ref('A')},{A:ref('B'),B:ref('A')},{},{A:undefined},Object.assign(Object.create({A:{k:'u',bits:8}}),{})]){
  // Invalid static metadata is rejected when the payload codec is constructed.
  invalid(()=>codec(ref('A'),types));
 }
});

test('recursive concrete nodes and repeated sibling references use independent alias chains',()=>{
 const types={Tree:{k:'record',fields:[{name:'value',value:{k:'u',bits:8}},{name:'next',value:{k:'option',item:ref('Tree')}}]}};
 const schema={k:'tuple',items:[ref('Tree'),ref('Tree')]},leaf={value:3,next:null},root={value:1,next:{some:{value:2,next:{some:leaf}}}};
 const c=codec(schema,types),bytes=c.encodeRequest([root,leaf]),decoded=c.decodeRequest(bytes);
 assert.equal(decoded[0].next.some.next.some.value,3);assert.equal(decoded[1].value,3);assert.deepEqual(c.encodeRequest(decoded),bytes);
 const shallow=codec(schema,types,{}, {requestDepth:2});assert.throws(()=>shallow.encodeRequest([root,leaf]),error=>error.code==='limit');
});

test('each codec freezes its metadata while separate registries define separate contracts',()=>{
 const request=ref('Scalar'),types={Scalar:{k:'u',bits:8}},a=codec(request,types),b=codec(request,{Scalar:{k:'u',bits:32}});
 assert.deepEqual(a.encodeRequest(128),Uint8Array.of(128,0));assert.deepEqual(b.encodeRequest(128),Uint8Array.of(128,1,0));
 assert.throws(()=>{types.Scalar={k:'u',bits:32}},TypeError);
 assert.throws(()=>{types.Scalar.bits=32},TypeError);
 assert.deepEqual(a.encodeRequest(128),Uint8Array.of(128,0));
});
