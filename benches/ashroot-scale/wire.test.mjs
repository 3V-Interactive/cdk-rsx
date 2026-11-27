// Uses a selected canonical artifact's actual SDK codecs; starts no IC server.
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {transport,hostValue} from './wire.mjs';
import {payload} from './calibration.mjs';
import {World,OPS,request,optional} from './oracle.mjs';
import {verifyBuild} from '../../tests/pocketic/verify-build.mjs';
const stem=process.env.ASHROOT_SCALE_WIRE_TEST_ARTIFACT;
test('artifact-owned SDK codecs roundtrip every public protocol method without IC',{skip:!stem},async()=>{
  const selected=resolve(stem),{manifest}=await verifyBuild(selected+'.manifest.json');assert.equal(manifest.sourceUnchangedDuringBuild,true);
  const iface=JSON.parse(await readFile(selected+'.wire.json','utf8')),runtime=await import(pathToFileURL(selected+'.wire.runtime.mjs'));
  const cfg={tables:10,indexes:4,relations:true,repeated:false,engine:'nyxus'},world=new World(cfg);world.apply(request(OPS.INSERT,0,1n,{seed:17n,score:999n}));
  const seen=[];const codecs=new Map(iface.methods.map(m=>[m.name,runtime.createMethodCodec(m,iface.types)]));
  const pic={async queryCall({method,arg}){const codec=codecs.get(method),args=hostValue(codec.decodeRequest(arg));seen.push(method);
      if(method==='get'){assert.deepEqual(args,[0,1n]);return codec.encodeResponse(optional(world.primary(0)[0]));}
      assert.match(method,/^api_\d{3}$/);const id=Number(method.slice(4));assert.deepEqual(args,[{table:0,key:1n,payload:payload(id)}]);
      return codec.encodeResponse({method:id,row:optional(world.primary(0)[0]),payload:args[0].payload});},
    async updateCall({method,arg}){assert.equal(method,'run');const codec=codecs.get(method),[req]=hostValue(codec.decodeRequest(arg));seen.push(method);
      const result=world.apply(req);return codec.encodeResponse({code:result.code,count:result.count,digest:0n,api_instructions:0n,frame_instructions:0n});}};
  const client=transport({pic,canisterId:'owned-test-id',iface,runtime});assert.deepEqual(await client.app.get(0,1n),optional(world.primary(0)[0]));
  assert.deepEqual(client.init,Uint8Array.of(0));
  assert.deepEqual(codecs.get('info').decodeRequest(client.encode('info',[]).arg),[]);
  const out=await client.app.run(request(OPS.UPSERT,0,2n,{seed:18n,score:888n}));assert.deepEqual([out.code,out.count],[0,1n]);
  for(const method of iface.methods.filter(m=>/^api_\d{3}$/.test(m.name))){const id=Number(method.name.slice(4));const value=await client.app[method.name]({table:0,key:1n,payload:payload(id)});
    assert.equal(value.method,id);assert.deepEqual(value.payload,payload(id));}
  assert.equal(seen.length,2+iface.methods.filter(m=>/^api_\d{3}$/.test(m.name)).length);
});
test('real artifact budgets reject oversized payloads before transport',{skip:!stem},async()=>{
  const selected=resolve(stem),iface=JSON.parse(await readFile(selected+'.wire.json','utf8')),runtime=await import(pathToFileURL(selected+'.wire.runtime.mjs'));
  if(!iface.methods.some(m=>m.name==='api_001'))return;let submitted=false;
  const client=transport({pic:{async queryCall(){submitted=true;throw new Error('unexpected submission');}},canisterId:'owned-test-id',iface,runtime});
  await assert.rejects(client.app.api_001({table:0,key:1n,payload:['x'.repeat(8192),null]}));assert.equal(submitted,false);
});
