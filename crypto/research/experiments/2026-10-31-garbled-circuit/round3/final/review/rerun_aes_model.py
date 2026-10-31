#!/usr/bin/env python3
"""Source-model qualification only: this does not compile or execute Rust/Wasm.

The candidate S-box gate expressions and exact byte shuffle immediates are read
from the proposed Rust sources. The independent AES oracle uses GF(2^8) inversion,
FIPS round equations and OpenSSL. No Cargo, Rust compiler or IC host is involved.
"""
from pathlib import Path
import argparse,hashlib,json,random,re,subprocess,shutil
OPENSSL=shutil.which("openssl") or "/nix/store/y490z63bh4d0yqh55fqvplnkn9kfda3r-openssl-3.4.3-bin/bin/openssl"
BASE=Path('/dev/shm/gc-aes-simd-r3-20261031/scratch-reuse')
SRC=Path('/srv/shared/code/newstack/crypto/algo/aes/src')
MASK=(1<<128)-1

# Independent polynomial arithmetic and FIPS AES-128 oracle.
def mul(a,b):
    out=0
    for _ in range(8):
        out ^= a * (b&1)
        a=((a<<1)^ (0x11b if a&128 else 0)) &255
        b >>=1
    return out

def power(a,n):
    out=1
    while n:
        if n&1:out=mul(out,a)
        a=mul(a,a);n>>=1
    return out

def sbox_math(x):
    inv=power(x,254)
    return inv ^ (((inv<<1)|(inv>>7))&255) ^ (((inv<<2)|(inv>>6))&255) ^ (((inv<<3)|(inv>>5))&255) ^ (((inv<<4)|(inv>>4))&255) ^ 0x63

def expand(key):
    out=[list(key)]
    rcon=1
    for r in range(10):
        old=out[-1]
        temp=[sbox_math(old[13]),sbox_math(old[14]),sbox_math(old[15]),sbox_math(old[12])]
        temp[0]^=rcon
        nxt=[old[j]^temp[j] for j in range(4)]
        for j in range(4,16):nxt.append(old[j]^nxt[j-4])
        out.append(nxt)
        rcon=mul(rcon,2)
    return out

def shift_bytes(a,power=1):return [a[4*((c+power*r)%4)+r] for c in range(4) for r in range(4)]
def mix_bytes(a):
    out=[]
    for c in range(4):
        x=a[c*4:c*4+4]
        out += [mul(x[r],2)^mul(x[(r+1)%4],3)^x[(r+2)%4]^x[(r+3)%4] for r in range(4)]
    return out

def aes_math(key,block):
    keys=expand(key)
    state=[x^y for x,y in zip(block,keys[0])]
    for r in range(1,11):
        state=shift_bytes([sbox_math(x) for x in state])
        if r<10:state=mix_bytes(state)
        state=[x^y for x,y in zip(state,keys[r])]
    return bytes(state)

# The exact proposed Rust S-box circuit, lifted without changing expressions.
def make_sbox():
    source=(SRC/'simd128/sbox.rs').read_text()
    body=[]
    for line in source.splitlines():
        line=line.strip()
        if line.startswith('let ') or re.match(r'state\[\d\] =',line):
            line=line.removeprefix('let ').removesuffix(';')
            assert re.fullmatch(r'[a-z0-9_\[\] =&^]+',line),line
            body.append('    '+line)
    namespace={}
    exec('def candidate_sbox(state):\n'+'\n'.join(body),{'__builtins__':{}},namespace)
    return namespace['candidate_sbox']
BP=make_sbox()

def actual_perms():
    source=(SRC/'simd128/vector.rs').read_text()
    out={}
    for name,body in re.findall(r'pub\(super\) fn (rotate_\d_\d|final_rows)\(self\) -> Self \{(.*?)(?=\n    \})',source,re.S):
        simd=re.search(r'i8x16_shuffle::<([0-9, ]+)>',body)
        native=re.search(r'from_le_bytes\(\[([^]]*(?:\][^]]*)*)\]\)',body)
        vals=[int(s) for s in simd.group(1).split(',')]
        native_vals=[int(s) for s in re.findall(r'b\[(\d+)\]',body)]
        assert vals==native_vals,(name,vals,native_vals)
        out[name]=vals
    assert len(out)==9,out
    return out
PERMS=actual_perms()

def perm(v,p):
    raw=v.to_bytes(16,'little')
    return int.from_bytes(bytes(raw[i] for i in p),'little')

def shr16(x,n):return sum(((x>>(i*16)&65535)>>n)<<(i*16) for i in range(8))
def shl16(x,n):return sum((((x>>(i*16)&65535)<<n)&65535)<<(i*16) for i in range(8))
def ortho(q):
    q=q[:]
    for n,pairs,byte in [(1,[(1,0),(3,2),(5,4),(7,6)],0x55),(2,[(2,0),(3,1),(6,4),(7,5)],0x33),(4,[(4,0),(5,1),(6,2),(7,3)],0x0f)]:
        mask=int.from_bytes(bytes([byte])*16,'little')
        for a,b in pairs:
            t=(q[a]^shr16(q[b],n))&mask
            q[a]^=t;q[b]^=shl16(t,n)
    return q

def pack(blocks):return ortho([int.from_bytes(b,'little') for b in blocks]+[0]*(8-len(blocks)))
def unpack(q):return [v.to_bytes(16,'little') for v in ortho(q)]

def mc(q,r):
    b=[perm(x,PERMS[f'rotate_1_{r}']) for x in q]
    s=[x^y for x,y in zip(q,b)]
    t=[s[7],s[0]^s[7],s[1],s[2]^s[7],s[3]^s[7],s[4],s[5],s[6]]
    return [b[i]^perm(s[i],PERMS[f'rotate_2_{r}'])^t[i] for i in range(8)]

def encode_keys(keys):
    out=[]
    for r,k in enumerate(keys):
        if r!=10:k=shift_bytes(k,-r)
        if r:k=[x^0x63 for x in k]
        out.append([int.from_bytes(bytes(255 if x>>p&1 else 0 for x in k),'little') for p in range(8)])
    return out

def candidate(key,blocks,round_keys=None):
    keys=encode_keys(expand(key)) if round_keys is None else round_keys
    q=[x^k for x,k in zip(pack(blocks),keys[0])]
    for r in range(1,10):
        BP(q)
        q=mc(q,r%4)
        q=[x^k for x,k in zip(q,keys[r])]
    q=[perm(x,PERMS['final_rows']) for x in q]
    BP(q)
    q=[x^k for x,k in zip(q,keys[10])]
    return unpack(q)[:len(blocks)]

def write_zero_keys():
    keys=encode_keys(expand(bytes(16)))
    text='''// Public AES-128 all-zero-key round schedule, already in the byte-fixsliced
// layout. Generated from independent GF(2^8) FIPS key expansion by
// check_model.py. Includes absorbed S-box NOT constants for rounds 1..10.
// Shared by ZeroKeyAes128; this public data needs no secret-owner wipe.
static PUBLIC_ZERO_KEYS: [[[u8; 16]; 8]; 11] = [\n'''
    for r,key in enumerate(keys):
        text+=f'    [ // round {r}\n'
        for x in key:text+='        ['+', '.join(f'0x{b:02x}' for b in x.to_bytes(16,'little'))+'],\n'
        text+='    ],\n'
    text+='];\n'
    (SRC/'simd128/zero_keys.rs').write_text(text)
    return keys

def openssl(key,blocks):
    p=subprocess.run([OPENSSL,'enc','-aes-128-ecb','-e','-K',key.hex(),'-nopad'],input=b''.join(blocks),capture_output=True,check=True)
    return [p.stdout[i:i+16] for i in range(0,len(p.stdout),16)]

def qualify_gc_fixtures():
    fixture=Path('/srv/shared/code/newstack/crypto/algo/garbled-circuit/fixtures/reference-vectors.json')
    document=json.loads(fixture.read_text())
    zero=bytes(16)
    def xor(*args):return bytes(a for a in [__import__('functools').reduce(int.__xor__, xs) for xs in zip(*args)])
    def hash_batch(labels,tweaks):
        inputs=[]
        for label,tweak in zip(labels,tweaks):
            value=int.from_bytes(label,'little')
            doubled=((value<<1)&MASK) ^ (0x87 if value>>127 else 0)
            inputs.append((doubled ^ tweak).to_bytes(16,'little'))
        return [xor(x,y) for x,y in zip(candidate(zero,inputs),inputs)]
    hashes=document['hash_vectors']
    for offset in range(0,len(hashes),4):
        rows=hashes[offset:offset+4]
        actual=hash_batch([bytes.fromhex(row['label_hex']) for row in rows],[int(row['tweak_decimal']) for row in rows])
        assert [x.hex() for x in actual]==[row['hash_hex'] for row in rows]
    evaluations=0
    gates=document['half_gate_vectors']
    # Pair independent garbler gates, using eight real AES block lanes.
    for offset in range(0,len(gates),2):
        rows=gates[offset:offset+2]
        labels=[];tweaks=[]
        for row in rows:
            labels += [bytes.fromhex(row[key+'_hex']) for key in ('a0','a1','b0','b1')]
            tweaks += [int(row['generator_tweak_decimal'])]*2+[int(row['evaluator_tweak_decimal'])]*2
        hashed=hash_batch(labels,tweaks)
        for lane,row in enumerate(rows):
            a0,a1,b0,b1=labels[lane*4:lane*4+4]
            ha0,ha1,hb0,hb1=hashed[lane*4:lane*4+4]
            delta=bytes.fromhex(row['delta_hex'])
            tg=xor(ha0,ha1,delta if b0[0]&1 else zero)
            te=xor(hb0,hb1,a0)
            assert (tg+te).hex()==row['table_tg_te_hex']
            for evaluation in row['evaluations']:
                a=bytes.fromhex(evaluation['a_label_hex']);b=bytes.fromhex(evaluation['b_label_hex'])
                ha,hb=hash_batch([a,b],[int(row['generator_tweak_decimal']),int(row['evaluator_tweak_decimal'])])
                out=xor(ha,tg if a[0]&1 else zero,hb,xor(te,a) if b[0]&1 else zero)
                assert out.hex()==evaluation['output_label_hex']
                evaluations+=1
    return {'gc_frozen_hash_vectors':len(hashes),'gc_frozen_half_gate_tables':len(gates),'gc_frozen_gate_evaluations':evaluations,'gc_fixture_sha256':hashlib.sha256(fixture.read_bytes()).hexdigest()}

def main():
    parser=argparse.ArgumentParser();parser.add_argument('--write-zero-keys',action='store_true')
    args=parser.parse_args()
    keys=write_zero_keys() if args.write_zero_keys else encode_keys(expand(bytes(16)))
    # Every input bit of the 1024-bit orthogonalization and its exact transpose.
    for b in range(8):
        for j in range(16):
            for p in range(8):
                raw=[bytes(16) for _ in range(8)]
                x=bytearray(16);x[j]=1<<p;raw[b]=bytes(x)
                q=pack(raw)
                expected=[0]*8;expected[p]=1<<(8*j+b)
                assert q==expected,(b,j,p)
                assert unpack(q)==raw
    # Full AES S-box truth table, across every byte and every active lane.
    for base in (0,128):
        raw=[bytes((base+b*16+j)&255 for j in range(16)) for b in range(8)]
        q=pack(raw);BP(q)
        for p in (0,1,5,6):q[p]^=MASK
        assert unpack(q)==[bytes(sbox_math(x) for x in b) for b in raw]
    rng=random.Random(0x20261031)
    # The byte-matrix equation independently proves each fixed-round linear map.
    for r in range(4):
        for _ in range(64):
            raw=[rng.randbytes(16) for _ in range(8)]
            actual=unpack(mc(pack(raw),r))
            expected=[bytes(shift_bytes(mix_bytes(shift_bytes(list(b),r)),-r)) for b in raw]
            assert actual==expected,r
    known=[(bytes.fromhex('000102030405060708090a0b0c0d0e0f'),bytes.fromhex('00112233445566778899aabbccddeeff'),bytes.fromhex('69c4e0d86a7b0430d8cdb78070b4c55a')),(bytes(16),bytes(16),bytes.fromhex('66e94bd4ef8a2c3b884cfa59ca342b2e'))]
    for key,pt,ct in known:
        assert aes_math(key,pt)==ct
        for n in (1,2,4,8):assert candidate(key,[pt]*n)==[ct]*n
    # Distinct and reversed lanes, varied widths, 256 independent general keys.
    aes_blocks=0
    for i in range(256):
        key=rng.randbytes(16)
        blocks=[rng.randbytes(16) for _ in range(8)]
        reference=openssl(key,blocks)
        for n in (1,2,4,8):
            actual=candidate(key,blocks[:n])
            assert actual==reference[:n],(i,n)
            assert candidate(key,list(reversed(blocks[:n])))==list(reversed(reference[:n])),(i,n,'reverse')
            aes_blocks+=2*n
        # The independent math AES is also cross-checked with OpenSSL.
        assert aes_math(key,blocks[0])==reference[0]
    for _ in range(64):
        blocks=[rng.randbytes(16) for _ in range(8)]
        assert candidate(bytes(16),blocks,keys)==openssl(bytes(16),blocks)
    gc=qualify_gc_fixtures()
    files={str(p.relative_to(BASE)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((BASE/'proposal').rglob('*')) if p.is_file()}
    result={'scope':'Rust-source model only; Rust/Wasm execution and IC costs remain unmeasured','openssl_version':subprocess.check_output([OPENSSL,'version'],text=True).strip(),'orthogonalization_basis_bits':1024,'sbox_truth_table_inputs':256,'linear_layer_batches':256,'linear_layer_blocks':2048,'general_keys':256,'general_key_candidate_blocks':aes_blocks,'zero_key_candidate_blocks':512,'fips_known_answers':2,'status':'PASS','source_sha256':files}
    result.update(gc)
    (Path('/dev/shm/gc-ot-ic-r3-20261031/final-source-review/aes-reuse-model-rerun.json')).write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))

if __name__=='__main__':main()
