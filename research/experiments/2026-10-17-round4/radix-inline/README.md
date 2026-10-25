# Inline fixed Radix values

This isolated candidate targets the selected-value indirection left after the
previous pooling optimization. The baseline is `c2ae4fa`, with the full
`2026-10-17-032600` benchmark. No result is claimed before the matched native and
actual IC runs.

## Representation

For a codec whose compiled `FIXED_SIZE` is at most 16 and whose
`REFERENCE_DEPTH` is `Some(0)`, the existing sixteen-byte node value field holds
its canonical encoding directly. This includes zero-width values. Variable,
reference-bearing, unknown-reference-depth and wider fixed codecs retain the
current external payload path: private pool through 1024 complete encoded bytes,
ordinary allocation above that. Eligibility concerns canonical encoded width,
not Rust layout, object ABI width, or the external payload's framing overhead.

Node sizes and adaptive fanouts are unchanged:

| Header bytes | Meaning |
| --- | --- |
| 0..2 | Compressed prefix length |
| 2..4 | Child count |
| 4 | Terminal presence flag, newly using formerly zeroed space |
| 5..8 | Unused |
| 8..24 | Inline canonical bytes or the existing external descriptor |
| 24..40 | Prefix overflow allocation identity |
| 40..56 | Inline key prefix |
| 56..64 | Unused |

The compiled value profile determines the field's interpretation. There is no
per-value dynamic union tag. A separate presence flag makes an absent value
independent of its bits: empty encodings, sixteen zero bytes and bytes whose low
bit resembles an external descriptor tag remain ordinary present values.

`FORMAT` advances to 3. The selected inline profile and exact width enter the
Radix resource schema, which also enters its recursive contract. Two codecs with
the same application schema but different inline eligibility therefore cannot
open the same resource accidentally. There is no old-format reader or migration
for this unreleased prototype change.

## Ownership and initialized-byte proof

Every node serializer starts with a fully zeroed buffer of its exact private
slot length. Its sole value writer sets the presence flag and both value words
for `Some`; `None` leaves the flag and field zero. All node loads, routing reads,
splits, growth, saves and merges use this common field representation. Existing
owned cursor frames copy those sixteen bytes and retain their normal revision,
Store identity and liveness checks. No borrowed node bytes escape.

Inline encoding uses the codec's canonical `encode_fixed` capability before any
persistent mutation. A compile-time assertion requires the fixed width to fit
its declared maximum. The sixteen-byte local buffer begins initialized, and only
the exact compiled prefix is decoded. Key-only lookup, key iteration, overwrite,
remove and clear do not call the value decoder. Errors from value decoding remain
ordinary value-read errors; encoding failures precede mutation.

The compiled reference-depth proof makes inline values incapable of owning
resource edges. Their replacement and removal need no payload allocation,
payload read, reference ledger or payload free. Structural node slots still use
the same public Store author API. External values retain the previous exact
length checks, reference multiplicity ledger, retain-before-release ordering,
pool fallback, retirement and cursor authority rules unchanged. The Store has no
Radix-specific knowledge or privileged path.

## Measurement and qualification

The ART author describes embedding tuple identifiers in pointer slots to remove
an indirection in [Viktor Leis's dissertation, section 3.2](https://mediatum.ub.tum.de/doc/1306494/1306494.pdf).
That is a mechanism precedent, not an IC performance result. Here the existing
terminal-node read already includes the sixteen bytes, so inlining removes a
dependent selected-value read without enlarging the node or speculatively reading
neighbors. It can also remove payload-slot allocation and reclamation. Remaining
routing, key materialization and codec work are separate costs.

The IC research lane supports testing this mechanism directly. The stable
baseline get/contains gap suggests a page-access cost but does not establish an
80k-instruction saving for every value. Measure both placements, point and batch
get beside contains, inserts and replacements, scans, bounded clear and committed
allocation. The existing six-cohort Radix catalog supplies the standalone screen;
the keyless values iterator is a different candidate and is not bundled here.

Focused native tests cover widths 0/1/8/16 and external controls, all-zero/high-bit
encodings, fanout transitions, split/merge/reopen, mutation errors, decoder
avoidance, stale cursors, rollback and schema mismatch. Existing ownership and
conversion suites remain required. Actual IC qualification must cover zero-width
and all-zero sixteen-byte terminals, width/external controls, traps, root upgrades
and reference-bearing fallback. The exact two-file patch passed independent
source review (SHA-256 `c27112cf1e25b1ab4db6ad87f04b35be098edc957345605b50f6f474ad932ea4`).
The manifest pins the reviewed source/test bytes and records the earlier freeze;
execution and performance qualification remain pending.
