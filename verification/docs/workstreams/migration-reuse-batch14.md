# Shared source/target migration image — batch 14

Work begins at factory `4776fd2a4`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This is lane C of the
[reviewed follow-up](../parallel-batch14.md). Preparation does not export a
qualified result; final source, original artifact identities and outcomes are
recorded after complete qualification and independent review. SDK source and
the runtime-fix counter **2** are unchanged.

## New source join

The [runner](../../tools/migration_reuse.py) stages the **complete unchanged**
production `map_build.rs`: actual Drain construction, push, complete next loop,
height/shape distribution, recursive target build and the `values` closure
interleave over the same storage. The only source substitution introduces the
fixture's explicit `std::vec::Vec` name resolution; its inverse must reproduce
the complete production file. The actual `Node::leaf`, production capacity
expression, degree, header and target-size constants are selected separately.
Whole source hashes, fragment hashes and canonical staged reconstruction bind
all selections. There is no authored replacement Drain or recursive builder.

One genuine Global `Box<Image>` owns six typed node slots. A checked returned-slot
stack/fresh-bump allocator reuses only empty slots. The actual Drain calls a supplied typed
decoder; its node snapshots receive origin observations. Actual value fetches
mark source rows taken; actual exhausted-frame deallocation requires all local
rows taken once and every child returned once before ending the source lease.
Every allocation checks that its selected slot is empty and outside the still-protected
source set. Independent arbitrary initial node/row/byte/child probes check all
pending source codec-byte and child frames; algorithm control never depends on
those observers. Numeric
lease observations do not create permissions: the actual enclosing Box supplies
the fixture storage, and every callback reentry is checked before borrowing it.

The mapper itself allocates, reads and frees scratch nodes in that **same**
image on every row. This is the case excluded by the separately threaded
Next/Storage contract in [batch 13](migration-builder-batch13.md). Neither a
noninterfering mapper nor preservation by an immutable source decoder is assumed.
The concrete allocation/deallocation and read/frame checks establish the finite
instance's reuse discipline while executing the original whole joined caller.

## Planned checked cases and boundaries

The source is an explicit valid five-row height-one tree with fixed distinct
ordered keys, arbitrary scalar bytes, five distinct adopted identity numbers
and five removed identity numbers. The physical node capacity calculation uses
key width 1, source value width 1000 and target width 1000 or 500, yielding actual
capacity-expression results 3 and 3/7. One target retains height one; the other
becomes a five-row leaf. The six-slot limit plus an exterior node makes fresh-only
allocation insufficient, and the caller requires observed source-slot reuse.
Both cases check every target row and scalar, conversion count, source read and
release count, removed/adopted field retirement, pending-source and exterior-node
frames, an arbitrary byte of an independent actual Box, and complete image return.

This is a bounded source-algorithm/storage-instance join. The lower row codec
is a compact three-byte typed representation, **not** the production width-sized
byte codec; its width constants serve the exact production geometry expression.
The six-cell Option vector comes from the earlier explicit finite sequence
embedding, not a refinement of standard Vec. Block values are slot identities,
not the actual Arena generation/offset tokens. Nested identity numbers and the
retirement ledger are not actual nested-owner permissions. Production Arena,
codecs/provider/TLS, arbitrary counts and allocation histories, the general
batch-13 builder contract, total termination, Wasm/IC execution and rollback
remain open. The four existing full SDK transform tests are a separate finite
native complement, never a stronger formal export.

The semantic negative retains all bodies and falsely denies the reached reuse.
A separate resealed source mutation omits actual finished-source release and
must fail canonical reconstruction before any verifier executes. Every authored
assertion/cover helper is independently inventoried before proof execution; all
ordinary Kani safety checks remain enabled with global unwind 9 and 90 seconds per
harness. The compiler-identity-bound sole Drain::next loop receives bound 4:
the height-one source requires at most two frame pops then the empty-stack
iteration. Its unwinding assertion remains enabled; an insufficient bound
rejects rather than truncates a path. No timeout or bound is raised to qualify
a previously capped caller.

```sh
python3 -B verification/tools/migration_reuse.py all
python3 -B verification/tools/migration_reuse.py audit --output ORIGINAL --seal-sha256 SHA
PYTHONPATH=verification/tools python3 -B -m unittest test_migration_reuse
```

Prototype source identities and failures are development-only until the shared
admission changes are integrated, the source is frozen, the full cohort passes
and integration independently reconsumes the originals. Generated output is
ignored and retained only until that review; authored source and this scope
remain in Git.
