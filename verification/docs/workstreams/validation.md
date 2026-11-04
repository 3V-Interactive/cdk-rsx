# Saved-image validation workstream

Source baseline: factory `9d6587bf886e6223ada0abcfae68b2a9546f9336`,
SDK `757bf506bb84c6487d6b367d56bb7f7bed96aea3`.

The target is the original `Pool::validate` scanner over all 98,304 page
slots, starting with arbitrary saved words. A well-formed runtime `Config`
and ownership of the physical control page are allowed entry assumptions;
a valid saved header or run partition is not. Success must establish the
saved header/config agreement, valid installed-state encoding, exact control
coverage, no owners beyond committed memory, the packed run partition,
and exact free and boundary summaries. Valid images must also be accepted,
so an implementation that always rejects cannot satisfy the contract.

The scan induction uses the scanner's existing `active` byte and a logical
prefix. Each processed cell has appropriate free-page boundary bits; each
processed adjacent pair satisfies the existing packed-partition relation.
The final active byte records whether the last processed page has an open
run. Six ordinary checked helpers prove owner range, prefix extension,
completion, two converse acceptance obligations, and concrete valid/invalid
scan examples. They introduce no trusted definitions or production changes.

A seventh checked helper constructs a complete 65,536-byte logical control
image satisfying `saved_valid`: one committed control page, an uninstalled
but correctly encoded Store flag, all other pages free, and exact free and
boundary summaries. It proves each component separately. This establishes
that the target predicate is satisfiable at the full 98,304-page capacity.

Qualification so far: the complete 61-file subset proves under the existing
pinned Creusot installation: 183 goals and 562 closed SMT leaves, including
all seven new helper files. Strict erasure translation passed before proof
search. Three unchanged baseline leaves needed a targeted replay with four
parallel provers and a 20-second search budget after the default five-second
budget timed out; formulas, source hashes, prover identities and contracts
were unchanged. A fresh whole-goal replay was stopped after its search chose
a slower strategy. The three prior strategies were reused only after
checking identical Coma modulo staging-directory prefixes; pinned solver
calls were forced with `--no-cache` and reports regenerated with `-u`.
An interrupted empty `owners` report was replayed the same way. The complete
manifest gate then accepted all 61 current reports; copied JSON alone was
never qualification. Both designated negative controls pass. The report
and diagnostics validators' 25 tests pass, and documentation checks
pass (1,193 local links in 183 Markdown files; research indexes current).
These are specification and scan-induction results, not yet a claim that the production validator is
verified. The shared physical-provider API is dependency `181c9c3c` (local
cherry-pick `32326139`); it supplies an independently observed physical count
through the unique borrowed control permission. Its additional primitive
contract remains an explicit conditional physical TCB, separate from the
saved-format claims.

The complete original validator has been annotated in a local candidate. Its
strict erasure check encounters a frontend limitation: the verifier's own
for-invariant macro emits an uninitialized `Snapshot` declaration, which its
erasure normalizer rejects before looking at its ghost type. A proposed
frontend patch skips only initializer-free ghost/Snapshot declarations. It
retains the original rejection for ordinary runtime declarations and leaves
initialized right-hand-side effect checking unchanged. Dedicated positive
and negative toolchain fixtures are drafted; the production scanner is not
registered as proved until that patch is qualified and its complete proof
passes. Production source and algorithm have not changed.

The first rebuilt frontend passed the declaration but exposed a second
for-macro limitation: its `before_loop` marker closure is wrapped in an empty
block, while the erasure classifier recognizes only direct marked closures.
Strict checking still rejects the original validator at that wrapper. An
ignored conditional staging copy has passed typechecking and is being used
only to develop proof obligations; it is not source-correspondence evidence.
The macro also rewrites the compiler's original `for` shape; its strict
erasure mismatch remains unresolved. A typed `NonHirLiteral` emitted for
runtime enum-constructor casts is another normalizer limitation. The
conditional scanner proof closes 126/150 leaves, with remaining coverage
prefix and summary induction obligations. None of those conditional leaves
is included in the 61-file qualified scope.

The exact forced solver options were `--only=prove --no-cache -j 4
--why3find-arg=-u --why3find-arg=--time --why3find-arg=20
--why3find-arg=--log-prover-results --why3find-arg=<owned-ignored-log>`, with
`-- --locked --offline` and these selected method paths:

```text
page_pool/proof/queries/impl_Pool_B/contains_proof
page_pool/proof/queries/impl_Pool_B/first_occupied_proof
page_pool/proof/updates/boundary_update_effect
```

The fourth replay selected `page_pool/proof/impl_Pool_B/owners_proof`.
The small diagnostics-parser change is separate: rustc's optional warning
count suffix is accepted only on its exact single-error compiler summary.
Designated erasure-error counts and unrelated-error rejection are preserved.
