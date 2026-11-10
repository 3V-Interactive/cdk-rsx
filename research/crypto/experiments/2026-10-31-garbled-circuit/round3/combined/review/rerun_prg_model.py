#!/usr/bin/env python3
"""Source-mask/schedule ChaCha model, independently anchored by Botan KATs.
Does not compile or execute Rust or claim installed-Wasm equivalence.
SPDX-License-Identifier: MIT
"""
from pathlib import Path
import hashlib, json, random, re, struct

BASE = Path('/dev/shm/gc-prg-r3-20261031')
SOURCE = BASE/'direct-writer/crypto/algo/prg/src/wasm_simd.rs'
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

class Model:
    """Explicit writer model; source text is separately inspected and hashed."""
    def __init__(self,rounds,key,nonce,position):
        assert 0<=position<=MAX
        self.rounds=rounds; self.state=initial(key,nonce,(position//64)&MASK)
        self.cache=bytearray([0xc3]*64); self.cached=64
        self.position=position-position%64
        if position%64:
            self.fill(bytearray(position%64))
    def snapshot(self):
        return (tuple(self.state),bytes(self.cache),self.cached,self.position)
    def fill(self,output):
        end=self.position+len(output)
        if end>MAX or end>=(1<<64): return False
        if not output: return True
        at=0
        if self.cached!=64:
            take=min(64-self.cached,len(output))
            output[:take]=self.cache[self.cached:self.cached+take]
            self.cached+=take; at+=take
        groups=(len(output)-at)//256
        if groups:
            length=groups*256
            output[at:at+length]=four_model(self.rounds,self.state,groups)
            self.state[12]=(self.state[12]+4*groups)&MASK; at+=length
        while len(output)-at>=64:
            output[at:at+64]=row_model(self.rounds,self.state)
            self.state[12]=(self.state[12]+1)&MASK; at+=64
        if at<len(output):
            tail=len(output)-at
            block=row_model(self.rounds,self.state)
            complete_rows=tail//16
            # Match direct-row stores and the cached partial-row copy.
            direct=complete_rows*16
            output[at:at+direct]=block[:direct]
            self.cache[direct:]=block[direct:]
            output[at+direct:]=self.cache[direct:tail]
            self.state[12]=(self.state[12]+1)&MASK
            self.cached=tail
        self.position=end
        return True

counts={'row_blocks':0,'four_lane_blocks':0,'botan_kats':0,'chunked_streams':0,'terminal_fills':0,'atomic_rejections':0,'geometry_cases':0}
rng=random.Random(0x20261031)
for rounds in (8,12,20):
    for index in range(64):
        key=rng.randbytes(32); nonce=rng.randbytes(12)
        counter=([0,1,2,3,255,256,0x7ffffffe,0xfffffffc,0xfffffffd,0xfffffffe,0xffffffff]+[rng.randrange(1<<32)])[index%12]
        state=initial(key,nonce,counter)
        assert row_model(rounds,state)==reference(rounds,state)
        counts['row_blocks']+=1
        if counter<=0xfffffffc:
            group_count=min(1+index%5,((1<<32)-counter)//4)
            actual=four_model(rounds,state,group_count)
            expect=b''.join(reference(rounds,initial(key,nonce,counter+i)) for i in range(4*group_count))
            assert actual==expect
            counts['four_lane_blocks']+=4*group_count

for line in FIXTURE.read_text().splitlines()[1:]:
    name,rounds,key,source_nonce,nonce,position,answer=line.split('\t')
    rounds=int(rounds); key=bytes.fromhex(key); nonce=bytes.fromhex(nonce); position=int(position)
    expected=bytes.fromhex(answer)
    assert reference_bytes(rounds,key,nonce,position,len(expected))==expected,name
    actual=bytearray([0x5a]*len(expected)); m=Model(rounds,key,nonce,position)
    assert m.fill(actual) and actual==expected,name
    counts['botan_kats']+=1
assert counts['botan_kats']==88

for rounds in (8,12,20):
    key=rng.randbytes(32); nonce=rng.randbytes(12)
    for offset in (0,1,31,32,63,64,65,255,256,257,(1<<32)-1,1<<32):
        for chunk in (1,3,16,31,32,63,64,65,127,128,129,255,256,257,511):
            length=1025; expected=reference_bytes(rounds,key,nonce,offset,length)
            m=Model(rounds,key,nonce,offset); output=bytearray()
            while len(output)<length:
                n=min(chunk,length-len(output)); part=bytearray([0x93]*n)
                assert m.fill(part); output.extend(part)
                before=m.snapshot(); assert m.fill(bytearray()) and m.snapshot()==before
            assert bytes(output)==expected and m.position==offset+length
            counts['chunked_streams']+=1
    # Exercise every partial-row and cached-head geometry, followed by groups.
    for prefix in range(1,64):
        for follow in (1,15,16,17,31,32,33,63,64,65,255,256,257):
            m=Model(rounds,key,nonce,0)
            a=bytearray([0xa5]*prefix); b=bytearray([0x5a]*follow)
            assert m.fill(a) and m.fill(b)
            assert bytes(a+b)==reference_bytes(rounds,key,nonce,0,prefix+follow)
            counts['geometry_cases']+=1
    for offset in range(258):
        start=MAX-offset
        for length in (0,1,2,15,16,17,31,32,33,63,64,65,127,128,129,255,256,257,258):
            m=Model(rounds,key,nonce,start); data=bytearray([0x79]*length); before=m.snapshot()
            accepted=m.fill(data); counts['terminal_fills']+=1
            if length>offset:
                assert not accepted and m.snapshot()==before and data==bytes([0x79])*length
                counts['atomic_rejections']+=1
            else:
                assert accepted and data==reference_bytes(rounds,key,nonce,start,length)
                assert m.position==start+length
                if m.position==MAX:
                    before=m.snapshot(); poison=bytearray([0xa5])
                    assert not m.fill(poison) and poison==bytes([0xa5]) and m.snapshot()==before
                    assert m.fill(bytearray()) and m.snapshot()==before
                    counts['atomic_rejections']+=1
# Exhaust all length/offset residues for arbitrary legal upper-domain tails.
# The mathematical bound in proof.md extends this finite residue check to all
# positions and lengths in the 2^38 domain.
for offset in range(64):
    for length in range(1025):
        cached=(64-offset)%64
        head=min(cached,length); groups=(length-head)//256
        remaining=length-head-256*groups
        blocks,tail=divmod(remaining,64)
        assert head+256*groups+64*blocks+tail==length
        assert 0<=tail<64 and 0<=blocks<4

receipt={
 'status':'PASS','scope':'Independent scalar oracle vs source-parsed SIMD masks/schedules and independently reviewed writer model; not Rust execution or an IC measurement',
 'source_sha256':sha(SOURCE.read_bytes()),'lib_sha256':sha((SOURCE.parent/'lib.rs').read_bytes()),
 'fixture_sha256':sha(FIXTURE.read_bytes()),'counts':counts,
 'parsed_prefix_quarters':prefix_calls,'parsed_first_group_quarters':first_calls,'parsed_repeat_quarters':repeat_calls,
 'parsed_row_operations':row_ops,'parsed_transposes':trans,'parsed_stores':stores,
 'rot8_mask':ROT_MASK[8],'rot16_mask':ROT_MASK[16],
 'residue_geometry_checks':64*1025,
 'rng_seed':'0x20261031','no_compilation_or_server':True,
}
path=Path('/dev/shm/gc-ot-ic-r3-20261031/source-review/prg-proposer-model-rerun.json'); path.write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt,indent=2))
