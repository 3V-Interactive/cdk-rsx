// Functional paired-profile KEEP rejection; no throughput claim.
import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {join} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
const root='/srv/shared/code/icrustmem-showtime-sdk';
const here=fileURLToPath(new URL('.',import.meta.url));
const binary='/srv/shared/code/showtime/.benchmark-tools/pocketic/360cc26cccf9d90d38070ed8d7104f4b4a2ca4e586b197af6f1cdd47e9c9fd67/pocket-ic';
const load=path=>import(pathToFileURL(join(root,path)));
const {verifyBuild}=await load('rrt/bench/chat-rsx/scripts/verify-build.mjs');
const {createSession}=await load('rrt/bench/chat-rsx/bench/session.mjs');
const {createWireActor,encodeWireInit}=await load('ver1/tools/wire-client.mjs');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const stringify=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const output=join(here,'cross-profile');
await mkdir(output,{recursive:false});
const report={status:'running',checks:[],rejections:[],artifacts:{},server:{path:binary,sha256:sha(await readFile(binary))},runner_sha256:sha(await readFile(fileURLToPath(import.meta.url)))};
const artifacts={};
let session;
try {
 for(const width of [32,64]) {
  const stem=join(here,'..',`artifacts${width}`,'v1');
  const {manifest,filesChecked}=await verifyBuild(stem+'.manifest.json');
  const memory=JSON.parse(await readFile(stem+'.memory.json','utf8'));
  assert.equal(manifest.canonicalBuild.target,`wasm${width}-unknown-unknown`);
  assert.equal(manifest.canonicalBuild.wire_source,"root::wire_interface() from the application's native rlib");
  assert.equal(memory.pointer_width,width);
  assert.equal(memory.platform_format,width===32?32:3);
  artifacts[width]={wasm:await readFile(stem+'.wasm'),wire:await readFile(stem+'.wire.json'),runtime:await readFile(stem+'.wire.runtime.mjs'),runtimeTs:await readFile(stem+'.wire.runtime.ts')};
  artifacts[width].iface=JSON.parse(artifacts[width].wire.toString());
  report.artifacts[width]={stem,wasm_sha256:sha(artifacts[width].wasm),wire_sha256:sha(artifacts[width].wire),memory,filesChecked};
 }
 assert.deepEqual(artifacts[32].wire,artifacts[64].wire);
 assert.deepEqual(artifacts[32].runtime,artifacts[64].runtime);
 assert.deepEqual(artifacts[32].runtimeTs,artifacts[64].runtimeTs);
 report.checks.push('fresh native descriptors and client runtimes are byte-identical for canonical32 and64');
 session=await createSession({binary,subnets:1});
 report.ownedInstance=session.pic.client.instancePath;
 const {pic}=session;
 const upgrade=(id,artifact)=>pic.upgradeCanister({canisterId:id,wasm:gzipSync(artifact.wasm),arg:encodeWireInit(artifact.iface,[]),upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
 for(const width of [32,64]) {
  const old=artifacts[width],other=artifacts[width===32?64:32];
  const id=await pic.createCanister({cycles:100_000_000_000_000n});
  await pic.installCode({canisterId:id,wasm:gzipSync(old.wasm),arg:encodeWireInit(old.iface,[])});
  const app=createWireActor({pic,canisterId:id,interface:old.iface});
  const check=async value=>{assert.equal(await app.generation(),1n);assert.deepEqual(await app.get(7n),{some:0xffffffffffffffffn});assert.deepEqual(await app.get(8n),{some:value});assert.equal(await app.get(999n),null)};
  await app.put(7n,0xffffffffffffffffn);await app.put(8n,92n);
  await upgrade(id,old);await check(92n);
  const before=await app.runtime_snapshot();
  let rejection;
  try {await upgrade(id,other)} catch(error) {rejection=String(error)}
  assert.ok(rejection,`memory${width} to opposite profile unexpectedly accepted`);
  assert.match(rejection,/memory|wasm|trap|unreachable/i);
  report.rejections.push({from:width,to:width===32?64:32,message:rejection,boundary:/unreachable/i.test(rejection)?'unreachable during post-upgrade; raw guard expected, no saved heap opened':'IC rejected before successful post-upgrade; see exact message'});
  await check(92n);assert.deepEqual(await app.runtime_snapshot(),before);
  await app.put(8n,1092n);await check(1092n);
  await upgrade(id,old);await check(1092n);
  report.checks.push(`memory${width} rejects opposite-profile KEEP, restores old scalar state/page authority, remains writable, then completes valid KEEP`);
 }
 report.status='PASS';
} catch(error) {report.status='FAIL';report.error=String(error.stack??error);throw error}
finally {await writeFile(join(output,'result.json'),stringify(report));if(session)await session.shutdown()}
console.log(JSON.stringify({status:report.status,checks:report.checks}));
