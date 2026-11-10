import assert from 'node:assert/strict';

export const PROGRAMS=['los0','los4','los16','los64','equality8','selector256','proximity1','proximity2','proximity4'];
export const PROXIMITY_PROGRAMS=['proximity1','proximity2','proximity4','equality8'];
export const STAGES=['randomness','garble','evaluate','serialize','parse'];
export const median=values=>{
  if (!values.length) return null;
  const a=values.map(BigInt).sort((x,y)=>x<y?-1:x>y?1:0),m=Math.floor(a.length/2);
  return (a.length%2?a[m]:(a[m-1]+a[m])/2n).toString();
};
export function matrix(batches=[1,10,100]) {
  return PROGRAMS.flatMap((program,program_id)=>STAGES.flatMap((stage,stage_id)=>batches.map(batch=>({
    program,program_id,stage,stage_id,batch,case_id:`${program}.${stage}`,
    party:stage==='evaluate'?'Bob':stage==='randomness'||stage==='garble'?'Alice':'local',
    scenario:program==='selector256'?'synthetic-selector-comparator':program==='equality8'?'same-runtime-equality-comparator':program.startsWith('proximity')?'private-proximity-circuit-only':'private-los-circuit-only',
    label:`${program}-${stage}-n${batch}`,
  }))));
}
export function options(argv) {
  const opt={samples:2,seed:'1',batches:'1,10,100'};
  const flags=['help','dry-run','correctness-only','instrumented'];
  const values=['artifact','out','pocket-ic','reference','reference-receipt','samples','seed','batches','cases'];
  for (let i=0;i<argv.length;i++) {
    const key=argv[i];assert.ok(key.startsWith('--'),`Unexpected ${key}`);
    const name=key.slice(2);assert.ok([...flags,...values].includes(name),`Unknown ${key}`);
    if (flags.includes(name)) opt[name]=true;
    else {assert.ok(i+1<argv.length,`Missing ${key} value`);opt[name]=argv[++i];}
  }
  opt.samples=Number(opt.samples);assert.ok([1,2,3].includes(opt.samples));
  assert.match(opt.seed,/^\d+$/);assert.ok(BigInt(opt.seed)<=0xffffffffffffffffn);
  opt.batches=opt.batches.split(',').map(Number);
  assert.ok(opt.batches.length&&opt.batches.every(n=>[1,10,100,1000].includes(n)));
  assert.equal(new Set(opt.batches).size,opt.batches.length);
  assert.ok(!opt.instrumented||opt['correctness-only'],'Instrumented artifacts are correctness-only');
  return opt;
}
export function selectedRows(opt) {
  const all=matrix(opt.batches);
  if (!opt.cases) return all;
  const selected=new Set(opt.cases.split(','));
  for (const id of selected) assert.ok(all.some(row=>row.case_id===id),`Unknown case ${id}`);
  return all.filter(row=>selected.has(row.case_id));
}
export function blockedRows(catalog,batches) {
  return catalog.flatMap(program=>batches.flatMap(batch=>['Alice','Bob'].map(party=>({
    program:program.name,benchmark:'actual-ic-chosen-ot-and-full-protocol',party,stage:'full-protocol',
    query_count:batch,declared_bob_bits:program.bob_bits,
    logical_ot_count:program.live_bob_bits*batch,generated_ot_count:null,check_ot_count:null,base_ot_count:null,
    actual_ot_cost:null,raw_cost:null,whole_message_cost:null,sent_payload_bytes:null,received_payload_bytes:null,
    rounds:null,sample_count:0,status:'BLOCKED',
    blocked_reason:'Actual IC OT is unavailable. Local fixture label selection is not OT; no private protocol is measured.',
  }))));
}
export function csv(rows) {
  const keys=[...new Set(rows.flatMap(Object.keys))];
  const cell=value=>{
    if (value===null||value===undefined) return '';
    const s=typeof value==='object'?JSON.stringify(value,(_,v)=>typeof v==='bigint'?v.toString():v):String(value);
    return /[",\n]/.test(s)?`"${s.replaceAll('"','""')}"`:s;
  };
  return keys.map(cell).join(',')+'\n'+rows.map(row=>keys.map(key=>cell(row[key])).join(',')).join('\n')+'\n';
}
