import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {tripwireContract, encodeTripwire, decodeTripwire} from './tripwire-codec.mjs';

function record(name, fixed_len, fields) {
  const descriptor = JSON.stringify({format: 'tripwire-compact-1', name, fixed_len, fields});
  const schema = createHash('sha256').update('cdk-rsx-tripwire-compact-message-v1\0').update(descriptor).digest().subarray(0, 16);
  return {descriptor, schema};
}
function contract(fixed_len, fields) {return tripwireContract(record('Fixture',fixed_len,fields));}
const identity=record=>Buffer.from(record.schema).toString('hex');
const schemas=(...records)=>Object.fromEntries(records.map(record=>[identity(record),record]));
function listField(name,item,max_count,item_fixed_len,bound) {
  const input=Buffer.alloc(36); input.write('tripwire-list-1\0'); input.writeUInt32LE(max_count,16);
  if(max_count!==0) item.schema.copy(input,20);
  const schema=createHash('sha256').update('cdk-rsx-tripwire-compact-message-v1\0').update(input).digest().subarray(0,16).toString('hex');
  return {name,kind:'list',boundary_offset:null,bound,schema,item_schema:max_count===0?null:identity(item),max_count,item_fixed_len};
}

test('one variable field is exactly its payload, including empty bytes', () => {
  const layout = contract(0, [{name: 'body', kind: 'bytes', boundary_offset: null, bound: 4}]);
  for (const body of [new Uint8Array(), new Uint8Array([0, 127, 255])]) {
    assert.deepEqual(encodeTripwire(layout, {body}), body);
    assert.deepEqual(decodeTripwire(layout, body), {body});
  }
  assert.throws(() => encodeTripwire(layout, {body: new Uint8Array(5)}));
  assert.throws(() => decodeTripwire(layout, new Uint8Array(5)));
});

test('mixed fields use cumulative payload ends and an implicit final end', () => {
  const layout = contract(11, [
    {name: 'id', kind: 'u8', offset: 0, bound: 0},
    {name: 'first', kind: 'bytes', boundary_offset: 1, bound: 3},
    {name: 'accepted', kind: 'bool', offset: 5, bound: 0},
    {name: 'text', kind: 'text', boundary_offset: 6, bound: 4},
    {name: 'last', kind: 'bytes', boundary_offset: null, bound: 3},
    {name: 'tag', kind: 'u8', offset: 10, bound: 0},
  ]);
  const value = {id: 7, first: new Uint8Array([8, 9]), accepted: true, text: 'é', last: new Uint8Array([10]), tag: 42};
  const expected = new Uint8Array([7, 2, 0, 0, 0, 1, 4, 0, 0, 0, 42, 8, 9, 0xc3, 0xa9, 10]);
  assert.deepEqual(encodeTripwire(layout, value), expected);
  const padded = new Uint8Array(expected.length + 4); padded.set(expected, 2);
  assert.deepEqual(decodeTripwire(layout, padded.subarray(2, -2)), value);
  for (const [at, end] of [[1, 6], [6, 1], [6, 0xffff_ffff]]) {
    const invalid = expected.slice(); new DataView(invalid.buffer).setUint32(at, end, true);
    assert.throws(() => decodeTripwire(layout, invalid));
  }
  assert.throws(() => decodeTripwire(layout, expected.subarray(0, 10)));
  const invalidBool = expected.slice(); invalidBool[5] = 2;
  assert.throws(() => decodeTripwire(layout, invalidBool));
});

test('fixed-only and zero-sized messages reject trailing bytes', () => {
  const layout = contract(8, [{name: 'id', kind: 'u64', offset: 0, bound: 0}]);
  const expected = new Uint8Array([8, 7, 6, 5, 4, 3, 2, 1]);
  assert.deepEqual(encodeTripwire(layout, {id: 0x0102_0304_0506_0708n}), expected);
  assert.deepEqual(decodeTripwire(layout, expected), {id: 0x0102_0304_0506_0708n});
  assert.throws(() => decodeTripwire(layout, new Uint8Array(9)));
  assert.throws(() => decodeTripwire(layout, new Uint8Array(7)));
  assert.deepEqual(encodeTripwire(contract(0, []), {}), new Uint8Array());
  assert.throws(() => decodeTripwire(contract(0, []), new Uint8Array(1)));
});

test('native metadata rejects invalid fixed-area placements', () => {
  assert.throws(() => contract(4, [{name: 'body', kind: 'bytes', boundary_offset: 0, bound: 4}]));
  assert.throws(() => contract(1, [{name: 'tag', kind: 'u8', offset: 1, bound: 0}]));
  assert.throws(() => contract(0, [{name: 'body', kind: 'bytes', boundary_offset: null, bound: -1}]));
});


test('native child refs compose nested frames and variable lists into one exact packet',()=>{
  const item=record('Item',4,[{name:'quantity',kind:'u32',offset:0,bound:4},{name:'title',kind:'text',boundary_offset:null,bound:8}]);
  const parent=record('Parent',5,[{name:'tag',kind:'u8',offset:0,bound:1},
    {name:'address',kind:'nested',boundary_offset:1,bound:12,schema:identity(item)},listField('items',item,3,null,48)]);
  const layout=tripwireContract(parent,schemas(item));
  const value={tag:7,address:{quantity:1,title:'A'},items:[{quantity:2,title:'é'},{quantity:3,title:''}]};
  const expected=Uint8Array.from([7,5,0,0,0,1,0,0,0,65,2,0,0,0,6,0,0,0,2,0,0,0,195,169,3,0,0,0]);
  assert.deepEqual(encodeTripwire(layout,value),expected);
  assert.deepEqual(decodeTripwire(layout,Buffer.from(expected)),value);
  for(const [at,end] of [[1,100],[10,4],[14,2],[14,100]]) {
    const invalid=expected.slice(); new DataView(invalid.buffer).setUint32(at,end,true);
    assert.throws(()=>decodeTripwire(layout,invalid));
  }
  const utf8=expected.slice(); utf8[22]=255; assert.throws(()=>decodeTripwire(layout,utf8));
  assert.throws(()=>tripwireContract(parent,{}));
  const wrong=record('Wrong',4,[{name:'value',kind:'u32',offset:0,bound:4}]);
  assert.throws(()=>tripwireContract(parent,{[identity(item)]:wrong}));
});

test('fixed list stride includes complete nested frames rather than only child headers',()=>{
  const scalar=record('Scalar',8,[{name:'id',kind:'u64',offset:0,bound:8}]);
  const wrapped=record('Wrapped',0,[{name:'value',kind:'nested',boundary_offset:null,bound:8,schema:identity(scalar)}]);
  const parent=record('Rows',0,[listField('items',wrapped,3,8,28)]);
  const layout=tripwireContract(parent,schemas(wrapped,scalar));
  const value={items:[{value:{id:1n}},{value:{id:0xffff_ffff_ffff_ffffn}}]};
  const expected=Uint8Array.from([2,0,0,0,1,0,0,0,0,0,0,0,255,255,255,255,255,255,255,255]);
  assert.deepEqual(encodeTripwire(layout,value),expected); assert.deepEqual(decodeTripwire(layout,expected),value);
  assert.throws(()=>decodeTripwire(layout,expected.slice(0,-1)));
  assert.throws(()=>tripwireContract(record('BadRows',0,[listField('items',wrapped,3,0,28)]),schemas(wrapped,scalar)));
});

test('zero-width and zero-cap lists retain counts without invented child schemas',()=>{
  const empty=record('Empty',0,[]),parent=record('Zeros',0,[listField('items',empty,128,0,4)]);
  const layout=tripwireContract(parent,schemas(empty));
  for(const count of [0,1,128]) {
    const value={items:Array.from({length:count},()=>({}))},expected=Uint8Array.from([count,0,0,0]);
    assert.deepEqual(encodeTripwire(layout,value),expected); assert.deepEqual(decodeTripwire(layout,expected),value);
  }
  assert.throws(()=>decodeTripwire(layout,Uint8Array.from([129,0,0,0])));
  const none=tripwireContract(record('NoItems',0,[listField('items',null,0,null,4)]));
  assert.deepEqual(encodeTripwire(none,{items:[]}),Uint8Array.from([0,0,0,0]));
  assert.deepEqual(decodeTripwire(none,Uint8Array.from([0,0,0,0])),{items:[]});
  assert.throws(()=>encodeTripwire(none,{items:[{}]}));
});

test('all native signed and unsigned scalar widths keep their full domains',()=>{
  const kinds=['i8','i16','i32','i64','i128','u16','u128','[u8;0]']; let offset=0;
  const fields=kinds.map((kind,index)=>{const width=kind==='[u8;0]'?0:Number(kind.slice(1))/8; const field={name:'v'+index,kind,offset,bound:width}; offset+=width; return field;});
  const layout=tripwireContract(record('Integers',offset,fields));
  const value={v0:-128,v1:-32768,v2:-2147483648,v3:-(1n<<63n),v4:-(1n<<127n),v5:65535,v6:(1n<<128n)-1n,v7:new Uint8Array()};
  assert.deepEqual(decodeTripwire(layout,encodeTripwire(layout,value)),value);
  for(const changed of [{v0:-129},{v1:32768},{v2:2147483648},{v3:1n<<63n},{v4:1n<<127n},{v5:65536},{v6:1n<<128n}]) assert.throws(()=>encodeTripwire(layout,{...value,...changed}));
});

test('all fixed integer widths preserve signed values and numeric limits', () => {
  const layout = contract(31, [
    {name: 'small', kind: 'u16', offset: 0, bound: 0},
    {name: 'signed', kind: 'i64', offset: 2, bound: 0},
    {name: 'wide', kind: 'u128', offset: 10, bound: 0},
    {name: 'narrow', kind: 'i8', offset: 26, bound: 0},
    {name: 'word', kind: 'i32', offset: 27, bound: 0},
  ]);
  const value = {small: 65535, signed: -42n, wide: (1n << 128n) - 1n, narrow: -128, word: -2147483648};
  const expected = new Uint8Array([255,255,214,255,255,255,255,255,255,255,...new Array(16).fill(255),128,0,0,0,128]);
  assert.deepEqual(encodeTripwire(layout, value), expected);
  assert.deepEqual(decodeTripwire(layout, expected), value);
  assert.throws(() => encodeTripwire(layout, {...value, small: 65536}));
  assert.throws(() => encodeTripwire(layout, {...value, signed: -(1n << 63n) - 1n}));
  assert.throws(() => encodeTripwire(layout, {...value, wide: 1n << 128n}));
  assert.throws(() => encodeTripwire(layout, {...value, word: 2147483648}));
});
