# Ashroot schema integrity producer cuts — batch 13

Baseline factory `a2f73e0be31653cbd35696ab50a78641a305f41a`; SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Product source is unchanged and
the runtime-fix counter remains **2**.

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
deliberately false reverse-edge omission. The final reviewed qualification is
recorded below. Generated evidence stays ignored beneath `verification/tmp`.

## Reviewed original cohort

Qualified producer `f88a50008ef5a63313b8d3fa098385f1ae91334e`, SDK at the
unchanged pin above. Root independently reconsumed all eight original artifacts:
exact source/metadata reconstruction, independent complete assertions/covers,
stage/tool/profile/environment/command/process declarations, reports and native
compiler/dependency/executable records. A second read-only source reviewer
confirmed the lower-law boundaries and validated-target negative with no
material correction. Review performed no proof or native re-execution.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `140951Z-rebuild-57d33f08` | Actual rebuild derives all three indexes | `85c56ef9f08a4af587a6a861edf70d526e82ca447aeb2c07a2af2a19f1c65b93` |
| `141014Z-traversal-5b6de532` | Executable finite traversal satisfies exact-once contract | `87325a92a06e370f78dc55f4925a06a13c92719ce7b4ef435061cd5b5c2cfbda` |
| `141026Z-validate-26610df9` | Actual deferred validation and error causes pass | `cb970502770ccb0efa79583ab2c3a1121b8dcb800d9fab7e47959ddac5ac368d` |
| `141101Z-late-target-95b00576` | Late/reordered target is validated after rebuild | `5a2fa3ac5256f24d9a068756e7604e261d52645b05c64691123617d438bdfb0d` |
| `141124Z-reverse-b3c585fc` | Complete compiled three-table incoming fold passes | `16e541d17f908a912dd813fc38abaf1af4f720b81e5df48c1c0b733c6f4fec88` |
| `141153Z-negative-88003644` | Only false nonhead-edge omission assertion fails | `6faff9aa2c7b536c2ce091aea199babea2fee4b9de8bd0a7d7524f671ce31fbf` |
| `141206Z-body-control-65ad1c40` | Resealed missing recursive dispatch rejected | `9d6255df8a8dcdc16c14ea832b8b71cb5eff11b9a46cf116f34c639c06721a63` |
| `141207Z-native-e2923c92` | Six original production migration cases pass | `7b04bc8241ed708cfd0998211b5ff16e8772b2fccdf8f531982140af78251d25` |

Original directories begin `verification/tmp/ashroot-schema-integrity-20261107T`
under `playground/verification-20261107-13/j-schema/`. Original map
`verification/tmp/ashroot-schema-integrity-20261107T141437Z-cohort-5ef84603/map.json`
has SHA-256 `f6b99b948e98b536960310c0e7581caf5df4f1fb97bad55d778c8ed60dac3cac`.
Five positives admit 4,373 checks including 26 independently authored assertions
and 11 reached covers. The negative admits 813 checks with exactly its one
designated failure. Eight admission tests and documentation/index checks pass.
The finite three-identity traversal/ordered/backend laws, scalar/pure callbacks
and unused-TypeId projection remain explicit premises. Physical traversal,
owning conversion, type admission, full planner/DB and publication refinement
remain open. Authored source, configurations and notes remain; reviewed generated
output is removed during cleanup.
