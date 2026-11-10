import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
const root='/dev/shm/gc-prg-batch-bench-r3-20261031';
const bench='/crypto/bench/garbled-circuit';
const old=await import(`${root}/baseline${bench}/matrix.mjs`);
const fresh=await import(`${root}/candidate${bench}/matrix.mjs`);
assert.equal(old.matrix().length,79);
assert.equal(fresh.matrix().length,88);
assert.deepEqual(fresh.matrix().slice(0,79),old.matrix());
assert.deepEqual(fresh.blockedRows(),old.blockedRows());
const unchanged={};
for(const file of ['canister/src/game_prg.rs','canister/src/aes32.rs','canister/src/xof.rs','canister/Cargo.toml']) {
 const a=await readFile(root+'/baseline'+bench+'/'+file),b=await readFile(root+'/candidate'+bench+'/'+file);
 assert.deepEqual(a,b);unchanged[file]=createHash('sha256').update(a).digest('hex');
}
const added=fresh.matrix().slice(79);
assert.ok(added.every(row=>row.case_id.endsWith('.batch-secret32')&&row.prg_bytes===0));
const result={status:'PASS',original_rows_preserved:79,added_rows:9,
 original_label_range:['g000','g078'],new_label_range:['g079','g087'],
 blocked_rows_unchanged:52,byte_identical_files:unchanged,
 scope:'Source/host matrix preservation; not compiled Rust or IC execution'};
await writeFile(root+'/proof/preservation.json',JSON.stringify(result,null,2)+'\n');
console.log(JSON.stringify(result,null,2));
