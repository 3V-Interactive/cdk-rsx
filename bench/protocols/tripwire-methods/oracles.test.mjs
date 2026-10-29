import assert from 'node:assert/strict';
import test from 'node:test';
import {checksum, expected} from './oracles.mjs';

const record = {
  ordinal: 10,
  request: {fields: ['u64','bool','text','u32','i64','bytes','u16','u128','[u8;20]','u8'].map((kind,index) => ({name:`field${String(index).padStart(2,'0')}`,kind}))},
  response: {fields: [{name:'checksum',kind:'u64'},{name:'sample',kind:'bytes'},{name:'label',kind:'text'},{name:'accepted',kind:'bool'}]},
};
const value = {field00:0xffff_ffff_ffff_ffffn,field01:true,field02:'hé🦀',field03:0xdead_beef,field04:-42n,
  field05:new Uint8Array([0,255,127]),field06:65535,field07:(1n<<128n)-1n,field08:new Uint8Array(20).fill(17),field09:0xa5};

test('independent mixed-value checksum matches the native golden case', () => {
  assert.equal(checksum(record,value),0x81ea_5584_71a1_cd21n);
  assert.deepEqual(expected(record,value),{checksum:0x81ea_5584_71a1_cd21n,sample:new Uint8Array([0x21,0xcd,0xa1,0x71,0x84,0x55,0xea,0x81]),label:'81ea558471a1cd21',accepted:false});
  for (const field of record.request.fields) {
    const changed={...value}, item=changed[field.name];
    changed[field.name]=typeof item==='bigint'?item+1n:typeof item==='number'?item-1:typeof item==='boolean'?!item:typeof item==='string'?item+'!':item.slice();
    if(item instanceof Uint8Array)changed[field.name][0]^=1;
    assert.notEqual(checksum(record,changed),checksum(record,value),field.name);
  }
});
