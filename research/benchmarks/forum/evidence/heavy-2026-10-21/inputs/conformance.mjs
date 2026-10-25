import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {Principal} from './measurement/client.mjs';
export const SMALL={users:100n,categories:16n,topics:200n,posts:2000n,likes:6000n};
export const LARGE={users:10000n,categories:64n,topics:10000n,posts:100000n,likes:300000n};
export const PHASES=['Users','Categories','Topics','Posts','Likes'];
export function userPrincipal(id) {const b=Buffer.alloc(9);b.writeBigUInt64LE(BigInt(id));b[8]=1;return Principal.fromUint8Array(b)}
export const controller=Principal.fromUint8Array(Uint8Array.of(93,41,77,3,1));
export const anon=Principal.anonymous();
export function normalize(value) {
 if(typeof value==='bigint')return value.toString();
 if(value?.toText&&value?.toUint8Array)return value.toText();
 if(Array.isArray(value))return value.map(normalize);
 if(value instanceof Uint8Array)return Array.from(value);
 if(value&&typeof value==='object')return Object.fromEntries(Object.keys(value).sort().map(k=>[k,normalize(value[k])]));
 return value;
}
export const hash=value=>createHash('sha256').update(JSON.stringify(normalize(value))).digest('hex');
export function ok(result,label='operation') {assert.ok(Object.hasOwn(result,'Ok'),`${label}: ${JSON.stringify(normalize(result))}`);return result.Ok}
export function err(result,kind) {assert.deepEqual(normalize(result),{Err:{[kind]:null}})}
export function expectedStats(c) {return {...c,watches:0n,read_positions:0n,next_user:c.users+1n,next_category:c.categories+1n,next_topic:c.topics+1n,next_post:c.posts+1n,sequence:0n}}
const postBody=p=>`post:${p}:`+'x'.repeat(512);
const topicTitle=t=>`Topic ${t} `+'t'.repeat(64);
export function expectedUser(id,c) {id=BigInt(id);return {id,principal:userPrincipal(id),username:`user_${id.toString().padStart(8,'0')}`,display_name:`User ${id}`,bio:'b'.repeat(128),post_count:c.posts/c.users}}
export function expectedTopic(id,c) {id=BigInt(id);return {id,category_id:1n+(id-1n)%c.categories,author_id:1n+(id-1n)%c.users,title:topicTitle(id),created:id,post_count:10n,latest_post_id:id*10n,locked:false}}
export function expectedPost(id,c) {id=BigInt(id);return {id,topic_id:1n+(id-1n)/10n,author_id:1n+(id-1n)%c.users,body:postBody(id),created:id,updated:id,like_count:3n,hidden:false}}
export function sampleIds(total,n=32,salt=0n) {total=BigInt(total);return Array.from({length:n},(_,i)=>1n+(BigInt(i)*2654435761n+salt)%total)}
export async function preflightSeed(as,c) {
 const request={config:c,phase:{Users:null},start:0n,count:1};
 const a=as(controller),before=await a.stats();
 err(await as(anon).seed_batch(request),'Unauthorized');
 err(await a.seed_batch({...request,count:0}),'Invalid');
 err(await a.seed_batch({...request,count:501}),'Limit');
 err(await a.seed_batch({...request,start:1n}),'Conflict');
 err(await a.seed_batch({...request,phase:{Topics:null}}),'Conflict');
 err(await a.seed_batch({...request,config:{...c,posts:0n}}),'Invalid');
 assert.deepEqual(await a.stats(),before);
 ok(await a.seed_batch(request));
 err(await as(userPrincipal(1n)).reply(1n,'partial seed'),'NotReady');
 err(await a.seed_batch(request),'Conflict');
 err(await a.seed_batch({...request,config:{...c,users:c.users+1n},start:1n}),'Conflict');
 err(await a.seed_batch({...request,phase:{Categories:null}}),'Conflict');
 assert.equal((await a.stats()).users,1n);return 1n;
}
export async function populate(actor,c,progress=()=>{},initialUsers=0n) {
 let batches=0;
 for(const phase of PHASES) {const total=c[phase.toLowerCase()];
  for(let start=phase==='Users'?initialUsers:0n;start<total;start+=500n) {const count=Number(total-start<500n?total-start:500n);ok(await actor.seed_batch({config:c,phase:{[phase]:null},start,count}),'seed_batch');batches++;if(batches%50===0)progress({phase,start:String(start),batches})}
  progress({phase,complete:true,batches});
 }
 assert.deepEqual(await actor.stats(),expectedStats(c));return {batches,stats:await actor.stats()};
}
export async function verifyPopulation(as,c,{full=false}={}) {
 const a=as(anon);assert.deepEqual(await a.stats(),expectedStats(c));
 const users=full?Array.from({length:Number(c.users)},(_,i)=>BigInt(i+1)):sampleIds(c.users,32);
 const topics=full?Array.from({length:Number(c.topics)},(_,i)=>BigInt(i+1)):sampleIds(c.topics,32);
 const seen=[];
 for(const u of users)assert.deepEqual(normalize(ok(await a.get_user(u))),normalize(expectedUser(u,c)));
 for(const t of topics) {
  const page=ok(await a.get_topic(t,0n,20));assert.deepEqual(page.topic,expectedTopic(t,c));assert.deepEqual(page.next,[]);assert.equal(page.posts.length,10);
  for(let i=0;i<10;i++){const p=(t-1n)*10n+BigInt(i)+1n;assert.deepEqual(page.posts[i],{post:expectedPost(p,c),liked_by_me:false});seen.push(p)}
  const tiny=ok(await a.get_topic(t,0n,3));assert.equal(tiny.posts.length,3);assert.deepEqual(tiny.next,[(t-1n)*10n+3n]);
  const next=ok(await a.get_topic(t,tiny.next[0],50));assert.equal(next.posts.length,7);assert.deepEqual(next.next,[]);
 }
 for(const p of sampleIds(c.posts,16,193n)) {
  const liker=1n+((p-1n)*17n)%c.users;assert.equal(ok(await as(userPrincipal(liker)).get_post(p)).liked_by_me,true);
  const other=1n+((p-1n)*17n+10n)%c.users;assert.equal(ok(await as(userPrincipal(other)).get_post(p)).liked_by_me,false);
 }
 for(const cat of sampleIds(c.categories,8)){
  const page=ok(await a.list_topics(cat,0n,20));const expected=Array.from({length:Number(c.topics)},(_,i)=>c.topics-BigInt(i)).filter(id=>1n+(id-1n)%c.categories===cat);
  assert.deepEqual(page.items.map(t=>t.id),expected.slice(0,20));assert.deepEqual(page.next,expected.length>20?[expected[19]]:[]);
 }
 for(const u of users.slice(0,16)){
  const page=ok(await a.list_user_posts(u,0n,50));const expected=Array.from({length:Number(c.posts/c.users)},(_,i)=>c.posts-((c.posts-u)%c.users)-BigInt(i)*c.users);
  assert.deepEqual(page.items.map(v=>v.post.id),expected.slice(0,50));
 }
 return {usersChecked:users.length,topicsChecked:topics.length,postsChecked:seen.length,identityHash:hash({config:c,seen,stats:await a.stats()})};
}
export async function verifyBehavior(as,c) {
 const publicActor=as(anon), admin=as(controller), moderator=as(userPrincipal(1n)), outsider=as(userPrincipal(c.users+500n));
 let before=await publicActor.stats();
 err(await publicActor.reply(1n,'valid body'),'Unauthorized');
 err(await outsider.reply(1n,'valid body'),'Unauthorized');
 err(await as(userPrincipal(3n)).create_category('private',''), 'Unauthorized');
 err(await moderator.set_hidden(c.posts+500n,true),'NotFound');
 err(await as(userPrincipal(2n)).edit_post(1n,'not mine'),'Unauthorized');
 err(await publicActor.list_topics(0n,0n,0),'Invalid');err(await publicActor.get_topic(1n,0n,51),'Limit');
 err(await publicActor.list_user_posts(c.users+1n,0n,20),'NotFound');
 assert.deepEqual(ok(await publicActor.list_topics(0n,1n,50)),{items:[],next:[]});
 assert.equal(ok(await publicActor.get_topic(1n,18446744073709551615n,20)).posts.length,0);
 assert.deepEqual(await publicActor.stats(),before,'rejections and reads must not mutate');
 const profile={username:'new_member',display_name:'New Member',bio:'A real community member'};
 const user=ok(await outsider.register(profile));assert.equal(user.id,c.users+1n);assert.equal(user.post_count,0n);
 err(await outsider.register(profile),'Conflict');
 const updated=ok(await outsider.update_profile('Edited Member','new biography'));assert.equal(updated.display_name,'Edited Member');
 before=await publicActor.stats();ok(await outsider.update_profile('Edited Member','new biography'));assert.deepEqual(await publicActor.stats(),before);
 const category=ok(await moderator.create_category('Applications','App discussions'));
 const created=ok(await outsider.create_topic(category.id,'A new topic','Original first post'));
 assert.equal(created.topic.created,4n);assert.equal(created.first_post.created,4n);assert.equal(created.first_post.updated,4n);assert.equal(created.topic.author_id,user.id);assert.equal(created.first_post.author_id,user.id);assert.equal(created.topic.post_count,1n);assert.equal(created.topic.latest_post_id,created.first_post.id);
 const reply=ok(await moderator.reply(created.topic.id,'Moderator reply'));assert.equal(reply.topic_id,created.topic.id);assert.equal(reply.created,5n);assert.equal(reply.updated,5n);
 const edited=ok(await outsider.edit_post(created.first_post.id,'Much larger edit '+ 'E'.repeat(1000)));assert.equal(edited.body.length,1017);assert.equal(edited.updated,6n);
 before=await publicActor.stats();ok(await outsider.edit_post(edited.id,edited.body));assert.deepEqual(await publicActor.stats(),before);
 assert.deepEqual(ok(await moderator.set_like(edited.id,true)),{liked:true,like_count:1n});
 before=await publicActor.stats();assert.deepEqual(ok(await moderator.set_like(edited.id,true)),{liked:true,like_count:1n});assert.deepEqual(await publicActor.stats(),before);
 assert.deepEqual(ok(await moderator.set_like(edited.id,false)),{liked:false,like_count:0n});
 assert.equal(ok(await outsider.set_watch(created.topic.id,true)),true);before=await publicActor.stats();ok(await outsider.set_watch(created.topic.id,true));assert.deepEqual(await publicActor.stats(),before);
 let d=ok(await outsider.dashboard());assert.equal(d.watched.length,1);assert.equal(d.unread_watched,1n);
 assert.equal(ok(await outsider.mark_read(created.topic.id,reply.id)),reply.id);d=ok(await outsider.dashboard());assert.equal(d.unread_watched,0n);
 before=await publicActor.stats();assert.equal(ok(await outsider.mark_read(created.topic.id,created.first_post.id)),reply.id);assert.deepEqual(await publicActor.stats(),before);
 err(await outsider.mark_read(created.topic.id,1n),'Invalid');
 assert.equal(ok(await moderator.set_locked(created.topic.id,true)),true);before=await publicActor.stats();err(await outsider.reply(created.topic.id,'blocked'),'Conflict');assert.deepEqual(await publicActor.stats(),before);ok(await moderator.set_locked(created.topic.id,false));
 ok(await moderator.set_hidden(edited.id,true));assert.equal(ok(await publicActor.get_post(edited.id)).post.body,'');before=await publicActor.stats();err(await outsider.edit_post(edited.id,'hidden edit'),'Conflict');err(await moderator.set_like(edited.id,true),'Conflict');assert.deepEqual(await publicActor.stats(),before);ok(await moderator.set_hidden(edited.id,false));
 assert.equal(ok(await publicActor.get_post(edited.id)).post.body,edited.body);assert.equal(ok(await publicActor.get_post(edited.id)).post.updated,14n);
 ok(await outsider.set_watch(created.topic.id,false));assert.equal(ok(await outsider.dashboard()).watched.length,0);
 err(await admin.seed_batch({config:c,phase:{Likes:null},start:c.likes,count:1}),'Conflict');
 assert.equal((await publicActor.stats()).sequence,15n);
 before=await publicActor.stats();
 err(await as(userPrincipal(c.users+501n)).register({...profile,display_name:'Duplicate username'}),'Conflict');
 err(await outsider.update_profile('é'.repeat(33),''),'Invalid');
 err(await outsider.edit_post(edited.id,'é'.repeat(2049)),'Invalid');
 assert.deepEqual(await publicActor.stats(),before);
 ok(await moderator.set_hidden(1n,true));
 const hidden=ok(await moderator.get_post(1n));assert.equal(hidden.liked_by_me,true);assert.equal(hidden.post.like_count,3n);assert.equal(hidden.post.body,'');assert.equal((await publicActor.stats()).likes,c.likes);
 ok(await moderator.set_hidden(1n,false));assert.equal(ok(await moderator.get_post(1n)).liked_by_me,true);
 for(let t=1n;t<=25n;t++)ok(await outsider.set_watch(t,true));
 let capped=ok(await outsider.dashboard());assert.deepEqual(capped.watched.map(w=>w.topic.id),Array.from({length:20},(_,i)=>25n-BigInt(i)));assert.equal(capped.unread_watched,20n);
 ok(await outsider.mark_read(25n,250n));assert.equal(ok(await outsider.dashboard()).unread_watched,19n);
 ok(await outsider.mark_read(1n,10n));assert.equal(ok(await outsider.dashboard()).unread_watched,19n);
 for(let t=1n;t<=25n;t++)ok(await outsider.set_watch(t,false));
 const unicode=ok(await outsider.edit_post(edited.id,'é'.repeat(2048)));assert.equal(Buffer.byteLength(unicode.body),4096);
 before=await publicActor.stats();ok(await outsider.edit_post(edited.id,unicode.body));assert.deepEqual(await publicActor.stats(),before);
 ok(await outsider.edit_post(edited.id,edited.body));
 const final=await publicActor.stats();assert.equal(final.sequence,71n);assert.equal(final.users,c.users+1n);assert.equal(final.categories,c.categories+1n);assert.equal(final.topics,c.topics+1n);assert.equal(final.posts,c.posts+2n);assert.equal(final.likes,c.likes);assert.equal(final.watches,0n);assert.equal(final.read_positions,3n);
 return {passed:true,stats:final,stateDigest:hash({stats:final,user:ok(await outsider.get_user(user.id)),topic:ok(await outsider.get_topic(created.topic.id,0n,50)),dashboard:ok(await outsider.dashboard())})};
}
