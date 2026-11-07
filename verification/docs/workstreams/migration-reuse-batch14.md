# Shared source/target migration image — batch 14

Lane C starts at factory `4776fd2a4`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; see the
[reviewed follow-up](../parallel-batch14.md). SDK source and the runtime-fix
counter **2** are unchanged. Development attempts are not qualified exports.
Final qualification requires the shared admission changes and independent
reconsumption of the original artifacts and source identities.

## Source and new proof cut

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
facts, not proved history. The complete actual `Drain::next` pops and releases
the exhausted leaf, takes the root separator once, and preserves the pending
root frame and unread right leaf. The exact selected `values` callback and the
actual parent-builder separator branch invoke an effectful mapper that allocates,
reads and frees scratch storage. That allocation must reuse the returned source
slot while the right leaf remains unread. The actual height/distribution code
supplies the second-child index and count; neither the earlier child build nor
the later right-child build is executed by this formal cut.

One actual Global `Box<Image>` owns six typed node slots. Its explicit checked
returned-slot stack/fresh-bump allocator writes only empty returned/fresh slots;
source release requires all local rows consumed once and children already
released. Pending-source protection and source-byte preservation are checked,
not assumed. Every finite pending node/row/byte/child position is enumerated directly.
A separate proof checks equivalence of reducing an exterior byte query
before/after the native-width cast.
The completed target child, exterior typed slot and an arbitrary byte of an
independent actual Box are framed. Checked exclusive reentry precedes each
reference reconstructed from the enclosing image pointer.

The owner guard destroys the remaining fixture image at the cut. This is actual
Box cleanup, not a proof that the remaining source subtree was consumed or its
nested fields retired. The earlier child's content and consumption/retirement
facts are supplied by construction. The selected transition proves precisely
its new separator conversion and source-leaf release/reuse obligations.

## Native complete caller and explicit seams

A separate native witness executes the **complete actual** `values`/Drain/
recursive-build caller on five rows, with five effectful mapper allocations in
that same owning image. Three scalar patterns are checked for each of two target
layouts: capacity 3 retains a height-one tree; capacity 7 yields a five-row leaf.
It checks whole target order/values, conversion and release counts, resource
identity ledgers, source-slot reuse, exterior frames and complete node-image
retirement. This finite native witness is complementary testing, not a formal
whole-caller theorem. The four existing full SDK Hylix transform tests are another
separate native complement using the actual production storage/codec path.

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
