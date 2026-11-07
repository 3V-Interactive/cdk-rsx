# Shared source/target migration image — batch 14

Lane C starts at factory `4776fd2a4`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; see the
[reviewed follow-up](../parallel-batch14.md). SDK source and the runtime-fix
counter **2** are unchanged. Development attempts are not qualified exports.
The final joined attempt remains **open**: both it and its semantic-control
path reached the ordinary 90-second cap. They export no downstream contract.
Only the separate byte-query equivalence proof completed formal admission;
source controls and finite native witnesses are complementary results.

## Actual-source attempt and constructed boundary

The [runner](../../tools/migration_reuse.py) retains the complete production
`map_build.rs`. Its sole import insertion resolves the fixture's explicit Vec;
the inverse must recover the entire original file. Actual `Node::leaf`, node
capacity, degree, header and target-size constants are selected separately.
File/fragment hashes and canonical reconstruction bind every source selection.
There is no replacement implementation of Drain, next or recursive build.

The formal cut begins at an **explicitly constructed completed-child boundary**
of a valid five-row height-one tree: the first target child is live; both rows
of the source-left leaf have been consumed; the root cursor points at its
separator; an exhausted left frame is still on the stack. These are initial
facts, not proved history. The attempt invokes complete actual `Drain::next` and authors obligations
for exhausted-left release, exact separator consumption, and preservation of
the pending root frame and unread right leaf. These obligations have not
completed verification. The exact selected `values` callback and the
actual parent-builder separator branch invoke an effectful mapper that allocates,
reads and frees scratch storage. That allocation must reuse the returned source
slot while the right leaf remains unread. The actual height/distribution code
supplies the second-child index and count; neither the earlier child build nor
the later right-child build is executed by this formal cut.

One actual Global `Box<Image>` owns six typed node slots. Its explicit checked
returned-slot stack/fresh-bump allocator writes only empty returned/fresh slots;
the fixture asserts that source release follows exact local-row consumption
and child release. Pending-source protection and byte preservation are
explicit executable obligations of the unqualified attempt, not assumptions
or completed theorems. Every finite pending node/row/byte/child position is enumerated directly.
A separate proof checks equivalence of reducing an exterior byte query
before/after the native-width cast.
The completed target child, exterior typed slot and an arbitrary byte of an
independent actual Box are framed. Checked exclusive reentry precedes each
reference reconstructed from the enclosing image pointer.

The owner guard destroys the remaining fixture image at the cut. This is actual
Box cleanup, not a proof that the remaining source subtree was consumed or its
nested fields retired. The earlier child's content and consumption/retirement
facts are supplied by construction. The authored transition obligations target precisely its new separator
conversion and source-leaf release/reuse; the capped run establishes none of
those as a completed formal contract.

## Native complete caller and explicit seams

A separate native witness executes the **complete actual** `values`/Drain/
recursive-build caller on five rows, with five effectful mapper allocations in
that same owning image. Three scalar patterns are checked for each of two target
layouts: capacity 3 retains a height-one tree; capacity 7 yields a five-row leaf.
It checks whole target order/values, conversion and release counts, resource
identity ledgers, source-slot reuse, exterior frames and complete node-image
retirement. This finite native witness is complementary testing, not a formal
whole-caller theorem. Four existing full SDK Hylix transform tests are a reusable separate
complement using the production storage/codec path; this cohort did not rerun
them.

All results share explicit lower seams: the row codec is a compact three-byte
typed representation, not the production width-sized byte codec; its declared
widths specialize the actual geometry expression. The six-cell Option vector
is the earlier finite sequence embedding, not a standard-Vec refinement. Block
values denote slots, not production Arena generation/offset tokens. Numeric
adopted/removed identities and their retirement ledger are not physical nested
owner permissions. Production Arena/provider/TLS refinement, arbitrary counts
and histories, reachability of the formal initial boundary from a complete
source call, physical nested-owner transfer, complete migration, the general
[batch-13 builder contract](migration-builder-batch13.md), total termination and
Wasm/IC rollback remain open. There are no continuation messages or journals;
the product migration policy remains one synchronous DTS upgrade.

The semantic negative retains every body and falsely denies the reached source
slot reuse. A separate resealed mutation replaces the actual finished-source
release and must be rejected by canonical-source admission before verification.
An independent source inventory enumerates all authored assertion/cover helpers.
The cut excludes only the unreachable whole-image-empty and source-branch-release
assertions, with explicit labels in the manifest. Ordinary Kani safety and
unwinding checks stay enabled: global unwind 9, the sole identity-bound actual
Drain loop at 3, and 90 seconds per harness. Insufficient bounds fail checks.

## Qualification and development history

Whole five-row joined SAT attempts and the earlier three-row actual prefix hit
the unchanged 90-second harness cap. They establish no positive theorem; they
were not relabeled as a weaker success. Constructed-boundary attempts also capped, including direct boundary
initialization and complete finite pending-frame enumeration. The latter
finished its core SAT/UNSAT decisions but exceeded the unchanged total harness
cap during remaining verifier processing. None exports a checked join. Source order was not
changed: an actual height-one build runs child(2), separator, child(2), never
separate leaf builds for the separator. The complete caller is retained only as
the native witness above. No proof check was disabled and no budget was raised.

```sh
python3 -B verification/tools/migration_reuse.py all
# The attempt/negative suites explicitly retain UNQUALIFIED_HARNESS_CAP.
# Neither is a downstream proof producer until its full admission succeeds.
python3 -B verification/tools/migration_reuse.py audit --output ORIGINAL --seal-sha256 SHA
PYTHONPATH=verification/tools python3 -B -m unittest test_migration_reuse
```

Generated outputs live in ignored `verification/tmp/`. Original artifacts, seals
and checkout identities are retained through integration review; only authored
source, reproducible runners and these concise scope notes belong in Git.


## Frozen original cohort

Producer `3790edb6d9acdf7177c7596c675f10ce2fdf72fc` includes the common
batch-14 admission/process changes; SDK source stays at the pin above.

| Original suffix | Result |
| --- | --- |
| `194345Z-attempt-f428e9b6` | Unqualified: ordinary 90-second harness cap; no joined contract |
| `194526Z-observer-ecf1b173` | Byte-query cast equivalence proved, 80 ms |
| `194532Z-negative-ef1d7e58` | Unqualified: ordinary 90-second harness cap; no semantic-negative admission |
| `194710Z-body-control-4a5d79b5` | Resealed actual finished-release mutation rejected |
| `194710Z-native-474b2829` | Six complete five-row native scenarios pass |

All original names have prefix `verification/tmp/migration-reuse-` in the
`playground/verification-20261107-14/c-migration/` producer. The original map
`verification/tmp/migration-reuse-originals.json` has SHA-256
`e4821487864afd469eb835e66d09944f1dac5fb74b5419c8b7650e68aef45b8d`.
Its two capped records explicitly carry `downstream_contract: false`; there is
no consumer importing this join as proved. The runner retains all ordinary
checks and classifies only a real nonzero timed-out harness as this unqualified
status; other malformed/failing results still reject. Nine component admission
tests and documentation/index checks pass. Generated originals remain ignored
through independent integration review, then are removed during cleanup.
