// Host-only adaptation of the frozen logical forum API to the SDK's native Wire.
import assert from 'node:assert/strict';
import {createWireActor} from '../../ver1/tools/wire-client.mjs';
import {Principal} from './measurement/client.mjs';
function adapt(schema,value,types,input) {
 while(schema.k==='ref')schema=types[schema.name];
 const next=(s,v)=>adapt(s,v,types,input);
 switch(schema.k){
 case 'unit':return input?null:undefined;
 case 'principal':return input?value:Principal.fromUint8Array(value);
 case 'newtype':return next(schema.item,value);
 case 'tuple':return schema.items.map((s,i)=>next(s,value[i]));
 case 'list':case 'array':return Array.from(value,v=>next(schema.item,v));
 case 'record':return Object.fromEntries(schema.fields.map(f=>[f.name,next(f.value,value[f.name])]));
 case 'option':return input?(value.length?{some:next(schema.item,value[0])}:null):(value===null?[]:[next(schema.item,value.some)]);
 case 'result':return input?(Object.hasOwn(value,'Ok')?{ok:next(schema.ok,value.Ok)}:{err:next(schema.err,value.Err)}):(Object.hasOwn(value,'ok')?{Ok:next(schema.ok,value.ok)}:{Err:next(schema.err,value.err)});
 case 'enum':{
  const name=input?Object.keys(value)[0]:value.tag,variant=schema.variants.find(v=>v.name===name);assert.ok(variant,`Unknown variant ${name}`);
  const item=next(variant.value,input?value[name]:value.value);
  return input?{tag:name,value:item}:{[name]:item===undefined?null:item};
 }
 default:return value;
 }
}
export function createRsxActor(pic,canisterId,sender,iface){
 const native=createWireActor({pic,canisterId,sender,interface:iface});
 return Object.fromEntries(iface.methods.map(method=>[method.name,async(...args)=>{
  const input=method.request.k==='unit'?[]:adapt(method.request,args,iface.types,true);
  const output=await native[method.name](...input);
  return adapt(method.response,output,iface.types,false);
 }]));
}
