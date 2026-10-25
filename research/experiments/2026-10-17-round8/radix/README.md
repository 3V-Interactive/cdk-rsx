# Borrowed Radix mutations

Baseline `80b18c3`; selected source is the
[successor overlay](successor/overlay/ver1/crates/cdk-rsx-collections/src/radix.rs).
Use [successor/candidate.patch](successor/candidate.patch), SHA-256
`30d1ba284143a310dd3effc6db01ce988ceb80b97d76a45a7f40793bb397805b`.
The [manifest](successor/manifest.json) pins source and focused tests.

The mutation walk borrows prefixes and routing bytes until a structural change
needs an owned Node. Fitting terminal writes publish only the existing 20-byte
presence/value envelope. Format4, object/wire profiles, reference accounting,
structural repair and cursor invalidation are unchanged.

The original frozen patch and failed native receipt are retained for provenance.
Its generic test array inferred `[i32; 16]`, an external value, while its allocation
assertion intended inline `[u8; 16]`. The successor makes that type explicit;
production source and every assertion are unchanged.

Independent source review and 40 focused native executions passed. An unchanged
12-case native diagnostic records dense terminal backing writes of 2112 → 20 bytes,
with every other traffic counter and allocation statistic unchanged. These are
requested bytes, not IC region charges or transient allocations.

Ordinary IC screen `140600` passed all 306 cases: 206 improvements, 90 ties and
10 losses; every observed memory metric ties. At 100,000 entries, population
improves 25.48% retained / 24.12% stable, insert32 improves 18.72% / 17.93%,
and bounded full clear improves 22.82% / 21.05%. Lookup controls tie. The losses
are all size100 insertion/population, at most 2.70% body instructions. This is
one exploratory candidate trial against three control trials.

Provisionally selected, pending final combined-build qualification. Detailed
mechanism, caveats and linked receipts are in the
[research note](../../2026-10-17-collection-notes/2026-10-17-round8-radix.md). No additional algorithm
variant, legacy reader or benchmark fixture change is included.
