import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {World,OPS,request,optional,unwrap,makeRow,rowDigest,bytesDigest,integer,text,START,MASK,summary,target} from './oracle.mjs';
import {calibrate,capabilities,verify,assertPreserved,payload} from './calibration.mjs';
import {assertPair} from './run.mjs';
const config={tables:10,indexes:8,relations:true,repeated:false,engine:'nyxus'};
function info(c,version=1,extra=0,full=true){return{tables:c.tables,base_indexes:c.indexes,foreign_indexes:Array.from({length:c.tables},(_,t)=>target(t,c)).filter(Boolean).length,
  repeated:c.repeated,engine:c.engine,version,...(full?{public_methods:7+extra,named_dtos:8+extra*2,extra_methods:extra}:{})};}
function iface(extra=0,full=true,definitions=(full?8:7)+extra*2){return{methods:['info','get','page','score','inspect','run',...(full?['indexes']:[]),...Array.from({length:extra},(_,i)=>`api_${String(i).padStart(3,'0')}`)].map(name=>({name})),
  types:Object.fromEntries(Array.from({length:definitions},(_,i)=>[`Type${i}`,{}]))};}
function fakeApp(world){return{info:async()=>info(world.config,world.version),get:async(t,id)=>optional(world.rows(t).has(id)?summary(world.rows(t).get(id),t,world.config,world.version):null),
  page:async(t,after,limit)=>world.primary(t).filter(r=>unwrap(after)===null||r.id>unwrap(after)).slice(0,limit),
  score:async(t,after,limit)=>world.score(t).filter(r=>{const cursor=unwrap(after);return cursor===null||r.score<cursor[0]||r.score===cursor[0]&&r.id>cursor[1];}).slice(0,limit),
  indexes:async t=>world.indexes(t),inspect:async()=>world.inspect()};}
// Mutation transport uses a separately held model, so driver/order/cursor errors
// are detectable independently of its expected-state instance.
async function scenario({full=true,extra=0,upgrade=true,c=config}={}){const actual=new World(c),app=fakeApp(actual),calls=[];let upgrades=0;
  const result=await calibrate({app,info:info(c,1,extra,full),iface:iface(extra,full),configuration:{engine:c.engine,tables:c.tables,ordinaryIndexesPerTable:c.indexes,
      relationships:c.relations?'on':'off',rowShapes:c.repeated?'repeated':'varied'},population:3,
    invoke:async(req,meta)=>{calls.push(meta);const r=actual.apply(req);return{code:r.code,count:r.count};},
    invokeQuery:async(name,[req])=>({method:Number(name.slice(4)),row:await app.get(req.table,req.key),payload:req.payload}),
    upgrade:upgrade?async()=>{upgrades++;actual.migrate();return{app,info:info(c,2,extra,full),iface:iface(extra,full)};}:null});
  return{result,actual,upgrades,calls};}

test('canonical fixed-width keys include signed extrema and u32 Text length',()=>{
  assert.equal(integer(-1n,64).toString('hex'),'ff'.repeat(8));
  assert.equal(integer((1n<<127n)+9n,128).toString('hex'),'09000000000000000000000000000080');
  assert.equal(text('r0000001',8).toString('hex'),'080000007230303030303031');
  assert.throws(()=>text('abcdefghx',8));assert.equal(bytesDigest([Buffer.from([0,1,255])]),(((START*0x100000001b3n)*0x100000001b3n+1n)*0x100000001b3n+255n)&MASK);
});
test('all six record families have distinct full-field digests and portable names',()=>{
  const digests=new Set();for(let table=0;table<6;table++){const row=makeRow(table,1n,{seed:17n,score:999n,parent:null},config);
    assert.equal(row.name,'r0000011');digests.add(rowDigest(row,table,config));}
  assert.equal(digests.size,6);const row=makeRow(3,1n,{seed:17n,score:999n,parent:null},config),old=rowDigest(row,3,config);
  row.memo='actual edited memo';assert.notEqual(rowDigest(row,3,config),old);
});
test('descending ties, sparse and reverse indexes preserve exact ordering/counts',()=>{
  const w=new World(config);for(const[id,seed]of[[3n,3n],[1n,1n],[2n,2n]])assert.equal(w.apply(request(OPS.INSERT,0,id,{seed,score:9n})).code,0);
  assert.deepEqual(w.score(0).map(r=>r.id),[1n,2n,3n]);assert.equal(w.indexes(0)[4].entries,2n);assert.equal(w.indexes(0)[8].entries,0n);
  w.apply(request(OPS.INSERT,1,8n,{seed:8n,score:2n,parent:optional(2n)},{parent_mode:1}));assert.equal(w.indexes(1)[8].entries,1n);
});
test('prefix batches retain only successful rows and refused writes preserve state',()=>{
  const w=new World(config);w.apply(request(OPS.INSERT,0,3n,{seed:99n}));const r=w.apply(request(OPS.BATCH,0,1n,{seed:1n},{count:5}));
  assert.deepEqual([r.code,r.count],[1,2n]);assert.deepEqual([...w.rows(0).keys()].sort(),[1n,2n,3n]);
  const before=w.inspect();assert.equal(w.apply(request(OPS.INSERT,0,4n,{seed:1n})).code,4);assert.deepEqual(w.inspect(),before);
});
test('migration copies edited fields and appends revision to the actual old digest',()=>{
  const w=new World(config);const row=makeRow(0,1n,{seed:17n,score:12345n,parent:null},config);row.country=97;row.amount=98765n;row.state=6;w.rows(0).set(1n,row);
  const before=[{table:0,rows:w.primary(0)}],old=before[0].rows[0].digest;w.migrate();const after=[{table:0,rows:w.primary(0)}];
  assertPreserved(before,after);assert.equal(after[0].rows[0].digest,bytesDigest([integer(2n,64)],old));assert.equal(w.rows(0).get(1n).amount,98765n);
});
test('complete calibration exercises every table, policy, budget and API shape then one upgrade',async()=>{
  const{result,actual,upgrades,calls}=await scenario({extra:10});assert.equal(upgrades,1);assert.equal(result.coverage,'FULL');
  assert.ok(result.checks.filter(c=>c.status==='PASS').length>=7);assert.equal(actual.version,2);assert.ok(actual.tables.every(t=>t.size===3));
  assert.equal(calls.filter(c=>c.label.startsWith('seed')).length,10);assert.ok(calls.some(c=>c.label.endsWith('edge-budget')));
  assert.ok(calls.some(c=>c.label.includes('g8.cascade')));assert.equal(new Set(Array.from({length:10},(_,id)=>id%6)).size,6);
  for(let id=0;id<6;id++)assert.ok(payload(id));
});
test('capacity fixture never claims public index or migration checks',async()=>{
  const{result,upgrades}=await scenario({full:false,upgrade:true});assert.equal(upgrades,0);assert.equal(result.coverage,'CAPACITY_V1_ONLY');
  assert.equal(result.checks.find(c=>c.name==='all-ordinary-and-reverse-index-digests').status,'NOT_AVAILABLE');
  assert.equal(result.checks.find(c=>c.name==='single-keep-upgrade-actual-field-preservation').status,'NOT_AVAILABLE');
});
test('zero-index, repeated and empty controls keep capability claims honest',async()=>{
  const a=await scenario({c:{...config,tables:1,indexes:0,relations:false,repeated:true},upgrade:false});assert.equal(a.result.coverage,'V1_ONLY');
  const b=await scenario({c:{...config,tables:0,indexes:0,relations:false},upgrade:false});assert.equal(b.result.coverage,'EMPTY_INTERCEPT_ONLY');assert.equal(b.result.completedCalls,1);
});
test('public capabilities and paired upgrade identity reject mismatches',()=>{
  assert.throws(()=>capabilities(iface(10),info(config,1,0)),/strictly equal/);
  const facts={format:'context',target:'target',compiler:'compiler',tooling:'tooling',rustflags:['same'],packages:[{name:'ashroot-scale-canister',version:'0.1.0',features:['default','tables10']},{name:'sdk',version:'1',features:[]}]};
  const base={target:'wasm64-unknown-unknown',toolchain:'pinned',compiler_path:'/compiler',host:'native',rustflags:['same'],profile:{opt:3},compatibility:{status:'approved',context:'v1-context',context_inputs:facts}};
  const source={package:'ashroot-scale-canister',canonicalBuild:base,features:['default','tables10']},target={package:'ashroot-scale-canister',canonicalBuild:structuredClone(base),features:['default','tables10','v2']};
  target.canonicalBuild.compatibility.context='v2-context';target.canonicalBuild.compatibility.context_inputs.packages[0].features.push('v2');
  const paired=assertPair(source,target);assert.equal(paired.sourceContext,'v1-context');assert.equal(paired.targetContext,'v2-context');assert.deepEqual(paired.explicitAllowedDiff.addedFeatures,['v2']);
  target.canonicalBuild.compatibility.context_inputs.packages[1].features.push('unexpected-sdk-feature');assert.throws(()=>assertPair(source,target),/beyond declared application/);
});
test('metadata deduplication leaves declared DTOs and method coverage unchanged',()=>{
  const current=iface(100,true,21);current.methods.push({name:'set_dispatch_paused',mode:'update'});
  const cap=capabilities(current,info(config,1,100));
  assert.equal(cap.methods,107);assert.equal(cap.publishedMethods,108);assert.equal(cap.declaredRustDtos,208);assert.equal(cap.publishedWireDefinitions,21);
  assert.throws(()=>capabilities(iface(100,true,20),{...info(config,1,100),named_dtos:20}));
  const old=capabilities(iface(0,false),info(config,1,0,false));
  assert.equal(old.declaredRustDtos,null);assert.equal(old.publishedWireDefinitions,7);
});
test('verification catches independently corrupted primary and derived-index evidence',async()=>{
  const w=new World(config);w.apply(request(OPS.INSERT,0,1n,{seed:1n,score:3n}));const app=fakeApp(w);
  app.indexes=async table=>w.indexes(table).map((e,i)=>i?e:{...e,digest:e.digest+1n});
  await assert.rejects(verify(app,w,{hasIndexes:true,label:'corrupt',tables:[0]}),/ordinary\/reverse indexes/);
});

test('independent JS field digests match the standalone Rust Key encoder for all families',async()=>{
  const evidence=JSON.parse(await readFile(new URL('./key-vectors.json',import.meta.url),'utf8'));
  const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
  assert.equal(hash(await readFile(new URL('./host-key-vectors.rs',import.meta.url))),evidence.probeSha256);
  assert.equal(hash(await readFile(new URL('../../cdk-rsx/crates/cdk-rsx-ashroot/src/key.rs',import.meta.url))),evidence.keySourceSha256);
  for(const vector of evidence.vectors){const row=makeRow(vector.family,1n,{seed:17n,score:999n,parent:optional(vector.parent===null?null:BigInt(vector.parent))},config);
    assert.equal(rowDigest(row,vector.family,config),BigInt(vector.digest),`Rust Key field digest family ${vector.family} parent ${vector.parent}`);}
});
