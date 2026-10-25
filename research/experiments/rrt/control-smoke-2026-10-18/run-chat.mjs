import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {parseOptions} from './fkinchat/bench/config.mjs';
import {createSession} from './fkinchat/bench/session.mjs';
import {installGroup,populate} from './fkinchat/bench/support.mjs';
import {createWorkload} from './fkinchat/bench/workload.mjs';
import {runLoad} from './fkinchat/bench/load.mjs';
import {verifyRun} from './fkinchat/bench/verify.mjs';
import {json} from './fkinchat/bench/metrics.mjs';
const binary=resolve('../../../ver1/tmp/pocketic16/pocket-ic');
const options=parseOptions(['--smoke','--subnets=2','--canisters-per-subnet=2','--users=256','--channels=16','--rates-per-subnet=50','--warmup-rounds=0','--measure-rounds=2','--callbacks=130',`--pocket-ic=${binary}`,`--build-dir=${resolve('artifacts/fkinchat')}`]);
async function sha(path){return createHash('sha256').update(await readFile(path)).digest('hex')}
assert.equal(await sha(binary),'69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792');
assert.equal(await sha('artifacts/fkinchat/chat.wasm'),'f52bef5f9297eb011419aeaf602b3d1ebdda425b9ce694003c56bb2f0ccad565');
const original=JSON.parse(await readFile('artifacts/fkinchat/manifest.json','utf8'));
for(const f of original.outputs) assert.equal(await sha(resolve('artifacts/fkinchat',f.path.split('/').at(-1))),f.sha256);
let ticks=0;const session=await createSession({binary,subnets:2,observeTick:e=>{if(e.kind==='tick-post')ticks++}});
const evidence={kind:'archived Motoko artifact compatibility and small workload smoke on PocketIC16',configuration:options,serverSha256:await sha(binary),wasmSha256:await sha('artifacts/fkinchat/chat.wasm'),originalBuild:original.createdAt,startedAt:new Date().toISOString()};
try {
 const originalGetTime=session.pic.getTime.bind(session.pic);
 session.pic.getTime=async()=>{const raw=await originalGetTime();const ms=Math.round(raw);assert.ok(Math.abs(raw-ms)<0.001);return ms};
 evidence.clockAdapter='PicJS0.16.1 nanosecond-to-Number milliseconds rounded to nearest integer, bounded <0.001ms; all advances integralms; same exact elapsed-round assertion retained';
 const group=await installGroup(session.pic,options,console.log);
 const workload=createWorkload({canisterIds:group.cells.map(c=>c.canisterId),userCount:256,channelCount:16,seed:42,payloadBytes:128,canistersPerSubnet:2});
 evidence.population=await populate(group.cells,workload,options,console.log);
 evidence.run=await runLoad({pic:session.pic,cells:group.cells,workload,options,ratePerSubnet:50,profile:session.profile,progress:console.log});
 evidence.verification=await verifyRun({pic:session.pic,cells:group.cells,workload,run:evidence.run,options});
 evidence.ticks=ticks;evidence.ok=true;
 console.log(JSON.stringify({ok:true,population:evidence.population.counts,final:evidence.run.final,rounds:evidence.run.rounds,verification:evidence.verification},json));
}catch(e){evidence.ok=false;evidence.error=String(e);throw e}
finally{await session.shutdown();evidence.serverShutdown=true;await mkdir('results',{recursive:true});await writeFile('results/chat-smoke.json',JSON.stringify(evidence,json,2)+'\n')}
