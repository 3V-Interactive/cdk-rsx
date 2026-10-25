// Fresh IC state per population, real completed Local graphs before probes.
import assert from 'node:assert/strict';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {IDL} from '@icp-sdk/core/candid';
import {group, options, drive, states, drained, args, enqueueRoots, checkReceipts, json} from '../../rrt/bench/fourcans-rsx/bench/support.mjs';
import {session} from '../../rrt/bench/fourcans-rsx/bench/session.mjs';
import {artifact} from '../../rrt/bench/fourcans-rsx/support/harness.mjs';
import {messageCounters, messageDelta} from '../../rrt/bench/fourcans-rsx/bench/message-instructions.mjs';
const flag=(name,fallback)=>{const i=process.argv.indexOf('--'+name);return i<0?fallback:process.argv[i+1];};
const output=resolve(flag('output',''));
assert.ok(output.includes('/rrt/tmp/hrrt/'));
const populations=flag('populations','0,128,512,2048').split(',').map(Number);
const probes=Number(flag('probes','32'));
const codecProfile=flag('codec-profile','false')==='true';
const build=resolve(flag('build-dir',process.env.TAKT_BUILD_DIR));
const observer=JSON.parse(await readFile(resolve(build,'observer-receipt.json'),'utf8'));
const delta=(before,after)=>Object.fromEntries(Object.keys(after).map(k=>[k,after[k]-before[k]]));
const add=rows=>rows.reduce((sum,row)=>Object.fromEntries(Object.keys(row).map(k=>[k,(sum[k]??0n)+row[k]])),{});
await mkdir(output,{recursive:false});
const source=await readFile(fileURLToPath(import.meta.url));
const result={scope:'Diagnostic actual Local graph admissions after completed retained heap populations on fresh IC instances. Same fixed-width probe inputs; every graph/effect completes. No snapshot restore or dropped work. Start phase boundaries plus unchanged complete-entry observer cover argument copy, decoding/drop, body/inline work, reply/drop, executor teardown and diagnostic residual.',
  sourceSha256:createHash('sha256').update(source).digest('hex'),build,populations,probes,canisters:4,rows:[]};
try {
  for(const population of populations){
    const active=await session(options(false,4));
    try {
      const pic=active.pic;
      const cells=await group(pic,{canisters:4,batchItems:1024,budget:500_000_000n,concurrency:4096,callbacks:40});
      let receipts=[];
      if(population){receipts=await enqueueRoots(pic,cells,population*cells.length,{delayMillis:0n},0,['Local']);
        await drive(pic,cells,rows=>rows.every(drained));await checkReceipts(cells,receipts);}
      const beforeState=await states(cells);assert.ok(beforeState.every(drained));
      const poolBefore=codecProfile?await Promise.all(cells.map(cell=>cell.actor.codec_pool_profile())):undefined;
      const before=await Promise.all(cells.map(cell=>cell.actor.start_phase_profile()));
      const counterBefore=await messageCounters(pic,cells,observer);
      const {definitions:{idlFactory}}=await artifact('reactor_cell');const start=idlFactory({IDL})._fields.find(([name])=>name==='start')[1];
      const encodedLengths=[];
      for(let i=0;i<probes;i++)for(let cell=0;cell<cells.length;cell++){
        const input=args(cells,cell,900000+i,{delayMillis:0n});
        encodedLengths.push(IDL.encode(start.argTypes,[{Local:null},input]).byteLength);
        const admitted=await cells[cell].actor.start({Local:null},input);assert.ok('ok'in admitted);
      }
      const after=await Promise.all(cells.map(cell=>cell.actor.start_phase_profile()));
      const counterAfter=await messageCounters(pic,cells,observer);
      const drainedResult=await drive(pic,cells,rows=>rows.every(drained));
      const final=drainedResult.rows;
      const poolAfter=codecProfile?await Promise.all(cells.map(cell=>cell.actor.codec_pool_profile())):undefined;
      assert.ok(final.every(row=>row.workflow.failed===0n&&row.workflow.failedExecutions===0n&&row.rejected===0n));
      assert.ok(final.every(row=>row.admitted===BigInt(population+probes)&&row.workflow.succeeded===BigInt(population+probes)));
      assert.ok(final.every(row=>row.counts.open===BigInt(population+probes)&&row.counts.reserve===0n&&row.counts.deliver===0n&&row.counts.close===0n&&row.counts.audit===BigInt(population+probes)));
      const phases=add(after.map((row,i)=>delta(before[i],row)));assert.equal(phases.count,BigInt(probes*cells.length));
      assert.equal(phases.prefix+phases.argument_copy+phases.decode_and_argument_drop+phases.body_and_inline_work+phases.reply_and_result_drop+phases.executor_teardown,phases.through_teardown);
      const complete=messageDelta(counterBefore,counterAfter);
      const startEntry=complete.entries.find(e=>e.label==='canister_update start');assert.equal(startEntry.count,phases.count);
      const row={populationPerCanister:population,probesPerCanister:probes,inputBytes:[...new Set(encodedLengths)],phases,
        completeStart:startEntry,residualIncludingDiagnosticBookkeeping:startEntry.instructions-phases.through_teardown,
        otherEntries:complete.entries.filter(e=>e.count&&e.label!=='canister_update start'),beforeState,final,poolBefore,poolAfter};
      result.rows.push(row);await writeFile(resolve(output,'result.json'),JSON.stringify(result,json,2)+'\n');
      console.log(JSON.stringify({population,...phases,wholeStart:startEntry.instructions,residual:row.residualIncludingDiagnosticBookkeeping},json));
    }finally{await active.shutdown();}
  }
}catch(error){result.failure=String(error.stack??error);await writeFile(resolve(output,'result.json'),JSON.stringify(result,json,2)+'\n');throw error;}
