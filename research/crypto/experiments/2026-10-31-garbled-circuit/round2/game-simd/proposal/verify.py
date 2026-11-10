#!/usr/bin/env python3
"""Lane math/KAT check only. Does not compile or claim Wasm execution."""
import hashlib
import json
import pathlib
import random
import re

BASE = pathlib.Path(__file__).resolve().parent
SOURCE = (BASE / "wasm_simd.rs").read_text()
FIXTURE = pathlib.Path("/srv/shared/code/newstack/crypto/algo/prg/fixtures/ietf-vectors.tsv")
MASK = (1 << 32) - 1

def numbers(text):
    return tuple(int(x.strip()) for x in text.split(","))

def rotation_mask(name):
    return numbers(re.search(r"fn " + name + r"\(.*?i8x16_shuffle::<([^>]+)>", SOURCE, re.S)[1])

ROT16 = rotation_mask("rol16")
ROT8 = rotation_mask("rol8")
PERMS = [(int(i), numbers(p)) for i, p in re.findall(
    r"s\.0\[(\d)\]\s*=\s*i32x4_shuffle::<([^>]+)>", SOURCE)]
QUADS = [tuple(map(int, quad)) for quad in re.findall(
    r"quarter::<16,\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+)>", SOURCE)]
TRANSPOSE32 = [numbers(x) for x in re.findall(r"let (?:ab|cd)[01]\s*=\s*i32x4_shuffle::<([^>]+)>", SOURCE)]
TRANSPOSE64 = [numbers(x) for x in re.findall(r"i64x2_shuffle::<([^>]+)>", SOURCE)]
assert len(PERMS) == 6 and len(QUADS) == 8
assert len(TRANSPOSE32) == 4 and len(TRANSPOSE64) == 4

def rot(x, count):
    return ((x << count) & MASK) | (x >> (32 - count))

def byte_shuffle_word(x, permutation):
    return int.from_bytes(bytes(x.to_bytes(4, "little")[i] for i in permutation), "little")

def vrot(x, count):
    if count in (8, 16):
        indices = ROT8 if count == 8 else ROT16
        raw = b"".join(word.to_bytes(4, "little") for word in x)
        raw = bytes(raw[i] for i in indices)
        return [int.from_bytes(raw[i:i+4], "little") for i in range(0, 16, 4)]
    return [rot(word, count) for word in x]

def add(a, b):
    return [(x + y) & MASK for x, y in zip(a, b)]

def xor(a, b):
    return [x ^ y for x, y in zip(a, b)]

def vector_quarter(s, indices):
    a, b, c, d = [s[i][:] for i in indices]
    a = add(a, b); d = vrot(xor(d, a), 16)
    c = add(c, d); b = vrot(xor(b, c), 12)
    a = add(a, b); d = vrot(xor(d, a), 8)
    c = add(c, d); b = vrot(xor(b, c), 7)
    for index, value in zip(indices, [a, b, c, d]):
        s[index] = value

def initial(key, nonce, counter):
    out = [int.from_bytes(b"expand 32-byte k"[i:i+4], "little") for i in range(0, 16, 4)]
    out += [int.from_bytes(key[i:i+4], "little") for i in range(0, 32, 4)]
    out += [counter] + [int.from_bytes(nonce[i:i+4], "little") for i in range(0, 12, 4)]
    return out

def scalar_block(rounds, state):
    s = state[:]
    for _ in range(rounds // 2):
        for a, b, c, d in [(0,4,8,12),(1,5,9,13),(2,6,10,14),(3,7,11,15),
                           (0,5,10,15),(1,6,11,12),(2,7,8,13),(3,4,9,14)]:
            s[a] = (s[a] + s[b]) & MASK; s[d] = rot(s[d] ^ s[a], 16)
            s[c] = (s[c] + s[d]) & MASK; s[b] = rot(s[b] ^ s[c], 12)
            s[a] = (s[a] + s[b]) & MASK; s[d] = rot(s[d] ^ s[a], 8)
            s[c] = (s[c] + s[d]) & MASK; s[b] = rot(s[b] ^ s[c], 7)
    return b"".join(((x+y)&MASK).to_bytes(4,"little") for x,y in zip(s,state))

def row_block(rounds, state):
    s = [state[4*i:4*i+4] for i in range(4)]
    for _ in range(rounds // 2):
        vector_quarter(s, (0,1,2,3))
        for i, perm in PERMS[:3]: s[i] = [s[i][j] for j in perm]
        vector_quarter(s, (0,1,2,3))
        for i, perm in PERMS[3:]: s[i] = [s[i][j] for j in perm]
    words = sum(s, [])
    return b"".join(((x+y)&MASK).to_bytes(4,"little") for x,y in zip(words,state))

def shuffle32(a, b, perm):
    both = a + b
    return [both[i] for i in perm]

def shuffle64(a, b, perm):
    pairs = [a[:2], a[2:], b[:2], b[2:]]
    return sum([pairs[i] for i in perm], [])

def four_blocks(rounds, state):
    assert state[12] <= MASK - 3
    s = [[state[i]] * 4 for i in range(16)]
    s[12] = [state[12] + lane for lane in range(4)]
    initial_vectors = [v[:] for v in s]
    for _ in range(rounds // 2):
        for indices in QUADS: vector_quarter(s, indices)
    s = [add(a,b) for a,b in zip(s, initial_vectors)]
    out = [bytearray() for _ in range(4)]
    for group in range(4):
        a,b,c,d = s[4*group:4*group+4]
        ab0 = shuffle32(a,b,TRANSPOSE32[0]); ab1 = shuffle32(a,b,TRANSPOSE32[1])
        cd0 = shuffle32(c,d,TRANSPOSE32[2]); cd1 = shuffle32(c,d,TRANSPOSE32[3])
        combinations = [(ab0,cd0),(ab0,cd0),(ab1,cd1),(ab1,cd1)]
        for lane, ((left,right), perm) in enumerate(zip(combinations, TRANSPOSE64)):
            out[lane] += b"".join(x.to_bytes(4,"little") for x in shuffle64(left,right,perm))
    return b"".join(out)

def simd_bytes(rounds, key, nonce, position, length):
    out = bytearray()
    while len(out) < length:
        state = initial(key, nonce, position // 64)
        if position % 64 == 0 and length-len(out) >= 256:
            buf = four_blocks(rounds, state); take = 256
        else:
            buf = row_block(rounds, state)[position % 64:]
            take = min(len(buf), length-len(out))
        out += buf[:take]; position += take
    return out

rng = random.Random(0x20261031)
block_checks = 0
for rounds in [8,12,20]:
    for case in range(16):
        key = rng.randbytes(32); nonce = rng.randbytes(12)
        for counter in [0,1,2,255,65535,(1<<31),MASK-3]:
            state = initial(key, nonce, counter)
            assert row_block(rounds,state) == scalar_block(rounds,state)
            expected = b"".join(scalar_block(rounds,initial(key,nonce,counter+j)) for j in range(4))
            assert four_blocks(rounds,state) == expected
            block_checks += 5
        for counter in [MASK-2,MASK-1,MASK]:
            state = initial(key,nonce,counter)
            assert row_block(rounds,state) == scalar_block(rounds,state)
            block_checks += 1

kat_count = 0
for line in FIXTURE.read_text().splitlines()[1:]:
    name, rounds, key, source_nonce, nonce, position, expected = line.split("\t")
    key = bytes.fromhex(key); nonce = bytes.fromhex(nonce); expected = bytes.fromhex(expected)
    assert simd_bytes(int(rounds),key,nonce,int(position),len(expected)) == expected, name
    kat_count += 1
result = {
    "source_sha256": hashlib.sha256(SOURCE.encode()).hexdigest(),
    "fixture_sha256": hashlib.sha256(FIXTURE.read_bytes()).hexdigest(),
    "method": "Independent scalar reference vs source-mask/source-quarter-schedule vector lane emulation",
    "profiles_rounds": [8,12,20],
    "individual_block_comparisons": block_checks,
    "upstream_frozen_kats": kat_count,
    "left_rotate_8_byte_shuffle": ROT8,
    "left_rotate_16_byte_shuffle": ROT16,
    "row_permutations": PERMS,
    "native_compiled": False,
    "wasm_compiled_or_executed": False,
    "performance_measured": False,
    "result": "PASS mathematical and known-answer checks; actual Wasm qualification still required",
}
(BASE / "verification.json").write_text(json.dumps(result,indent=2)+"\n")
print(json.dumps(result,indent=2))
