import {fileURLToPath} from 'node:url';
import {assert, readFile, join, dirname, resolve, HASH, load, equal, save,
  artifact, verifySources, Context, rowStatistics, stats} from './cohort-common.mjs';
import {CountMinModel, lookupOracle, lookupRows, mutationRows, selfTest} from '../../worktrees/base/bench/minima/sketches.mjs';
import {profileDetails} from '../../worktrees/base/bench/minima/run.mjs';
const HERE = dirname(fileURLToPath(import.meta.url));
const directory = resolve(process.argv[2]);
const cohort = process.argv[3] ?? 'selected-minima-only';
const resultBytes = await readFile(join(directory, 'results.json')), result = JSON.parse(resultBytes);
assert.equal(result.status, 'PASS'); assert.equal(result.population, 100000);
assert.equal(result.sketchOwnerOnly, true); assert.equal(result.baselineRestorationChecked, true); selfTest();
const context = new Context(directory); await context.start();
const host = await load(join(directory, 'host-receipt.json'));
equal(host.provenance, result.provenance); assert.equal(host.population, 100000); assert.equal(host.samples, 32);
const provenance = await verifySources(result.provenance);
const saved = await load(join(directory, 'artifacts.json')); equal(saved, result.artifacts);
assert.ok(saved.reject); assert.deepEqual(saved.normal.features, []); assert.ok(saved.reject.features.includes('reject-contract'));
const artifacts = await Promise.all(Object.values(saved).map(artifact));
const wasm = saved.normal.wasmSha256;
const starts = Array.from({length:32}, (_,i) => BigInt((i+1)*7919+17)); equal(host.starts, starts);
equal((await readFile(join(directory, 'rows.jsonl'), 'utf8')).trim().split('\n').map(x => JSON.parse(x)), result.rows);
equal((await readFile(join(directory, 'setup.jsonl'), 'utf8')).trim().split('\n').map(x => JSON.parse(x)), result.setup);
assert.equal(result.rows.length, 150); assert.equal(result.profiles.length, 9);
const baseline = CountMinModel.baseline(), positives = new Map();
const core = actual => ({checksum:BigInt(actual.checksum),found:BigInt(actual.found),exact_lookups:BigInt(actual.exact_lookups)});
const body = actual => BigInt(actual.body_instructions ?? actual.bodyCounter0);
function lookup(actual, row, start, model = baseline, remember = false) {
  const wanted = lookupOracle(row,start,model), got = core(actual), count = BigInt(row.count);
  assert.ok(body(actual)>0n);
  if(row.kind===0) {
    assert.equal(got.checksum,wanted.checksum);assert.equal(got.found,count);assert.equal(got.exact_lookups,0n);
    assert.ok(got.checksum>=wanted.trueFrequency);
  } else if(row.kind===5||row.filtered) {
    assert.equal(got.checksum,wanted.checksum);assert.equal(got.found,wanted.found);
    if(row.kind===5)assert.equal(got.exact_lookups,count);
    else {
      assert.ok(got.exact_lookups>=wanted.found&&got.exact_lookups<=count);
      const previous=positives.get(`${row.kind}/${row.count}/${row.miss}/${start}`);
      if(remember&&previous)assert.equal(got.exact_lookups,previous.found);
    }
  } else {
    assert.equal(got.exact_lookups,0n);assert.ok(got.found>=wanted.found&&got.found<=count);
    assert.ok(got.checksum>=wanted.checksum&&got.checksum<=count*(count+1n)/2n);
    if(wanted.absent===0n){assert.equal(got.found,count);assert.equal(got.checksum,wanted.checksum);}
    if(remember) {
      const id=`${row.kind}/${row.count}/${row.miss}/${start}`, previous=positives.get(id);
      if(previous)equal(got,previous);else positives.set(id,got);
    }
  }
  return {...wanted,falsePositives:row.kind===0||row.kind===5?null:(row.filtered?got.exact_lookups:got.found)-wanted.found};
}
const frequency = row => row.kind<2||row.kind>=4;
function mutation(actual,row,end) {
  assert.ok(body(actual)>0n);assert.equal(BigInt(actual.exact_lookups),0n);
  const count=row.kind===1?1:row.count;assert.equal(BigInt(actual.found),BigInt(count));
  const start=row.remove?end-row.count:end;
  assert.equal(BigInt(actual.checksum),frequency(row)?BigInt(count):BigInt(row.count)*(BigInt(start)*2n+BigInt(row.count)+1n));
  return frequency(row)?end:row.remove?end-row.count:end+row.count;
}
function frequencyProof(proof,model) {
  equal(proof.model,model.receipt());assert.equal(proof.samples.length,12);
  for(const sample of proof.samples) {
    const wanted=lookupOracle({kind:0,count:100,miss:sample.miss},BigInt(sample.start),model);
    assert.equal(BigInt(sample.checksum),wanted.checksum);assert.equal(BigInt(sample.found),100n);assert.equal(BigInt(sample.exact_lookups),0n);
  }
}
function snapshot(proof,model,countingEnd=100000,cuckooEnd=100000) {
  const status=proof.status;equal(status.raw.slice(0,3),[100000n,BigInt(countingEnd),BigInt(cuckooEnd)]);
  assert.equal(status.seeded,100000n.toString());assert.equal(Number(status.countingEnd),countingEnd);assert.equal(Number(status.cuckooEnd),cuckooEnd);
  frequencyProof(proof.frequency,model);
  for(const sample of proof.samples)lookup({...sample,bodyCounter0:1},
    {kind:sample.kind,count:100,miss:99,filtered:sample.filtered},BigInt(sample.start),model);
  lookup({...proof.exact,bodyCounter0:1},{kind:5,count:100,miss:50,filtered:false},431n,model);
}
snapshot(await load(join(directory,'population-status.json')),baseline);
let repliesChecked=0;const rows=[];
const cases=[...lookupRows(),...mutationRows()];
for(let i=0;i<cases.length;i++) {
  const row=result.rows[i],wanted=cases[i];for(const[key,value]of Object.entries(wanted))equal(row[key],value);
  assert.equal(row.samples,32);assert.equal(row.replies.length,32);
  const measured=await context.trace(row.label,32,row.method,wasm);assert.equal(row.tracePath,measured.tracePath);
  rowStatistics(row,measured,'heapFees',row.replies.map(body));equal(row.exactProbes,stats(row.replies.map(x=>x.exact_lookups)));
  if(row.method==='sketch_lookup') {
    equal(row.starts,starts);
    const models=row.replies.map((reply,j)=>{assert.equal(reply.sample,j);repliesChecked++;return lookup(reply,row,starts[j],baseline,true);});
    const sum=key=>models.reduce((total,model)=>total+model[key],0n);
    equal(row.absentRequests,sum('absent'));equal(row.trueFrequencySum,row.kind===0?sum('trueFrequency'):null);
    equal(row.warmupBusinessResult,core(row.replies[0]));assert.equal(row.firstSampleRepeatsWarmup,true);
    equal(row.falsePositives,row.kind===0||row.kind===5?null:sum('falsePositives'));
    assert.equal(row.realizedMissRate,Number(sum('absent'))/(row.count*32));
  } else {
    let end=!frequency(row)&&row.remove?100000+32*row.count:100000,model=baseline.clone();
    const before=result.setup.find(x=>x.row===row.label&&x.phase==='before');assert.ok(before);
    equal(before.countingOrCuckooEnd,end);assert.equal(before.outsideCapture,true);assert.equal(before.frequencyReset,frequency(row));
    for(let j=0;j<32;j++) {
      const reply=row.replies[j];assert.equal(reply.sample,j);end=mutation(reply,row,end);repliesChecked++;
      if(frequency(row)){if(row.kind===1)model.merge(baseline);else model.addPrefix(row.count);}
    }
    if(frequency(row))frequencyProof(row.frequencyValidation,model);
    else {
      for(const proof of [...row.originalMembersAfterCapture,...row.originalMembersAfterCleanup])assert.equal(proof.verifiedTrue,proof.count);
      if(row.remove)assert.equal(row.prefillMembershipValidated,32*row.count);
      else equal(row.newMembershipValidation,{start:100000,count:32*row.count,verifiedTrue:32*row.count});
    }
    const after=result.setup.find(x=>x.row===row.label&&x.phase==='after');assert.ok(after);
    assert.equal(after.admittedIntervalRestored,true);assert.equal(after.frequencyBaselineRestored,true);
  }
  rows.push({label:row.label,instructions:row.instructions,heapFees:row.heapFees,
    semanticRepliesSha256:HASH(JSON.stringify(row.replies.map(({bodyCounter0,...reply})=>reply)))});
}
equal(await load(join(directory,'profiles.json')),result.profiles);
const diagnostics=[[1,'counting'],[2,'cuckoo'],[3,'binary-fuse'],[4,'bloom-128k'],[6,'bloom-512k']]
  .map(([kind,name])=>({kind,count:8,miss:50,batched:false,filtered:false,label:`${name}-scalar-8`}));
diagnostics.push({kind:1,count:8,miss:50,batched:true,filtered:false,label:'counting-batch-8'},
  {kind:3,count:8,miss:50,batched:true,filtered:false,label:'binary-fuse-batch-8'},
  {kind:0,count:1,miss:0,batched:false,filtered:false,label:'count-min-estimate-1'},
  {method:'sketch_mutate',kind:0,count:1,batched:false,remove:false,label:'count-min-add-1'});
for(let i=0;i<9;i++) {
  const savedProfile=result.profiles[i],row=diagnostics[i];assert.equal(savedProfile.label,row.label);
  const method=i===8?'sketch_mutate':'sketch_lookup';
  const off=await context.trace('reference-'+row.label,1,method,wasm);
  const on=await context.trace('profile-'+row.label,1,method,wasm,true);
  equal(profileDetails(on),savedProfile.profile);
  const delta=BigInt(on.executions[0].instructions)-BigInt(off.executions[0].instructions);
  assert.equal(delta,0n);equal(savedProfile.observerInstructionDelta,delta);
  const a={...savedProfile.measurement,bodyCounter0:savedProfile.bodyCounter0};
  const b={...savedProfile.unprofiledCompanion.measurement,bodyCounter0:savedProfile.unprofiledCompanion.bodyCounter0};
  equal(core(a),core(b));if(i===8){mutation(a,row,100000);mutation(b,row,100000);}
  else{lookup(a,row,starts[1]);lookup(b,row,starts[1]);equal(savedProfile.row,row);equal(savedProfile.start,starts[1]);}
}
assert.equal(repliesChecked,4800);equal(await load(join(directory,'lifecycle.json')),result.lifecycle);
equal(result.lifecycle.map(x=>[x.name,x.status]),[
  'same-wasm-keep-and-legitimate-overflow-full-edges','bad-contract-upgrade-rollback',
  'add-merge-counting-cuckoo-trap-rollback','committed-sketch-updates-keep-and-admitted-baseline-restore'].map(name=>[name,'PASS']));
snapshot(result.lifecycle[0].before,baseline);equal(result.lifecycle[0].edgesBefore.slice(0,3),[1n,1n,1n]);
const changed=baseline.clone();changed.addPrefix(1000);
snapshot(result.lifecycle[3].changed,changed,100032,100032);snapshot(result.lifecycle[3].restored,baseline);
const raw=await context.finish(4818,168);
await save(resolve(process.argv[4]),{status:'PASS',directory,cohort,resultSha256:HASH(resultBytes),
  auditorSha256:HASH(await readFile(fileURLToPath(import.meta.url))),commonSha256:HASH(await readFile(join(HERE,'cohort-common.mjs'))),
  artifacts,provenance,primaryRows:150,savedPrimaryRepliesReplayed:repliesChecked,profileRepliesReplayed:18,
  independentBaseline:baseline.receipt(),rows,lifecycleStages:result.lifecycle,...raw,
  limitations:['Filter false-positive checks retain the exact-hit and bounded filter-only semantics, not a claimed probabilistic guarantee.',
    'Saved admitted-membership summaries record live assertions, not every individual returned membership bit.',
    'Only retained lifecycle snapshots can be replayed offline; actual transitions/assertions execute in the pinned runner.',
    'No no-op subtraction; remaining metered work is not pure CPU.']});
console.log(JSON.stringify({status:'PASS',suite:'sketches',replies:repliesChecked,executions:raw.completeCommittedExecutions,traces:raw.traceCount}));
