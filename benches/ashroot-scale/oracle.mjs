// Independent host records, canonical Key bytes, ordering and relationship rules.
import assert from 'node:assert/strict';
export const MASK=(1n<<64n)-1n, START=0xcbf29ce484222325n;
export const OPS={EMPTY:0,INSERT:1,REPLACE:2,UPSERT:3,REMOVE:4,BATCH:5,PARENT:6,CLEAR:7};
export const optional=value=>value===null||value===undefined?null:{some:value};
export const unwrap=value=>value===null||value===undefined?null:value.some;
export const json=(_,value)=>typeof value==='bigint'?value.toString():value;
export const mix=(state,value)=>(state*0x100000001b3n+BigInt(value))&MASK;
export function integer(value,bits){let n=BigInt.asUintN(bits,BigInt(value));const out=Buffer.alloc(bits/8);
  for(let i=0;i<out.length;i++){out[i]=Number(n&255n);n>>=8n;}return out;}
export function text(value,capacity){const body=Buffer.from(value,'utf8');assert.ok(body.length<=capacity);
  return Buffer.concat([integer(body.length,32),body,Buffer.alloc(capacity-body.length)]);}
const bool=value=>Buffer.from([value?1:0]);
export function bytesDigest(parts,state=START){for(const part of parts)for(const byte of part)state=mix(state,byte);return state;}
export function compare(a,b){if(Array.isArray(a)){for(let i=0;i<a.length;i++){const d=compare(a[i],b[i]);if(d)return d;}return 0;}
  return a<b?-1:a>b?1:0;}
export function target(table,config,version=1){if(!config.relations)return null;const parent=table-table%4;
  switch(table%4){case 0:return table+1<config.tables?{table:table+1,rule:1}:null;
    case 1:return{table:parent,rule:1};case 2:return{table:parent,rule:version===2?1:2};case 3:return{table:parent,rule:3};}}
export const family=(table,config)=>config.repeated?0:table%6;
export const capacity=(table,config)=>[8,24,32,48,64,128][family(table,config)];
export function makeRow(table,id,input,config,version=1){const seed=BigInt(input.seed),score=BigInt(input.score)&MASK,parent=unwrap(input.parent);
  assert.ok(seed>=0n&&seed<=0x0fffffffn);const row={id:BigInt(id),seed,score,country:Number(seed%31n),
    name:`r${seed.toString(16).padStart(7,'0')}`,active:seed%3n!==0n,parent:parent===null?null:BigInt(parent),
    revision:version===2&&table===0?2n:0n,family:family(table,config)};
  switch(row.family){case 0:row.amount=seed*101n;row.state=Number(seed%7n);break;
    case 1:row.location=[seed,-seed];row.stats=[Number(seed&0xffffffffn),seed*13n];break;
    case 2:row.identity=[[seed,seed*17n],[Number(seed&0xffffffffn),seed%2n===0n]];row.permissions=((seed<<9n)|(seed>>55n))&MASK;break;
    case 3:row.ledger=[seed*10007n,-seed];row.memo=`memo/${seed.toString(16).padStart(16,'0')}`;break;
    case 4:row.flags=[seed%2n===0n,seed%3n===0n,seed%5n===0n];row.nested=[Number(seed&255n),[Number(seed&65535n),[Number(seed&0xffffffffn),seed*19n]]];break;
    case 5:row.supply=seed*65537n;row.bounds=[[seed,0n],[seed+100n,100n]];break;}
  return row;}
export function rowDigest(row,table,config,version=1){const p=[integer(row.seed,64),integer(row.score,64),integer(row.country,32),
  text(row.name,capacity(table,config)),bool(row.active),bool(row.parent!==null),integer(row.parent??0n,64)];
  switch(row.family){case 0:p.push(integer(row.amount,128),integer(row.state,8));break;
    case 1:p.push(...row.location.map(v=>integer(v,64)),integer(row.stats[0],32),integer(row.stats[1],64));break;
    case 2:p.push(integer(row.identity[0][0],64),integer(row.identity[0][1],64),integer(row.identity[1][0],32),bool(row.identity[1][1]),integer(row.permissions,64));break;
    case 3:p.push(integer(row.ledger[0],128),integer(row.ledger[1],64),text(row.memo,48));break;
    case 4:p.push(...row.flags.map(bool),integer(row.nested[0],8),integer(row.nested[1][0],16),integer(row.nested[1][1][0],32),integer(row.nested[1][1][1],64));break;
    case 5:p.push(integer(row.supply,128),...row.bounds.flat().map(v=>integer(v,64)));break;}
  if(version===2&&table===0)p.push(integer(row.revision,64));return bytesDigest(p);}
export function summary(row,table,config,version=1){return{id:row.id,seed:row.seed,score:row.score,country:row.country,name:row.name,
  parent:optional(row.parent),revision:row.revision,digest:rowDigest(row,table,config,version)};}
export function projected(row,position,table,config){switch(position){
  case 0:return{key:row.score,bytes:integer(row.score,64),descending:true};
  case 1:return{key:row.name,bytes:text(row.name,capacity(table,config))};
  case 2:return{key:row.country,bytes:integer(row.country,32)};
  case 3:return{key:[row.country,row.score],bytes:Buffer.concat([integer(row.country,32),integer(row.score,64)])};
  case 4:return row.active?{key:row.score,bytes:integer(row.score,64)}:null;
  case 5:return{key:row.seed*65537n,bytes:integer(row.seed*65537n,128)};
  case 6:return{key:[row.active,row.country],bytes:Buffer.concat([bool(row.active),integer(row.country,32)])};
  case 7:return{key:[[row.country,row.score],row.seed],bytes:Buffer.concat([integer(row.country,32),integer(row.score,64),integer(row.seed,64)])};}}
const result=(code=0,count=0n,work={})=>({code,count:BigInt(count),work});
export function request(operation,table,key,input={},extra={}){return{operation,table,key:BigInt(key),input:{seed:0n,score:0n,parent:null,...input},
  count:0,parent_mode:0,row_limit:100_000,edge_limit:100_000,...extra};}
export class World{
  constructor(config,version=1){this.config={...config};this.version=version;this.tables=Array.from({length:config.tables},()=>new Map());}
  rows(table){assert.ok(Number.isInteger(table)&&table>=0&&table<this.tables.length,`Unknown table ${table}`);return this.tables[table];}
  sorted(table){return[...this.rows(table).values()].sort((a,b)=>compare(a.id,b.id));}
  primary(table){return this.sorted(table).map(row=>summary(row,table,this.config,this.version));}
  score(table){return this.sorted(table).map(row=>({id:row.id,score:row.score})).sort((a,b)=>compare(b.score,a.score)||compare(a.id,b.id));}
  entries(table,position){const relation=target(table,this.config,this.version);const foreign=position===this.config.indexes&&relation!==null;
    assert.ok(foreign||position<this.config.indexes);const entries=[];
    for(const row of this.rows(table).values()){const p=foreign?(row.parent===null?null:{key:row.parent,bytes:integer(row.parent,64)}):projected(row,position,table,this.config);
      if(p)entries.push({...p,id:row.id});}
    entries.sort((a,b)=>(a.descending?-1:1)*compare(a.key,b.key)||compare(a.id,b.id));return entries;}
  indexes(table){const count=this.config.indexes+Number(target(table,this.config,this.version)!==null);
    return Array.from({length:count},(_,position)=>{let digest=START;const entries=this.entries(table,position);
      for(const e of entries){digest=bytesDigest([e.bytes],digest);digest=mix(digest,e.id);}return{position,entries:BigInt(entries.length),digest};});}
  status(table){let digest=START;for(const row of this.sorted(table)){digest=mix(digest,row.id);digest=mix(digest,rowDigest(row,table,this.config,this.version));}
    const relation=target(table,this.config,this.version);return{table,rows:BigInt(this.rows(table).size),digest,parent_table:optional(relation?.table),
      rule:relation?.rule??0,indexes:this.config.indexes+Number(relation!==null),row_family:family(table,this.config)};}
  inspect(){return this.tables.map((_,table)=>this.status(table));}
  validate(table,row){if(row.parent===0n)return 3;const relation=target(table,this.config,this.version);
    if(row.parent!==null&&relation&&!this.rows(relation.table).has(row.parent))return 5;
    if(this.config.indexes>=4)for(const old of this.rows(table).values())if(old.id!==row.id&&old.name===row.name)return 4;return 0;}
  input(req,offset=0n){const parent=req.parent_mode===0?null:req.parent_mode===1?req.input.parent:req.parent_mode===2?optional(req.key+offset):undefined;
    if(parent===undefined)return null;return{seed:req.input.seed+offset,score:(req.input.score+offset)&MASK,parent};}
  put(req,offset=0n){const input=this.input(req,offset);if(!input||input.seed>0x0fffffffn)return result(3);
    const id=req.key+offset,rows=this.rows(req.table),old=rows.get(id);if(req.operation===OPS.INSERT&&old)return result(1);
    if(req.operation===OPS.REPLACE&&!old)return result(2);const row=makeRow(req.table,id,input,this.config,this.version),code=this.validate(req.table,row);
    if(code)return result(code);rows.set(id,row);return result(0,1n,{inserted:Number(!old),replaced:Number(Boolean(old))});}
  remove(req){const root=this.rows(req.table).get(req.key);if(!root)return result(2);const deleted=new Map(),queue=[[req.table,req.key]],edges=new Set();
    const identity=(table,id)=>`${table}:${id}`;
    while(queue.length){const[table,id]=queue.pop(),tag=identity(table,id);if(deleted.has(tag))continue;deleted.set(tag,[table,id]);
      for(let child=0;child<this.tables.length;child++){const relation=target(child,this.config,this.version);if(relation?.table!==table)continue;
        for(const row of this.rows(child).values())if(row.parent===id){edges.add(identity(child,row.id));if(relation.rule===1)queue.push([child,row.id]);}}}
    const cleared=new Map();for(const[table,id]of deleted.values())for(let child=0;child<this.tables.length;child++){
      const relation=target(child,this.config,this.version);if(relation?.table!==table)continue;
      for(const row of this.rows(child).values())if(row.parent===id&&!deleted.has(identity(child,row.id))){
        if(relation.rule===2)return result(6);if(relation.rule===3)cleared.set(identity(child,row.id),[child,row]);}}
    if(deleted.size+cleared.size>req.row_limit||edges.size>req.edge_limit)return result(7);
    for(const[table,id]of deleted.values())this.rows(table).delete(id);
    for(const[table,row]of cleared.values())this.rows(table).set(row.id,{...row,parent:null});
    return result(0,deleted.size,{deleted:deleted.size,referencesCleared:cleared.size});}
  apply(req){if(req.operation===OPS.EMPTY)return result();if(req.operation===OPS.CLEAR){const count=this.tables.reduce((n,rows)=>n+rows.size,0);
      if(count>req.row_limit)return result(7);this.tables.forEach(rows=>rows.clear());return result(0,count,{deleted:count});}
    if(req.table<0||req.table>=this.tables.length)return result(3);
    if([OPS.INSERT,OPS.REPLACE,OPS.UPSERT].includes(req.operation))return this.put(req);
    if(req.operation===OPS.REMOVE)return this.remove(req);
    if(req.operation===OPS.PARENT){const old=this.rows(req.table).get(req.key);if(!old)return result(2);
      const row={...old,parent:unwrap(req.input.parent)},code=this.validate(req.table,row);if(code)return result(code);
      this.rows(req.table).set(req.key,row);return result(0,1n,{replaced:1});}
    if(req.operation===OPS.BATCH){const last=BigInt(Math.max(0,req.count-1));if(req.count>128||req.key+last>MASK||req.input.seed+last>0x0fffffffn)return result(7);
      if(!this.input(req))return result(3);let count=0n;for(let offset=0n;offset<BigInt(req.count);offset++){
        const next=this.put({...req,operation:OPS.INSERT},offset);if(next.code)return result(next.code,count,{inserted:Number(count)});count++;}
      return result(0,count,{inserted:Number(count)});}
    return result(3);}
  migrate(){assert.equal(this.version,1);if(this.tables.length)for(const row of this.rows(0).values())row.revision=2n;this.version=2;}
}
