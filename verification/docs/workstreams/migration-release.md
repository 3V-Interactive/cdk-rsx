# Hylix migration at the drain handoff

The [runner](../../tools/migration_reuse.py) selects the complete SDK
[map builder](../../../cdk-rsx/crates/cdk-rsx-collections/src/hylix/map_build.rs).
Both the release check and the [larger reuse attempt](migration-reuse-batch14.md)
start with the same [constructed image](../../proofs/migration-reuse/kernel.rs).
The five keys are fixed. The five scalar fields and the added byte are arbitrary.

The height-one source has two leaves. Both rows of the left leaf have been
consumed, the first destination child is live, and the parent cursor points to
the separator. One real `Drain::next` must release just the exhausted left leaf,
return its slot once, yield the separator with its original owner identities,
and leave two rows pending. The check compares all key, value and child positions
of the protected nodes. It checks read counts, consumption masks, the parent
cursor and the link to the unread leaf.

The [positive harness](../../proofs/migration-reuse/cases.rs) requires a reached
release with a zero separator scalar and a final scalar of 255. The control
must fail only at `NEGATIVE_REUSE_DRAIN_KEEPS_EXHAUSTED_LEAF`. Both use
native64, the six-slot typed storage image, three-byte row encoding, six-cell
vector, unwind nine and a bound of three on the actual drain loop. The
90-second harness limit and unwinding checks apply to both actions.

## Reuse by the mapper

The mapper check executes the same drain step and continues in the same
image. The [fixture mapper](../../proofs/migration-reuse/kernel.rs) allocates
a temporary node, reads its contents, releases it and retires the separator’s
discarded edge. Only the previously released slot may be reused. The check
requires the first destination child’s two entries, the untouched pending
source, the exact conversion and retirement counts and the return of the
temporary slot. Every protected node check includes all three bytes of all
five key and value positions and all four child links. The comparisons are
combined per node to keep the solver’s trace smaller.

The positive cover requires actual reuse with the right leaf still unread.
The negative must fail only at `NEGATIVE_REUSE_MAPPER_MISSES_RELEASED_LEAF`.
Both mapper harnesses allow 180 seconds for the extra work after the drain.
They retain the release check's unwind bounds and safety checks. A timeout
fails the gate even if the solver has already checked some assertions.
The mapper belongs to this
fixture. The wider `attempt` action also executes the selected SDK builder
statements and checks an exterior allocation. Its timeout records carry no
downstream proof claim.

## Running the checks

Run `python3 -B tools/test.py run --task proof:migration-reuse` from a clean
checkout with the pinned verifier. The task runs `release` and `mapper` with
their respective negative controls. The runner’s `audit` command accepts each
original output path and seal digest.

Construction of the preceding history,
production Arena allocation, complete builder execution and IC rollback
remain outside this proof. A separate [native witness](../../../tests/fuzz/seeds/hylix_transform/mapper_reuse.hex)
requires reuse with a fresh generation in the production Arena while a suffix
is unread. The [installed lifecycle](../../../tests/pocketic/engine-composition-migration.mjs)
checks obsolete generations across rejection, conversion and KEEP.
