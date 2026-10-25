# Aeris implementation provenance

Primary specification: Yuvaraj Chesetti, Navid Eslami, Huanchen Zhang, Niv Dayan
and Prashant Pandey, *Aeris Filter: A Strongly and Monotonically Adaptive Range
Filter*, Proceedings of the ACM on Management of Data 4(1), article 7 (2026),
<https://doi.org/10.1145/3786621>, sections 3.1–3.2 and Figure 5. The supplied
<https://prashantpandey.github.io/assets/pdf/uploads/sigmod26_skiqf.pdf> serves
this Aeris paper despite the filename. The paper states CC BY 4.0.

Reference repository: <https://github.com/saltsystemslab/AerisFilter>, commit
`c6056288b621715e1123d43e8bd9e0c5b79f4ed6`, BSD-3-Clause, SALT Systems Lab.
Metadata, license and `adaptiveqf/src/{gqf,arqf}.c` were inspected, especially
the reference's distinct-memento padding convention. The license is preserved
in `LICENSE.aeris-reference`. This is independently authored scalar Rust, not a
line-by-line port of the reference's compact integer/SIMD implementation.

Implemented: integer partitions and exact distinct sorted suffixes; quotient
runs and prefix-free growing fingerprints; the three occupied, keepsake-end and
extension metadata bits, including the dual end-of-run use; a first extension
of one memento width followed by whole-slot extensions; lexicographic extension
ordering; packed suffix lists terminated by remaining-slot length or descending
zero padding. False-positive refinement rehashes and redistributes every key in
each affected keepsake, including real query-partition keys outside the queried
range. Subsequent insertion chooses a distinguishing prefix. Deletion retains
an encoded suffix while another backing key still shares its fingerprint and
suffix; a filter positive alone never authorizes removal.

The caller supplies a complete authoritative exact-key slice, within max_keys,
for refinement and before deletion. This is an intentional unoptimized backing
access API; the collection does not implement the paper's B-epsilon-tree reverse
map, expansion, rejuvenation or concurrency. The slice must describe the same
dataset and be coupled to updates synchronously. Structural consistency checks
cannot establish external authority. Queries take `&self` and never adapt;
refinement requires a mutable committed update because IC query writes vanish.

Scope is finite: fixed quotient geometry, explicit key/displacement/95%-slot
budgets and a pinned 128-bit hash formed from domain-separated XXH64 outputs.
Failure to distinguish within the configured hash-length budget or fit the
proposed encoding returns unchanged. No unbounded strong/monotonic-adaptivity
guarantee is claimed; successful splits never shorten existing fingerprints for
an unchanged dataset. Newly inserted keys change that dataset. Point-only
configurations retain one suffix bit to preserve a nonzero first extension.
Fixed slot widths round to whole bytes. Queries decode a bounded image; updates
stage a bounded proposed image and publish aligned nodes, with faults trapping
for IC rollback and no journal. All Global vectors/maps are transient.

Root admission includes `AERIS_POLICY`, the value-specific
`AerisConfig::contract()` and normal Minima/collection policies. The policy
also depends on Memento's shared range/bit helpers. Native tests preserve Figure
5-style bit fixtures, the full 128-bit boundary, exact range/membership oracles,
shared-suffix deletion, complete-backing rejection, unchanged budget failure,
provider reopen and foreign-root rejection. IC lifecycle/cost qualification is
separate.
