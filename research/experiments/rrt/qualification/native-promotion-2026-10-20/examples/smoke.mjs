// Small public-API smoke using the existing canonical Wire/PocketIC helpers.
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {join,resolve} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';

const required=name=>{
  const arg=process.argv.find(value=>value.startsWith(`--${name}=`));
  assert.ok(arg,`Missing --${name}=...`);
  return resolve(arg.slice(name.length+3));
};
const source=required('source-root'),output=required('output'),binary=required('pocket-ic');
const load=path=>import(pathToFileURL(join(source,path)));
const {verifyBuild}=await load('rrt/bench/chat-rsx/scripts/verify-build.mjs');
const {createSession}=await load('rrt/bench/chat-rsx/bench/session.mjs');
const {createWireActor,encodeWireInit}=await load('ver1/tools/wire-client.mjs');
const {Principal,encodeWithId}=await load('rrt/bench/chat-rsx/vendor/dcid/dist/index.js');
const sha=data=>createHash('sha256').update(data).digest('hex');
const json=value=>JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v,2)+'\n';
const artifacts={},checks=[];
for(const [name,stem] of [['chat','rrt-chat-canister'],['basic','rrt-rechain-basic-canister']]) {
  const path=join(output,name,stem);
  const {manifest,filesChecked}=await verifyBuild(path+'.manifest.json');
  assert.equal(manifest.sourceUnchangedDuringBuild,true);
  assert.equal(manifest.canonicalBuild.target,'wasm64-unknown-unknown');
  assert.equal(manifest.format,'cdk-rsx-typed-root-artifacts-v1');
  artifacts[name]={manifest,filesChecked,wasm:await readFile(path+'.wasm'),
    iface:JSON.parse(await readFile(path+'.wire.json','utf8'))};
}
const owner=Principal.fromUint8Array(Uint8Array.of(10,1));
const session=await createSession({binary,subnets:1}),{pic}=session;
const instance=pic.client.instancePath;
const pass=name=>{checks.push(name);console.log(name)};
async function install(name,args) {
  const artifact=artifacts[name];
  const id=await pic.createCanister({sender:owner,controllers:[owner],cycles:100_000_000_000_000n});
  const arg=encodeWireInit(artifact.iface,args);
  await pic.installCode({sender:owner,canisterId:id,wasm:gzipSync(artifact.wasm),arg});
  return {id,arg,artifact,actor:createWireActor({pic,canisterId:id,interface:artifact.iface,sender:owner})};
}
async function keep(cell) {
  await pic.upgradeCanister({sender:owner,canisterId:cell.id,
    wasm:gzipSync(cell.artifact.wasm),arg:cell.arg,
    upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
}
async function turns(count=8) {
  for(let i=0;i<count;i++) {await pic.advanceTime(1000);await pic.tick(1)}
}
try {
  const basic=await install('basic',[]);
  assert.equal(await basic.actor.value(),0n);
  assert.ok(Object.hasOwn(await basic.actor.add(0n),'err'));
  assert.deepEqual(await basic.actor.add(7n),{ok:0n});
  const created=await basic.actor.create('first');
  assert.ok(Object.hasOwn(created,'ok'));
  assert.equal(created.ok.blockId,1n);
  assert.equal(created.ok.name,'first');
  assert.deepEqual(await basic.actor.get_object(created.ok.id),{some:created.ok});
  assert.equal(await basic.actor.value(),7n);
  const blocks=await basic.actor.get_blocks([{start:0n,length:10n}],null);
  assert.ok(Object.hasOwn(blocks,'ok'));
  assert.equal(blocks.ok.blocks.length,2);
  await turns();
  await keep(basic);
  assert.equal(await basic.actor.value(),7n);
  assert.deepEqual(await basic.actor.get_object(created.ok.id),{some:created.ok});
  assert.deepEqual(await basic.actor.add(3n),{ok:2n});
  assert.equal(await basic.actor.value(),10n);
  pass('basic public rejection, reducer commits, blocks and object survive drained KEEP; fresh dispatch works');

  const chat=await install('chat',[owner,64n,1_000_000_000n,10n,1_900_000n,40n]);
  const user=encodeWithId(chat.id,2n),channel=encodeWithId(chat.id,1n);
  assert.deepEqual(await chat.actor.admin_populate_users([{id:user,principal:owner}]),{tag:'ok',value:1n});
  assert.deepEqual(await chat.actor.admin_populate_channels([{id:channel}]),{tag:'ok',value:1n});
  assert.deepEqual(await chat.actor.admin_populate_memberships([{user,channel,principal:owner}]),{tag:'ok',value:1n});
  assert.equal(await chat.actor.membership(user,channel),true);
  const body=Uint8Array.of(0,255,65,0,128);
  const sent=await chat.actor.send({sender:user,target:channel,nonce:1n,body});
  assert.equal(sent.tag,'ok');
  let status;
  for(let i=0;i<40;i++) {
    status=await chat.actor.workflow_status(sent.value);
    if(status.tag!=='Pending') break;
    await pic.tick(1);
  }
  assert.deepEqual(status,{tag:'Done',value:{target:channel,sequence:1n}});
  const history=await chat.actor.history(channel,0n,10n);
  assert.equal(history.length,1);
  assert.deepEqual(history[0].body,body);
  assert.equal(history[0].sender,user);
  assert.equal(history[0].nonce,1n);
  await turns();
  const before=await chat.actor.stats();
  assert.equal(before.pending,0n);
  assert.equal(before.channelMessages,1n);
  for(const key of ['outgoing','incoming','completions','activeCalls']) assert.equal(before.transport[key],0n);
  await keep(chat);
  assert.deepEqual(await chat.actor.history(channel,0n,10n),history);
  assert.equal(await chat.actor.membership(user,channel),true);
  assert.deepEqual(await chat.actor.workflow_status(sent.value),status);
  const sentAgain=await chat.actor.send({sender:user,target:channel,nonce:2n,body});
  assert.equal(sentAgain.tag,'ok');
  for(let i=0;i<40;i++) {
    status=await chat.actor.workflow_status(sentAgain.value);
    if(status.tag!=='Pending') break;
    await pic.tick(1);
  }
  assert.deepEqual(status,{tag:'Done',value:{target:channel,sequence:2n}});
  assert.equal((await chat.actor.history(channel,0n,10n)).length,2);
  pass('chat public population and Takt local send retain exact message bytes through drained KEEP; fresh workflow works');
  await writeFile(join(output,'examples-smoke-result.json'),json({status:'PASS',checks,
    ownedInstance:instance,server:{path:binary,sha256:sha(await readFile(binary))},
    artifacts:Object.fromEntries(Object.entries(artifacts).map(([name,a])=>[name,{
      commit:a.manifest.commit,wasm_sha256:a.manifest.wasmSha256,files_checked:a.filesChecked}])),
    runner_sha256:sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch(error) {
  await writeFile(join(output,'examples-smoke-failure.json'),json({checks,ownedInstance:instance,error:String(error.stack??error)}));
  throw error;
} finally {await session.shutdown()}
