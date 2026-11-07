# Source cursor event induction — batch 12

B12-C begins at factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It follows ranked target 4 in
the [risk review](../../research/experiments/2026-11-07-risk-priorities/README.md)
and the [batch assignment](../parallel-batch12.md). SDK source is unchanged.
This is a new conditional source-cursor decomposition, not complete consuming
migration, allocator reuse or an actual linear ownership proof.

## Source correspondence and checked checkpoint

The [runner](../../tools/tree_migration.py) authenticates complete
`hylix/map_build.rs`, `map.rs` and the actual `Drain::new/push/next` fragments.
It stages one complete dispatch iteration of `next`, from the leaf/internal
branch through the exhausted-frame boundary. The outer stack lookup/backedge
and subsequent pop/deallocation are outside this checked cut. `K/V` become
`u64/Value`; the mutable remaining scalar becomes an explicit argument; row
returns become `Event::Row`; child push/backedge becomes `Event::Child`;
exhaustion becomes `Event::Exhausted`. These substitutions are reversible.
Strict erasure checks the explicit specialization, not the full production loop.
The complete actual `push` suffix after its storage read executes against a real
standard `Vec<Frame>`; its checked result preserves the arbitrary existing
prefix and appends the supplied decoded node with `next=0`.

The typed lower representation has arbitrary keys, scalar values and two named
nested identity numbers. Its node count ranges through the production maximum
31, established by the pinned capacity expression. All leaf slots and internal
`2*count+1` events are symbolic. Checked typed key/value/child accessors and
`must` are complete proof goals. They do not establish the production byte
codec, pointer, allocation, provider or ownership bridge. Proof-only child-count
snapshots support the separate full-loop investigation below.

The dispatch theorem preserves each key, scalar and both identity fields,
selects the exact child index, increments the cursor once, decrements remaining
only for a row, and leaves an exhausted frame unchanged. The checked
`dispatch_handoff` caller consumes that actual result and splits the supplied
ordered event-identity chunks at precisely the old cursor position. Each row
chunk contains its two named nested identities. Child chunks may have arbitrary
length and describe arbitrary-depth subtrees. A genuine recursive
`flatten_append` lemma composes any number of child and ancestor summaries;
its variant is the unbounded logical sequence length. This is not another
finite-capacity replacement Vec or larger fixed tree.

Exact sequence equality preserves order and multiplicity of symbolic identity
numbers. A consuming interpretation additionally requires an independently
valid, disjoint mapping from those numbers to actual node/nested-owner
permissions. This proof does not construct that mapping, consume a physical
permission, prove allocation identity freshness, or execute nested retirement.
No conclusion about a linear resource follows solely from numeric equality.
Unconditional callers construct a nonempty row with distinct moved/retired
identities, both internal-event kinds, exhausted leaf, two real Vec pushes and
a nonempty recursive-summary handoff. No theorem assumes a trusted Drain or
builder result.

## Complete-loop feasibility boundary

`full_loop.rs` and the runner retain complete actual `new`/`next`/`push`
candidates. Their explicit specialization replaces the storage callback with an
explicit Decoder field, specializes key/value/block types, projects the source
map to its root/count, and replaces the null-block predicate by the zero numeric
ID. Exact original specialized methods remain unused erasure targets. Only
snapshots, invariants and checked ghost lemmas augment their checked bodies.

The candidate uses an arbitrary standard Vec stack and inductive subtree-count
and ordered sequence invariants. The decoder's supplied laws relate each child
count and full `(key, value)` sequence to the returned typed node; reads and
deallocation preserve those abstract interpretations. The sequence contains the
scalar and both named identity fields, without reducing values to counts. The
intended complete-next law is
`old_pending = [returned_row] ++ new_pending`, or an empty old pending sequence
on `None`, together with the remaining-count relation. Constructor and push
contracts establish the stack interpretation; row/child joins, prefix/frame
transport and exhausted-pop lemmas preserve it. Concrete nonempty reader callers
exercise count/exhaustion and every returned value field.

This is conditional ordered-sequence/count/safety partial correctness. Its
decoder does not consume ownership or prohibit repeated/cyclic child IDs; there
is no well-founded forest/rank or loop-termination theorem. The immutable abstract
source interpretation is an explicit lower premise, not a proof that production
bytes retain that interpretation during interleaved allocation reuse. A
confirmed conditional sequence proof still leaves allocation-token partitions,
production codec/Arena refinement, target construction, differing target shapes,
allocation reuse, nested conversion/retirement, `map_build::values` and the
`transform::values` owner wrapper open.
B10's finite five-row relation and B11's separate bounds/distribution exports
are preserved with their original premises and identities; neither is silently
imported as this missing join.

## Qualification and controls

Pending clean-source qualification and independent root audit. Every run records
the original factory/SDK identity before tool authentication, all proof/tool
support inputs, canonical staged bytes, pinned tools/configuration, exact argv,
cwd, the complete deterministic minimal environment dictionary and actual
translation/prover exits. The same dictionary reaches raw goal printing.
Canonical declarations independently bind argv, cwd, full environment, normal
5-second/depth-6 solver settings, four proof jobs and the actual absence of an
outer process timeout; ambient compiler/loader/configuration variables are absent. Why3 prints
the entire generated/imported goal inventory before proof search; the consumer
reprints byte-identical raw translations in a fresh report-free tree. Original
reports and end seals remain intact under ignored `verification/tmp/`.

The source checkpoint uses normal Why3 5-second/depth-6 settings, standard Vec
contracts and full safety goals. The row and resource semantic negatives retain
the executable bodies and must leave exactly their designated single main leaf
open. The checked dispatch increment and full-loop decrement mutations must fail strict erasure. Full-loop count and exact returned-key negatives retain the bodies and require one designated open leaf each. A separately
resealed original-target child-index mutation must fail canonical reconstruction
before launching a verifier. Admission tests cover source/stage drift, same-byte
symlinks, helper assumptions, imported-tool closure, resealed environment/argv/
cwd/timeout/stage drift and missing/extra/open goals.
No Kani/product/native build, SDK mutation, performance or IC claim is made.

```sh
PYTHONPATH=verification/tools python3 -B -m unittest test_tree_migration
python3 -B verification/tools/tree_migration.py all
python3 -B verification/tools/tree_migration.py full-loop
python3 -B verification/tools/tree_migration.py audit --output ORIGINAL --seal-sha256 ORIGINAL_SHA
```

The preliminary producer `199a3c03f7b12a1178fc61bb375226b014b1ba8c` was stopped during its controls after root
review found that its runner inherited ambient variables but recorded only a
selected environment subset. It is unqualified; its ignored outputs and owned
process-stop record remain historical evidence. The repair changes runner
admission only, preserving the complete 52-file/119-goal proof source and normal
caps. A fresh coherent cohort is required from the repaired committed source.
