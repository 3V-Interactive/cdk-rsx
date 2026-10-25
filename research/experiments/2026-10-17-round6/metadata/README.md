# Keep reusable scratch initialized

Status: selected for final combined qualification. Independent source review,
focused native qualification and the complete ordinary screen passed; see
[measured tradeoffs](MEASUREMENTS.md). Baseline is
`0ad1dd5d2ebc913f440fab974686982b75f28477`, measured in
`2026-10-17-045958`. No production source was changed by the experiment author.

The generic `Memory::with_bytes` implementation currently resizes its scratch
vector to every requested length. A short read shrinks that length; a later
larger read then initializes the reused tail with zeroes immediately before the
backing read overwrites it. The candidate retains the vector's initialized
high-water length and reads and lends only `scratch[..len]`. Direct-memory
backends retain their existing lending implementation.

This changes temporary workspace reuse, with no new cache, persisted layout,
admission state, public method or application configuration. It uses initialized
`Vec` storage throughout. The backing receives the same offset and requested
length, and the callback receives exactly that range. A backing error returns
before the callback; a successful retry overwrites the entire exposed prefix.
The unused suffix remains private workspace.

Store's four scratch callers consume the callback slice and compare vector
capacities afterward; none relies on the vector length equalling the request.
Nested loans own separate vectors while their callbacks run, preserving existing
borrow and scratch-return behavior. Hybrid memory still validates and routes the
requested range. Direct Vec and retained-memory implementations already leave
the supplied scratch unchanged, so an exact scratch-length postcondition was
never part of the backend contract.

The expected benefit is fewer redundant initializations during alternating large
and small copying reads. First reads still initialize newly allocated bytes.
This does not imply a fixed IC page-charge saving: existing backing requests are
unchanged, and the effect of removed temporary writes depends on the workload.
The measurement screen covers all 13 collection families at 100, 10,000 and
100,000 records on both placements: 2,940 one-trial cases, including unchanged
ordinary read/mutation APIs and retained controls.

Frozen inputs:

| Input | SHA256 |
| --- | --- |
| `source.patch` | `0f98c5f05c9d2efb6ddc0acad2a95efc14a4330bb83c70fea58ebdf97b47a995` |
| `tests.patch` | `aa106c97e690b3cf4549d0573ad6efaab796d55a73df16e89064df9cdb5ef61b` |
| `tests/scratch_windows.rs` | `7ec25c48195cba5182dbe5abfd2bb5301579bfd9b49cf3d26488e69716c75cd9` |

The four focused tests deliberately inherit the generic `with_bytes` method:

- Alternating long, short, empty and long windows preserve initialized scratch
  while reading and exposing exactly the requested ranges.
- A partial backing error skips the callback; a successful retry and a decoder
  error followed by another read preserve correct bytes.
- Direct lending and Hybrid routing do not depend on scratch length.
- Nested Store Read and Write callbacks preserve their outer views across
  different window sizes, mutation and reopening on both placements.

The focused command is
`cargo test -p cdk-rsx-store --test scratch_windows -- --nocapture`.
Pinned rustfmt and patch application checks passed before measurement. Independent
source review approved both exact patches. The measurement owner completed native
and ordinary IC performance gates; final composed qualification is separate. Broader descriptor-admission or collection-root provenance
ideas are separate hypotheses and are not included in this candidate.
