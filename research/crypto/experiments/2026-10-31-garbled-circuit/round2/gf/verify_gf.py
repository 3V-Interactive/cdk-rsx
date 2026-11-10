#!/usr/bin/env python3
"""Independent GF-double differential; prints a receipt without modifying source or frozen evidence."""
import csv
import difflib
import hashlib
import json
from pathlib import Path
import random

ROOT = next(p for p in Path(__file__).resolve().parents if (p / '.git').exists())
SCRATCH = None  # This reusable verifier writes only its JSON stdout.
SOURCE = ROOT / 'crypto/algo/garbled-circuit/src/hash.rs'
MASK64 = (1 << 64) - 1
MASK128 = (1 << 128) - 1

OLD = '''pub fn gf_double(label: &Label) -> Label {
    let mut result = [0u8; 16];
    let mut carry = 0;
    for i in 0..16 {
        let next = label[i] >> 7;
        result[i] = (label[i] << 1) | carry;
        carry = next;
    }
    result[0] ^= 0x87 & 0u8.wrapping_sub(carry);
    result
}'''
NEW = '''pub fn gf_double(label: &Label) -> Label {
    let lo = u64::from_le_bytes(label[..8].try_into().unwrap());
    let hi = u64::from_le_bytes(label[8..].try_into().unwrap());
    let reduction = 0u64.wrapping_sub(hi >> 63) & 0x87;
    let next_lo = (lo << 1) ^ reduction;
    let next_hi = (hi << 1) | (lo >> 63);
    let mut result = [0u8; 16];
    result[..8].copy_from_slice(&next_lo.to_le_bytes());
    result[8..].copy_from_slice(&next_hi.to_le_bytes());
    result
}'''


def bytewise(label):
    result = bytearray(16)
    carry = 0
    for i, value in enumerate(label):
        result[i] = ((value << 1) | carry) & 255
        carry = value >> 7
    result[0] ^= 0x87 * carry
    return bytes(result)


def two_words(label):
    lo = int.from_bytes(label[:8], 'little')
    hi = int.from_bytes(label[8:], 'little')
    reduction = (- (hi >> 63) & MASK64) & 0x87
    next_lo = ((lo << 1) & MASK64) ^ reduction
    next_hi = ((hi << 1) & MASK64) | (lo >> 63)
    return next_lo.to_bytes(8, 'little') + next_hi.to_bytes(8, 'little')


def polynomial(label):
    value = int.from_bytes(label, 'little')
    return (((value << 1) & MASK128) ^ (0x87 * (value >> 127))).to_bytes(16, 'little')


def check(label):
    assert len(label) == 16
    expected = bytewise(label)
    assert two_words(label) == expected == polynomial(label), label.hex()


def main():
    source_before = SOURCE.read_bytes()
    source_text = source_before.decode()
    assert source_text.count(OLD) == 1 or source_text.count(NEW) == 1, 'Unexpected GF implementation'
    check(bytes(16))
    for bit in range(128):
        check((1 << bit).to_bytes(16, 'little'))
    boundaries = [0, MASK128, 1 << 127, (1 << 127) - 1, (1 << 127) | 1,
                  MASK64, 1 << 64, MASK64 << 64, (1 << 64) | (1 << 63),
                  0x0123456789abcdef_fedcba9876543210,
                  0xaaaaaaaaaaaaaaaa_5555555555555555]
    for value in boundaries:
        check(value.to_bytes(16, 'little'))
    seeds = [0, 1, 0xc0ffee, 0x0123456789abcdef, MASK64]
    per_seed = 20000
    for seed in seeds:
        rng = random.Random(seed)
        for _ in range(per_seed):
            check(rng.getrandbits(128).to_bytes(16, 'little'))
    fixture_path = ROOT / 'crypto/algo/garbled-circuit/fixtures/hash-vectors.tsv'
    fixtures = list(csv.DictReader(fixture_path.open(), delimiter='\t'))
    assert len(fixtures) == 12
    for row in fixtures:
        label = bytes.fromhex(row['label_hex'])
        check(label)
        assert two_words(label).hex() == row['doubled_hex']
    patch = ''.join(difflib.unified_diff(
        source_text.replace(NEW, OLD).splitlines(keepends=True),
        source_text.replace(OLD, NEW).splitlines(keepends=True),
        fromfile='a/crypto/algo/garbled-circuit/src/hash.rs',
        tofile='b/crypto/algo/garbled-circuit/src/hash.rs'))
    assert SOURCE.read_bytes() == source_before, 'Main source changed during the review'
    receipt = {
        'status': 'PASS', 'scope': 'Mathematical/source proposal only; no Cargo compilation, no IC performance claim',
        'source': str(SOURCE), 'source_sha256': hashlib.sha256(source_before).hexdigest(),
        'zero': 1, 'one_bit_basis_cases': 128, 'boundary_cases': len(boundaries),
        'random_cases': len(seeds) * per_seed, 'random_seeds': [str(s) for s in seeds],
        'independent_fixture_rows': len(fixtures),
        'fixture_sha256': hashlib.sha256(fixture_path.read_bytes()).hexdigest(),
        'patch_sha256': hashlib.sha256(patch.encode()).hexdigest(),
        'main_source_modified': False,
        'linearity_argument': 'All three maps are GF(2)-linear. Agreement on all 128 unit vectors and zero proves equality for every 128-bit input; seeded random and fixture cases separately check byte conversions and reduction boundaries.',
        'xor_decision': 'No proposal: qualified Work::kernel XOR arm already contains two v128.load, one v128.xor and one v128.store.'
    }
    print(json.dumps(receipt, indent=2))


if __name__ == '__main__':
    main()
