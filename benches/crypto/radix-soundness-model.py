#!/usr/bin/env python3
"""Exhaustive, independent SMALL additive prime-group proof checks.

These are mathematical models over Z/pZ, not secp256k1 tests, ROM proofs,
implementation tests, or breaks of the reviewed production-parameter protocol.
Uses Python's stdlib only. Run from any directory; stdout is a JSON receipt.
--source-root selects a source checkout; the default is this script's repository.
Captured source bytes and HEAD must remain stable. Unrelated changes are allowed.
"""

import argparse
from fractions import Fraction
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
import platform
import subprocess


DEFAULT_SOURCE_ROOT = Path(__file__).resolve().parents[2]
SOURCE_FILES = [
    'cdk-rsx/ver1/crates/crypto/batch/src/lib.rs',
    'cdk-rsx/ver1/crates/crypto/batch/src/radix_certificate.rs',
    'cdk-rsx/ver1/crates/crypto/batch/src/radix_certificate/grouping.rs',
    'cdk-rsx/ver1/crates/crypto/batch/src/radix_certificate/checkpoints.rs',
    'cdk-rsx/ver1/crates/crypto/batch/src/schnorr_hints.rs',
    'cdk-rsx/ver1/crates/crypto/batch/src/simd_msm.rs',
    'cdk-rsx/ver1/crates/crypto/vendor/k256/src/arithmetic/prepared/schnorr_hints.rs',
    'benches/crypto/canister/src/radix.rs',
    'benches/crypto/canister/src/radix/packed.rs',
    'research/crypto/query-batch-hints.md',
    'research/crypto/benchmarks/2026-10-27-schnorr-radix-r4.md',
]


def dot(left, right, p):
    return sum(a * b for a, b in zip(left, right)) % p


def horner(points, beta, p):
    result = 0
    for point in reversed(points):
        result = (beta * result + point) % p
    return result


def relation(actual, supplied, challenges, p):
    return dot(actual, challenges, p) == dot(supplied, challenges, p)


def exhaustive_inner(p, t, m):
    """ALL nonzero error vectors and ALL independent challenges, fixed W."""
    challenge_size = 1 << t
    assert challenge_size < p
    challenges = list(product(range(challenge_size), repeat=m))
    limit = challenge_size ** (m - 1)
    histogram = {}
    maximizing = None
    errors_checked = 0
    for delta in product(range(p), repeat=m):
        if not any(delta):
            continue
        errors_checked += 1
        successes = sum(dot(delta, r, p) == 0 for r in challenges)
        assert successes <= limit, (p, t, m, delta, successes, limit)
        histogram[successes] = histogram.get(successes, 0) + 1
        if successes == limit:
            maximizing = delta
    assert maximizing is not None  # A single nonzero error hits r_j=0 exactly.

    # Also restrict to columns with identity reconstruction for a FALSE MSM.
    # One base P=1 with scalar 1 gives the actual columns (1,0,...), T=1.
    actual = (1,) + (0,) * (m - 1)
    false_candidates = 0
    both_accepts = 0
    for supplied in product(range(p), repeat=m):
        if horner(supplied, 2, p) != 0:
            continue
        assert supplied != actual
        false_candidates += 1
        successes = sum(relation(actual, supplied, r, p) for r in challenges)
        assert successes <= limit
        both_accepts += successes
    assert false_candidates == p ** (m - 1)
    return {
        'p': p, 't': t, 'columns': m,
        'bad_error_vectors': errors_checked,
        'challenge_tuples_per_vector': len(challenges),
        'maximum_accepting_tuples': limit,
        'maximum_acceptance_fraction': str(Fraction(limit, len(challenges))),
        'maximum_witness_delta': maximizing,
        'success_count_histogram': histogram,
        'false_reconstruction_candidates': false_candidates,
        'both_equations_accepting_pairs': both_accepts,
    }


def exhaustive_outer(p, records):
    """Ideal independent full-order nonzero weights; a0=1, not seeded ChaCha."""
    weights = [(1,) + tail for tail in product(range(1, p), repeat=records - 1)]
    maximum = 0
    maximizing = None
    errors = 0
    for delta in product(range(p), repeat=records):
        if not any(delta):
            continue
        errors += 1
        successes = sum(dot(delta, a, p) == 0 for a in weights)
        # If only delta[0] is bad, a0=1 makes rejection certain.
        if not any(delta[1:]):
            assert successes == 0
        bound = (p - 1) ** (records - 2)
        assert successes <= bound
        if successes > maximum:
            maximum, maximizing = successes, delta
    assert maximum == (p - 1) ** (records - 2)
    return {
        'p': p, 'records': records, 'bad_error_vectors': errors,
        'weight_tuples_per_vector': len(weights),
        'maximum_accepting_tuples': maximum,
        'maximum_acceptance_fraction': str(Fraction(maximum, len(weights))),
        'maximum_witness_delta': maximizing,
        'scope': 'independent fresh ideal weights only; not deterministic transcript sampling',
    }


def checkpoint_suffix(points, beta, p):
    # saved[j-1] is the Horner state after including column j, 1<=j<=m-2.
    saved = [0] * (len(points) - 2)
    state = points[-1]
    for j in range(len(points) - 2, 0, -1):
        state = (beta * state + points[j]) % p
        saved[j - 1] = state
    return tuple(saved)


def checkpoint_accepts(points, saved, beta, p):
    last = len(points) - 1
    for j in range(last):
        following = points[last] if j + 1 == last else saved[j]
        expected = 0 if j == 0 else saved[j - 1]
        if (beta * following + points[j] - expected) % p:
            return False
    return True


def exhaustive_checkpoints(p, m):
    comparisons = 0
    accepted = 0
    for points in product(range(p), repeat=m):
        valid_suffixes = []
        for saved in product(range(p), repeat=m - 2):
            comparisons += 1
            if checkpoint_accepts(points, saved, 2, p):
                valid_suffixes.append(saved)
        if horner(points, 2, p) == 0:
            assert valid_suffixes == [checkpoint_suffix(points, 2, p)]
            accepted += 1
        else:
            assert not valid_suffixes
    return {
        'p': p, 'columns': m, 'point_suffix_pairs': comparisons,
        'accepted_unique_suffixes': accepted,
        'equivalence': 'all recurrences iff Horner identity, exactly one accepted suffix',
    }


def modified_protocol_counterexamples():
    p, beta, challenge_size = 11, 2, 8
    actual = (1, 0)
    rs = list(product(range(challenge_size), repeat=2))

    # Correct columns of an invalid equation pass relation for EVERY challenge.
    assert horner(actual, beta, p) != 0
    assert all(relation(actual, actual, r, p) for r in rs)

    # Zero columns pass reconstruction for EVERY invalid equation.
    zeros = (0, 0)
    assert horner(zeros, beta, p) == 0

    # Reused r: delta=(1,-1), so relation cancels for EVERY r, while T=1.
    reused = (2, p - 1)
    assert horner(reused, beta, p) == 0
    assert all(relation(actual, reused, (r, r), p) for r in range(challenge_size))

    # Challenges disclosed BEFORE W: solve two group-linear equations after r.
    disclosed = (1, 3)
    denominator = (disclosed[1] - beta * disclosed[0]) % p
    w1 = disclosed[0] * pow(denominator, -1, p) % p
    adaptive = ((-beta * w1) % p, w1)
    assert horner(adaptive, beta, p) == 0
    assert relation(actual, adaptive, disclosed, p)

    # Powers of one scalar have a polynomial root bound, not 1/2^t in general.
    poly_actual = (p - 2, 0, 0)
    poly_w = (p - 2, p - 1, 1)
    assert horner(poly_w, beta, p) == 0
    poly_roots = [r for r in range(challenge_size)
                  if relation(poly_actual, poly_w, (1, r, r * r % p), p)]
    assert poly_roots == [0, 1]

    return {
        'scope': 'counterexamples to MODIFIED designs only, not reviewed implementation',
        'p': p, 'beta': beta, 'actual_columns': actual, 'actual_MSM': 1,
        'omit_reconstruction': {'supplied': actual, 'relation_accepts_all_challenges': True},
        'omit_relation': {'supplied': zeros, 'reconstruction_accepts': True},
        'reuse_one_weight': {'supplied': reused, 'both_accept_all_reused_weights': True},
        'adapt_W_after_challenge': {'r': disclosed, 'supplied': adaptive, 'both_accept': True},
        'powers_of_one_weight': {'actual': poly_actual, 'supplied': poly_w,
                                'roots': poly_roots, 'fraction': '2/8 > 1/8'},
    }


def toy_fiat_shamir_grinding():
    # Tiny t deliberately makes deterministic grinding visible. This is not a
    # simulation of SHA-256 at the real security parameter or of curve hardness.
    p, t, m, beta = 11, 2, 3, 2
    actual = (1, 0, 0)
    trials = []
    for tail in product(range(p), repeat=m - 1):
        w0 = -sum(beta ** (j + 1) * value for j, value in enumerate(tail)) % p
        supplied = (w0,) + tail
        # Full fixed toy statement, parameters and all canonical W, before r.
        framed = bytes([p, t, m, beta, *actual, *supplied])
        seed = sha256(b'toy/radix/seed/v1\x00' + framed).digest()
        rs = tuple(sha256(b'toy/radix/column/v1\x00' + seed + j.to_bytes(4, 'little'))
                   .digest()[0] & ((1 << t) - 1) for j in range(m))
        assert horner(supplied, beta, p) == 0
        trials.append((supplied, rs, relation(actual, supplied, rs, p)))
    accepts = [(i + 1, w, r) for i, (w, r, ok) in enumerate(trials) if ok]
    assert accepts  # A reproducible toy example, not a security theorem.
    return {
        'scope': 'tiny t=2 toy hash search, not real-parameter attack or ROM proof',
        'candidates': len(trials), 'accepting_candidates': len(accepts),
        'first_accept': {'trials': accepts[0][0], 'W': accepts[0][1], 'r': accepts[0][2]},
        'note': 'No assertion that this deterministic finite sample equals/bounds 2^-t.',
    }


def arithmetic_bounds():
    n = int('fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141', 16)
    rows = []
    for b in range(8, 33):
        m = (256 + b - 1) // b
        q, rem = divmod(256, b)
        digit_sum = q * ((1 << b) - 1) + ((1 << rem) - 1)
        if b <= 28:
            assert digit_sum < 1 << 32
            # Product diagonal plus incoming carry fits u64 strictly.
            assert digit_sum * ((1 << 32) - 1) + digit_sum - 1 < 1 << 64
        for t in [128, 160]:
            bits = t + b + (m - 1).bit_length()
            c_max = ((1 << t) - 1) * digit_sum
            maximum_group = (1001 - 1 - m) // 2
            folded_bits = bits + (maximum_group - 1).bit_length()
            assert c_max < 1 << bits
            assert maximum_group * c_max < 1 << folded_bits
            assert 1 << folded_bits < n
            rows.append({'b': b, 't': t, 'm': m, 'digit_sum_max': digit_sum,
                         'coefficient_bits': bits, 'max_group': maximum_group,
                         'folded_bits': folded_bits})
    return {'all_50_parameter_bounds_pass': True, 'rows': rows,
            'max_coefficient_bits': max(row['coefficient_bits'] for row in rows),
            'max_folded_bits': max(row['folded_bits'] for row in rows)}


def source_identity(root):
    def git(*args):
        return subprocess.check_output(['git', '-C', str(root), *args], text=True).strip()

    top = Path(git('rev-parse', '--show-toplevel')).resolve()
    if top != root:
        raise ValueError(f'--source-root must be the repository root: {top}')
    # Every recorded path must be tracked; unrelated untracked files are ignored.
    git('ls-files', '--error-unmatch', '--', *SOURCE_FILES)
    return {
        'commit': git('rev-parse', 'HEAD'),
        'SDK_tree': git('rev-parse', 'HEAD:cdk-rsx'),
        'sha256': {name: sha256((root / name).read_bytes()).hexdigest() for name in SOURCE_FILES},
        'tracked_status': git('status', '--porcelain=v1', '--untracked-files=no', '--', *SOURCE_FILES),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, default=DEFAULT_SOURCE_ROOT,
                        help='source repository root (default: this script repository)')
    args = parser.parse_args()
    if not __debug__:
        parser.error('run without Python optimization (-O); model checks use assert')
    root = args.source_root.resolve(strict=True)
    before = source_identity(root)
    result = {
        'status': 'PASS',
        'scope': 'independent exhaustive toy mathematics; no native build, IC run, or security proof',
        'python': platform.python_version(),
        'source_root': str(root),
        'source_commit': before['commit'],
        'SDK_tree': before['SDK_tree'],
        'script_sha256': sha256(Path(__file__).read_bytes()).hexdigest(),
        'source_sha256': before['sha256'],
        'inner_exhaustive': [exhaustive_inner(p, t, m) for p, t, m in [
            (5, 1, 1), (5, 1, 2), (5, 1, 3),
            (5, 2, 1), (5, 2, 2), (5, 2, 3),
            (7, 2, 2), (7, 2, 3), (11, 3, 2), (11, 3, 3)]],
        'outer_exhaustive': [exhaustive_outer(p, 3) for p in [5, 7, 11]],
        'checkpoints_exhaustive': [exhaustive_checkpoints(p, m) for p, m in [(5, 3), (7, 3), (5, 4)]],
        'modified_protocol_counterexamples': modified_protocol_counterexamples(),
        'toy_fiat_shamir_grinding': toy_fiat_shamir_grinding(),
        'arithmetic_bounds': arithmetic_bounds(),
    }
    after = source_identity(root)
    if before['commit'] != after['commit'] or before['sha256'] != after['sha256']:
        raise RuntimeError('captured source bytes or HEAD changed during the model run')
    result['source_status_before_and_after'] = 'captured source bytes and HEAD stable'
    result['tracked_source_dirty'] = bool(before['tracked_status'] or after['tracked_status'])
    result['tracked_source_status_before'] = before['tracked_status']
    result['tracked_source_status_after'] = after['tracked_status']
    result['total_inner_error_challenge_pairs'] = sum(
        row['bad_error_vectors'] * row['challenge_tuples_per_vector']
        for row in result['inner_exhaustive'])
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == '__main__':
    main()
