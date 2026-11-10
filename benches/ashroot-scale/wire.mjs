// Transport only. The verified artifact supplies the SDK's actual Wire codec.
import assert from 'node:assert/strict';
// SDK records deliberately decode without prototypes. Return owned plain host
// records for independent comparisons; no serialization or field coercion occurs.
export function hostValue(value){if(Array.isArray(value))return value.map(hostValue);
  if(value===null||typeof value!=='object'||ArrayBuffer.isView(value))return value;
  return Object.fromEntries(Object.entries(value).map(([key,child])=>[key,hostValue(child)]));}
export function transport({pic,canisterId,iface,runtime,sender,onCall=()=>{}}){const methods=new Map();
  for(const method of iface.methods){assert.ok(!methods.has(method.name));methods.set(method.name,{method,codec:runtime.createMethodCodec(method,iface.types)});}
  function encode(name,args){const entry=methods.get(name);assert.ok(entry,`Unknown Wire method ${name}`);
    return{...entry,arg:entry.codec.encodeRequest(args.length?args:null)};}
  async function call(name,args){const{method,codec,arg}=encode(name,args);const mode=method.mode==='update'?'updateCall':'queryCall';
    assert.ok(['query','composite_query','update'].includes(method.mode));
    const raw=await pic[mode]({canisterId,sender,method:name,arg});const value=hostValue(codec.decodeResponse(raw));
    onCall({name,mode:method.mode,requestBytes:arg.length,responseBytes:raw.length});return value;}
  const app=Object.fromEntries([...methods.keys()].map(name=>[name,(...args)=>call(name,args)]));
  let init=new Uint8Array();if(iface.constructor!==null){const c=iface.constructor;
    const codec=runtime.createMethodCodec({...c,response:{k:'unit'},responseBytes:1,responseNodes:1,responseDepth:1},iface.types);init=codec.encodeRequest(null);}
  return{app,call,encode,init};}
