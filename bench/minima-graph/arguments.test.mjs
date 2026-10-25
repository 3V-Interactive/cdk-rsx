import test from 'node:test';
import assert from 'node:assert/strict';
import {parseArguments,measurementProtocol} from './run.mjs';
test('large screen and policy token parse as valued arguments',()=>{
 const policy='ab'.repeat(32),args=parseArguments(['--policy',policy,'--vertices','8192','--samples','16','--shapes','sparse,skewed','--all-neighbors']);
 assert.equal(args.policy,policy);assert.equal(args.vertices,8192);assert.equal(args.samples,16);assert.equal(args.shapes,'sparse,skewed');assert.equal(args['all-neighbors'],true);
});
test('out-of-bound experiments and unknown options reject before creating a session',()=>{
 assert.throws(()=>parseArguments(['--vertices','65537']));assert.throws(()=>parseArguments(['--samples','33']));assert.throws(()=>parseArguments(['--unknown']));
});

test('bounded screen is an explicit flag and records omitted lifecycle scope',()=>{
 const args=parseArguments(['--screen-only','--skip-profiles','--vertices','8192','--samples','32']);
 assert.equal(args['screen-only'],true);assert.equal(args['skip-profiles'],true);
 const protocol=measurementProtocol(args);assert.equal(protocol.name,'bounded-performance-screen-v1');assert.match(protocol.lifecycle,/Omitted: full BFS completion/);assert.notDeepEqual(protocol,measurementProtocol({}));
});
