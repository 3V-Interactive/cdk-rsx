// Public deterministic benchmark inputs. No production randomness/key API.
// AES-GCM-SIV reference follows RFC8452 with public BigInt POLYVAL and OpenSSL AES.
// Final Ascon reference adapts the CC0 ascon/ascon-c reference, source
//446347f21b209f3921c65ece70027c366cbe1693; existing license/source pins live in
//algo/symmetric/provenance/LICENSE.ascon and ascon.json. BigInt arithmetic is a
//host oracle, not a constant-time production implementation.
import assert from 'node:assert/strict';
import {createCipheriv, createDecipheriv, createHash} from 'node:crypto';

export const ALGORITHMS=Object.freeze({chachapoly:0,xchachapoly:1,aes128gcm:2,aes256gcm:3,aes128gcmsiv:4,aes256gcmsiv:5,ascon:6});
export const BACKENDS=Object.freeze({reference:0,optimized:1,cohort:2,'cohort-poly2':3});
export const BUFFERS=Object.freeze({inplace:0,'record-copy':1,'shared-scratch':2});
export const WIDTHS=Object.freeze([[32,12],[32,24],[16,12],[32,12],[16,12],[32,12],[16,16]]);
const hash=(text)=>createHash('sha256').update(text).digest();
const le=(b)=>{let n=0n;for(let i=b.length-1;i>=0;i--)n=n*256n+BigInt(b[i]);return n;};
const out=(n,size)=>{const b=Buffer.alloc(size);for(let i=0;i<size;i++){b[i]=Number(n&255n);n>>=8n;}return b;};
const xor=(a,b)=>Buffer.from(a.map((v,i)=>v^b[i]));
const pad=(b)=>Buffer.concat([b,Buffer.alloc((16-b.length%16)%16)]);
const ecb=(key,blocks)=>{const c=createCipheriv(`aes-${key.length*8}-ecb`,key,null);c.setAutoPadding(false);return Buffer.concat([c.update(blocks),c.final()]);};
const M128=(1n<<128n)-1n, RED=(1n<<127n)|(1n<<126n)|(1n<<121n)|1n;
function mul(a,b){let r=0n;for(let i=0;i<128;i++){if(b&1n)r^=a;b>>=1n;const high=a>>127n;a=(a<<1n)&M128;if(high)a^=RED;}return r;}
function sivSeal(key,nonce,aad,plain){
  const count=2+key.length/8, derivation=Buffer.alloc(count*16);
  for(let i=0;i<count;i++){derivation.writeUInt32LE(i,i*16);nonce.copy(derivation,i*16+4);}
  const blocks=ecb(key,derivation), parts=[];for(let i=0;i<count;i++)parts.push(blocks.subarray(i*16,i*16+8));
  const material=Buffer.concat(parts), enc=material.subarray(16), inverse=(1n<<127n)|(1n<<124n)|(1n<<121n)|(1n<<114n)|1n;
  const h=mul(le(material.subarray(0,16)),inverse);
  const lengths=Buffer.concat([out(BigInt(aad.length)*8n,8),out(BigInt(plain.length)*8n,8)]);
  const input=Buffer.concat([pad(aad),pad(plain),lengths]);let s=0n;
  for(let i=0;i<input.length;i+=16)s=mul(s^le(input.subarray(i,i+16)),h);
  const value=out(s,16);for(let i=0;i<12;i++)value[i]^=nonce[i];value[15]&=127;
  const tag=ecb(enc,value), initial=Buffer.from(tag);initial[15]|=128;
  const counters=Buffer.alloc(Math.ceil(plain.length/16)*16);let counter=initial.readUInt32LE(0);
  for(let i=0;i<counters.length;i+=16){initial.copy(counters,i);counters.writeUInt32LE(counter,i);counter=(counter+1)>>>0;}
  const stream=ecb(enc,counters),body=xor(plain,stream);return {body,tag};
}
function hchacha(key,nonce){
  const x=new Uint32Array(16),constants=[0x61707865,0x3320646e,0x79622d32,0x6b206574];
  x.set(constants);for(let i=0;i<8;i++)x[4+i]=key.readUInt32LE(i*4);for(let i=0;i<4;i++)x[12+i]=nonce.readUInt32LE(i*4);
  const rot=(v,n)=>(v<<n|v>>>(32-n))>>>0;
  const q=(a,b,c,d)=>{x[a]=(x[a]+x[b])>>>0;x[d]=rot(x[d]^x[a],16);x[c]=(x[c]+x[d])>>>0;x[b]=rot(x[b]^x[c],12);x[a]=(x[a]+x[b])>>>0;x[d]=rot(x[d]^x[a],8);x[c]=(x[c]+x[d])>>>0;x[b]=rot(x[b]^x[c],7);};
  for(let i=0;i<10;i++){q(0,4,8,12);q(1,5,9,13);q(2,6,10,14);q(3,7,11,15);q(0,5,10,15);q(1,6,11,12);q(2,7,8,13);q(3,4,9,14);}
  const result=Buffer.alloc(32);[0,1,2,3,12,13,14,15].forEach((v,i)=>result.writeUInt32LE(x[v],i*4));return result;
}
const M64=(1n<<64n)-1n,RC=[0xf0,0xe1,0xd2,0xc3,0xb4,0xa5,0x96,0x87,0x78,0x69,0x5a,0x4b];
function permute(s,short=false){
  const ror=(v,n)=>((v>>BigInt(n))|(v<<BigInt(64-n)))&M64;
  for(const rc of RC.slice(short?4:0)){
    let [a,b,c,d,e]=s;c^=BigInt(rc);a^=e;e^=d;c^=b;
    let t0=a^(~b&c),t1=b^(~c&d),t2=c^(~d&e),t3=d^(~e&a),t4=e^(~a&b);
    t1^=t0;t0^=t4;t3^=t2;t2=~t2&M64;
    s[0]=(t0^ror(t0,19)^ror(t0,28))&M64;s[1]=(t1^ror(t1,61)^ror(t1,39))&M64;s[2]=(t2^ror(t2,1)^ror(t2,6))&M64;s[3]=(t3^ror(t3,10)^ror(t3,17))&M64;s[4]=(t4^ror(t4,7)^ror(t4,41))&M64;
  }
}
function asconSeal(key,nonce,aad,plain){
  const k=[le(key.subarray(0,8)),le(key.subarray(8))],s=[0x00001000808c0001n,...k,le(nonce.subarray(0,8)),le(nonce.subarray(8))];
  permute(s);s[3]^=k[0];s[4]^=k[1];
  if(aad.length){let offset=0;for(;offset+16<=aad.length;offset+=16){s[0]^=le(aad.subarray(offset,offset+8));s[1]^=le(aad.subarray(offset+8,offset+16));permute(s,true);}
    const tail=aad.subarray(offset);for(let i=0;i<tail.length;i++)s[i>>3]^=BigInt(tail[i])<<BigInt(8*(i%8));s[tail.length>>3]^=1n<<BigInt(8*(tail.length%8));permute(s,true);}
  s[4]^=1n<<63n;const body=Buffer.alloc(plain.length);let offset=0;
  for(;offset+16<=plain.length;offset+=16){s[0]^=le(plain.subarray(offset,offset+8));s[1]^=le(plain.subarray(offset+8,offset+16));out(s[0],8).copy(body,offset);out(s[1],8).copy(body,offset+8);permute(s,true);}
  const tail=plain.subarray(offset);for(let i=0;i<tail.length;i++){s[i>>3]^=BigInt(tail[i])<<BigInt(8*(i%8));body[offset+i]=Number(s[i>>3]>>BigInt(8*(i%8))&255n);}
  s[tail.length>>3]^=1n<<BigInt(8*(tail.length%8));s[2]^=k[0];s[3]^=k[1];permute(s);s[3]^=k[0];s[4]^=k[1];return {body,tag:Buffer.concat([out(s[3],8),out(s[4],8)])};
}
export function seal(algorithm,key,nonce,aad,plain){
  if(algorithm===4||algorithm===5)return sivSeal(key,nonce,aad,plain);
  if(algorithm===6)return asconSeal(key,nonce,aad,plain);
  if(algorithm===1){key=hchacha(key,nonce.subarray(0,16));nonce=Buffer.concat([Buffer.alloc(4),nonce.subarray(16)]);}
  const name=algorithm<=1?'chacha20-poly1305':`aes-${key.length*8}-gcm`;
  const cipher=createCipheriv(name,key,nonce,{authTagLength:16});cipher.setAAD(aad,{plaintextLength:plain.length});
  const body=Buffer.concat([cipher.update(plain),cipher.final()]),tag=cipher.getAuthTag();
  // OpenSSL independently opens its own generated standard AEAD inputs.
  const open=createDecipheriv(name,key,nonce,{authTagLength:16});open.setAAD(aad,{plaintextLength:body.length});open.setAuthTag(tag);
  assert.deepEqual(Buffer.concat([open.update(body),open.final()]),plain);
  return {body,tag};
}
export function population(algorithm,count,size,shared,seed='symmetric-wire-20261025',aadLength=32){
  const [keyLen,nonceLen]=WIDTHS[algorithm];const rows=[];
  for(let i=0;i<count;i++){
    const key=hash(`${seed}/${algorithm}/key/${shared?0:i}`).subarray(0,keyLen),nonce=Buffer.from(hash(`${seed}/${algorithm}/nonce`).subarray(0,nonceLen));nonce.writeBigUInt64BE(BigInt(i),nonceLen-8);
    const aad=Buffer.alloc(aadLength===null?[0,1,15,16,17,32,33][i%7]:aadLength,i&255),plain=Buffer.alloc(size);let offset=0;
    while(offset<size){const block=hash(`${seed}/plain/${i}/${offset}`);block.copy(plain,offset);offset+=block.length;}
    const {body,tag}=seal(algorithm,key,nonce,aad,plain);
    rows.push({key:key.toString('hex'),nonce:nonce.toString('hex'),aad:aad.toString('hex'),plain:plain.toString('hex'),body:body.toString('hex'),tag:tag.toString('hex')});
  }
  assert.equal(new Set(rows.map(r=>r.nonce)).size,count);assert.equal(new Set(rows.map(r=>r.key)).size,shared?1:count);
  return {algorithm,count,size,shared,aadLength,rows};
}
export function request(corpus,{backend=1,buffer=0,pattern='valid',packed=false,control=false}={}){
  const cfg={algorithm:corpus.algorithm,backend,buffer_mode:buffer,control};
  const rows=corpus.rows.map((r,i)=>{const tag=Buffer.from(r.tag,'hex');if(pattern==='invalid'||pattern==='mixed'&&i%2)tag[i%16]^=1;
    return {nonce:Buffer.from(r.nonce,'hex'),aad:Buffer.from(r.aad,'hex'),body:Buffer.from(r.body,'hex'),tag};});
  const keys=Buffer.concat(corpus.rows.slice(0,corpus.shared?1:corpus.count).map(r=>Buffer.from(r.key,'hex')));
  if(!packed)return {config:cfg,keys,records:rows};
  return {config:cfg,keys,nonces:Buffer.concat(rows.map(r=>r.nonce)),tags:Buffer.concat(rows.map(r=>r.tag)),aad:Buffer.concat(rows.map(r=>r.aad)),bodies:Buffer.concat(rows.map(r=>r.body)),body_lengths:rows.map(r=>r.body.length),aad_lengths:rows.map(r=>r.aad.length)};
}
export function validate(reply,corpus,{backend=1,buffer=0,pattern='valid',packed=false,control=false}={}){
  const stats=reply.stats;assert.equal(stats.ok,true,stats.error);assert.equal(stats.logical_operations,corpus.count);assert.deepEqual(stats.config,{algorithm:corpus.algorithm,backend,buffer_mode:buffer,control});
  const contexts=control?0:corpus.shared?1:corpus.count;
  assert.equal(stats.key_contexts_built,backend>=2?0:contexts);assert.equal(stats.key_contexts_dropped,backend>=2?0:contexts);
  assert.equal(stats.cohort_calls,!control&&backend>=2?1:0);assert.equal(stats.cohort_key_inputs,!control&&backend>=2?contexts:0);assert.equal(stats.cohort_workspace_allocations,!control&&backend>=2?2:0);
  const groups=Array.from({length:Math.ceil(corpus.count/4)},(_,i)=>corpus.rows.slice(i*4,i*4+4)).filter(g=>g.length===4&&g.every(r=>r.body.length===g[0].body.length&&r.aad.length===g[0].aad.length)).length;
  assert.equal(stats.cohort_uniform_groups,!control&&backend>=2?groups:0);assert.equal(BigInt(stats.cohort_workspace_bytes)>0n,!control&&backend>=2);assert.equal(stats.within_call_key_reuses,control?0:corpus.count-contexts);
  assert.equal(stats.scratch_allocations,control||buffer===0?0:buffer===1?corpus.count:corpus.size?1:0);
  assert.equal(BigInt(stats.copied_body_bytes),control||buffer===0?0n:2n*BigInt(corpus.count*corpus.size));
  assert.equal(BigInt(stats.ciphertext_bytes),BigInt(corpus.count*corpus.size));assert.equal(BigInt(stats.aad_bytes),BigInt(corpus.rows.reduce((n,r)=>n+r.aad.length/2,0)));
  if(packed){assert.equal(reply.authenticated.length,corpus.count);assert.equal(reply.plaintext.length,corpus.count*corpus.size);assert.deepEqual(reply.body_lengths,Array(corpus.count).fill(corpus.size));}
  else assert.equal(reply.outputs.length,corpus.count);
  for(let i=0;i<corpus.count;i++){
    const ok=!control&&(pattern==='valid'||pattern==='mixed'&&i%2===0),expected=ok?Buffer.from(corpus.rows[i].plain,'hex'):Buffer.alloc(corpus.size);
    const authenticated=packed?reply.authenticated[i]===1:reply.outputs[i].authenticated;
    const body=packed?reply.plaintext.subarray(i*corpus.size,(i+1)*corpus.size):reply.outputs[i].body;
    assert.equal(authenticated,ok,`record${i} verdict`);assert.deepEqual(Buffer.from(body),expected,`record${i} complete plaintext/wipe`);
  }
}
