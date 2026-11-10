//! Host encoding for exact native-exported Tripwire contracts in this experiment.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
const enc=new TextEncoder(),dec=new TextDecoder('utf-8',{fatal:true});
const bytes=value=>value instanceof Uint8Array?new Uint8Array(value.buffer,value.byteOffset,value.byteLength):Uint8Array.from(value);
export function contract(record){
 const descriptor=JSON.parse(record.descriptor),schema=bytes(record.schema);
 assert.equal(descriptor.format,'tripwire-compact-1');assert.ok(Number.isInteger(descriptor.fixed_len)&&descriptor.fixed_len>=0&&descriptor.fixed_len<=2048);assert.equal(schema.length,16);
 const hash=createHash('sha256').update('cdk-rsx-tripwire-compact-message-v1\0').update(record.descriptor).digest().subarray(0,16);assert.deepEqual(schema,new Uint8Array(hash));
 let offset=0,variable=0;const variables=descriptor.fields.filter(isVariable).length;
 assert.equal(new Set(descriptor.fields.map(field=>field.name)).size,descriptor.fields.length);
 for(const field of descriptor.fields){
  if(isVariable(field)){
   assert.ok(Number.isInteger(field.bound)&&field.bound>=0);
   assert.equal(field.boundary_offset,++variable===variables?null:offset);
   if(field.boundary_offset!==null)offset+=4;
  }else{assert.equal(field.offset,offset);offset+=width(field);}
 }
 assert.equal(offset,descriptor.fixed_len);
 return{...descriptor,schema};
}
function isVariable(field){return field.kind==='text'||field.kind==='bytes';}
function width(field) {
  if (field.kind === 'bool' || field.kind === 'u8') return 1;
  if (field.kind === 'u16') return 2;
  if (field.kind === 'u32') return 4;
  if (field.kind === 'u64') return 8;
  assert.match(field.kind, /^\[u8;\d+\]$/);
  return Number(field.kind.slice(4, -1));
}
export function encodeTripwire(contract, value) {
  const fields = contract.fields, payloads = new Map(); let length = contract.fixed_len;
  assert.deepEqual(Object.keys(value).sort(), fields.map(field => field.name).sort());
  for (const field of fields) {
    if (isVariable(field)) {
      const data = field.kind === 'text' ? enc.encode(value[field.name]) : bytes(value[field.name]);
      assert.ok(data.length <= field.bound); payloads.set(field.name, data); length += data.length;
    }
  }
  assert.ok(length <= 2 * 1024 * 1024);
  const out = new Uint8Array(length), view = new DataView(out.buffer);
  let tail = 0;
  for (const field of fields) {
    const offset = field.offset, item = value[field.name];
    if (isVariable(field)) {const data = payloads.get(field.name);out.set(data,contract.fixed_len+tail);tail+=data.length;if(field.boundary_offset!==null)view.setUint32(field.boundary_offset,tail,true);}
    else if (field.kind === 'u64') view.setBigUint64(offset, item, true);
    else if (field.kind === 'u16') view.setUint16(offset, item, true);
    else if (field.kind === 'u32') view.setUint32(offset, item, true);
    else if (field.kind === 'u8') view.setUint8(offset, item);
    else if (field.kind === 'bool') {assert.equal(typeof item, 'boolean'); view.setUint8(offset, Number(item));}
    else {assert.equal(item.length, width(field)); out.set(item, offset);}
  }
  return out;
}
export function decodeTripwire(contract, raw) {
  const data = bytes(raw), view = new DataView(data.buffer, data.byteOffset, data.byteLength), result = {};
  assert.ok(data.length >= contract.fixed_len);
  const payloadLength=data.length-contract.fixed_len;let tail=0;
  for (const field of contract.fields) {
    const offset = field.offset;
    if (isVariable(field)) {
      const end=field.boundary_offset===null?payloadLength:view.getUint32(field.boundary_offset,true);
      assert.ok(end>=tail&&end<=payloadLength&&end-tail<=field.bound);
      const selected = data.slice(contract.fixed_len+tail,contract.fixed_len+end);tail=end;
      result[field.name] = field.kind === 'text' ? dec.decode(selected) : selected;
    } else if (field.kind === 'u64') result[field.name] = view.getBigUint64(offset, true);
    else if (field.kind === 'u16') result[field.name] = view.getUint16(offset, true);
    else if (field.kind === 'u32') result[field.name] = view.getUint32(offset, true);
    else if (field.kind === 'u8') result[field.name] = view.getUint8(offset);
    else if (field.kind === 'bool') {const item = view.getUint8(offset); assert.ok(item <= 1); result[field.name] = item === 1;}
    else result[field.name] = data.slice(offset, offset + width(field));
  }
  assert.equal(tail,payloadLength,'Unexpected trailing Tripwire response bytes');
  return result;
}

export function principal(value){const input=value?.toUint8Array?value.toUint8Array():bytes(value);assert.ok(input.length<=29);const result=new Uint8Array(30);result[0]=input.length;result.set(input,1);return result;}
function natural(value){let n=BigInt(value);assert.ok(n>=0n);const result=[];while(n){result.push(Number(n&255n));n>>=8n;}return Uint8Array.from(result);}
function naturalValue(value){let result=0n;for(let i=value.length-1;i>=0;i--)result=(result<<8n)|BigInt(value[i]);return result;}
export function ingressCodec(manifest){
 assert.equal(manifest.format,'fourcans-tripwire-ingress-v1');const request=contract(manifest.request),response=contract(manifest.response);
 return{encode(kind,input){const index=manifest.workflows.indexOf(kind.tag);assert.ok(index>=0);return encodeTripwire(request,{workflow:index,run:natural(input.run),job:natural(input.job),left:principal(input.left),right:principal(input.right),child:principal(input.child),units:natural(input.units),delay_millis:natural(input.delayMillis)});},
 decode(raw){const result=decodeTripwire(response,raw);if(result.accepted)return{tag:'ok',value:naturalValue(result.receipt)};assert.ok(result.problem<manifest.problems.length);return{tag:'err',value:{tag:manifest.problems[result.problem],value:null}};}};
}
export function headerCodec(record){const layout=contract(record);return value=>{const c=value.context,k=c.contract;return encodeTripwire(layout,{format:value.format,source:principal(c.source),genesis:Uint8Array.from(c.genesis),chain:c.chain,index:c.index,has_parent:c.phash!==null,parent:c.phash===null?new Uint8Array(32):Uint8Array.from(c.phash.some),committed_at_ns:c.committed_at_ns,schema_id:Uint8Array.from(k.schema_id),record_hook_id:Uint8Array.from(k.record_hook_id),read_hook_id:Uint8Array.from(k.read_hook_id),commitment:k.commitment.tag==='Public'?0:1,blinding_epoch:c.blinding_epoch,read_policy:Uint8Array.from(value.read_policy)});};}

/** App output variants: one tag, exact principal bytes, and no absent metrics. */
export function outputCodec(manifest) {
  assert.equal(manifest.format, 'fourcans-tripwire-output-v1');
  const outer = {observe: contract(manifest.observe), dispatch: contract(manifest.dispatch)};
  const absent = contract(manifest.without_metrics), present = contract(manifest.with_metrics);
  assert.equal(outer.observe.fixed_len, 1); assert.equal(outer.dispatch.fixed_len, 1);
  assert.equal(absent.fixed_len, 1); assert.equal(present.fixed_len, 17);
  return {
    encode(kind, value) {
      assert.ok(Object.hasOwn(outer, kind));
      const caller = value.caller?.toUint8Array ? value.caller.toUint8Array() : bytes(value.caller);
      const payload = bytes(value.value); assert.ok(caller.length <= 29 && payload.length <= 1_000_000);
      const tail = new Uint8Array(caller.length + payload.length); tail.set(caller); tail.set(payload, caller.length);
      const has_metrics = value.metrics !== null;
      const fields = {caller_len: caller.length, tail};
      if (has_metrics) {
        for (const name of ['instructions', 'elapsed_nanos']) {const n = value.metrics[name]; assert.equal(typeof n, 'bigint'); assert.ok(n >= 0n && n <= 0xffffffffffffffffn); fields[name] = n;}
      }
      const output = encodeTripwire(has_metrics ? present : absent, fields);
      return encodeTripwire(outer[kind], {has_metrics, output});
    },
    decode(kind, raw) {
      assert.ok(Object.hasOwn(outer, kind));
      const frame = decodeTripwire(outer[kind], raw), fields = decodeTripwire(frame.has_metrics ? present : absent, frame.output);
      assert.ok(fields.caller_len <= 29 && fields.caller_len <= fields.tail.length);
      const caller = fields.tail.subarray(0, fields.caller_len), value = fields.tail.subarray(fields.caller_len);
      assert.ok(value.length <= 1_000_000);
      return {caller, value, metrics: frame.has_metrics ? {instructions: fields.instructions, elapsed_nanos: fields.elapsed_nanos} : null};
    },
  };
}
