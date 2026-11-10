import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {seal,population,request,WIDTHS} from './symmetric-wire-vectors.mjs';
const hex=(s)=>Buffer.from(s,'hex');
test('NIST GCM and RFC8452 SIV published answers',()=>{
  const a=seal(2,Buffer.alloc(16),Buffer.alloc(12),Buffer.alloc(0),Buffer.alloc(16));assert.equal(a.body.toString('hex'),'0388dace60b6a392f328c2b971b2fe78');assert.equal(a.tag.toString('hex'),'ab6e47d42cec13bdf53a67b21257bddf');
  const b=seal(4,hex('01000000000000000000000000000000'),hex('030000000000000000000000'),Buffer.alloc(0),Buffer.alloc(0));assert.equal(b.tag.toString('hex'),'dc20e2d83f25705bb49e439eca56de25');
  const c=seal(5,hex('0100000000000000000000000000000000000000000000000000000000000000'),hex('030000000000000000000000'),Buffer.alloc(0),hex('0100000000000000'));assert.equal(c.body.toString('hex'),'c2ef328e5c71c83b');assert.equal(c.tag.toString('hex'),'843122130f7364b761e0b97427e3df28');
});
test('Final Ascon oracle checks every retained official AEAD KAT',async()=>{
  const text=await readFile(new URL('../../cdk-rsx/ver1/crates/crypto/symmetric/tests/vectors/LWC_AEAD_KAT_128_128.txt',import.meta.url),'utf8');let count=0;
  for(const record of text.trim().split(/\n\s*\n/)){
    const r=Object.fromEntries(record.split(/\r?\n/).filter(l=>l.includes('=')).map(l=>l.split('=').map(v=>v.trim())));
    const {body,tag}=seal(6,hex(r.Key),hex(r.Nonce),hex(r.AD),hex(r.PT));assert.equal(Buffer.concat([body,tag]).toString('hex'),r.CT.toLowerCase());count++;
  }
  assert.equal(count,100);
});
test('Live records and packed arenas preserve exact100 distinct incoming records',()=>{
  for(let algorithm=0;algorithm<7;algorithm++)for(const shared of [false,true]){
    const corpus=population(algorithm,100,32,shared),a=request(corpus,{pattern:'mixed'}),b=request(corpus,{pattern:'mixed',packed:true});
    assert.equal(a.keys.length,WIDTHS[algorithm][0]*(shared?1:100));assert.equal(a.records.length,100);
    assert.deepEqual(Buffer.concat(a.records.map(r=>r.body)),b.bodies);assert.deepEqual(Buffer.concat(a.records.map(r=>r.tag)),b.tags);assert.equal(b.bodies.length,3200);
    assert.equal(new Set(corpus.rows.map(r=>r.plain)).size,100);assert.equal(new Set(corpus.rows.map(r=>r.nonce)).size,100);
  }
});
