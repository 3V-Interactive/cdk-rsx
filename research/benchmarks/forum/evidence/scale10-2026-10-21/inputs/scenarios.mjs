import assert from 'node:assert/strict';
import {performance} from 'node:perf_hooks';
import {traceCall} from './measurement/client.mjs';
import {ok,hash,userPrincipal,sampleIds,controller,anon} from './conformance.mjs';
export async function benchmark(session,id,as,c,{samples=64,progress=()=>{},save=async()=>{}}={}) {
 const phases=[];let phaseIndex=0;
 const moderator=as(userPrincipal(1n));
 const users=sampleIds(c.users,samples,37n), topics=sampleIds(c.topics,samples,71n), posts=sampleIds(c.posts,samples,113n);
 async function phase(name,method,kind,invoke,n=samples) {
  await as(controller).noop(); // one untimed loading call before the sequence
  const wall=[],responses=[];
  const measurement=await traceCall(session,{canisterId:id,label:name,expectedCalls:n,invoke:async()=>{
   for(let i=0;i<n;i++){const start=performance.now();const value=await invoke(i);wall.push(performance.now()-start);responses.push(value)}
   return hash(responses);
  }});
  const group=measurement.summary.groups[kind];
  assert.equal(measurement.summary.observedExecutions,n,`${name}: query cache or unexpected auxiliary execution`);
  assert.equal(group.executions,n,`${name}: execution kind differs`);
  assert.equal(group.aborted,0,`${name}: aborted attempt`);
  const row={name,method,kind,samples:n,instructions:group.instructions,
   meanInstructions:Number(group.instructions)/n,pageAccessInstructions:group.pageAccessInstructions,
   meanHeapPageInstructions:Number(group.pageAccessInstructions)/n,accessedHeapPages:group.accessedPages,dirtyHeapPages:group.dirtyPages,
   responseDigest:measurement.value,wallMillis:wall,trace:measurement.tracePath,
   traceComplete:measurement.summary.instructionTotalsComplete,memoryDetailsComplete:measurement.summary.memoryDetailsComplete,
   cycleDebit:measurement.metadata.cycleDebit};
  phases.push(row);await save(phases);progress({phase:++phaseIndex,name,meanInstructions:row.meanInstructions});return responses;
 }
 await phase('noop','noop','replicated',()=>as(controller).noop());
 await phase('stats-read','stats','query',i=>as(userPrincipal(users[i])).stats());
 await phase('register','register','replicated',i=>as(userPrincipal(10_000_000n+BigInt(i))).register({username:`bench_${i.toString().padStart(8,'0')}`,display_name:`Benchmark ${i}`,bio:'profile '.repeat(24)}).then(ok));
 await phase('profile-update','update_profile','replicated',i=>as(userPrincipal(users[i])).update_profile(`Updated ${users[i]}`,'new biography '.repeat(16)).then(ok));
 await phase('category-create','create_category','replicated',i=>moderator.create_category(`Bench category ${i}`,'category description '.repeat(6)).then(ok));
 await phase('topic-create','create_topic','replicated',i=>as(userPrincipal(users[i])).create_topic(1n+BigInt(i)%c.categories,`Discussion ${i} `+'T'.repeat(72),'New topic body '+'N'.repeat(512)).then(ok));
 await phase('reply','reply','replicated',i=>as(userPrincipal(users[i])).reply(topics[i],`Reply ${i}:`+'R'.repeat(512)).then(ok));
 await phase('post-edit-grow','edit_post','replicated',i=>as(userPrincipal(1n+(posts[i]-1n)%c.users)).edit_post(posts[i],`Edited ${i}:`+'E'.repeat(768)).then(ok));
 const liker=p=>as(userPrincipal(1n+((p-1n)*17n+10n)%c.users));
 await phase('like-add','set_like','replicated',i=>liker(posts[i]).set_like(posts[i],true).then(ok));
 await phase('like-idempotent','set_like','replicated',i=>liker(posts[i]).set_like(posts[i],true).then(ok));
 await phase('like-remove','set_like','replicated',i=>liker(posts[i]).set_like(posts[i],false).then(ok));
 await phase('watch-add','set_watch','replicated',i=>as(userPrincipal(users[i])).set_watch(topics[i],true).then(ok));
 await phase('read-advance','mark_read','replicated',i=>as(userPrincipal(users[i])).mark_read(topics[i],topics[i]*10n).then(ok));
 await phase('watch-remove','set_watch','replicated',i=>as(userPrincipal(users[i])).set_watch(topics[i],false).then(ok));
 await phase('topic-lock','set_locked','replicated',i=>moderator.set_locked(topics[i],true).then(ok));
 await phase('topic-unlock','set_locked','replicated',i=>moderator.set_locked(topics[i],false).then(ok));
 await phase('post-hide','set_hidden','replicated',i=>moderator.set_hidden(posts[i],true).then(ok));
 await phase('post-unhide','set_hidden','replicated',i=>moderator.set_hidden(posts[i],false).then(ok));
 const qUsers=sampleIds(c.users,samples,83n),qTopics=sampleIds(c.topics,samples,109n),qPosts=sampleIds(c.posts,samples,137n);
 await phase('user-get','get_user','query',i=>as(userPrincipal(qUsers[i])).get_user(qUsers[i]).then(ok));
 await phase('post-get','get_post','query',i=>as(userPrincipal(qUsers[i])).get_post(qPosts[i]).then(ok));
 await phase('topic-read','get_topic','query',i=>as(userPrincipal(qUsers[i])).get_topic(qTopics[i],0n,20).then(ok));
 await phase('category-feed','list_topics','query',i=>as(userPrincipal(qUsers[i])).list_topics(1n+BigInt(i)%c.categories,i===0?0n:1n+(BigInt(i)*104729n)%c.topics,20).then(ok));
 await phase('global-feed','list_topics','query',i=>as(userPrincipal(qUsers[i])).list_topics(0n,i===0?0n:1n+(BigInt(i)*104729n)%c.topics,20).then(ok));
 await phase('author-posts','list_user_posts','query',i=>as(userPrincipal(qUsers[i])).list_user_posts(qUsers[i],0n,20).then(ok));
 const dashboardN=Math.min(samples,32),dUsers=sampleIds(c.users,dashboardN,199n),dTopics=sampleIds(c.topics,20,271n);
 for(const user of dUsers)for(const topic of dTopics)ok(await as(userPrincipal(user)).set_watch(topic,true));
 await phase('dashboard','dashboard','query',i=>as(userPrincipal(dUsers[i])).dashboard().then(ok),dashboardN);
 // A real browser interaction: five ordinary actor calls, not a fused benchmark endpoint.
 const mixedWall=[], mixedN=Math.min(samples,32);
 await as(controller).noop();
 const mixed=await traceCall(session,{canisterId:id,label:'mixed-discussion',expectedCalls:mixedN*5,invoke:async()=>{
  const responses=[];
  for(let i=0;i<mixedN;i++){
   const start=performance.now(),t=1n+(BigInt(i)*104729n+389n)%c.topics,p=t*10n;
   const viewer=1n+((p-1n)*17n+20n)%c.users,a=as(userPrincipal(viewer));
   const page=ok(await a.get_topic(t,0n,20));const like=ok(await a.set_like(p,true));
   const reply=ok(await a.reply(t,'Ordinary discussion reply '+'M'.repeat(512)));
   const read=ok(await a.mark_read(t,reply.id));const post=ok(await a.get_post(reply.id));
   responses.push({page,like,reply,read,post});mixedWall.push(performance.now()-start);
  }
  return hash(responses);
 }});
 assert.equal(mixed.summary.observedExecutions,mixedN*5);
 const total=mixed.summary.groups.replicated.instructions+mixed.summary.groups.query.instructions;
 const summary={samples:mixedN,publicCalls:mixedN*5,instructions:total,meanInstructions:Number(total)/mixedN,
  meanInstructionsPerPublicCall:Number(total)/(mixedN*5),responseDigest:mixed.value,wallMillis:mixedWall,trace:mixed.tracePath,
  groups:mixed.summary.groups,traceComplete:mixed.summary.instructionTotalsComplete};
 return {phases,mixed:summary,finalStats:await as(anon).stats()};
}
