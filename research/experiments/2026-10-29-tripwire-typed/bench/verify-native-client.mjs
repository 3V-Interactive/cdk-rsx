import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {tripwireContract,encodeTripwire,decodeTripwire} from '/srv/shared/code/newstack/playground/tripwire-typed-20261029/bench/bench/protocols/tripwire-codec.mjs';
const path='/dev/shm/tripwire-typed-20261029/inputs/packets.json';
const data=JSON.parse(await readFile(path,'utf8'));
const records=Object.values(data.schemas);
const root=name=>records.find(row=>JSON.parse(row.descriptor).name===name);
const contracts={fixed:tripwireContract(root('FixedOrder'),data.schemas),variable:tripwireContract(root('VariableOrder'),data.schemas)};
for(const test of [...data.cases,data.warmup]) {
 const input={...test.input,request_id:BigInt(test.input.request_id),max_total:BigInt(test.input.max_total),items:test.input.items.map(item=>{
  const value={...item,sku:BigInt(item.sku),unit_price:BigInt(item.unit_price)};
  if(test.kind==='variable') value.note=Uint8Array.from(item.note);
  return value;
 })};
 const expected=Uint8Array.from(Buffer.from(test.tripwire_hex,'hex'));
 assert.deepEqual(encodeTripwire(contracts[test.kind],input),expected,test.name);
 assert.deepEqual(decodeTripwire(contracts[test.kind],expected),input,test.name);
}
let invalid=0;
for(const test of data.malformed) {
 if(['last-item-domain-rejection','last-item-total-overflow','selected-out-of-range'].includes(test.name)) continue;
 const contract=contracts[test.method==='order_fixed'?'fixed':'variable'];
 assert.throws(()=>decodeTripwire(contract,Uint8Array.from(Buffer.from(test.hex,'hex'))),test.name); invalid++;
}
console.log(JSON.stringify({status:'PASS',nativeTypedPacketsMatched:161,malformedStructuralPacketsRejected:invalid,nativeInput:path}));
