# OmniSketch provenance and scope

Independent implementation of Wieger R. Punter, Odysseas Papapetrou and Minos
Garofalakis, *OmniSketch: Multi-dimensional update stream analytics with
arbitrary predicates*, The VLDB Journal 35, article 9 (2026),
DOI [10.1007/s00778-025-00960-6](https://link.springer.com/article/10.1007/s00778-025-00960-6).
The precise implemented algorithm is Section 3.2's **S1 cash-register / append-only
OmniSketch**: per-attribute Count-Min arrays, bottom-B common record signatures
per cell, intersection across every selected row and attribute, and equation
(4)'s `n_max/B` scaling. Unsampled streams (`n_max<B`) use scaling one, because
the complete signatures are present. This implements equality conjunctions over
arbitrary subsets of configured attributes. It does not implement dyadic ranges,
general Boolean expressions or Section 4's S2 / bounded-deletion extension.

The paper is open access under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The authors' linked [wiegerpunter/omnisketch](https://github.com/wiegerpunter/omnisketch)
reference was reviewed at `8dc67b5e2e4a46550424fa0d2bf8f457f6d67060`. Its
repository does not include a license granting redistribution of the OmniSketch
implementation. No reference code was copied, translated or vendored. This
Rust code was independently authored from the paper and retains the workspace
Apache-2.0 license. It replaces the paper's red-black sample trees with fixed
sorted arrays, and uses pinned 64-bit XXH64 signatures instead of 32-bit
MurmurHash; these are explicit representation/hash choices in CONTRACT.

Each record append has a globally unique identity and immutable configured
attribute values. Repeated IDs, updates, deletes and signed multiplicities are
unsupported. Disjoint merge requires record IDs to be disjoint between source
streams. The bounded sketch cannot verify uniqueness, immutability or global
disjointness without the original stream; no exact-presence or receipt cache is
introduced. The total append count is retained separately and guards overflow
before mutation. Every cell count is bounded by that total. A query estimate is
not a membership decision or an exact count. Small sample intersections have
poor relative accuracy, and Count-Min collisions can add false positives.
The explicit ROWS/WIDTH/SAMPLES configuration is pinned; no epsilon/delta
guarantee is claimed automatically for arbitrary caller-selected geometry.

Physical representation: one aligned 4 KiB node per cell, with LE u64 count,
LE u32 sample length, four reserved zero bytes, sorted unique LE u64 signatures
and unused zero padding. ATTRS in 1..=8, ROWS in 1..=8, WIDTH in 1..=256,
SAMPLES in 2..=510, and at most 4096 nodes bound work and physical space.
Collection allocation owns complete aligned 64 KiB blocks. Default three-attribute
geometry uses 288 nodes / 18 blocks; it does not imply small physical cost.
Canonical record and attribute FixedKey bytes use the crate's pinned XXH64,
domain-separated for sampling / attributes / per-attribute rows. Signature
collisions are a finite 64-bit statistical limitation. CONTRACT pins all
geometry, encoding, hash, key and interpretation sources; merge also checks
retained seeds. The descriptor retains only Collection, immutable seed, count
and PhantomData. Queries and merge additionally use bounded `SAMPLES*8` stack
bytes; selected cell indices take 512 bytes. No provider or workspace is retained.

Native tests independently reconstruct all Count-Min counts and bottom samples,
check equation (4) on reference samples, test exact unsampled conjunctions,
compare disjoint merge with complete replay, run seeded conjunction ensembles,
verify overflow/configuration/authority rejection without mutation, exercise
full u64 signatures / bounded sample replacement / corrupt headers, and compile
NyxusData and invalid-geometry admission. Native tests do not qualify actual
wasm64 lifecycle, rollback or IC execution costs.
