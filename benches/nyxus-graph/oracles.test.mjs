import test from 'node:test';
import assert from 'node:assert/strict';
import {selfTest,Oracle,seedEdge,edgeChecksum} from './oracles.mjs';
test('all native useful-work oracle lanes and sequential zero semantics',()=>assert.equal(selfTest().status,'PASS'));
test('deep paths return exact complete or explicitly inconclusive impact',()=>{const m=new Oracle(100);for(let i=0;i<1000;i++)m.apply({edge:seedEdge(2,100,i),remove:false});const r=m.impact(0,1000,10000n);assert.equal(r.complete,true);assert.equal(r.count,100n);let sum=0n;for(let i=1;i<100;i++)sum=BigInt.asUintN(64,sum+edgeChecksum(i,i,0));assert.equal(r.checksum,sum);assert.equal(m.impact(0,1000,1n).complete,false);});
test('sparse and hub 10k datasets each retain exactly 100k edge identities',()=>{for(const shape of[0,1]){const m=new Oracle(10000);for(let i=0;i<100000;i++)m.apply({edge:seedEdge(shape,10000,i),remove:false});assert.equal(m.edges,100000);assert.equal(m.revision,100000n);}});
