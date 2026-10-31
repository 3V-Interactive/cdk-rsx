// Source preservation + independent frozen-GC byte checks. No native execution.
// Optional argument: freshly root-built native-reference.json, deeply checked.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {createHash} from 'node:crypto';
import {blake3} from '/srv/shared/code/newstack/rrt/bench/fourcans-rsx/node_modules/@noble/hashes/blake3.js';
import {matrix as oldMatrix} from './base/crypto/bench/garbled-circuit/matrix.mjs';
import {matrix as newMatrix,rowProfile,secretBatchCohorts,SUITE,SUITE_NAME} from './candidate/crypto/bench/garbled-circuit/matrix.mjs';
const root='/srv/shared/code/newstack',here='/dev/shm/gc-blake3-query-batch-20261031/bench';
const prefix='crypto/bench/garbled-circuit/';
const frozenPath=`${root}/crypto/research/experiments/2026-10-31-garbled-circuit/round3/final/native-reference.json`;
const frozenBytes=fs.readFileSync(frozenPath),frozen=JSON.parse(frozenBytes);
const sha=x=>createHash('sha256').update(x).digest('hex');
const read=(mode,path)=>fs.readFileSync(`${here}/${mode}/${prefix}${path}`,'utf8');
assert.equal(JSON.parse(fs.readFileSync(`${root}/rrt/bench/fourcans-rsx/node_modules/@noble/hashes/package.json`)).version,'1.8.0');
assert.equal(oldMatrix().length,88);assert.equal(newMatrix().length,91);
assert.deepEqual(newMatrix().slice(0,88),oldMatrix());
assert.equal(frozen.rows.length,88);assert.equal(frozen.secret_batch_probe.cases.length,51);
assert.deepEqual(newMatrix().slice(88).map(row=>row.label),['g088','g089','g090']);
for(const row of newMatrix().slice(88)){
 assert.equal(row.case_id,'prg-batch-secret32');assert.equal(rowProfile(row).suite_id,SUITE);assert.equal(row.profile_id,undefined);
}
const normalize=s=>s.replace(/\s+/g,'');
// The original record generator's complete source prefix is preserved.
const oldGenerator=read('base','canister/src/secret_batch.rs').split('pub fn reference_cases()')[1].split('\n    cases\n}')[0];
const newGenerator=read('candidate','canister/src/secret_batch.rs').split('pub fn reference_cases()')[1].split('    // Append profile 3 only.')[0];
assert.equal(normalize(newGenerator),normalize(oldGenerator));
const tupleLists=[...read('candidate','canister/src/secret_batch.rs').matchAll(/for \(index, \(first_query, count\)\) in \[([^]*?)\]\s*\.into_iter\(\)/g)].map(x=>normalize(x[1]));
assert.equal(tupleLists.length,2);assert.equal(tupleLists[0],tupleLists[1]);
// The existing scalar prg-secret32 constructor and kernel remain exact source.
for(const [start,end]of [
 ['                "prg-secret32" => {','                "prg-init" |'],
 ['            Self::Secret32 {\n                session, outputs, ..','            Self::EqualityGarble'],
]){
 let a=read('base','canister/src/fixture.rs').split(start)[1].split(end)[0];
 let b=read('candidate','canister/src/fixture.rs').split(start)[1];
 b=b.split(start.includes('"prg-secret32"')?'                "prg-batch-secret32" => {':'            Self::Secret32Batch {')[0];
 assert.equal(normalize(a),normalize(b));
}
const gcFixture=read('candidate','canister/src/fixture.rs').split('                "prg-batch-secret32" => {')[1].split('                "prg-init" |')[0];
for(const fragment of ['fixture_bytes(seed ^ 0x53454544, 0)','Prg::new(query_seed, &session, i, Purpose::Garbling)','session: PrgSession::new(query_seed, &session)'])assert(gcFixture.includes(fragment));
assert.equal((gcFixture.match(/\.fill_secrets\(/g)??[]).length,0,'setup expectation must remain cold');
const referenceSrc=read('candidate','canister/src/bin/reference.rs');
const expectedBranch=referenceSrc.split('let output = if accepted {')[1].split('let actual = secret_batch::probe')[0];
assert(expectedBranch.includes('Prg::new('));assert(!expectedBranch.includes('fill_secrets('));assert(!expectedBranch.includes('query4('));
const oldControl=read('base','run.sh').split('\n').find(line=>line.includes('control) gc_prg_features='));
assert.equal(read('candidate','run.sh').split('\n').find(line=>line.includes('control) gc_prg_features=')),oldControl);
assert(read('candidate','run.sh').split('\n').find(line=>line.includes('selected) gc_prg_features=')).includes('--features prg-query-batch'));
const identity=mode=>new Function('artifact','SUITE','SUITE_NAME',read(mode,'run.mjs').match(/function identity\(artifact\) \{([^]*?)\n\}/)[1]);
const receipt=features=>({receipt:{features,commit:'test',wasmSha256:'test'}});
for(const features of [[],['prg-simd'],['prg-xof4'],['prg-xof4','batched-aes','game-prg-simd'],['prg-xof4','aes-simd','game-prg-simd']]){
 assert.deepEqual(identity('candidate')(receipt(features),SUITE,SUITE_NAME),identity('base')(receipt(features),SUITE,SUITE_NAME));
}
assert.equal(identity('candidate')(receipt(['prg-query-batch']),SUITE,SUITE_NAME).variant,'prg-query-batch');
assert.equal(identity('candidate')(receipt(['prg-xof4','prg-query-batch','aes-simd','game-prg-simd']),SUITE,SUITE_NAME).variant,'prg-xof4+prg-query-batch+game-prg-simd+aes-simd');

const mask=(1n<<64n)-1n;
const fixture=(seed,index=0n)=>{
 const bytes=Buffer.alloc(32);let x=(seed^(index*0xd1342543de82ef95n&mask))&mask;
 for(let off=0;off<32;off+=8){x=(x+0x9e3779b97f4a7c15n)&mask;let v=x;v=((v^(v>>30n))*0xbf58476d1ce4e5b9n)&mask;v=((v^(v>>27n))*0x94d049bb133111ebn)&mask;v^=v>>31n;bytes.writeBigUInt64LE(v,off);}
 return bytes;
};
const seed=BigInt(frozen.seed),querySeed=fixture(seed^0x53454544n),session=fixture(seed^0x47435f42454e4348n);
const context=Buffer.from('p2p-gc-bench/v1/private-rng');
const secret=(query,purpose)=>{
 const suffix=Buffer.alloc(9);suffix.writeBigUInt64LE(query);suffix[8]=purpose;
 return Buffer.from(blake3(Buffer.concat([querySeed,session,suffix]),{context,dkLen:32}));
};
const fnv=bytes=>bytes.reduce((sum,b)=>(sum^BigInt(b))*0x100000001b3n&mask,0xcbf29ce484222325n);
const rol=(v,n)=>((v<<n)|(v>>(64n-n)))&mask;
const newRows=[],byteEquivalence=[];
for(const n of [1,100,1000]){
 const bytes=Array.from({length:n},(_,i)=>secret(BigInt(i),0));
 const checksums=bytes.map(x=>String(fnv(x))),checksum=String(checksums.reduce((s,x)=>rol(s,11n)^BigInt(x),0n));
 const old=frozen.rows.find(row=>row.case_id==='prg-secret32'&&row.batch===n);
 assert.deepEqual(checksums,old.checksums);assert.equal(checksum,old.checksum);
 newRows.push({...old,case_id:'prg-batch-secret32'});
 byteEquivalence.push({batch:n,bytes:32*n,full_output_sha256:sha(Buffer.concat(bytes)),checksums_equal_frozen_prg_secret32:true,aggregate_checksum:checksum});
}
const addedCases=frozen.secret_batch_probe.cases.slice(0,17).map((record,i)=>({...record,profile:3,purpose:i%3,output_offset:(i*7+3)%32}));
const addedExpected=addedCases.map(record=>{
 const first=BigInt(record.first_query),accepted=!record.count||first+BigInt(record.count-1)<=mask;
 const output=accepted?Buffer.concat(Array.from({length:record.count},(_,i)=>secret(first+BigInt(i),record.purpose))):Buffer.alloc(record.count*32,0xa5);
 return {accepted,output:[...output]};
});
const allCases=[...frozen.secret_batch_probe.cases,...addedCases],cohorts=secretBatchCohorts(allCases);
assert.deepEqual(cohorts.map(group=>group.length),[64,4]);
assert.deepEqual(cohorts.map(group=>group.reduce((sum,x)=>sum+x.record.count*32,0)),[24512,4416]);
assert.deepEqual(addedCases.map(x=>x.purpose),Array.from({length:17},(_,i)=>i%3));

let nativeComparison='Not run: pass the freshly root-built native-reference.json as an argument.';
if(process.argv[2]){
 const candidate=JSON.parse(fs.readFileSync(process.argv[2]));
 assert.equal(candidate.rows.length,91);assert.deepEqual(candidate.rows.slice(0,88),frozen.rows);
 assert.deepEqual(candidate.rows.slice(88),newRows);
 for(const key of Object.keys(frozen))if(!['rows','secret_batch_probe'].includes(key))assert.deepEqual(candidate[key],frozen[key],key);
 assert.deepEqual(candidate.secret_batch_probe.cases.slice(0,51),frozen.secret_batch_probe.cases);
 assert.deepEqual(candidate.secret_batch_probe.expected.slice(0,51),frozen.secret_batch_probe.expected);
 assert.deepEqual(candidate.secret_batch_probe.cases.slice(51),addedCases);
 assert.deepEqual(candidate.secret_batch_probe.expected.slice(51),addedExpected);
 nativeComparison={candidate:process.argv[2],sha256:sha(fs.readFileSync(process.argv[2])),old_rows_deep_equal:88,old_probe_records_deep_equal:51,new_rows_deep_equal:3,new_probe_records_noble_equal:17,all_other_reference_fields_deep_equal:true};
}
const result={kind:'Source preservation and pinned Noble full-byte oracle; no build or Wasm execution',frozen_commit:'d4ff60c0b43a1ac957c6999ef7513866ebf7d148',frozen_reference:frozenPath,frozen_reference_sha256:sha(frozenBytes),old_matrix_rows_deep_equal:88,new_labels:['g088','g089','g090'],old_probe_generator_source_preserved:true,original_gc_secret32_constructor_and_kernel_source_preserved:true,old_control_build_features_preserved:true,new_rows_frozen_gc_suite_id:SUITE,byteEquivalence,typed_probe_count:68,cohort_geometry:cohorts.map(group=>({cases:group.length,output_bytes:group.reduce((sum,x)=>sum+x.record.count*32,0)})),new_probe_purposes:[0,1,2],new_probe_atomic_query_rejections:addedExpected.filter(x=>!x.accepted).length,nativeComparison,pass:true};
fs.writeFileSync(`${here}/provenance-result.json`,JSON.stringify(result,null,2)+'\n');
console.log(JSON.stringify(result,null,2));
