import assert from 'node:assert/strict';

export const SUITE = 'c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf';
export const SUITE_NAME = 'portable-gc-gate-only-v1';
export const GAME_PROFILES=['game-prg-chacha8-v1','game-prg-chacha12-v1','control-prg-chacha20-v1'];
export const AES32_PROFILE='rustcrypto-aes128-fixslice32-v1';
export function rowProfile(row) {
  if (row.profile_id) return {suite_id:null,suite_name:null,profile_id:row.profile_id,gc_suite_compatible:false,
    profile_scope:row.scenario==='application-prg'?'Separate application PRG and nonce/key context; not the frozen GC BLAKE3 randomness contract.':'General-key AES primitive backend, separate from the frozen GC construction.'};
  return {suite_id:SUITE,suite_name:SUITE_NAME,profile_id:SUITE,gc_suite_compatible:true,
    profile_scope:'Frozen BLAKE3 GC function contract; no OT or full private protocol.'};
}
export const REQUIRED_FIELDS = ['suite_id','source_commit','artifact_hash','runtime','meter_unit',
  'build_profile','scenario','benchmark','party','stage','query_count','logical_ot_count',
  'generated_ot_count','check_ot_count','base_ot_count','raw_cost','harness_cost','adjusted_cost',
  'cost_per_query','sent_payload_bytes','received_payload_bytes','sent_framing_bytes',
  'received_framing_bytes','rounds','wasm_pages','peak_heap_bytes','sample_count',
  'wall_time_median_ns','wall_time_p95_ns'];
const primitive = ['xor','gf-double','aes-setup','aes-block','gate-hash','and-garble','and-evaluate',
  'prg-init','prg-session-init','prg-session-stream','prg-secret32'];
export function xofCohorts(cases) {
  const cohorts=[];let cohort=[],bytes=0;
  for (let index=0;index<cases.length;index++) {
    const record=cases[index];assert.ok(record.output_len>=0&&record.output_len<=4097);
    if (cohort.length===64||bytes+record.output_len>24*1024) {
      cohorts.push(cohort);cohort=[];bytes=0;
    }
    cohort.push({index,record});bytes+=record.output_len;
  }
  if (cohort.length) cohorts.push(cohort);
  return cohorts;
}
export function secretBatchCohorts(cases) {
  const cohorts=[];let cohort=[],bytes=0;
  for (let index=0;index<cases.length;index++) {
    const record=cases[index];assert.ok(Number.isInteger(record.count)&&record.count>=0&&record.count<=128);
    const outputBytes=record.count*32;
    if (cohort.length===64||bytes+outputBytes>24*1024) {
      cohorts.push(cohort);cohort=[];bytes=0;
    }
    cohort.push({index,record});bytes+=outputBytes;
  }
  if (cohort.length) cohorts.push(cohort);
  return cohorts;
}
export function matrix() {
  return [
    ...primitive.flatMap(case_id => [1,100,1000].map(batch => ({case_id,batch,prg_bytes:0,
      party: case_id === 'and-garble' ? 'Alice' : case_id === 'and-evaluate' ? 'Bob' : 'local',
      stage:case_id,scenario:'primitive'}))),
    ...[16,128,1024,65536,1048576].map(prg_bytes => ({case_id:'prg-fill',batch:1,prg_bytes,
      party:'local',stage:'prg-stream-fill',scenario:'primitive'})),
    ...['garble','evaluate'].flatMap(stage => [1,10,100,1000].map(batch => ({
      case_id:`eq8-${stage}-gate-only`,batch,prg_bytes:0,party:stage === 'garble' ? 'Alice' : 'Bob',
      stage:`${stage}-cached-aes`,scenario:'equality8-gate-only'}))),
    ...GAME_PROFILES.flatMap(profile_id=>[
      ...[1,100,1000].map(batch=>({case_id:`${profile_id}.secret32`,profile_id,batch,prg_bytes:0,
        party:'local',stage:'shared-session-stream-and-fill32',scenario:'application-prg'})),
      ...[16,128,1024,65536,1048576].map(prg_bytes=>({case_id:`${profile_id}.fill`,profile_id,batch:1,prg_bytes,
        party:'local',stage:'prepared-stream-fill',scenario:'application-prg'})),
    ]),
    ...[['aes32-block',1],['aes32-pair',2],['aes32-four',4]].flatMap(([case_id,blocks_per_invocation])=>
      [1,100,1000].map(batch=>({case_id,profile_id:AES32_PROFILE,blocks_per_invocation,batch,prg_bytes:0,
        party:'local',stage:'cached-general-key-encryption',scenario:'aes128-general-key'}))),
    // Append these nine populations; previous labels g000..g078 stay fixed.
    ...GAME_PROFILES.flatMap(profile_id=>[1,100,1000].map(batch=>({
      case_id:`${profile_id}.batch-secret32`,profile_id,batch,prg_bytes:0,
      party:'local',stage:'shared-session-one-batch-call-fill-secrets32',scenario:'application-prg'}))),
    // Frozen BLAKE3 GC profile; retain all previous labels g000..g087.
    ...[1,100,1000].map(batch=>({case_id:'prg-batch-secret32',batch,prg_bytes:0,
      party:'local',stage:'shared-session-one-batch-call-fill-secrets32',scenario:'primitive'})),
  ].map((row,i) => ({...row,label:`g${String(i).padStart(3,'0')}`}));
}
export function blockedRows() {
  const rows = [];
  for (const party of ['Alice','Bob']) {
    for (const scenario of ['cold','warm']) rows.push({benchmark:'base-ot',party,
      stage:'base-ot',scenario,query_count:null,logical_ot_count:null});
    for (const count of [8,80,800,8000]) for (const scenario of ['cold','warm','preprocessed']) {
      rows.push({benchmark:'chosen-ot',party,stage:'chosen-ot',scenario,
        query_count:count/8,logical_ot_count:count});
      rows.push({benchmark:'equality8-full-protocol',party,stage:'full-protocol',scenario,
        query_count:count/8,logical_ot_count:count});
    }
  }
  return rows;
}
export function options(argv) {
  const out = {samples:2,seed:'1'};
  for (let i=0;i<argv.length;i++) {
    const key = argv[i];
    assert.ok(key.startsWith('--'), `Unexpected argument ${key}`);
    const name = key.slice(2);
    assert.ok(['help','dry-run','correctness-only','instrumented','artifact','out','pocket-ic','reference','reference-receipt','samples','seed','cases','profile-case'].includes(name), `Unknown option ${key}`);
    if (['help','dry-run','correctness-only','instrumented'].includes(name)) out[name]=true;
    else {assert.ok(i+1<argv.length, `Missing value for ${key}`);out[name]=argv[++i];}
  }
  out.samples=Number(out.samples);
  assert.ok([2,3].includes(out.samples), '--samples must be2 or3');
  assert.match(out.seed,/^\d+$/);assert.ok(BigInt(out.seed)<=0xffffffffffffffffn);
  assert.ok(!out.instrumented||out['correctness-only'],'--instrumented requires --correctness-only');
  return out;
}
export function selectedRows(opt) {
  const all=matrix();
  if (!opt.cases) return all;
  const selected=new Set(opt.cases.split(','));
  for (const name of selected) assert.ok(all.some(row=>row.case_id===name),`Unknown case ${name}`);
  return all.filter(row=>selected.has(row.case_id));
}
export const median = values => {
  if (!values.length) return null;
  const ordered=values.map(BigInt).sort((a,b)=>a<b?-1:a>b?1:0),m=Math.floor(ordered.length/2);
  return (ordered.length%2 ? ordered[m] : (ordered[m-1]+ordered[m])/2n).toString();
};
export const p95 = values => {
  if (!values.length) return null;
  const ordered=values.map(BigInt).sort((a,b)=>a<b?-1:a>b?1:0);
  return ordered[Math.ceil(ordered.length*0.95)-1].toString();
};
export function csv(rows) {
  const keys=[...new Set([...REQUIRED_FIELDS,...rows.flatMap(Object.keys)])];
  const cell=value=>{
    if (value===null || value===undefined) return '';
    const text=typeof value==='object'?JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v):String(value);
    return /[",\n]/.test(text)?`"${text.replaceAll('"','""')}"`:text;
  };
  return keys.map(cell).join(',')+'\n'+rows.map(row=>keys.map(key=>cell(row[key])).join(',')).join('\n')+'\n';
}
