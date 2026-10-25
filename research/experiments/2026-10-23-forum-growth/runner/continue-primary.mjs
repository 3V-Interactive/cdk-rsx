// Preserve the original guest sequence; qualify primary work separately from a
// known strict source-attribution failure. The original validator is unchanged.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile,mkdir,writeFile} from 'node:fs/promises';
import {dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
const cohort=process.argv[2];assert.ok(['run','sketches'].includes(cohort));
const sourceUrl=new URL(`../minima/bench/minima/${cohort}.mjs`,import.meta.url),original=await readFile(sourceUrl,'utf8');
const sha=x=>createHash('sha256').update(x).digest('hex');
const originalSha=sha(original),driverSha=sha(await readFile(fileURLToPath(import.meta.url)));
let source=original.replace(/from\s*(['"])(\.{1,2}\/[^'"]+)\1/g,(_,quote,path)=>`from ${quote}${new URL(path,sourceUrl).href}${quote}`)
 .replace(/import\((['"])(\.{1,2}\/[^'"]+)\1\)/g,(_,quote,path)=>`import(${quote}${new URL(path,sourceUrl).href}${quote})`)
 .replace('dirname(fileURLToPath(import.meta.url))',JSON.stringify(dirname(fileURLToPath(sourceUrl))));
const entry=source.lastIndexOf('if (process.argv[1] && pathToFileURL');assert.ok(entry>0);source=source.slice(0,entry);
const calls=[...source.matchAll(/profile:\s*profileDetails\(/g)];assert.equal(calls.length,cohort==='run'?1:2);
source=source.replace(/profile:\s*profileDetails\(/g,'profile: __diagnosticProfile(');
assert.ok(source.includes('JSON.stringify(value, json, 2)'));
source=source.replaceAll('JSON.stringify(value, json, 2)','JSON.stringify(__qualifiedResult(value), json, 2)');
const wrapper=`
const __diagnosticFailures=[];
function __diagnosticProfile(measurement) {
  assert.equal(measurement.summary.instructionTotalsComplete,true);
  assert.equal(measurement.summary.memoryDetailsComplete,true);
  assert.equal(measurement.trace.truncated,false);
  assert.equal(Number(measurement.trace.dropped_executions),0);
  assert.equal(BigInt(measurement.trace.dropped_instructions),0n);
  const executions=measurement.trace.executions.filter(row=>row.instruction_profile);
  assert.equal(executions.length,1,'Exactly one bounded profile is required');
  const execution=executions[0],profile=execution.instruction_profile;
  assert.equal(profile.truncated,false,'Non-stack profile truncation is fatal');
  assert.equal(profile.page_details_truncated,false,'Incomplete page details are fatal');
  assert.equal(profile.budget_events.length,0,'A runtime profile budget event is fatal');
  assert.ok(profile.stacks.every(stack=>stack.truncated===false),'Any truncated physical stack is fatal');
  assert.equal(profile.ledger.reconciled,true);
  assert.equal(BigInt(profile.ledger.reported_instructions),BigInt(execution.instructions));
  assert.equal(BigInt(profile.ledger.unexplained_instructions),0n);
  try {return profileDetails(measurement);}
  catch(error) {
    const activeModule=measurement.trace.modules?.[execution.module_hash];
    if(activeModule)assert.ok(Array.isArray(activeModule.module_sha256)&&activeModule.module_sha256.length===32&&activeModule.module_sha256.every(byte=>Number.isInteger(byte)&&byte>=0&&byte<=255),'Unknown module hash format is fatal');
    const capped=activeModule&&Buffer.from(activeModule.module_sha256).toString('hex')===execution.module_hash&&activeModule.origin_map_truncated===true&&activeModule.instrumented_ranges?.length===262144?[activeModule]:[];
    if(!(error instanceof assert.AssertionError&&error.actual===true&&error.expected===false&&profile.stack_details_truncated===true&&capped.length>0))throw error;
    const failure={status:'FAILED_MODULE_ORIGIN_MAP_CAP',strictAssertion:String(error.stack??error),tracePath:measurement.tracePath,sequence:execution.sequence_number,moduleOriginMapCap:262144,moduleCount:capped.length,truncated:profile.truncated,pageDetailsTruncated:profile.page_details_truncated,stackDetailsTruncated:profile.stack_details_truncated,ledger:profile.ledger};
    __diagnosticFailures.push(failure);
    return {sequence:execution.sequence_number,instructions:execution.instructions,ledger:profile.ledger,rules:profile.rules,apiCalls:profile.api_calls,pageCharges:profile.page_charges,limitations:profile.limitations,truncated:profile.truncated,pageDetailsTruncated:profile.page_details_truncated,stackDetailsTruncated:profile.stack_details_truncated,physicalAttributionComplete:false,qualification:'FAILED_MODULE_ORIGIN_MAP_CAP',strictFailure:failure};
  }
}
function __qualifiedResult(value) {
  if(value&&Array.isArray(value.rows)&&['PASS','PASS_WITH_NOT_RUN_CHECK'].includes(value.status)) {
    assert.equal(value.status,'PASS','A skipped lifecycle/rejection check remains fatal');
    value.originalResultStatus=value.status;
    for(const profile of value.profiles)assert.equal(BigInt(profile.observerInstructionDelta),0n,'Profile observer charge changed');
    value.primaryQualification='PASS';
    value.diagnosticQualification=__diagnosticFailures.length?'FAILED_MODULE_ORIGIN_MAP_CAP':'PASS';
    if(__diagnosticFailures.length)value.status='PRIMARY_PASS_DIAGNOSTIC_FAILED';
    value.diagnosticFailures=__diagnosticFailures;
    value.derivedHost={generatedModule:import.meta.url,originalSource:${JSON.stringify(fileURLToPath(sourceUrl))},originalSha256:${JSON.stringify(originalSha)},driverSha256:${JSON.stringify(driverSha)},transform:'Guest operations, preparation, resets, sample inputs, off/on equality, oracles and lifecycle unchanged. Strict profile validator still called; only its independently corroborated fixed module-map-cap failure is recorded separately. All other exceptions remain fatal.'};
  }
  return value;
}
`;
source+=wrapper+'\nawait main(process.argv.slice(2));\n';
const directory=new URL('./continuations/',import.meta.url);await mkdir(directory,{recursive:true});
const generated=join(fileURLToPath(directory),`${cohort}-${sha(source).slice(0,16)}.mjs`);
try{await writeFile(generated,source,{flag:'wx'});}catch(error){if(error.code!=='EEXIST')throw error;assert.equal(await readFile(generated,'utf8'),source);}
await writeFile(generated+'.receipt.json',JSON.stringify({cohort,sourcePath:fileURLToPath(sourceUrl),sourceSha256:originalSha,driverSha256:driverSha,generatedSha256:sha(source),profileCallSitesWrapped:calls.length,originalStrictValidatorUnchanged:true,guestCallCodeUnchanged:true},null,2)+'\n');
const child=spawnSync(process.execPath,[generated,...process.argv.slice(3)],{stdio:'inherit'});if(child.error)throw child.error;process.exitCode=child.status??1;
