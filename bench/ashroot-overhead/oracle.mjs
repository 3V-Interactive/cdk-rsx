// Independent logical model. It never imports the measured Rust implementation.
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';

export const OPS = Object.freeze({EMPTY:0,READ:1,DB_WITH_ROW:2,TABLE_WITH_ROW:3,
  DB_CONTAINS:4,TABLE_CONTAINS:5,LEN:6,IS_EMPTY:7,SCAN_KEYS:8,ROWS:9,VISIT_ROWS:10,
  LOOKUP:11,INDEX_ROWS:12,INDEX_VIEW:13,QUERY_VIEW:14,INDEX_LEN:15,INDEX_IS_EMPTY:16,
  INDEX_FIRST:17,INDEX_SCAN:18,INDEX_ENTRIES:19,INSERT:20,REPLACE:21,UPSERT:22,
  UPDATE_WITH:23,INSERT_MANY:24,REPLACE_MANY:25,UPSERT_MANY:26,ATOMIC:27,
  ATOMIC_TRAP:28,REMOVE:29,REMOVE_EFFECTS:30,REMOVE_MANY:31,CLEAR_TABLE:32,
  CLEAR_ALL:33,BIND:34,MINIMA_ROOT:35,CREATE:36,PLANNER:37,PLAN_ACCESSORS:38,
  TEXT:39,KEY_CODEC:40,RESOURCE:41,ROWS_HINT:42,LOOKUP_HINT:43,ENTRIES_HINT:44,
  PRIMITIVE_PRIMARY:100,PRIMITIVE_INDEX:101,PRIMITIVE_COMPOSED:102,
  PRIMITIVE_VALIDATE:103,PRIMITIVE_PROJECT:104,PRIMITIVE_UNIQUE_MAP:105,
  PRIMITIVE_UNIQUE_SET:106,PRIMITIVE_SORTED_BUILD:107,PRIMITIVE_GROUPED_READ:108});
const MAX=(1n<<64n)-1n, FACTOR=0x9e3779b185ebca87n;
const bytes=text=>new TextEncoder().encode(text);
const copy=value=>structuredClone(value);
export const compare=(a,b)=>a<b?-1:a>b?1:0;
export const json=(_,value)=>typeof value==='bigint'?value.toString():value;
export const optional=value=>value===null?null:{some:value};
export const unwrap=value=>value===null?null:(Object.hasOwn(value,'some')?value.some:value);
const u64=value=>BigInt(value??0)&MAX;
const numberFields=['age','country','score','owner','car','bonus'];

export function seeded(id){id=u64(id);return {age:(id*37n&MAX)%101n,
  name:`user-${id.toString(16).padStart(16,'0')}`,country:(id*17n&MAX)%13n,
  score:(id*43n&MAX)%1009n,owner:0n,car:0n,has_owner:false,has_car:false,
  enabled:id%3n!==0n,bonus:0n};}
export function row(value={}){const result={age:0n,name:'',country:0n,score:0n,
  owner:0n,car:0n,has_owner:false,has_car:false,enabled:false,bonus:0n,...value};
  for(const name of numberFields)result[name]=u64(result[name]);return result;}
export function key(value={}){return {a:u64(value.a),b:u64(value.b),text:value.text??''};}
export function request(value={}){return {op:0,table:0,index:0,key:0n,row:row(),keys:[],rows:[],
  bounds:{lower_kind:0,lower:key(),upper_kind:0,upper:key()},after:null,limit:100,
  visits:100,filter:0,fail_at:0,limits:{rows:1_000_000,edges:4_000_000,bytes:268_435_456n},
  payload:new Uint8Array(),...value,row:row(value.row),key:u64(value.key),
  keys:(value.keys??[]).map(u64),rows:(value.rows??[]).map(([id,r])=>[u64(id),row(r)]),
  bounds:{lower_kind:0,lower:key(),upper_kind:0,upper:key(),...value.bounds,
    lower:key(value.bounds?.lower),upper:key(value.bounds?.upper)},
  after:value.after===null||value.after===undefined?null:optional((()=>{const [k,id]=unwrap(value.after);return[key(k),u64(id)];})()),
  limits:{rows:1_000_000,edges:4_000_000,bytes:268_435_456n,...value.limits,
    bytes:u64(value.limits?.bytes??268_435_456n)},payload:Uint8Array.from(value.payload??[])};}
export function outcome(value={}){return {code:0,detail:0n,changed:0n,inserted:0n,replaced:0n,
  deleted:0n,nullified:0n,visited:0n,returned:0n,consumed:0n,digest:0n,failed_key:null,
  hint_low:0n,hint_high:null,...value};}
export function semanticOutcome(value){const result={...value};delete result.api_instructions;
  delete result.frame_instructions;return result;}
export function mix(out,value){out.digest=(((out.digest<<9n)|(out.digest>>55n))&MAX)*FACTOR&MAX;
  out.digest^=u64(value);}
const scalar=value=>{const out=outcome({returned:1n});mix(out,value);return out;};
class Refusal extends Error{constructor(code,detail=0){super(`oracle refusal ${code}:${detail}`);this.code=code;this.detail=BigInt(detail);}}
const refuse=(code,detail=0)=>{throw new Refusal(code,detail);};
function validate(r){if(bytes(r.name).length>24||r.age>200n||r.country>999n||
  (!r.has_owner&&r.owner!==0n)||(!r.has_car&&r.car!==0n))refuse(7);}
function digestRow(out,id,r,kind,versioned=false,owned=false){out.visited++;
  if(kind===3&&r&&r.score%2n!==0n)return false;
  out.returned++;mix(out,id);mix(out,r?1n:0n);
  if(r){mix(out,r.score);if(kind!==0){for(const name of ['age','country','owner','car'])mix(out,r[name]);
    for(const name of ['has_owner','has_car','enabled'])mix(out,r[name]?1n:0n);
    mix(out,bytes(r.name).length);for(const b of bytes(r.name))mix(out,b);
    if(versioned)mix(out,r.bonus);}
    if(kind===2&&owned){const payload=r._payload??[];mix(out,payload.length);for(const b of payload)mix(out,b);}}
  return true;}
function digestEntry(out,k,id){out.visited++;out.returned++;mix(out,k.a);mix(out,k.b);
  mix(out,bytes(k.text).length);for(const b of bytes(k.text))mix(out,b);mix(out,id);}

// Slot kinds specify the public query order. Reverse edges reuse these slots.
export function definitions(table,version=1){switch(table){
  case 0:return[];case 1:return[{field:'score',desc:true}];
  case 2:return[{field:'age'},{field:'name'},{field:'country'},{field:'score',desc:true}];
  case 3:return[{field:'name',unique:true},{field:'age'}];
  case 4:return[{field:'score',sparse:'enabled'}];case 5:return[{field:'score'}];
  case 6:return[{field:'owner',present:'has_owner',target:5,rule:'cascade'},
    {field:'car',present:'has_car',target:5,rule:'cascade'}];
  case 7:return[{field:'owner',present:'has_owner',target:5,rule:'restrict'}];
  case 8:return[{field:'owner',present:'has_owner',target:5,rule:'null'},
    {field:'car',present:'has_car',target:5,rule:'null'},{pair:['owner','score'],unique:true}];
  case 9:return[{field:'owner',present:'has_owner',target:9,rule:'cascade'},
    {field:'car',present:'has_car',target:9,rule:'cascade'}];
  case 10:return[{pair:['country','score']}];case 11:return[{custom:true}];
  case 20:return version===1?[{field:'score'}]:[{field:'score',desc:true},{field:'country'},{field:'name',unique:true}];
  case 21:case 22:case 12:return[{field:'age'},{field:'name'},{field:'country'},{field:'score',desc:true}];
  case 23:return[{field:'score'}];
  case 24:return[{field:'owner',present:'has_owner',target:20,rule:'cascade'}];
  case 25:case 26:return[];
  case 241:case 246:return[{field:'age'},{field:'name'},{field:'country'},{field:'score',desc:true}];
  default:return[];}}
function project(def,r){if(def.sparse&&!r[def.sparse]||def.present&&!r[def.present])return null;
  if(def.pair)return key({a:r[def.pair[0]],b:r[def.pair[1]]});
  return def.field==='name'?key({text:r.name}):key({a:r[def.field]});}
function keyCompare(def,a,b){let order=def.field==='name'?Buffer.compare(Buffer.from(a.text),Buffer.from(b.text)):
  compare(a.a,b.a)||(def.pair?compare(a.b,b.b):0);return def.desc?-order:order;}
function sameKey(def,a,b){return a===null?b===null:b!==null&&keyCompare(def,a,b)===0;}
function inBounds(k,bounds,cmp){if(![0,1,2].includes(bounds.lower_kind)||![0,1,2].includes(bounds.upper_kind))refuse(7);
  const low=cmp(k,bounds.lower),high=cmp(k,bounds.upper);
  return(bounds.lower_kind===0||low>0||low===0&&bounds.lower_kind===1)&&
    (bounds.upper_kind===0||high<0||high===0&&bounds.upper_kind===1);}

export class World{
  constructor(engine='nyxus',version=1){this.engine=engine;this.version=version;this.tables=new Map();
    for(const t of [...Array(12).keys(),...(engine==='minima'?[]:[12]),20,21,22,24,
      ...(version===1?[23]:[25,26]),240,241,242,243,244,246,...(engine==='minima'?[245]:[])])this.tables.set(t,new Map());this.overrides=new Map();}
  clone(){const result=new World(this.engine,this.version);result.tables=copy(this.tables);result.overrides=copy(this.overrides);return result;}
  rows(table){if(!this.tables.has(table))refuse(7);return this.tables.get(table);}
  outputRow(r){const result={...r};delete result._payload;return result;}
  primary(table){return[...this.rows(table)].sort((a,b)=>compare(a[0],b[0])).map(([id,r])=>[id,this.outputRow(r)]);}
  entries(table,index){const def=definitions(table,this.version)[index];if(!def||def.custom)refuse(7);
    const override=this.overrides.get(`${table}:${index}`);
    const pairs=override?copy(override):[...this.rows(table)].flatMap(([id,r])=>{const k=project(def,r);return k===null?[]:[[k,id]];});
    return pairs.sort((a,b)=>keyCompare(def,a[0],b[0])||compare(a[1],b[1]));}
  indexCount(table,index){const def=definitions(table,this.version)[index];if(!def)refuse(7);
    return def.custom?this.rows(table).size:this.entries(table,index).length;}
  freezeIndexes(table){for(let i=0;i<definitions(table,this.version).length;i++)
    if(!definitions(table,this.version)[i].custom&&!this.overrides.has(`${table}:${i}`))
      this.overrides.set(`${table}:${i}`,this.entries(table,i));}
  normalized(table,input,payload=[]){const r=row(input);validate(r);
    if(!(this.version===2&&[12,21,22].includes(table)))r.bonus=0n;
    if(table===12){r._payload=Uint8Array.from(payload);if(this.version===2)r.bonus=42n;}return r;}
  put(table,id,input,mode='upsert',payload=[],factory=false,failAt=0){const map=this.rows(table),old=map.get(id);
    // The public mode decision precedes factory and candidate validation.
    if(mode==='insert'&&old)refuse(1);if(mode==='replace'&&!old)refuse(2);
    if(factory&&failAt===1)refuse(7);const r=this.normalized(table,input,payload);
    definitions(table,this.version).forEach((def,index)=>{if(def.custom)return;
      const before=old?project(def,old):null,after=project(def,r);
      if(sameKey(def,before,after))return;
      if(def.unique&&after&&this.entries(table,index).some(([k,owner])=>owner!==id&&keyCompare(def,k,after)===0))refuse(3,index);
      if(def.target!==undefined&&after&&!(def.target===table&&after.a===id)&&!this.rows(def.target).has(after.a))refuse(4,def.target);});
    map.set(id,r);return Boolean(old);}
  seed(table,start,count){for(let i=0;i<count;i++){const id=BigInt(start)+BigInt(i);
    if(table===246){this.freezeIndexes(table);for(const[slot,def]of definitions(table).entries())this.overrides.get(`${table}:${slot}`).push([project(def,seeded(id)),id]);}
    else this.put(table,id,seeded(id),'insert');}}
  incoming(table,id){const result=[];for(const [child,rows]of this.tables)definitions(child,this.version).forEach((def,index)=>{
    if(def.target===table)for(const [key,r]of rows){const ref=project(def,r);if(ref&&ref.a===id)result.push({table:child,key,index,rule:def.rule});}});
    return result.sort((a,b)=>a.table-b.table||a.index-b.index||compare(a.key,b.key));}
  plan(roots,limits){if(limits.rows===0||limits.edges===0||limits.bytes===0n)refuse(6);
    const rows=[],seen=new Set(),nulls=new Map(),nullRows=new Set();let affected=0,logical=0n,edges=0,examined=0;
    const identity=(t,k)=>`${t}:${k}`;const charge=n=>{logical+=n;if(logical>limits.bytes)refuse(6);};
    const admit=(t,k)=>{const s=identity(t,k),isNew=!nullRows.has(s);if(isNew&&affected+1>limits.rows)refuse(6);
      charge(32n);seen.add(s);rows.push([t,k]);if(isNew)affected++;};
    for(const[t,k]of roots){if(++examined>limits.rows)refuse(6);if(seen.has(identity(t,k)))continue;
      if(!this.rows(t).has(k))refuse(2);admit(t,k);}
    for(let p=0;p<rows.length;p++)for(const d of this.incoming(...rows[p])){if(++edges>limits.edges)refuse(6);
      const s=identity(d.table,d.key),deleted=seen.has(s);
      if(!deleted&&!nullRows.has(s)&&!this.rows(d.table).has(d.key))refuse(9);
      if(d.rule==='restrict')refuse(5,d.table);
      if(d.rule==='cascade'){if(!deleted)admit(d.table,d.key);continue;}
      if(deleted)continue;const token=`${s}:${d.index}`;if(nulls.has(token))continue;
      const isNew=!nullRows.has(s);if(isNew&&affected+1>limits.rows)refuse(6);
      charge(48n+(isNew?16n:0n));nulls.set(token,d);if(isNew){nullRows.add(s);affected++;}}
    const edits=[...nulls.values()].filter(d=>!seen.has(identity(d.table,d.key)))
      .sort((a,b)=>a.table-b.table||compare(a.key,b.key)||a.index-b.index);
    return{rows,seen,edits,logical};}
  delete(plan,limits){const next=this.clone(),grouped=new Map();for(const edit of plan.edits){const token=`${edit.table}:${edit.key}`;
      const candidate=grouped.get(token)??{table:edit.table,key:edit.key,row:copy(this.rows(edit.table).get(edit.key))};
      if(edit.index===0){candidate.row.has_owner=false;candidate.row.owner=0n;}
      else if(edit.index===1){candidate.row.has_car=false;candidate.row.car=0n;}else refuse(9);grouped.set(token,candidate);}
    if(plan.edits.length){const extra=BigInt(plan.edits.length)*296n+BigInt(plan.edits.length+plan.rows.length)*8n;
      if(plan.logical+extra>limits.bytes)refuse(6);}
    for(const[t,id]of plan.rows)next.rows(t).delete(id);
    // Remove all affected old rows before checking the complete candidate set.
    for(const c of grouped.values())next.rows(c.table).delete(c.key);
    for(const c of grouped.values())next.put(c.table,c.key,c.row,'insert');
    this.tables=next.tables;return outcome({changed:BigInt(plan.rows.length+grouped.size),
      deleted:BigInt(plan.rows.length),nullified:BigInt(grouped.size)});}
  apply(raw){const q=request(raw),before=this.clone();let out=outcome();try{
    const map=this.rows(q.table),ordered=this.primary(q.table),isVersioned=this.version===2&&[12,21,22].includes(q.table);
    const observe=(id,r)=>{if(q.fail_at&&out.visited+1n===BigInt(q.fail_at))refuse(7);
      return digestRow(out,id,r,q.filter,isVersioned,q.table===12);};
    if(q.op===OPS.EMPTY||[OPS.BIND,OPS.CREATE,OPS.RESOURCE].includes(q.op))return out;
    if(q.op===OPS.MINIMA_ROOT)return scalar(this.engine==='minima'?1n:0n);
    if(q.op===OPS.TEXT){if(bytes(q.row.name).length>24)refuse(7);out=scalar(BigInt(bytes(q.row.name).length));for(const b of bytes(q.row.name))mix(out,b);return out;}
    if(q.op===OPS.KEY_CODEC)return scalar(q.key);
    if([OPS.PLANNER,OPS.PLAN_ACCESSORS].includes(q.op)){
      const graph=new World(this.engine);graph.tables=new Map([[0,new Map(q.rows)]]);
      graph.incoming=(_table,id)=>q.rows.flatMap(([child,r])=>[
        ...(r.has_owner&&r.owner===id?[{table:0,key:child,index:0,rule:q.filter===1?'restrict':q.filter===2?'null':'cascade'}]:[]),
        ...(r.has_car&&r.car===id?[{table:0,key:child,index:1,rule:'cascade'}]:[])]);
      const plan=graph.plan(q.keys.map(id=>[0,id]),q.limits);
      out.visited=out.returned=out.deleted=BigInt(plan.rows.length);out.nullified=BigInt(plan.edits.length);
      mix(out,plan.rows.length);mix(out,plan.rows.length===0&&plan.edits.length===0?1n:0n);mix(out,plan.logical);
      for(const[t,id]of plan.rows){mix(out,t);mix(out,id);}for(const e of plan.edits){mix(out,e.table);mix(out,e.key);mix(out,e.index);}return out;}
    if(q.op===OPS.READ||q.op===OPS.INDEX_VIEW||q.op===OPS.QUERY_VIEW)
      return q.table===11&&q.op===OPS.QUERY_VIEW?scalar(BigInt(map.size)):out;
    if([OPS.DB_WITH_ROW,OPS.TABLE_WITH_ROW].includes(q.op)){observe(q.key,map.get(q.key));return out;}
    if([OPS.DB_CONTAINS,OPS.TABLE_CONTAINS].includes(q.op))return{...scalar(map.has(q.key)?1n:0n),visited:1n};
    if(q.op===OPS.LEN)return scalar(BigInt(map.size));if(q.op===OPS.IS_EMPTY)return scalar(map.size===0?1n:0n);
    const primary=()=>ordered.filter(([id])=>inBounds(key({a:id}),q.bounds,(a,b)=>compare(a.a,b.a))&&
      (q.after===null||id>unwrap(q.after)[1]));
    if(q.op===OPS.SCAN_KEYS){for(const[id]of primary().slice(0,q.limit)){out.visited++;out.returned++;mix(out,id);}return out;}
    if([OPS.ROWS,OPS.VISIT_ROWS,OPS.ROWS_HINT].includes(q.op)){
      const candidates=primary(),cap=q.op===OPS.VISIT_ROWS?q.visits:q.limit;
      if(cap)for(const[id]of candidates.slice(0,q.visits)){observe(id,map.get(id));
        if(q.op===OPS.ROWS_HINT?out.visited>=BigInt(q.limit):q.op!==OPS.VISIT_ROWS&&out.returned>=BigInt(q.limit))break;}
      if(q.op===OPS.ROWS_HINT){out.hint_high=optional(q.limit===0?BigInt(q.visits):
        out.visited<BigInt(q.limit)&&out.visited<BigInt(q.visits)?0n:BigInt(q.visits)-out.visited);out.hint_low=0n;}
      return out;}
    if([OPS.LOOKUP,OPS.LOOKUP_HINT,OPS.PRIMITIVE_GROUPED_READ].includes(q.op)){
      const cap=q.visits;
      if(q.limit)for(const id of q.keys.slice(0,cap)){observe(id,map.get(id));out.consumed++;
        if(q.op===OPS.LOOKUP_HINT?out.visited>=BigInt(q.limit):out.returned>=BigInt(q.limit))break;}
      if(q.op===OPS.LOOKUP_HINT)out.hint_high=optional(q.limit===0?BigInt(q.visits):out.visited<BigInt(q.limit)&&out.visited<BigInt(q.visits)?0n:BigInt(q.visits)-out.visited);
      return out;}
    if([OPS.INDEX_LEN,OPS.INDEX_IS_EMPTY].includes(q.op)){const n=BigInt(this.indexCount(q.table,q.index));return scalar(q.op===OPS.INDEX_LEN?n:n===0n?1n:0n);}
    if(q.op===OPS.INDEX_FIRST){const def=definitions(q.table,this.version)[q.index];if(!def||def.custom)refuse(7);
      const found=this.entries(q.table,q.index).find(([k])=>keyCompare(def,k,q.bounds.lower)===0);
      out.returned=1n;mix(out,found?1n:0n);if(found){out.visited=1n;mix(out,found[1]);}return out;}
    if([OPS.INDEX_ROWS,OPS.INDEX_SCAN,OPS.INDEX_ENTRIES,OPS.ENTRIES_HINT].includes(q.op)){
      const def=definitions(q.table,this.version)[q.index];if(!def||def.custom)refuse(7);
      const after=q.after===null?null:unwrap(q.after),candidates=this.entries(q.table,q.index).filter(([k,id])=>
        inBounds(k,q.bounds,(a,b)=>keyCompare(def,a,b))&&(!after||keyCompare(def,k,after[0])>0||
          keyCompare(def,k,after[0])===0&&id>after[1]));
      const max=q.op===OPS.INDEX_SCAN?q.limit:q.visits;
      if(q.limit)for(const[k,id]of candidates.slice(0,max)){if(q.op===OPS.INDEX_ROWS)observe(id,map.get(id));else digestEntry(out,k,id);
        if(out.returned>=BigInt(q.limit))break;}
      if(q.op===OPS.ENTRIES_HINT)out.hint_high=optional(q.limit===0?BigInt(q.visits):out.visited<BigInt(q.limit)&&out.visited<BigInt(q.visits)?0n:BigInt(q.visits)-out.visited);
      return out;}
    if([OPS.INSERT,OPS.REPLACE,OPS.UPSERT,OPS.UPDATE_WITH].includes(q.op)){
      const replaced=this.put(q.table,q.key,q.row,q.op===OPS.INSERT?'insert':q.op===OPS.UPSERT?'upsert':'replace',q.payload,q.op===OPS.UPDATE_WITH,q.fail_at);
      return outcome({changed:1n,inserted:replaced?0n:1n,replaced:replaced?1n:0n});}
    if([OPS.INSERT_MANY,OPS.REPLACE_MANY,OPS.UPSERT_MANY].includes(q.op)){
      for(const[id,r]of q.rows.slice(0,q.visits)){out.consumed++;try{const replaced=this.put(q.table,id,r,
        q.op===OPS.INSERT_MANY?'insert':q.op===OPS.REPLACE_MANY?'replace':'upsert',q.payload);
        out.changed++;out[replaced?'replaced':'inserted']++;}catch(error){if(!(error instanceof Refusal))throw error;
        out.code=error.code;out.detail=error.detail;out.failed_key=optional(id);break;}}return out;}
    if([OPS.ATOMIC,OPS.ATOMIC_TRAP].includes(q.op)){let at=0;for(const[id,r]of q.rows.length?q.rows:[[q.key,q.row]]){
      if(q.fail_at&&++at===q.fail_at)throw new Error('EXPECTED_TRAP');
      this.put(q.table,id,r,'insert',q.payload);out.changed++;out.inserted++;}
      if(q.op===OPS.ATOMIC_TRAP)throw new Error('EXPECTED_TRAP');return out;}
    if(q.op===OPS.CLEAR_ALL){if(q.limits.rows===0||q.limits.bytes===0n)refuse(6);
      const domain=[...this.tables].filter(([t])=>t<240),count=domain.reduce((n,[,m])=>n+m.size,0);
      if(count>q.limits.rows||BigInt(count)*32n>q.limits.bytes)refuse(6);
      for(const[t,m]of domain){m.clear();for(const token of this.overrides.keys())if(token.startsWith(`${t}:`))this.overrides.delete(token);}
      return outcome({changed:BigInt(count),deleted:BigInt(count)});}
    if([OPS.REMOVE,OPS.REMOVE_EFFECTS,OPS.REMOVE_MANY,OPS.CLEAR_TABLE,OPS.PLANNER,OPS.PLAN_ACCESSORS].includes(q.op)){
      const roots=q.op===OPS.CLEAR_TABLE?ordered.map(([id])=>id):q.op===OPS.REMOVE_MANY?q.keys:
        [OPS.PLANNER,OPS.PLAN_ACCESSORS].includes(q.op)&&q.keys.length?q.keys:[q.key];
      if(q.op===OPS.CLEAR_TABLE&&(roots.length>q.limits.rows||BigInt(roots.length)*16n>q.limits.bytes))refuse(6);
      const plan=this.plan(roots.map(id=>[q.table,id]),q.limits);
      if([OPS.PLANNER,OPS.PLAN_ACCESSORS].includes(q.op)){out.deleted=BigInt(plan.rows.length);
        out.nullified=BigInt(new Set(plan.edits.map(d=>`${d.table}:${d.key}`)).size);out.detail=plan.logical;
        for(const[t,id]of plan.rows){mix(out,t);mix(out,id);}for(const e of plan.edits){mix(out,e.table);mix(out,e.key);mix(out,e.index);}return out;}
      const result=this.delete(plan,q.limits);if(q.op===OPS.REMOVE){result.changed=result.deleted;result.nullified=0n;}return result;}
    if(q.op===OPS.PRIMITIVE_VALIDATE){validate(q.row);return out;}
    if(q.op===OPS.PRIMITIVE_PROJECT){validateText(q.row);for(const k of[key({a:q.row.age}),key({text:q.row.name}),key({a:q.row.country}),key({a:q.row.score})])digestEntry(out,k,q.key);return out;}
    if([OPS.PRIMITIVE_PRIMARY,OPS.PRIMITIVE_INDEX,OPS.PRIMITIVE_COMPOSED].includes(q.op)){
      const r=this.normalized(q.table,q.row,q.payload);this.freezeIndexes(q.table);
      if(q.op!==OPS.PRIMITIVE_PRIMARY)for(const[slot,def]of definitions(q.table,this.version).entries()){
        if(q.op===OPS.PRIMITIVE_INDEX&&slot!==q.index)continue;const k=project(def,r);if(k){const pairs=this.overrides.get(`${q.table}:${slot}`);
          if(!pairs.some(([old,id])=>id===q.key&&keyCompare(def,old,k)===0))pairs.push([k,q.key]);}}
      if(q.op!==OPS.PRIMITIVE_INDEX)map.set(q.key,r);out.changed=q.op===OPS.PRIMITIVE_COMPOSED?5n:1n;return out;}
    if([OPS.PRIMITIVE_UNIQUE_MAP,OPS.PRIMITIVE_UNIQUE_SET].includes(q.op)){
      validateText(q.row);for(const[,r]of q.rows)validateText(r);
      const candidates=q.rows.filter(([,r])=>r.name===q.row.name).sort((a,b)=>compare(a[0],b[0]));
      return scalar(candidates.length?candidates[0][0]:0n);}
    if(q.op===OPS.PRIMITIVE_SORTED_BUILD){this.freezeIndexes(q.table);map.clear();
      for(const[id,r]of q.rows)map.set(id,this.normalized(q.table,r,q.payload));return scalar(BigInt(map.size));}
    refuse(7);
  }catch(error){if(error instanceof Refusal){if([OPS.ATOMIC,OPS.ATOMIC_TRAP].includes(q.op)){
      this.tables=before.tables;this.overrides=before.overrides;return{trap:true};}
      this.tables=before.tables;this.overrides=before.overrides;return outcome({code:error.code,detail:error.detail});}
    if(error.message==='EXPECTED_TRAP'){this.tables=before.tables;this.overrides=before.overrides;return{trap:true};}throw error;}}
}
function validateText(r){if(bytes(r.name).length>24)refuse(7);}

function substitute(value,vars){if(typeof value==='string'&&Object.hasOwn(vars,value))return vars[value];
  if(Array.isArray(value))return value.map(x=>substitute(x,vars));
  if(value&&typeof value==='object')return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,substitute(v,vars)]));return value;}
function rowSpec(spec,vars){const d=substitute(spec??{},vars),{seed,patch,...fields}=d;
  return row({...('seed'in d?seeded(seed):{}),...(patch??fields)});}
export function expandCase(def,population,engine='nyxus',version=1){const vars={'$n':population,'$hit':1n,'$last':BigInt(population),
  '$miss':999_999n,'$new':1_000_000n,'$max':MAX};const setup=def.setup??{seed:[{table:def.table??2,start:1,count:'$n'}]};
  const world=new World(engine,version),actions=[];
  for(const seed of setup.seed??[]){const s=substitute(seed,vars);const a={kind:'seed',table:s.table,start:BigInt(s.start),count:Number(s.count)};
    world.seed(a.table,a.start,a.count);actions.push(a);}
  for(const item of setup.put??[]){const s=substitute(item,vars),q=request({op:OPS.UPSERT,table:s.table,key:s.key,
      row:rowSpec(item.row,vars),payload:s.payload??[]});const expected=world.apply(q);assert.equal(expected.code,0,`${def.id}: invalid setup`);actions.push({kind:'run',request:q,expected});}
  for(const item of setup.steps??[]){const q=makeRequest(item,vars),expected=world.apply(q);assert.equal(expected.code,0,`${def.id}: invalid setup step`);actions.push({kind:'run',request:q,expected});}
  return{world,actions,request:makeRequest({...def.request,op:def.op,table:def.table??def.request?.table??2},vars)};}
function makeRequest(spec,vars){const s=substitute(spec,vars),op=typeof s.op==='string'?OPS[s.op]:s.op;
  const rows=(spec.rows??[]).map(([id,r])=>[substitute(id,vars),rowSpec(r,vars)]);
  return request({...s,op,row:rowSpec(spec.row,vars),rows});}

export function migrationWorld(engine,config,source=null){const old=source??new World(engine,1),next=new World(engine,2),n=Number(config.migration_rows);
  if(!source){const mode=Number(config.migration_mode);if(mode===24){old.seed(20,1_000_000n,n);
      for(let i=0;i<n;i++){const id=2_000_000n+BigInt(i);old.put(24,id,{...seeded(id),owner:1_000_000n+BigInt(i),has_owner:true},'insert');}}
    else if([12,20,21,22,23].includes(mode))for(let i=0;i<n;i++){const id=1_000_000n+BigInt(i);
      old.put(mode,id,seeded(id),'insert',bytes(`payload-${id}`));}}
  if(config.fault&2||config.fault&4)return{old,expected:old.clone(),trap:true};
  for(const[t,map]of old.tables){if(t===23)continue;for(const[id,r]of map){const value=copy(r);
      if(t===21)value.bonus=(r.score*2n+r.age)&MAX;if(t===22)value.bonus=(r.score*3n+r.country)&MAX;
      if(t===12)value.bonus=42n;next.rows(t).set(id,value);}}
  // Seed mode is intentionally isolated from the source-row mapper cases.
  if(Number(config.migration_mode)===26)for(let i=0;i<n;i++){const id=3_000_000n+BigInt(i);next.put(26,id,seeded(id),'insert');}
  if(config.fault&1)return{old,expected:old.clone(),trap:true};
  return{old,expected:next,trap:false};}

// Logical requirements are independent of engine dispatch, tree searches,
// page geometry and allocation strategies. These counts are not instruction
// predictions: a bulk clear/build can implement many row changes in one call.
export function logicalFloor(before,after,raw,result,{category='api',config=null}={}){
  const q=request(raw),exact={},unknown=[];
  const name=Object.entries(OPS).find(([,value])=>value===q.op)?.[0]??'MIGRATE';
  const floor={format:'ashroot-logical-cost-v1',behavior:config?'MIGRATE':name,category,
    costModel:'research/experiments/2026-11-03-ashroot-overhead/api-cost-model.md',
    units:'Logical row/entry requirements, not separate tree calls, decoded values, allocations or instructions.',
    exact,conditional:unknown};
  if(result.trap){floor.status='ROLLED_BACK';exact.committedRowChanges=0n;
    unknown.push('Executed work before the trap remains charged; final state does not determine its search/mutation/retirement counts.');return floor;}
  if(config){floor.status='MIGRATION_SUCCESS';const n=BigInt(config.migration_rows),mode=Number(config.migration_mode);
    exact.sourceRows=BigInt([...before.tables.values()].reduce((n,m)=>n+m.size,0));
    exact.targetRows=BigInt([...after.tables.values()].reduce((n,m)=>n+m.size,0));
    exact.sourceOrderedEntries=BigInt([...before.tables.keys()].reduce((n,t)=>n+definitions(t,before.version).reduce((a,d,i)=>a+(d.custom?0:before.entries(t,i).length),0),0));
    exact.targetOrderedEntries=BigInt([...after.tables.keys()].reduce((n,t)=>n+definitions(t,after.version).reduce((a,d,i)=>a+(d.custom?0:after.entries(t,i).length),0),0));
    if([12,21,22].includes(mode))exact.convertedSourceRows=n;
    if(mode===20)exact.rowsWhoseIndexContractChanges=n;
    if(mode===23)exact.droppedRows=n;if(mode===24)exact.finalForeignReferences=n;
    if(mode===26)exact.seededRows=n;
    unknown.push('Owner reuse, consuming conversion, index rebuild strategy and final contract validation vary by migration mode and engine.');
    return floor;}
  const batch=[OPS.INSERT_MANY,OPS.REPLACE_MANY,OPS.UPSERT_MANY].includes(q.op);
  if(result.code&&!batch){floor.status='REFUSED_BEFORE_MUTATION';exact.committedRowChanges=0n;
    unknown.push('Required first-failure preflight depends on the selected guard, error priority and changing inputs; no universal search/validation count is assigned.');return floor;}
  floor.status=result.code?'COMMITTED_BATCH_PREFIX':'SUCCESS';
  const add=(key,n=1n)=>{exact[key]=(exact[key]??0n)+BigInt(n);};
  const transition=(table,id,old,next)=>{if(next){add('primaryRowInstalls');add(old?'replacedRows':'insertedRows');add('candidateRowsValidated');}
    else add('primaryRowsRemoved');
    for(const def of definitions(table,before.version)){if(def.custom){if(Boolean(old)!==Boolean(next))add('customIndexMembershipChanges');continue;}
      const a=old?project(def,old):null,b=next?project(def,next):null;if(sameKey(def,a,b))continue;
      if(a)add('orderedIndexEntryRemovals');if(b)add('orderedIndexEntryInsertions');
      if(def.unique&&b)add('uniqueKeyDecisions');if(def.target!==undefined&&b)add('foreignReferenceDecisions');}
    if(table===12){if(next){add('ownedRowsInstalled');add('ownedPayloadBytesInstalled',(next._payload??[]).length);}
      if(old){add('owningRowsRetired');add('ownedPayloadBytesRetired',(old._payload??[]).length);}}};
  const write=[OPS.INSERT,OPS.REPLACE,OPS.UPSERT,OPS.UPDATE_WITH,OPS.ATOMIC].includes(q.op)||batch;
  if(write){Object.assign(exact,{primaryRowInstalls:0n,primaryRowsRemoved:0n,orderedIndexEntryInsertions:0n,orderedIndexEntryRemovals:0n});
    const map=copy(before.rows(q.table));const inputs=batch?q.rows.slice(0,Number(result.changed)):
      q.op===OPS.ATOMIC?(q.rows.length?q.rows:[[q.key,q.row]]):[[q.key,q.row]];
    for(const[id,input]of inputs){const old=map.get(id),next=before.normalized(q.table,input,q.payload);transition(q.table,id,old,next);map.set(id,next);}
    add('primaryKeyModeDecisions',inputs.length);
    if(batch){add('inputItemsConsumed',result.consumed);if(result.code)unknown.push('The refused suffix item adds guard work beyond the successful prefix counted here.');}
    unknown.push('Primary mode checks can share a tree search with installation; logical decisions are not extra independent lookups.');return floor;}
  if([OPS.REMOVE,OPS.REMOVE_EFFECTS,OPS.REMOVE_MANY,OPS.CLEAR_TABLE,OPS.CLEAR_ALL].includes(q.op)){
    Object.assign(exact,{primaryRowInstalls:0n,primaryRowsRemoved:0n,orderedIndexEntryInsertions:0n,orderedIndexEntryRemovals:0n});
    for(const[t,rows]of before.tables)if(t<240)for(const[id,old]of rows){const next=after.rows(t).get(id);
      if(!next||JSON.stringify(old,json)!==JSON.stringify(next,json))transition(t,id,old,next);}
    exact.committedRowChanges=(exact.primaryRowInstalls??0n)+(exact.primaryRowsRemoved??0n);
    unknown.push('Relationship traversal requires existence, reverse-edge and budget guards. Bulk clear can detach collections without one tree deletion per removed row.');return floor;}
  if([OPS.DB_WITH_ROW,OPS.TABLE_WITH_ROW,OPS.DB_CONTAINS,OPS.TABLE_CONTAINS].includes(q.op))add('primaryPointDecisions');
  if([OPS.DB_WITH_ROW,OPS.TABLE_WITH_ROW,OPS.ROWS,OPS.ROWS_HINT,OPS.VISIT_ROWS,OPS.LOOKUP,OPS.LOOKUP_HINT,OPS.INDEX_ROWS].includes(q.op)){
    add('observedRowCandidates',result.visited);add('acceptedRowResults',result.returned);}
  if([OPS.LOOKUP,OPS.LOOKUP_HINT,OPS.INDEX_ROWS].includes(q.op))add('primaryPointDecisions',result.visited);
  if(q.op===OPS.SCAN_KEYS)add('emittedPrimaryKeys',result.returned);
  if([OPS.INDEX_SCAN,OPS.INDEX_ENTRIES,OPS.ENTRIES_HINT].includes(q.op))add('observedOrderedIndexEntries',result.visited);
  if(q.op===OPS.INDEX_ROWS)add('observedOrderedIndexEntries',result.visited);
  if([OPS.LEN,OPS.IS_EMPTY,OPS.INDEX_LEN,OPS.INDEX_IS_EMPTY].includes(q.op))add('collectionMetadataDecisions');
  if(q.op===OPS.INDEX_FIRST)add('orderedIndexPointDecisions');
  if([OPS.PLANNER,OPS.PLAN_ACCESSORS].includes(q.op)){add('plannedDeletedRows',result.deleted);add('plannedNullifyIntents',result.nullified);
    unknown.push('Planner roots, reverse edges, cycle de-duplication and first refusal determine guard and scratch work.');}
  if([OPS.PRIMITIVE_PRIMARY,OPS.PRIMITIVE_COMPOSED,OPS.PRIMITIVE_SORTED_BUILD].includes(q.op)){
    const inputs=q.op===OPS.PRIMITIVE_SORTED_BUILD?q.rows:[[q.key,q.row]];
    add('primaryRowInstalls',inputs.length);
    if(q.op===OPS.PRIMITIVE_COMPOSED)add('orderedIndexEntryInsertions',4);
    if(q.op===OPS.PRIMITIVE_SORTED_BUILD)unknown.push('Sorted bulk construction does not imply one ordinary insertion/search per installed row.');}
  if(q.op===OPS.PRIMITIVE_INDEX)add('orderedIndexEntryInsertions');
  if(q.op===OPS.PRIMITIVE_VALIDATE)add('candidateRowsValidated');
  if(q.op===OPS.PRIMITIVE_PROJECT)add('orderedKeyProjections',4);
  if([OPS.PRIMITIVE_UNIQUE_MAP,OPS.PRIMITIVE_UNIQUE_SET].includes(q.op)){add('temporaryEntriesSupplied',q.rows.length);add('temporaryUniqueKeyQueries');
    unknown.push('Temporary build, query and owner retirement are included; node allocation and retirement call counts depend on the builder.');}
  if(q.op===OPS.PRIMITIVE_GROUPED_READ){add('observedRowCandidates',result.visited);add('acceptedRowResults',result.returned);
    add('prefetchCandidateIds',q.limit?Math.min(q.keys.length,q.visits):0);unknown.push('Grouped prefetch may read candidates beyond the accepted output limit.');}
  if([OPS.EMPTY,OPS.READ,OPS.INDEX_VIEW,OPS.QUERY_VIEW].includes(q.op)){
    exact.collectionMutations=0n;unknown.push(q.table===11&&q.op===OPS.QUERY_VIEW?'The custom query reads its maintained counter.':'A transient view constructor need not traverse or decode collection entries.');}
  if([OPS.BIND,OPS.CREATE,OPS.RESOURCE,OPS.MINIMA_ROOT].includes(q.op))unknown.push('Lifecycle descriptor/provider validation, creation and retirement are measured as their actual installed contract, with no universal per-row floor.');
  if([OPS.TEXT,OPS.KEY_CODEC].includes(q.op))unknown.push('Pure helper work depends on bounded input length and representation; no tree search is required.');
  if(!unknown.length)unknown.push('Seek, comparison, decode and page work depend on engine and cursor state; numeric fields count logical observations only.');
  return floor;}

export function selfTest(){
  const w=new World();w.seed(2,1n,4);assert.equal(w.apply({op:OPS.DB_CONTAINS,table:2,key:1n}).digest,1n);
  assert.equal(w.apply({op:OPS.INSERT,table:2,key:1n,row:seeded(99n)}).code,1);
  const before=w.primary(2);assert.equal(w.apply({op:OPS.REPLACE,table:2,key:1n,row:{...seeded(1n),age:201n}}).code,7);assert.deepEqual(w.primary(2),before);
  const atomic=w.apply({op:OPS.ATOMIC_TRAP,table:2,rows:[[99n,seeded(99n)]]});assert.equal(atomic.trap,true);assert.deepEqual(w.primary(2),before);
  const graph=new World();graph.put(9,1n,{...seeded(1n),owner:1n,has_owner:true},'insert');
  graph.put(9,2n,{...seeded(2n),owner:1n,has_owner:true},'insert');
  assert.equal(graph.apply({op:OPS.REMOVE,table:9,key:1n}).deleted,2n);assert.equal(graph.rows(9).size,0);
  const component=new World();const q={op:OPS.PRIMITIVE_PRIMARY,table:2,key:9n,row:seeded(9n)};component.apply(q);
  assert.equal(component.primary(2).length,1);for(let i=0;i<4;i++)assert.deepEqual(component.entries(2,i),[]);
  const ties=new World();for(const id of[1n,2n,3n])ties.put(1,id,{...seeded(id),score:100n},'insert');
  assert.deepEqual(ties.entries(1,0).map(x=>x[1]),[1n,2n,3n]);
  assert.equal(new World().apply({op:OPS.CLEAR_ALL,limits:{rows:0}}).code,6);
  const owned=new World();owned.put(12,1n,seeded(1n),'insert',bytes('owned payload'));
  assert.equal(owned.apply({op:OPS.DB_WITH_ROW,table:12,key:1n,filter:2}).digest,12220499070079685232n);
  owned.put(12,1n,seeded(1n),'replace',[]);const emptyBody=owned.apply({op:OPS.DB_WITH_ROW,table:12,key:1n,filter:2});
  const projected=owned.apply({op:OPS.DB_WITH_ROW,table:12,key:1n,filter:1});mix(projected,0n);
  assert.equal(emptyBody.digest,projected.digest);
  return{status:'PASS',checks:11};}
if(process.argv[1]&&fileURLToPath(import.meta.url)===process.argv[1])console.log(JSON.stringify(selfTest()));
