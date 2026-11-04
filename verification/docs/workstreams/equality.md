# Source equality as an explicit cross-verifier boundary

Factory source: `9d6587bf886e6223ada0abcfae68b2a9546f9336`; SDK source:
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. No SDK implementation or production
build changes are required.

## What is established

The existing Kani producer calls the **actual** compiler-generated
`Owner::eq`, `Owner::ne`, `Run::eq` and `Run::ne`. It proves equality and its
negation against the variant/field oracle for every valid Owner, all four
independent 64-bit Run fields, and aliased or distinct immutable references.
All nine Owner pairs and distinct-start/distinct-count Run cases are reachable.
The negative producer deliberately drops Run.count and must fail its single
named assertion. Neither suite stubs a comparison.

Creusot proves two separate correspondences between `DeepModel` equality and
those variant/field oracles. Four ordinary clients use these correspondences to
establish model equality/inequality from the imported comparison contracts.
Their executable bodies are checked with `--erasure-check=error` against ordinary
Rust callers of the actual comparisons in
[`equality_targets.rs`](../../proofs/page-pool/creusot/equality_targets.rs).
These callers are test fixtures, not four extra production methods proved.

The original Creusot-derived `PartialEq` bodies are **not** proved here. The
pinned frontend has no useful postcondition on these local derives; translating
Owner's discriminant intrinsic does not establish the desired theorem. Local
`extern_spec` is rejected by this frontend. Instead the four exact single-call
wrappers in [`equality.rs`](../../proofs/page-pool/creusot/equality.rs) are
explicit trusted comparison leaves. Their trusted attributes skip wrapper-body
erasure checking. The runner compensates with an exact audit of each signature,
postcondition, termination annotation, erasure target and single direct call.
Each client's own erasure checking remains mandatory.

## Compiler and model correspondence

[`equality_bridge.py`](../../tools/equality_bridge.py) expands the unchanged
production module with each pinned native compiler:

| Role | Compiler |
| --- | --- |
| Kani | `1.100.0-nightly (8925ea358 2026-08-20)` |
| Creusot | `1.99.0-nightly (11177f223 2026-08-02)` |
| SDK production | `1.101.0-nightly (7df81381d 2026-10-14)` |

The entire Owner/Run PartialEq impl bodies must match the reviewed canonical
forms. Only `&Self` versus the explicit type spelling and inlining the two
single-use pure Owner discriminant bindings are accepted. Arbitrary rewriting
or changed operations fail. All three impls generate only `eq`; `ne` is inherited
from core. Actual `ne` is checked by Kani. Equivalence of the different pinned
core implementations and the normal semantics of their default `ne` remain
standard-library/compiler trust, not a cross-compiler machine-code proof.

The source audit fixes Owner's three variants/discriminants, Run's two usize
fields and the reviewed Kani producer hashes. It also audits both consumer
oracles. Creusot proves their DeepModel correspondence rather than assuming it.
Changing a type, oracle, producer or derive requires renewed review and proofs.

## Mandatory producer gate

Every `creusot.py run`, including translation-only and negative controls,
executes the fresh equality producer and its negative control. No saved success
receipt authorizes a new consumer. The bridge binds producer results to the
current consumer run, full source hashes and `x86_64-unknown-linux-gnu` target;
it rechecks the reports, source identities, compiler binaries and target before
and after consuming the imported contracts. Missing producers, changed inputs,
a different target and altered comparison/oracle bodies block qualification.
Generated expansions, receipts and solver results remain ignored under `tmp/`.

The extra trusted leaves are exactly:

- `owner_eq` / `owner_ne`: equality / inequality of Owner variants.
- `run_eq` / `run_ne`: equality / inequality of both Run fields.

Their boundary assumes valid Rust shared references to initialized values,
ordinary immutable reads, no writes or reentry, and termination of these finite
scalar comparisons. The compiler-body audit supports the effect/termination
claim; Kani supplies safety/property checks. This is native 64-bit verification;
it does not establish Wasm compilation or IC execution. The existing raw-memory
provider leaves remain separate assumptions. There is no implicit transfer to
`Option<Run>` or another container's PartialEq implementation.

## Reproduce and controls

```sh
python3 -m unittest discover -s verification/tools -p 'test_equality_bridge.py'
python3 verification/tools/creusot.py run
python3 verification/tools/equality_bridge.py controls
```

The focused controls reject missing qualification, missing/partial producers,
changed target/source, another consumer's ticket, extra trusted code, altered
wrapper effects, false oracles and unreviewed generated impl bodies. The final
command additionally changes the field oracle only in a staged proof and
requires Creusot to reject its DeepModel correspondence.

For isolated worktrees the SDK production compiler is discovered from the
factory common Git directory and used read-only. `EQUALITY_PRODUCTION_RUSTC`
can select another installed copy, but its exact pinned version is required.
Verifier Cargo/XDG targets remain private to the worktree.

## Qualification result

The complete 58-file suite passed: 191 verification goals and 563 discharged
solver leaves with strict erasure. All 80 verification-tool unit tests passed.
An earlier identical Rust suite also passed (574 leaves); a concurrent
32-worker repeat timed out on existing allocator goals. Restricting each
Creusot runner to eight solver workers avoids oversubscribing this shared host.
Goal/specification counts and solver budgets are unchanged. Leaf counts vary
with successful proof decomposition and are not a coverage measure.

The imports target value PartialEq for Owner/Run. Rust's blanket comparison impl
for references is a distinct callee; the erasure fixtures dereference their
arguments to call the qualified value impl. A proof caller cannot substitute a
reference/container comparison and rely on the value import implicitly.

## Explicit Option<Run> extension for release

Release compares `containing(...) != Some(run)`. The four value imports do not
justify that additional core PartialEq instance. The separate
[`option_equality.rs` Kani producer](../../proofs/page-pool/kani/option_equality.rs)
executes actual instantiated `Option<Run>::eq` **and** `ne`, checking every
None/Some pair, arbitrary Run fields and shared-reference aliases. Covers
include unequal counts, unequal starts and full native-width records.

Two additional exact-call leaves, `option_run_eq` and `option_run_ne`, live in
[`option_equality.rs`](../../proofs/page-pool/creusot/option_equality.rs).
Creusot proves their own Option DeepModel/oracle mapping and both caller
erasures. They are audited separately, and the mandatory gate refuses to run
with only the original value producers. The total comparison boundary is now
six leaves, in addition to the two raw-memory provider leaves.

Production core's reviewed Option implementation compares matching Some values
using their actual value equality, returns true for None/None, and false for
mixed variants. Its `ne` inherits the core `!eq` default. The original Kani
producer actually executes this instantiated library operation in its pinned
stdlib. Equivalence of this small core Option comparison across the Kani,
Creusot and production stdlib pins remains an **explicit standard-library trust
assumption**. Only the Owner/Run generated derive bodies are mechanically
compared across all three compilers; no claim is made that expanded product
source includes external stdlib bodies. The extension imports no Option
allocator lookup or mutation algorithm.

The final combined lookup/equality/release qualification passed 82 proof files,
281 goals and 916 discharged leaves; all 83 verification-tool unit tests passed.
That result includes explicit Option imports and the exact release acceptance
iff. The earlier 58-file result above records the narrower four-leaf checkpoint.
