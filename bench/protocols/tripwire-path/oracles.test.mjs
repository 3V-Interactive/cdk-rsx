import assert from 'node:assert/strict';
import test from 'node:test';
import {LENGTHS,PROFILES,pattern,scenario,validate} from './oracles.mjs';

test('minimal consumer has exact empty and selected-byte behavior',()=>{
  assert.deepEqual([...pattern(4,0)],[3,20,37,54]);
  for(const profile of PROFILES)for(let index=0;index<LENGTHS.length;index++){
    const value=scenario(profile,index,7);
    validate(value,Object.assign(Object.create(null),value.expected));
    assert.throws(()=>validate(value,{...value.expected,extra:0}));
    assert.throws(()=>validate(value,{...value.expected,nonce:0n}));
    assert.equal(value.expected.len,BigInt(value.expectedBodyCopyBytes));
    if(profile==='reject')assert.equal(value.input.user_id,0n);
  }
});
