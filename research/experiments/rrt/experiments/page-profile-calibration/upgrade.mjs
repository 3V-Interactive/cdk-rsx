// A diagnostic profile is fresh-install-only. This is an invalidation gate,
// not a claim that cumulative counters can continue across an upgrade.
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {resolve,join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import assert from 'node:assert/strict';
const args=Object.fromEntries(process.argv.slice(2).map(a=>{const p=a.indexOf('=');assert.ok(p>2);return[a.slice(2,p),a.slice(p+1)];}));
const root=resolve(args.repository),output=resolve(args.output);
assert.ok(output.startsWith('/srv/shared/code/icrustmem/rrt/tmp/page-profile/'));
await mkdir(output,{recursive:false});
const {createSession}=await import(pathToFileURL(join(root,'rrt/bench/chat-rsx/bench/session.mjs')));
const {owner}=await import(pathToFileURL(join(root,'rrt/bench/chat-rsx/bench/support.mjs')));
const json=x=>JSON.stringify(x,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const pin=async path=>{const b=await readFile(path);return{path,bytes:b.length,sha256:createHash('sha256').update(b).digest('hex')};};
const sources=await Promise.all([process.argv[1],resolve(args.artifact),resolve(args['pocket-ic'])].map(pin));
const session=await createSession({binary:resolve(args['pocket-ic']),subnets:1});
try{
  const pic=session.pic,subnet=(await pic.getTopology()).find(s=>s.type==='Application');
  const canisterId=await pic.createCanister({sender:owner,controllers:[owner],cycles:1_000_000_000_000_000_000n,targetSubnetId:subnet.id});
  const wasm=new Uint8Array(await readFile(resolve(args.artifact)));
  await pic.installCode({sender:owner,canisterId,wasm,arg:new Uint8Array(),targetSubnetId:subnet.id});
  await pic.client.updateCall({sender:owner,canisterId,method:'noop',payload:new Uint8Array()});
  const snapshot=async name=>{
    const {body}=await pic.client.queryCall({sender:owner,canisterId,method:'__cdk_rsx_page_profile',payload:new Uint8Array()});
    await writeFile(join(output,name+'.raw.gz'),gzipSync(body));
    const v=new DataView(body.buffer,body.byteOffset,body.byteLength);
    return Array.from({length:12},(_,i)=>v.getBigUint64(i*8,true));
  };
  const before=await snapshot('before');assert.equal(before[2],0n);assert.equal(before[3],1n);
  await pic.upgradeCanister({sender:owner,canisterId,wasm,arg:new Uint8Array(),
    upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{replace:null}]}});
  const after=await snapshot('after');assert.equal(after[2],128n,'An upgrade explicitly invalidates the profile');
  assert.deepEqual(await snapshot('after-repeat'),after,'Readout remains nonmutating');
  assert.deepEqual(await Promise.all(sources.map(s=>pin(s.path))),sources,'Inputs unchanged before/after');
  await writeFile(join(output,'results.json'),json({command:process.argv,sources,beforeHeader:before,afterHeader:after,
    replaceUpgradeExplicitlyInvalid:true,counterContinuityClaim:false,scope:'Header invalidity only; counters after upgrade are deliberately unusable. This ordinary Wasm fixture does not support KEEP/EOP.'}));
}finally{await session.shutdown();}
await writeFile(join(output,'process.json'),json({exit:0,serversReaped:true}));
