import assert from 'node:assert/strict';
import {performance} from 'node:perf_hooks';
import {traceCall} from './measurement/client.mjs';
import {ok,hash,userPrincipal,controller,anon} from './conformance.mjs';
import {ForumModel,selfTest} from './heavy-model.mjs';

export async function setupHeavy(as,config){
 selfTest();const model=new ForumModel(config),mod=as(userPrincipal(1n));
 for(let i=0n;i<16n;i++){
  const id=1n+(i*6151n)%config.posts,p=model.post(id),body=`Maintenance ${i}: `+'alpha βeta\t'.repeat(48)+'\nlast word';
  ok(await as(userPrincipal(p.author_id)).edit_post(id,body));p.body=body;model.sequence++;
  ok(await mod.set_hidden(id,true));p.hidden=true;model.sequence++;
 }
 for(let i=0n;i<8n;i++){const id=1n+(i*131n)%config.topics;ok(await mod.set_locked(id,true));model.topic(id).locked=true;model.sequence++}
 for(let i=0n;i<16n;i++){
  const id=2n+(i*6113n)%(config.posts-1n),p=model.post(id);if(p.hidden)continue;
  const liker=1n+((id-1n)*17n+7n)%config.users;ok(await as(userPrincipal(liker)).set_like(id,true));p.like_count++;model.sequence++;
 }
 for(let user=1n;user<=32n;user++)for(let j=0n;j<4n;j++){
  const topic=1n+(user*97n+j*173n)%config.topics,last=(topic-1n)*10n+(j%2n===0n?10n:1n),actor=as(userPrincipal(user));
  ok(await actor.set_watch(topic,true));ok(await actor.mark_read(topic,last));model.watch(user,topic,last);model.sequence+=2n;
 }
 for(let i=0n;i<8n;i++){
  const user=1n+i,topic=2n+i,body=`A real additional reply ${i}: `+'more discussion '.repeat(48);
  assert.equal(model.topic(topic).locked,false);const returned=ok(await as(userPrincipal(user)).reply(topic,body));
  assert.equal(returned.id,model.reply(user,topic,body).id);
 }
 assert.equal((await as(anon).stats()).sequence,model.sequence);
 return model;
}
export async function validateHeavy(as,model){
 const moderator=as(userPrincipal(1n));const maximum=(1n<<64n)-1n;
 for(const [method,max] of [['audit_content',4096],['reconcile_topics',128],['rollup_authors',256]]){
  assert.deepEqual(await as(anon)[method](0n,1),{Err:{Unauthorized:null}});
  assert.deepEqual(await as(userPrincipal(3n))[method](0n,1),{Err:{Unauthorized:null}});
  assert.deepEqual(await moderator[method](0n,0),{Err:{Invalid:null}});
  assert.deepEqual(await moderator[method](0n,max+1),{Err:{Limit:null}});
  assert.deepEqual(ok(await moderator[method](maximum,1)),model.expect(method,maximum,1));
  for(const [after,limit] of [[0n,3],[1n,2],[0n,3]])assert.deepEqual(ok(await moderator[method](after,limit)),model.expect(method,after,limit),`${method} conformance ${after}/${limit}`);
 }
 // Refresh actual modified state after an existing summary, then compare again.
 const p=model.post(1n);ok(await moderator.set_hidden(1n,false));p.hidden=false;model.sequence++;
 const body='changed after summary\n'+('κείμενο '.repeat(96));ok(await as(userPrincipal(p.author_id)).edit_post(1n,body));p.body=body;model.sequence++;
 for(const method of ['audit_content','reconcile_topics','rollup_authors'])assert.deepEqual(ok(await moderator[method](0n,3)),model.expect(method,0n,3),`${method} refreshed state`);
 assert.equal((await as(anon).stats()).sequence,model.sequence);
 return {passed:true,sequence:model.sequence,topicSummaryRows:model.topicSummaries.size,authorSummaryRows:model.authorSummaries.size};
}
export async function benchmarkHeavy(session,id,as,model,{samples=16,progress=()=>{},save=async()=>{}}={}){
 const moderator=as(userPrincipal(1n)),phases=[];
 for(const [name,method,kind,total,limit] of [
  ['content-audit','audit_content','query',model.posts.length,4096],
  ['topic-reconciliation','reconcile_topics','replicated',model.topics.length,128],
  ['author-rollup','rollup_authors','replicated',model.users.length,256],
 ]){
  // Keep distinct query windows even when the whole Small fixture fits in one
  // call. Repeated identical queries would measure the replica's result cache.
  const count=Math.min(limit,kind==='query'?Math.max(1,Math.floor(total/2)):total),span=Math.max(0,total-count),windows=Array.from({length:samples},(_,i)=>BigInt(Math.floor(i*span/Math.max(1,samples-1))));
  // Expected answers are computed outside every captured window.
  const expected=windows.map(after=>model.expect(method,after,count)),wall=[],responses=[];
  await as(controller).noop();
  const measured=await traceCall(session,{canisterId:id,label:name,expectedCalls:samples,invoke:async()=>{
   for(let i=0;i<samples;i++){const t=performance.now(),value=ok(await moderator[method](windows[i],count));wall.push(performance.now()-t);assert.deepEqual(value,expected[i],`${method}, window ${windows[i]}`);responses.push(value)}return hash(responses);
  }});
  const group=measured.summary.groups[kind];assert.equal(measured.summary.observedExecutions,samples);assert.equal(group.executions,samples);assert.equal(group.aborted,0);
  const work=expected.map(r=>({posts:r.scanned_posts,bytes:method==='audit_content'?r.body_bytes:r.rows.reduce((n,x)=>n+x.body_bytes,0n),summaryRows:BigInt(r.rows?.length??0)}));
  const row={name,method,kind,samples,limit:count,windows,instructions:group.instructions,meanInstructions:Number(group.instructions)/samples,
   pageAccessInstructions:group.pageAccessInstructions,meanHeapPageInstructions:Number(group.pageAccessInstructions)/samples,
   accessedHeapPages:group.accessedPages,dirtyHeapPages:group.dirtyPages,responseDigest:measured.value,
   wallMillis:wall,work,meanPosts:work.reduce((n,x)=>n+Number(x.posts),0)/samples,meanBodyBytes:work.reduce((n,x)=>n+Number(x.bytes),0)/samples,
   meanSummaryRows:work.reduce((n,x)=>n+Number(x.summaryRows),0)/samples,
   trace:measured.tracePath,traceComplete:measured.summary.instructionTotalsComplete,memoryDetailsComplete:measured.summary.memoryDetailsComplete,
   cycleDebit:measured.metadata.cycleDebit};
  phases.push(row);await save(phases);progress({phase:name,meanInstructions:row.meanInstructions,meanPosts:row.meanPosts,meanSummaryRows:row.meanSummaryRows});
 }
 const finalStats=await as(anon).stats();assert.equal(finalStats.sequence,model.sequence);
 return {phases,finalStats,summaryRows:{topics:model.topicSummaries.size,authors:model.authorSummaries.size}};
}
