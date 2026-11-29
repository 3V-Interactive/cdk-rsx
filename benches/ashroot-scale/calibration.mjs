// Capability-aware logical checks; transport and trace ownership stay in run.mjs.
import assert from 'node:assert/strict';
import {World,OPS,optional,unwrap,request,summary,target,bytesDigest,integer} from './oracle.mjs';

export function capabilities(iface,info){const workload=iface.methods.filter(m=>m.name!=='set_dispatch_paused'),names=new Set(workload.map(m=>m.name));
  for(const name of['info','get','page','score','inspect','run'])assert.ok(names.has(name),`Missing ${name}`);
  const full=names.has('indexes'),extra=workload.filter(m=>/^api_\d{3}$/.test(m.name)).length;
  assert.ok([0,10,100].includes(extra));assert.equal(workload.length,(full?7:6)+extra);
  for(let id=0;id<extra;id++)assert.ok(names.has(`api_${String(id).padStart(3,'0')}`));
  if(full){assert.equal(info.public_methods,7+extra);assert.equal(info.named_dtos,8+extra*2);assert.equal(info.extra_methods,extra);}
  else assert.equal(extra,0,'Capacity-only fixture has no protocol-size axis');
  return{generation:full?'schema-api-v2':'capacity-v1',indexes:full,upgrade:full,extraMethods:extra,
    methods:workload.length,publishedMethods:iface.methods.length,declaredRustDtos:full?info.named_dtos:null,publishedWireDefinitions:Object.keys(iface.types).length};}
export function configFrom(info,configuration){const config={tables:Number(info.tables),indexes:Number(info.base_indexes),repeated:info.repeated,
  relations:configuration.relationships==='on',engine:configuration.engine};
  assert.equal(config.tables,configuration.tables);assert.equal(config.indexes,configuration.ordinaryIndexesPerTable);
  assert.equal(config.repeated,configuration.rowShapes==='repeated');assert.equal(info.engine,config.engine);
  const foreign=Array.from({length:config.tables},(_,t)=>target(t,config)).filter(Boolean).length;
  assert.equal(info.foreign_indexes,foreign);return config;}
export async function verify(app,world,{hasIndexes,label,tables=world.tables.map((_,t)=>t)}){
  const primary=[];for(const table of tables){const expected=world.primary(table),rows=[];let after=null;
    for(;;){const page=await app.page(table,optional(after),100);assert.ok(page.length<=100,`${label}: page bound`);
      if(!page.length)break;for(const row of page){assert.ok(after===null||row.id>after,`${label}: primary cursor`);after=row.id;}
      rows.push(...page);assert.ok(rows.length<=expected.length,`${label}: unbounded primary pagination`);}
    assert.deepEqual(rows,expected,`${label}: table ${table} full primary records/digests`);primary.push({table,rows});
    for(const row of[rows[0],rows.at(-1)].filter(Boolean))assert.deepEqual(await app.get(table,row.id),optional(row),`${label}: point read ${table}:${row.id}`);
    if(world.config.indexes){const expectedScore=world.score(table);let score=[],cursor=null;
      for(;;){const page=await app.score(table,optional(cursor),100);assert.ok(page.length<=100);
        if(!page.length)break;const tail=page.at(-1);assert.notDeepEqual([tail.score,tail.id],cursor);cursor=[tail.score,tail.id];score.push(...page);
        assert.ok(score.length<=expectedScore.length,`${label}: unbounded score pagination`);}
      assert.deepEqual(score,expectedScore,`${label}: ordered score index ${table}`);}
    if(hasIndexes)assert.deepEqual(await app.indexes(table),world.indexes(table),`${label}: all ordinary/reverse indexes ${table}`);}
  assert.deepEqual(await app.inspect(),world.inspect(),`${label}: complete table counts, policies and field digests`);return primary;}
export function payload(id){const max=(1n<<64n)-1n;switch(id%6){case 0:return[max,true];
  case 1:return[`payload/${id}`,optional(max)];case 2:return[[id,9n],[77,max]];
  case 3:return[optional(`payload/${id}`),[(1n<<128n)-1n,-9n]];
  case 4:return[[255,65535],[0xffffffff,[max,true]]];case 5:return[[[7n,'nested']],optional([77n,max])];}}
export async function publicCalls(app,world,cap,invokeQuery){if(!cap.extraMethods||!world.config.tables)return{methods:0,payloadFamilies:0};
  for(let id=0;id<cap.extraMethods;id++){const name=`api_${String(id).padStart(3,'0')}`,table=id%world.config.tables,input={table,key:1n,payload:payload(id)};
    const response=await invokeQuery(name,[input],{label:`api${world.version}.${id}`,work:{pointReads:1}});
    assert.deepEqual(response,{method:id,row:optional(summary(world.rows(table).get(1n),table,world.config,world.version)),payload:input.payload},name);}
  return{methods:cap.extraMethods,payloadFamilies:6};}
export function assertPreserved(before,after){assert.equal(after.length,before.length);
  for(let table=0;table<before.length;table++){assert.equal(after[table].table,before[table].table);
    assert.equal(after[table].rows.length,before[table].rows.length);for(let i=0;i<before[table].rows.length;i++){
      const old=before[table].rows[i],next=after[table].rows[i],expected={...old};if(table===0){expected.revision=2n;expected.digest=bytesDigest([integer(2n,64)],old.digest);}
      assert.deepEqual(next,expected,`KEEP actual stored fields ${table}:${old.id}`);}}}
export async function calibrate({app,info,iface,configuration,invoke,invokeQuery,upgrade,population=100,onPhase=async()=>{}}){
  assert.ok(Number.isInteger(population)&&population>=1&&population<=4090,'Population must leave room below the fixture inspection bound');
  const cap=capabilities(iface,info),config=configFrom(info,configuration),world=new World(config,1),checks=[];
  assert.equal(info.version,1);let completedCalls=0;
  const execute=async(req,label)=>{const expected=world.apply(req),actual=await invoke(req,{label,expected:{code:expected.code,count:expected.count},work:expected.work});
    assert.equal(actual.code,expected.code,`${label}: business result`);assert.equal(actual.count,expected.count,`${label}: completed rows`);completedCalls++;return expected;};
  const inspect=async(label,tables)=>verify(app,world,{hasIndexes:cap.indexes,label,tables});
  if(!config.tables){await execute(request(OPS.EMPTY,0,0n),'empty-intercept');await inspect('empty');
    return{capabilities:cap,coverage:'EMPTY_INTERCEPT_ONLY',checks:[{name:'empty',status:'PASS'}],completedCalls,population,world};}
  for(let table=0;table<config.tables;table++)for(let start=1;start<=population;start+=100){const count=Math.min(100,population-start+1),relation=target(table,config);
    const linked=relation!==null&&table%4!==0,seed=BigInt(table*4096+start);
    await execute(request(OPS.BATCH,table,BigInt(start),{seed,score:500_000n+seed},{count,parent_mode:linked?2:0}),`seed.t${table}.k${start}`);}
  await inspect('seeded');checks.push({name:'all-selected-tables-seeded-and-read',status:'PASS',tables:config.tables,rows:config.tables*population});await onPhase('seeded',world);
  for(let table=0;table<config.tables;table++){const key=BigInt(Math.min(50,population)),old=world.rows(table).get(key),input={seed:1_000_000n+BigInt(table),score:9_000_000n+BigInt(table),parent:optional(old.parent)};
    await execute(request(OPS.REPLACE,table,key,input,{parent_mode:1}),`crud.t${table}.replace`);
    await execute(request(OPS.INSERT,table,key,{seed:3_333_333n,score:0n} ),`crud.t${table}.duplicate`);
    if(config.indexes)await execute(request(OPS.INSERT,table,10_002n,input,{parent_mode:1}),`crud.t${table}.unique`);
    await execute(request(OPS.UPSERT,table,10_001n,{seed:2_000_000n+BigInt(table),score:100n}),`crud.t${table}.upsert-new`);
    await execute(request(OPS.UPSERT,table,10_001n,{seed:2_100_000n+BigInt(table),score:110n}),`crud.t${table}.upsert-existing`);
    await execute(request(OPS.REMOVE,table,10_001n),`crud.t${table}.remove`);}
  await execute(request(OPS.INSERT,0,20_002n,{seed:3_000_000n,score:3n}),'prefix.existing');
  await execute(request(OPS.BATCH,0,20_000n,{seed:3_100_000n,score:77n},{count:5}),'prefix.partial');
  await inspect('prefix',[0]);for(const key of[20_000n,20_001n,20_002n])await execute(request(OPS.REMOVE,0,key),`prefix.cleanup.${key}`);
  await execute(request(OPS.BATCH,0,30_000n,{seed:3_200_000n},{count:129}),'admission.batch');
  await execute(request(OPS.REPLACE,0,30_000n,{seed:3_200_000n}),'missing.replace');
  await inspect('crud');checks.push({name:'all-table-crud-unique-prefix-admission',status:'PASS',tables:config.tables});
  async function relationships(version){if(!config.relations||config.tables<2)return{status:'NOT_APPLICABLE',reason:'No declared relation in this cell'};
    const last=(config.tables-2)-(config.tables-2)%4;
    const groups=[...new Set([0,4,8,last])].filter(parent=>parent+1<config.tables).sort((a,b)=>a-b);
    for(const parent of groups){const key=40_000n+BigInt(parent),ids=[];
      for(let table=parent;table<Math.min(parent+4,config.tables);table++){ids.push(table);await execute(request(OPS.INSERT,table,key,
        {seed:4_000_000n+BigInt(table),score:700n+BigInt(table),parent:table===parent?null:optional(key)},{parent_mode:1}),`relations.v${version}.g${parent}.insert${table}`);}
      if(version===1&&parent+2<config.tables){await execute(request(OPS.REMOVE,parent,key),`relations.v1.g${parent}.restricted`);
        await inspect(`restricted.g${parent}`,ids);await execute(request(OPS.REMOVE,parent+2,key),`relations.v1.g${parent}.remove-restrict`);}
      if(version===1){await execute(request(OPS.PARENT,parent+1,key,{parent:optional(999_999_999n)}),`relations.v1.g${parent}.missing-parent`);
        await execute(request(OPS.PARENT,parent+1,key,{parent:optional(0n)}),`relations.v1.g${parent}.invalid-parent`);
        await execute(request(OPS.PARENT,parent,key,{parent:optional(key)}),`relations.v1.g${parent}.cycle`);
        await execute(request(OPS.REMOVE,parent,key,{}, {row_limit:1}),`relations.v1.g${parent}.row-budget`);
        await execute(request(OPS.REMOVE,parent,key,{}, {edge_limit:0}),`relations.v1.g${parent}.edge-budget`);
        await inspect(`bounded.g${parent}`,ids);}
      await execute(request(OPS.REMOVE,parent,key),`relations.v${version}.g${parent}.cascade`);
      await inspect(`cascade.v${version}.g${parent}`,ids);
      if(parent+3<config.tables)await execute(request(OPS.REMOVE,parent+3,key),`relations.v${version}.g${parent}.cleanup-null`);}
    return{status:'PASS',groups,scope:'First three row-family groups plus the highest related typed position; all relations are seeded and every reverse index is verified'};}
  checks.push({name:'v1-relationships-cycle-and-budgets',...await relationships(1)});
  checks.push({name:'v1-public-api',status:cap.extraMethods?'PASS':'NOT_REQUESTED',...await publicCalls(app,world,cap,invokeQuery)});
  const before=await inspect('before-upgrade');await onPhase('before-upgrade',world);
  if(cap.upgrade&&upgrade){const next=await upgrade({world,work:{sourceRows:config.tables*population,targetRows:config.tables*population,rootUpgrades:1}});
    app=next.app;assert.equal(next.info.version,2);assert.deepEqual(capabilities(next.iface,next.info),cap);configFrom(next.info,configuration);
    world.migrate();const after=await inspect('after-upgrade');assertPreserved(before,after);checks.push({name:'single-keep-upgrade-actual-field-preservation',status:'PASS'});
    checks.push({name:'v2-changed-relationship-policy',...await relationships(2)});
    checks.push({name:'v2-public-api',status:cap.extraMethods?'PASS':'NOT_REQUESTED',...await publicCalls(app,world,cap,invokeQuery)});
    await inspect('final-v2');await onPhase('final-v2',world);
  }else checks.push({name:'single-keep-upgrade-actual-field-preservation',status:'NOT_AVAILABLE',reason:cap.upgrade?'No canonical V2 artifact supplied':'First capacity fixture has no V2 migration or public index evidence'});
  checks.push({name:'all-ordinary-and-reverse-index-digests',status:cap.indexes?'PASS':'NOT_AVAILABLE',reason:cap.indexes?undefined:'First capacity fixture has no indexes endpoint'});
  return{capabilities:cap,coverage:cap.upgrade&&upgrade?'FULL':cap.upgrade?'V1_ONLY':'CAPACITY_V1_ONLY',checks,completedCalls,population,world};}
