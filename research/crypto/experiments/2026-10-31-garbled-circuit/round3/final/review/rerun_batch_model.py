#!/usr/bin/env python3
"""Source-mask/schedule ChaCha model, independently anchored by Botan KATs.
Does not compile or execute Rust or claim installed-Wasm equivalence.
SPDX-License-Identifier: MIT
"""
from pathlib import Path
import hashlib, json, random, re, struct

BASE = Path('/dev/shm/gc-prg-batch-r3-20261031')
SOURCE = Path('/srv/shared/code/newstack/crypto/algo/prg/src/wasm_simd.rs')
FIXTURE = BASE/'baseline/crypto/algo/prg/fixtures/ietf-vectors.tsv'
text = SOURCE.read_text()
code = re.sub(r'//[^\n]*', '', text)
MASK = (1 << 32)-1
MAX = 1 << 38

def body(name):
    m = re.search(r'\bfn '+name+r'(?:<[^\n]*>)?\(', code)
    assert m, name
    start=code.index('{',m.end())+1; depth=1; end=start
    while depth:
        if code[end]=='{': depth+=1
        elif code[end]=='}': depth-=1
        end+=1
    return code[start:end-1]

def sha(data): return hashlib.sha256(data).hexdigest()
def shuffle(a,b,mask,width=4):
    raw=struct.pack('<4I',*a)+struct.pack('<4I',*b)
    out=b''.join(raw[i*width:(i+1)*width] for i in mask)
    return list(struct.unpack('<4I',out))
def masks(name):
    m=re.search(r'i8x16_shuffle::<([^>]+)>',body(name))
    return tuple(map(int,m[1].split(',')))
ROT_MASK={k:masks('rol'+str(k)) for k in (8,16)}
for k in (7,12):
    b=body('rol'+str(k))
    assert re.sub(r'\s+','',b)==f'v128_or(u32x4_shl(x,{k}),u32x4_shr(x,{32-k}))'
def rotate(x,k):
    if k in ROT_MASK: return shuffle(x,x,ROT_MASK[k],1)
    return [((v<<k)|(v>>(32-k)))&MASK for v in x]
def add(a,b): return [(x+y)&MASK for x,y in zip(a,b)]
def xor(a,b): return [x^y for x,y in zip(a,b)]
quarter_expected='''let (mut a, mut b, mut c, mut d) = (s[A], s[B], s[C], s[D]);
a = i32x4_add(a, b); d = rol16(v128_xor(d, a));
c = i32x4_add(c, d); b = rol12(v128_xor(b, c));
a = i32x4_add(a, b); d = rol8(v128_xor(d, a));
c = i32x4_add(c, d); b = rol7(v128_xor(b, c));
(s[A], s[B], s[C], s[D]) = (a, b, c, d);'''
assert re.sub(r'\s+','',body('quarter'))==re.sub(r'\s+','',quarter_expected)
def q(s,A,B,C,D):
    a,b,c,d=(s[i] for i in (A,B,C,D))
    a=add(a,b); d=rotate(xor(d,a),16)
    c=add(c,d); b=rotate(xor(b,c),12)
    a=add(a,b); d=rotate(xor(d,a),8)
    c=add(c,d); b=rotate(xor(b,c),7)
    for i,v in zip((A,B,C,D),(a,b,c,d)): s[i]=v

def quarter_calls(s):
    return [tuple(map(int,m)) for m in re.findall(r'quarter::<16,\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+)>',s)]
row_ops=[]
for line in body('row_rounds').splitlines():
    if 'quarter::' in line:
        assert 'quarter::<4, 0, 1, 2, 3>' in line
        row_ops.append(('q',None,None))
    elif '= i32x4_shuffle::' in line:
        m=re.fullmatch(r'\s*s\.0\[(\d)\] = i32x4_shuffle::<([^>]+)>\(s\.0\[\1\], s\.0\[\1\]\);\s*',line)
        assert m,line
        row_ops.append(('shuffle',int(m[1]),tuple(map(int,m[2].split(',')))))
assert len(row_ops)==8
four=body('four_blocks_many')
prefix_calls=quarter_calls(four[:four.index('let mut s =')])
group=four[four.index('for out in output {'):]
first_calls=quarter_calls(group[:group.index('for _ in 1..R::COUNT')])
repeat_calls=quarter_calls(group[group.index('for _ in 1..R::COUNT'):group.index('for i in 0..16')])
assert prefix_calls==[(1,5,9,13),(2,6,10,14),(3,7,11,15)]
assert first_calls==[(0,4,8,12),(0,5,10,15),(1,6,11,12),(2,7,8,13),(3,4,9,14)]
assert repeat_calls==[(0,4,8,12),(1,5,9,13),(2,6,10,14),(3,7,11,15),(0,5,10,15),(1,6,11,12),(2,7,8,13),(3,4,9,14)]
trans=[]
for target,mask,a,b in re.findall(r'let (ab0|ab1|cd0|cd1) = i32x4_shuffle::<([^>]+)>\((\w+), (\w+)\);',four):
    trans.append((target,tuple(map(int,mask.split(','))),a,b))
stores=[]
for block,mask,a,b in re.findall(r'store_group_row\(out, (\d), group, i64x2_shuffle::<([^>]+)>\((\w+), (\w+)\)\);',four):
    stores.append((int(block),tuple(map(int,mask.split(','))),a,b))
assert len(trans)==4 and len(stores)==4

def initial(key,nonce,counter):
    return list(struct.unpack('<4I',b'expand 32-byte k'))+list(struct.unpack('<8I',key))+[counter]+list(struct.unpack('<3I',nonce))

def reference(rounds,state):
    """Ordinary scalar IETF oracle, independent of all parsed SIMD masks."""
    s=list(state)
    def rol(v,n): return ((v<<n)|(v>>(32-n)))&MASK
    def quarter(a,b,c,d):
        s[a]=(s[a]+s[b])&MASK; s[d]=rol(s[d]^s[a],16)
        s[c]=(s[c]+s[d])&MASK; s[b]=rol(s[b]^s[c],12)
        s[a]=(s[a]+s[b])&MASK; s[d]=rol(s[d]^s[a],8)
        s[c]=(s[c]+s[d])&MASK; s[b]=rol(s[b]^s[c],7)
    for _ in range(rounds//2):
        quarter(0,4,8,12); quarter(1,5,9,13); quarter(2,6,10,14); quarter(3,7,11,15)
        quarter(0,5,10,15); quarter(1,6,11,12); quarter(2,7,8,13); quarter(3,4,9,14)
    return struct.pack('<16I',*[(x+y)&MASK for x,y in zip(s,state)])

def row_model(rounds,state):
    s=[state[i:i+4] for i in range(0,16,4)]
    for _ in range(rounds//2):
        for op,index,mask in row_ops:
            if op=='q': q(s,0,1,2,3)
            else: s[index]=shuffle(s[index],s[index],mask)
    return b''.join(struct.pack('<4I',*add(s[i],state[i*4:i*4+4])) for i in range(4))

def four_model(rounds,state,count):
    assert count>=1 and state[12]+4*count<=1<<32
    prefix=[[x]*4 for x in state]
    for call in prefix_calls: q(prefix,*call)
    result=bytearray()
    for index in range(count):
        counter=state[12]+4*index
        s=[v[:] for v in prefix]
        s[12]=list(range(counter,counter+4))
        for call in first_calls: q(s,*call)
        for _ in range(1,rounds//2):
            for call in repeat_calls: q(s,*call)
        feed=[[x]*4 for x in state]; feed[12]=list(range(counter,counter+4))
        s=[add(x,y) for x,y in zip(s,feed)]
        output=bytearray(256)
        for group in range(4):
            env=dict(zip(('a','b','c','d'),s[group*4:group*4+4]))
            for target,mask,a,b in trans: env[target]=shuffle(env[a],env[b],mask)
            for block,mask,a,b in stores:
                value=shuffle(env[a],env[b],mask,8)
                offset=64*block+16*group
                output[offset:offset+16]=struct.pack('<4I',*value)
        result.extend(output)
    return bytes(result)

def reference_bytes(rounds,key,nonce,position,length):
    assert 0<=position<=MAX and 0<=length<=MAX-position
    out=bytearray()
    while length:
        block=reference(rounds,initial(key,nonce,position//64))
        offset=position%64; take=min(64-offset,length)
        out.extend(block[offset:offset+take]); position+=take; length-=take
    return bytes(out)


# The independent scalar oracle and source-parsed quarter arithmetic above are
# inherited unchanged from the direct-writer source verification. The new API
# is checked below, including its distinct-query initialization and 32B stores.
kernel=body('fill_secrets')
batch_calls=quarter_calls(kernel)
assert batch_calls==repeat_calls
trans_batch=[]
for target,mask,a,b in re.findall(r'let (ab0|ab1|cd0|cd1) = i32x4_shuffle::<([^>]+)>\((\w+), (\w+)\);',kernel):
    trans_batch.append((target,tuple(map(int,mask.split(','))),a,b))
stores_batch=[]
for lane,mask,a,b in re.findall(r'store_secret_row\(&mut out\[(\d)\], row, i64x2_shuffle::<([^>]+)>\((\w+), (\w+)\)\);',kernel):
    stores_batch.append((int(lane),tuple(map(int,mask.split(','))),a,b))
assert trans_batch==trans and stores_batch==stores
assert 'for i in 0..8 {' in kernel and 'for row in 0..2 {' in kernel
assert 's.0[13] = i32x4(q0 as i32, q1 as i32, q2 as i32, q3 as i32);' in kernel
assert '(q0 >> 32) as i32' in kernel and '(q3 >> 32) as i32' in kernel
assert '15 => u32::from(purpose)' in kernel and '_ => 0' in kernel
assert 'let first = first_query + group_index as u64 * 4;' in kernel
assert 'let last = out.len() - 1;' in kernel
assert 'let q1 = first.wrapping_add(core::cmp::min(1, last) as u64);' in kernel
assert 'let q2 = first.wrapping_add(core::cmp::min(2, last) as u64);' in kernel
assert 'let q3 = first.wrapping_add(last as u64);' in kernel

UINT64_MAX=(1<<64)-1
def range_ok(first,count):
    assert 0<=first<=UINT64_MAX and 0<=count<=UINT64_MAX
    return count==0 or first+count-1<=UINT64_MAX

def batch_model(rounds,key,first,purpose,output):
    if not range_ok(first,len(output)): return False
    if not output: return True
    init=initial(key,bytes(12),0)
    init[15]=purpose
    initial_vec=[[word]*4 for word in init]
    for offset in range(0,len(output),4):
        count=min(4,len(output)-offset)
        qfirst=first+offset
        queries=[qfirst+min(lane,count-1) for lane in range(4)]
        assert all(0<=query<=UINT64_MAX for query in queries)
        s=[v[:] for v in initial_vec]
        s[13]=[query&MASK for query in queries]
        s[14]=[query>>32 for query in queries]
        for _ in range(rounds//2):
            for call in batch_calls: q(s,*call)
        for i in range(8): s[i]=add(s[i],initial_vec[i])
        for row in range(2):
            env=dict(zip(('a','b','c','d'),s[row*4:row*4+4]))
            for target,mask,a,b in trans_batch: env[target]=shuffle(env[a],env[b],mask)
            for lane,mask,a,b in stores_batch:
                if lane<count:
                    value=shuffle(env[a],env[b],mask,8)
                    output[offset+lane][row*16:row*16+16]=struct.pack('<4I',*value)
    return True

def nonce(query,purpose): return struct.pack('<Q',query)+bytes((purpose,0,0,0))

counts={'botan_scalar_anchors':0,'batch_calls':0,'secret_outputs':0,'range_rejections':0,'empty_max_queries':0,'partial_final_groups':0}
# Independently anchor all three round counts before the new API differential.
for line in FIXTURE.read_text().splitlines()[1:]:
    name,rounds,key,source_nonce,n,position,answer=line.split('\t')
    rounds=int(rounds); key=bytes.fromhex(key); n=bytes.fromhex(n); position=int(position)
    expected=bytes.fromhex(answer)
    assert reference_bytes(rounds,key,n,position,len(expected))==expected,name
    # The unchanged row kernel is independently checked against the same KAT
    # bytes, including all offsets and counter starts in these records.
    remaining=len(expected); pos=position; actual=bytearray()
    while remaining:
        block=row_model(rounds,initial(key,n,pos//64))
        skip=pos%64; take=min(64-skip,remaining)
        actual.extend(block[skip:skip+take]);pos+=take;remaining-=take
    assert actual==expected,name
    counts['botan_scalar_anchors']+=1
assert counts['botan_scalar_anchors']==88
rng=random.Random(0x20261031)
for rounds in (8,12,20):
    for key in (bytes(32),bytes([255])*32,bytes(range(32)),rng.randbytes(32)):
        for purpose in (0,1,127,128,255):
            for first in (0,1,255,256,(1<<32)-3,(1<<32)-2,(1<<32)-1,1<<32,(1<<63)-1,(1<<64)-18,(1<<64)-5,(1<<64)-1):
                for count in (0,1,2,3,4,5,7,8,9,15,16,17):
                    output=[bytearray([0xa5]*32) for _ in range(count)]
                    before=[bytes(x) for x in output]
                    accepted=batch_model(rounds,key,first,purpose,output)
                    assert accepted==range_ok(first,count)
                    counts['batch_calls']+=1
                    if not accepted:
                        assert [bytes(x) for x in output]==before
                        counts['range_rejections']+=1
                    else:
                        for index,secret in enumerate(output):
                            expected=reference(rounds,initial(key,nonce(first+index,purpose),0))[:32]
                            assert secret==expected,(rounds,first,purpose,count,index)
                            counts['secret_outputs']+=1
                        if count%4: counts['partial_final_groups']+=1
                        if count==0 and first==UINT64_MAX: counts['empty_max_queries']+=1
# Large actual batch and high-word carry, ending exactly at maximum query.
for rounds in (8,12,20):
    key=rng.randbytes(32)
    for first in (0,(1<<32)-500,UINT64_MAX-999):
        output=[bytearray([0x93]*32) for _ in range(1000)]
        assert batch_model(rounds,key,first,255,output)
        for index,secret in enumerate(output):
            assert secret==reference(rounds,initial(key,nonce(first+index,255),0))[:32]
        counts['batch_calls']+=1;counts['secret_outputs']+=len(output)
# Allocation-free range checks, including lengths no machine can allocate.
range_cases=0
for first in (0,1,2,UINT64_MAX-2,UINT64_MAX-1,UINT64_MAX):
    for count in (0,1,2,3,4,UINT64_MAX-1,UINT64_MAX):
        actual=range_ok(first,count)
        expected=count==0 or count-1<=UINT64_MAX-first
        assert actual==expected
        range_cases+=1
receipt={
 'status':'PASS',
 'scope':'Independent scalar KAT anchors, source-parsed SIMD quarter/transpose emulator, and reviewed distinct-query batch initializer/output model; not Rust or IC execution',
 'source_sha256':sha(SOURCE.read_bytes()),
 'lib_sha256':sha((SOURCE.parent/'lib.rs').read_bytes()),
 'tests_sha256':sha((SOURCE.parent/'tests.rs').read_bytes()),
 'fixture_sha256':sha(FIXTURE.read_bytes()),
 'counts':counts,'allocation_free_range_cases':range_cases,
 'batch_quarters':batch_calls,'output_transposes':trans_batch,'output_lane_stores':stores_batch,
 'rng_seed':'0x20261031','no_compilation_or_server':True,
}
p=Path('/dev/shm/gc-ot-ic-r3-20261031/final-source-review/batch-model-rerun.json');p.write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt,indent=2))
