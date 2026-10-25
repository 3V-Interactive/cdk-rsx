#!/usr/bin/env node
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const key = row => `${row.layout}/${row.shape}/${row.name}`;
function semantic(value) {
  if(Array.isArray(value))return value.map(semantic);
  if(value&&typeof value==='object')return Object.fromEntries(Object.entries(value).filter(([name])=>name!=='measurement').map(([name,item])=>[name,semantic(item)]));
  return value;
}
function metric(before,after) {
 const b=BigInt(before.total),a=BigInt(after.total);
 return {before,after,deltaTotal:String(a-b),percent:b===0n?null:100*Number(a-b)/Number(b)};
}
export function compare(before,after) {
 for(const result of [before,after])assert.equal(result.status,'PASS');
 for(const name of ['serverSha256','samples','vertices'])assert.equal(before[name],after[name],`Unmatched ${name}`);
 assert.deepEqual(before.protocol,after.protocol,'Unmatched measurement protocol');
 const indexed=new Map(after.rows.map(row=>[key(row),row]));assert.equal(indexed.size,after.rows.length);assert.equal(before.rows.length,after.rows.length);
 const rows=before.rows.map(b=>{
  const a=indexed.get(key(b));assert.ok(a,`Missing ${key(b)}`);
  for(const name of ['kind','samples','count','logicalQueriesPerCall'])assert.equal(a[name],b[name],`${key(b)} ${name}`);
  assert.deepEqual(a.inputs,b.inputs,`${key(b)} changed requests`);assert.deepEqual(semantic(a.replies),semantic(b.replies),`${key(b)} changed exact logical replies/progress`);
  const metrics={};for(const name of ['instructions','bodyCounter0','heapPageInstructions','accessedHeapRegions','dirtyHeapRegions'])if(b[name]||a[name]){assert.ok(b[name]&&a[name]);metrics[name]=metric(b[name],a[name]);}
  return {layout:b.layout,shape:b.shape,name:b.name,samples:b.samples,logicalQueriesPerCall:b.logicalQueriesPerCall??null,metrics};
 });
 return {status:'PASS',protocol:before.protocol,serverSha256:before.serverSha256,samples:before.samples,vertices:before.vertices,beforeArtifact:before.artifacts.normal,afterArtifact:after.artifacts.normal,beforePolicy:before.compiledCollectionPolicy,afterPolicy:after.compiledCollectionPolicy,rows,scope:'Matched exact inputs and logical replies, including bounded progress. Complete execution metrics stay separate from body intervals, provider diagnostics, setup and cycles. Different collection policies are expected for different frozen sources; each result independently verifies its installed policy. No unmeasured method or graph shape inherits these changes.'};
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){const [b,a,out]=process.argv.slice(2);assert.ok(b&&a&&out,'compare.mjs BEFORE_RESULT AFTER_RESULT NEW_OUTPUT');const result=compare(JSON.parse(await readFile(b,'utf8')),JSON.parse(await readFile(a,'utf8')));await writeFile(out,JSON.stringify(result,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({status:result.status,rows:result.rows.length}));}
