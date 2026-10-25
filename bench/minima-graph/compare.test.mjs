import test from 'node:test';
import assert from 'node:assert/strict';
import {compare} from './compare.mjs';
const fixture=()=>({status:'PASS',serverSha256:'pin',samples:32,vertices:512,compiledCollectionPolicy:'policy',artifacts:{normal:{wasmSha256:'wasm'}},rows:[{layout:'packed',shape:'sparse',name:'lookup',kind:1,samples:32,count:1,logicalQueriesPerCall:1,inputs:[{source:0}],replies:[{values:[0],revision:'4',measurement:{body_instructions:'100'}}],instructions:{total:'1000'}}]});
test('comparison preserves complete totals while allowing measured body costs to change',()=>{const b=fixture(),a=fixture();a.rows[0].instructions.total='900';a.rows[0].replies[0].measurement.body_instructions='75';const r=compare(b,a);assert.equal(r.rows[0].metrics.instructions.deltaTotal,'-100');});
test('comparison rejects changed pins, requests and exact logical answers',()=>{for(const mutate of [a=>a.serverSha256='other',a=>a.rows[0].inputs[0].source=1,a=>a.rows[0].replies[0].values[0]=1]){const a=fixture();mutate(a);assert.throws(()=>compare(fixture(),a));}});

test('comparison rejects different lifecycle and bounded screen protocols',()=>{const b=fixture(),a=fixture();b.protocol={name:'full-lifecycle-v1'};a.protocol={name:'bounded-performance-screen-v1'};assert.throws(()=>compare(b,a),/Unmatched measurement protocol/);});
