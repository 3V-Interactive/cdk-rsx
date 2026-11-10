import assert from 'node:assert/strict';
import test from 'node:test';
import {evaluate, checkReply, statistics} from './oracles.mjs';

const order = {name:'one',kind:'variable',reject:false,input:{request_id:7,address:{postal_code:8001,city:'Zürich',street:'42 Rust Road'},selected:0,
  items:[{sku:1000,quantity:2,unit_price:123,taxable:true,label:'λ',note:[0,255]}]}};
test('order oracle totals exact tax and consumes all variable bytes', () => {
  const expected=evaluate(order); assert.equal(expected.total,258n); assert.equal(expected.units,2n);
  for (const field of ['label','note']) {
    const changed=structuredClone(order);
    if(field==='label') changed.input.items[0].label+='x'; else changed.input.items[0].note.push(17);
    assert.notEqual(evaluate(changed).digest,expected.digest);
  }
  const state={revision:0n,units:0n,total:0n,digest:0n};
  const {units,...reply}=expected;
  checkReply(order,{...reply,revision:1n,body_instructions:100n},state);
  assert.deepEqual(state,{revision:1n,units:2n,total:258n,digest:expected.digest});
});
test('early rejection and zero records have distinct state transitions', () => {
  const state={revision:4n,units:5n,total:6n,digest:7n};
  const reject={...order,reject:true}; const {units,...reply}=evaluate(reject);
  checkReply(reject,{...reply,revision:4n,body_instructions:90n},state);
  assert.deepEqual(state,{revision:4n,units:5n,total:6n,digest:7n});
  const zero=structuredClone(order); zero.input.items=[];
  assert.equal(evaluate(zero).count,0); assert.equal(evaluate(zero).total,0n);
});
test('reply and exact instruction statistics detect changed work', () => {
  const state={revision:0n,units:0n,total:0n,digest:0n}; const {units,...reply}=evaluate(order);
  assert.throws(()=>checkReply(order,{...reply,total:1n,revision:1n,body_instructions:1n},state));
  assert.deepEqual(statistics([1n,4n,8n]),{samples:3,total:13n,min:1n,max:8n,meanNumerator:13n,meanDenominator:3});
});
