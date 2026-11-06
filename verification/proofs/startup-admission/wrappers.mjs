// Execute actual emitted bytes. Controlled callees are operational fixtures;
// actual generated root/IC behavior is qualified separately.
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
const root=process.argv[2], control=process.argv[3]??'positive', selected=process.argv[4];
const metadata=JSON.parse(await readFile(join(root,'wrappers.json'),'utf8'));
const results=[];
for (const item of metadata) {
  if(selected && item.width!==Number(selected))continue;
  assert.equal(item.manifest.pointer_width,item.width);
  const instance=async(kind='')=>{
    const bytes=await readFile(join(root,item.prefix+(kind?'-'+kind:'')+'.wasm'));
    const {instance}=await WebAssembly.instantiate(bytes,{});return instance.exports;
  };
  const prepare=(e,accept=1,fail=0)=>{
    const b=new Uint8Array(e.memory.buffer),v=new DataView(b.buffer);
    b.fill(0xa5,item.stack,item.static+16);
    for(const [a,value] of item.words)v.setBigUint64(a,BigInt(value),true);
    v.setBigUint64(item.marker,BigInt(item.magic),true);
    v.setInt32(item.trace+4,accept,true);v.setInt32(item.trace+8,fail,true);
    return v;
  };
  if(control!=='positive') {
    const e=await instance(control),v=prepare(e,control==='guard'?0:1);
    let trapped=false;try{e.canister_post_upgrade()}catch(error){assert.ok(error instanceof WebAssembly.RuntimeError);trapped=true;}
    if(control==='guard')assert.ok(trapped && v.getInt32(item.trace,true)===1 && v.getBigUint64(item.trace+16,true)===0n,'NEGATIVE_EMITTED_ACCEPTANCE_GUARD');
    else assert.equal(v.getInt32(item.trace,true),134,'NEGATIVE_EMITTED_RESTORE_BEFORE_ADMISSION');
    throw Error('negative control unexpectedly passed');
  }
  const cases=[
    ['install',false,1,0,124,false],['install-reject',false,0,0,1,true],
    ['current',true,1,0,134,false],['reject',true,0,0,1,true],
    ['restore-failure',true,1,1,13,true],['bad-bootstrap',true,1,0,0,true],['bad-clean',true,1,0,0,true],
  ];
  for(const [name,upgrade,accept,fail,trace,trap]of cases) {
    const e=await instance(),v=prepare(e,accept,fail);
    if(name==='bad-bootstrap')v.setBigUint64(item.format,0n,true);
    if(name==='bad-clean')v.setBigUint64(item.marker,0n,true);
    let trapped=false;try{e[upgrade?'canister_post_upgrade':'canister_init']()}catch(error){assert.ok(error instanceof WebAssembly.RuntimeError);trapped=true;}
    assert.equal(trapped,trap,name);assert.equal(v.getInt32(item.trace,true),trace,name);
    assert.equal(v.getBigUint64(item.trace+16,true),trap?0n:1234n,name);
    if(trace) {
      assert.equal(v.getInt32(item.trace+12,true),upgrade?1:0,name);
      assert.equal(v.getUint32(item.static,true),1953719668,name);
      assert.equal(v.getBigUint64(item.stack,true),0n,name);assert.equal(v.getBigUint64(item.static+8,true),0n,name);
      if(upgrade)assert.equal(v.getBigUint64(item.marker,true),0n,name);
    } else {
      assert.equal(v.getBigUint64(item.stack,true),0xa5a5a5a5a5a5a5a5n,name);
      assert.equal(v.getBigUint64(item.static+8,true),0xa5a5a5a5a5a5a5a5n,name);
    }
    results.push({width:item.width,name,trace,trapped});
  }
}
await writeFile(join(root,'wrapper-execution.json'),JSON.stringify({cases:results})+'\n');
console.log('STARTUP_WRAPPERS_OK');
