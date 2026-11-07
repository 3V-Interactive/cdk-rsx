# Ashroot schema integrity producer cuts — batch 13

This lane targets actual `migration::rebuild`, deferred `validate_table`, and the
compiled metadata/index dispatch used by `Head::incoming`. It supplements the
batch-12 supplied deletion-plan boundary; it does not assume that plan or infer
exact traversal from `visited == count`.

The source-preserving specialization uses three complete primary identities and
three maintained indexes: unique score, country foreign index at position 1
(target table 2, Cascade), and organization foreign index at position 2 (target
table 0, Restrict). The child table is position 1, between two parent schemas with no indexes. The
actual complete ChildList incoming fold visits all three compiled heads. Projection bytes are arbitrary
and sparse, and parent existence is independent of successful rebuild. Actual
Cons metadata is flattened by the actual checked source before Head dispatch.

The executable lower contracts supply complete ascending primary traversal,
immutable backend reads, pure scalar projections, exact pair storage and parent
lookup. Those laws are explicit premises for physical SDK/engine refinement;
these logical scalar records contain no owning allocator resources. Successful
rebuild must derive every index from each input row exactly once, and validation
must consult the complete target's foreign parents. A late/reordered-parent
fixture and nonhead reverse-index dispatch expose missing producer work.

Native production-path checks complement these bounded proofs; neither turns
finite logical contracts into an unbounded physical storage theorem. Migration build/bind/publication and owning row conversion,
custom Definition/author policy obligations, full planner composition and IC
rollback remain separate frontiers. Migration remains one synchronous DTS
upgrade, with no continuation messages or journals.

The first producer (`ec4fcde3f`) proved rebuild and the independent finite
traversal law. Its validation attempt stopped at a Kani frontend panic while
reading static metadata containing Rust `TypeId`; this is not a runtime finding.
The current specialization reversibly erases only the unused `Target.type_id`
field and its two type-ID initializers. It retains actual Cons metadata,
flattening, target positions and delete rules. A source guard refuses the
translation if either selected runtime consumer reads that erased field.

The intermediate `1284d7acb` cohort passed all five positive suites, the
semantic negative and source-body control, plus six exact original native
migration tests. Self-review then strengthened the negative fixture: it now
constructs its parent and passes actual deferred validation before asserting the
deliberately false reverse-edge omission. Final qualification is pending. Generated evidence stays ignored beneath
`verification/tmp`; the final original map and seals will be independently
reviewed before integration.
