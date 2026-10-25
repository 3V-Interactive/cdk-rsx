from pathlib import Path
import shutil,hashlib,json
O=Path(__file__).resolve().parent; H=O/'harness'; M=Path('/srv/shared/code/icrustmem'); S=O/'source/takt'
assert not H.exists(); H.mkdir()
for p in ['examples/reactor/fourcans/test','checks/support']:
 shutil.copytree(S/p,H/p)
shutil.copy2(S/'mops.toml',H/'mops.toml')
(H/'node_modules').symlink_to(M/'rrt/bench/fourcans-rsx/node_modules',target_is_directory=True)
T=H/'examples/reactor/fourcans/test'; C=H/'checks/support'
p=T/'support.mjs';s=p.read_text().replace("'../../../../../ash/node_modules/@dfinity/pic/dist/pocket-ic-client-types.js'","'@dfinity/pic/dist/pocket-ic-client-types.js'");p.write_text(s)
p=C/'harness.mjs';s=p.read_text().replace("import {createPocketIcInstance} from '../../../ash/src/pocketic';","import {session} from '../../examples/reactor/fourcans/test/session.mjs';\nconst createPocketIcInstance = options => session(options, {binary: process.env.POCKET_IC_BIN});");p.write_text(s)
shutil.copy2(M/'rrt/bench/chat-rsx/bench/session.mjs',T/'shared-session.mjs')
(T/'session.mjs').write_text("import assert from 'node:assert/strict';\nimport {createSession} from './shared-session.mjs';\nexport async function session(options, {binary, roundInstructions, nonDtsInstructions} = {}) {\n  assert.ok(!roundInstructions && !nonDtsInstructions, 'Ordinary replica limits required');\n  assert.equal(process.env.RRT_PIC_SERVER_URL, 'http://127.0.0.1:42653');\n  return createSession({binary, subnets: options.application.length, processingTimeoutMs: options.processingTimeoutMs});\n}\n")
shutil.copy2(M/'rrt/bench/fourcans-rsx/bench/native-memory-trace.mjs',T/'native-memory-trace.mjs')
(T/'maintenance-tail.mjs').write_text('''import assert from 'node:assert/strict';
import {states, drained, canisterLogs} from './support.mjs';
import {getBlocks, getTipCertificate, hashBlock, verifyTipCertificate} from '../../../../checks/support/rechain-client.mjs';
const quiet = row => drained(row) && row.scheduler.permits === 0n && row.scheduler.callbackUnits === 0n;
const instructions = rows => rows.reduce((n,r) => n+r.rts.lifetimeInstructions,0n);
export async function measureMaintenanceTail(pic,cells,{primary,balancesBefore,timeBefore,roundMillis,maxRounds=100}) {
  assert.equal(roundMillis,600);
  assert.equal(await pic.getTime(),timeBefore);
  assert.deepEqual(await Promise.all(cells.map(c=>pic.getCyclesBalance(c.canisterId))),balancesBefore);
  const expected=primary.perCanister.map(r=>r.total), samples=[];
  let rows=await states(cells), proofs, published, rounds=0;
  const observe=async()=>{
    proofs=await Promise.all(cells.map(async c=>(await getTipCertificate(c.actor))[0]));
    published=proofs.map(p=>p?.tips.find(t=>t.chain===0)?.tip.Tip?.index??null);
    for(let i=0;i<cells.length;i++) {
      for(const f of ['counts','admitted','rejected','total','fingerprints']) assert.deepEqual(rows[i][f],primary.perCanister[i][f]);
      for(const f of ['admitted','succeeded','failedExecutions','entered','completed','failed','attempts']) assert.equal(rows[i].workflow[f],primary.perCanister[i].workflow[f]);
      for(const f of ['processedRequests','processedNotifications','callFailures']) assert.equal(rows[i].metrics[f],primary.perCanister[i].metrics[f]);
      assert.ok(published[i]===null || (published[i]>=0n && published[i]<expected[i]));
    }
  };
  await observe(); const before=published.slice();
  const done=()=>rows.every(quiet)&&expected.every((n,i)=>n===0n?published[i]===null:published[i]===n-1n);
  while(!done()&&rounds<maxRounds){await pic.advanceTime(roundMillis);await pic.tick(1);rounds++;rows=await states(cells);await observe();samples.push({round:rounds,rows,certifiedThrough:published.slice()});}
  const timeAfter=await pic.getTime();assert.equal(timeAfter-timeBefore,rounds*roundMillis);
  const balancesAfter=await Promise.all(cells.map(c=>pic.getCyclesBalance(c.canisterId)));
  const logs=await Promise.all(cells.map(c=>canisterLogs(pic,c)));
  assert.ok(logs.every(entries=>entries.every(e=>!e.text.includes('[TRAP]'))));
  const result={scope:'Normal scheduled publication; no forced flush/collector/application calls. Motoko GC debt is not exposed.',finished:done(),rounds,simulatedMillis:rounds*roundMillis,maxRounds,expectedLogLengths:expected,certifiedThroughBefore:before,certifiedThrough:published,perCanister:rows,samples,timeBefore,timeAfter,balancesBefore,balancesAfter,cyclesCharged:balancesBefore.reduce((n,x,i)=>n+x-balancesAfter[i],0),rtsInstructions:instructions(rows)-instructions(primary.perCanister),logs};
  if(!result.finished)return result;
  for(let i=0;i<cells.length;i++) {assert.equal((await cells[i].actor.get_chain_info({from:[]},[])).Ok.log_length,expected[i]);if(!expected[i])continue;await verifyTipCertificate(pic,cells[i].canisterId,proofs[i]);const b=(await getBlocks(cells[i].actor,[{start:published[i],length:1n}])).blocks[0];assert.equal(b.id,expected[i]-1n);assert.deepEqual(hashBlock(b.block),Uint8Array.from(proofs[i].tips.find(t=>t.chain===0).tip.Tip.hash));}
  return result;
}
''')
p=T/'benchmark.mjs';s=p.read_text();s=s.replace("import {report} from './report.mjs';","import {report} from './report.mjs';\nimport {startNativeMemoryTrace} from './native-memory-trace.mjs';\nimport {measureMaintenanceTail} from './maintenance-tail.mjs';")
s=s.replace("await mkdir(directory, {recursive: true});","await mkdir(directory, {recursive: false});")
s=s.replace("  try {\n    const pic = session.pic;","  let nativeTrace = null;\n  try {\n    const pic = session.pic;")
s=s.replace("    const wallStart = performance.now();","    nativeTrace = await startNativeMemoryTrace(pic, cells, directory, runKey);\n    console.log(JSON.stringify({nativeTraceStarted:true,instancePath:pic.client.instancePath,canisters:cells.map(c=>c.canisterId.toText())}));\n    const wallStart = performance.now();")
s=s.replace("    const wallMillis = performance.now() - wallStart;","    const wallMillis = performance.now() - wallStart;\n    const nativePrimary = await nativeTrace.capture('primary');")
s=s.replace("    runs.push(run);","    assert.equal(BigInt(latencies.length), workflowSum(rows, 'succeeded'), 'Every completed execution contributes to latency');\n    assert.equal(admissionLatencies.length, roots, 'Every admitted root contributes to queue latency');\n    const tail = await measureMaintenanceTail(pic,cells,{primary:run,balancesBefore:balancesAfter,timeBefore:finalTime,roundMillis});\n    await writeFile(new URL('maintenance-tail.json',diagnosticsDirectory),JSON.stringify(tail,json,2)+'\\n');\n    await nativeTrace.stop();\n    const nativeComplete = await nativeTrace.capture('complete');\n    run.nativeInstructions={primary:nativePrimary,complete:nativeComplete};\n    run.maintenanceTail=tail;\n    run.complete={rounds:run.rounds+tail.rounds,simulatedMillis:run.simulatedMillis+tail.simulatedMillis,cyclesCharged:run.cyclesCharged+tail.cyclesCharged,instructions:nativeComplete.replicated.instructions,pageAccessInstructions:nativeComplete.replicated.pageAccessInstructions};\n    assert.ok(tail.finished,'Normal publication did not complete');\n    assert.equal(nativeComplete.replicated.errors,0,'Replicated trace contains failures');\n    runs.push(run);")
s=s.replace("  } finally {await session.shutdown()}","  } finally {if(nativeTrace)await nativeTrace.stop();await session.shutdown()}")
s=s.replace("measuredAt: new Date().toISOString(), pocketIc:","measuredAt: new Date().toISOString(), pocketIcServerUrl:process.env.RRT_PIC_SERVER_URL, nativeTraceScope:'Complete primary workload plus normal publication tail; exact native host trace, no Wasm probes', pocketIc:")
p.write_text(s)
files={str(p.relative_to(H)):hashlib.sha256(p.read_bytes()).hexdigest() for p in H.rglob('*') if p.is_file()}
(O/'harness-inputs.json').write_text(json.dumps(files,indent=2)+'\n')
print('Prepared',H,len(files),'files')
