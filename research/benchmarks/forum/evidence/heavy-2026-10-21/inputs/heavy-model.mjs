import assert from 'node:assert/strict';

const OFFSET=14695981039346656037n, PRIME=1099511628211n, MASK=(1n<<64n)-1n;
const encoder=new TextEncoder();
export class Fnv {
 constructor(){this.lo=0x84222325;this.hi=0xcbf29ce4}
 byte(byte){const lo=(this.lo^byte)>>>0,product=lo*435;this.lo=product>>>0;this.hi=(this.hi*435+Math.floor(product/4294967296)+(lo&0xffffff)*256)>>>0;return this}
 bytes(bytes){for(const b of bytes)this.byte(b);return this}
 u64(value){let n=BigInt(value);for(let i=0;i<8;i++){this.byte(Number(n&255n));n>>=8n}return this}
 text(value){const bytes=encoder.encode(value);return this.u64(bytes.length).bytes(bytes)}
 get value(){return BigInt(this.hi)*4294967296n+BigInt(this.lo)}
}
export function wordCount(text){let words=0n,inside=false;for(const byte of encoder.encode(text)){const white=byte===32||(byte>=9&&byte<=13);if(!white&&!inside)words++;inside=!white}return words}
function postMix(hash,p){for(const v of [p.id,p.topic_id,p.author_id,p.like_count,p.hidden?1n:0n])hash.u64(v);return hash.text(p.body)}
const topicFields=['topic_id','posts','visible_posts','latest_post_id','body_bytes','words','likes','checksum'];
const authorFields=['user_id','posts','visible_posts','body_bytes','words','likes_received','watches','unread_watched','checksum'];
const choose=(rows,after,limit)=>{const selected=rows.filter(r=>r.id>after).slice(0,limit+1);return {rows:selected.slice(0,limit),next:selected.length>limit?[selected[limit-1].id]:[]}};
const bytes=text=>BigInt(encoder.encode(text).length);
export class ForumModel {
 constructor(config){
  this.config=config;this.sequence=0n;this.users=[];this.topics=[];this.posts=[];
  this.byTopic=new Map();this.byAuthor=new Map();this.watches=new Map();this.reads=new Map();
  this.topicSummaries=new Map();this.authorSummaries=new Map();
  for(let id=1n;id<=config.users;id++)this.users.push({id,username:`user_${String(id).padStart(8,'0')}`,post_count:0n});
  for(let id=1n;id<=config.topics;id++)this.topics.push({id,category_id:1n+(id-1n)%config.categories,title:`Topic ${id} `+'t'.repeat(64),locked:false});
  for(let id=1n;id<=config.posts;id++){
   const p={id,topic_id:1n+(id-1n)/10n,author_id:1n+(id-1n)%config.users,body:`post:${id}:`+'x'.repeat(512),like_count:3n,hidden:false};
   this.posts.push(p);this.user(p.author_id).post_count++;
   for(const [map,key]of[[this.byTopic,p.topic_id],[this.byAuthor,p.author_id]]){if(!map.has(key))map.set(key,[]);map.get(key).push(p)}
  }
 }
 user(id){return this.users[Number(id)-1]}
 topic(id){return this.topics[Number(id)-1]}
 post(id){return this.posts[Number(id)-1]}
 watch(user,topic,lastRead){if(!this.watches.has(user))this.watches.set(user,new Set());this.watches.get(user).add(topic);this.reads.set(`${user}:${topic}`,lastRead)}
 reply(author_id,topic_id,body){const p={id:BigInt(this.posts.length+1),author_id,topic_id,body,like_count:0n,hidden:false};this.posts.push(p);this.byAuthor.get(author_id).push(p);this.byTopic.get(topic_id).push(p);this.user(author_id).post_count++;this.sequence++;return p}
 audit(after,limit){
  const {rows,next}=choose(this.posts,after,limit),hash=new Fnv(),authors=new Set(),categories=new Map();
  let body_bytes=0n,words=0n,likes=0n;
  for(const p of rows){const topic=this.topic(p.topic_id),user=this.user(p.author_id),n=bytes(p.body),w=wordCount(p.body);
   authors.add(p.author_id);body_bytes+=n;words+=w;likes+=p.like_count;
   let c=categories.get(topic.category_id);if(!c){c={category_id:topic.category_id,posts:0n,visible_posts:0n,body_bytes:0n,words:0n,likes:0n};categories.set(topic.category_id,c)}
   c.posts++;c.visible_posts+=p.hidden?0n:1n;c.body_bytes+=n;c.words+=w;c.likes+=p.like_count;
   postMix(hash,p).u64(topic.category_id).u64(topic.locked?1n:0n).u64(user.post_count).text(user.username).text(topic.title);
  }
  return {scanned_posts:BigInt(rows.length),through_post:rows.at(-1)?.id??after,next,distinct_authors:BigInt(authors.size),body_bytes,words,likes,checksum:hash.value,categories:[...categories.values()].sort((a,b)=>Number(a.category_id-b.category_id))};
 }
 reconcile(after,limit){
  const chosen=choose(this.topics,after,limit),previous=new Fnv();let previous_rows=0n,scanned_posts=0n;
  const rows=chosen.rows.map(topic=>{
   const old=this.topicSummaries.get(topic.id);if(old){previous_rows++;for(const field of topicFields)previous.u64(old[field])}
   const hash=new Fnv().u64(topic.id),posts=this.byTopic.get(topic.id)??[];
   const row={topic_id:topic.id,posts:BigInt(posts.length),visible_posts:0n,latest_post_id:posts.at(-1)?.id??0n,body_bytes:0n,words:0n,likes:0n,checksum:0n};
   for(const p of posts){row.visible_posts+=p.hidden?0n:1n;row.body_bytes+=bytes(p.body);row.words+=wordCount(p.body);row.likes+=p.like_count;postMix(hash,p)}
   row.checksum=hash.value;this.topicSummaries.set(topic.id,row);scanned_posts+=row.posts;return row;
  });
  if(rows.length)this.sequence++;
  return {scanned_posts,previous_rows,previous_checksum:previous.value,rows,next:chosen.next};
 }
 rollup(after,limit){
  const chosen=choose(this.users,after,limit),previous=new Fnv();let previous_rows=0n,scanned_posts=0n;
  const rows=chosen.rows.map(user=>{
   const old=this.authorSummaries.get(user.id);if(old){previous_rows++;for(const field of authorFields)previous.u64(old[field])}
   const hash=new Fnv().u64(user.id),posts=this.byAuthor.get(user.id)??[];
   const row={user_id:user.id,posts:BigInt(posts.length),visible_posts:0n,body_bytes:0n,words:0n,likes_received:0n,watches:0n,unread_watched:0n,checksum:0n};
   for(const p of posts){row.visible_posts+=p.hidden?0n:1n;row.body_bytes+=bytes(p.body);row.words+=wordCount(p.body);row.likes_received+=p.like_count;postMix(hash,p)}
   for(const id of [...(this.watches.get(user.id)??[])].sort((a,b)=>Number(a-b))){const last=this.reads.get(`${user.id}:${id}`)??0n,latest=this.byTopic.get(id)?.at(-1)?.id??0n;row.watches++;if(latest>last)row.unread_watched++;hash.u64(id).u64(last).u64(latest)}
   row.checksum=hash.value;this.authorSummaries.set(user.id,row);scanned_posts+=row.posts;return row;
  });
  if(rows.length)this.sequence++;
  return {scanned_posts,previous_rows,previous_checksum:previous.value,rows,next:chosen.next};
 }
 expect(method,after,limit){return method==='audit_content'?this.audit(after,limit):method==='reconcile_topics'?this.reconcile(after,limit):this.rollup(after,limit)}
}

// A slow, separate arithmetic implementation verifies the optimized host oracle.
export function selfTest(){
 for(const bytes of [[],encoder.encode('hello'),Array.from({length:1024},(_,i)=>(i*37)%256)]){let h=OFFSET;for(const b of bytes)h=((h^BigInt(b))*PRIME)&MASK;assert.equal(new Fnv().bytes(bytes).value,h)}
 assert.equal(new Fnv().text('').value,new Fnv().u64(0).value);
 assert.equal(new Fnv().bytes(encoder.encode('hello')).value,0xa430d84680aabd0bn);
 assert.equal(wordCount(' alpha\tβeta\n\r gamma\u00a0delta '),3n);
 const model=new ForumModel({users:3n,categories:1n,topics:1n,posts:10n,likes:30n});
 model.post(1n).body=' a\tb c ';model.post(1n).hidden=true;
 const a=model.audit(0n,1);assert.equal(a.body_bytes,7n);assert.equal(a.words,3n);assert.equal(a.categories[0].visible_posts,0n);assert.deepEqual(a.next,[1n]);
 const first=model.reconcile(0n,1),second=model.reconcile(0n,1);assert.equal(first.previous_rows,0n);assert.equal(second.previous_rows,1n);assert.deepEqual(first.rows,second.rows);
 const roll=model.rollup(0n,3);assert.equal(roll.scanned_posts,10n);assert.equal(model.rollup(0n,3).previous_rows,3n);
 assert.equal(model.audit((1n<<64n)-1n,2).scanned_posts,0n);
}
