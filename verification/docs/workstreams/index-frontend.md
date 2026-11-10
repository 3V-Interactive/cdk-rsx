# Builtin indexing in strict erasure

The final source audit of factory `c018e9da12b7da3fd40e4851c5fb9c62e6ca8c40`,
SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4`, found two evaluation-order
defects in the index frontend. The integration owner reproduced both native
differences and both unexpected strict-erasure acceptances on immutable tool
`/nix/store/ap3x2k9hb7915iqbfda2k113hqjs5fbg-creusot-wrapped`. Earlier green
controls did not cover these cases. No SDK implementation counterexample is
claimed by these frontend findings.

The repair patch is committed at `dd1a4c71`. Its source author did not run a
compiler, native control or solver. Owner-built immutable tooling and fresh
qualification of the final committed fixtures and all consumers are required;
the historical results below do not qualify this repair.

## Place reads and ordered bounds checks

In safe Rust, `words[{ words[0] = 1; 0usize }]` with a mutable `[99u64]` reads
`1`. Copying the array into `saved` before the index and reading `saved[...]`
instead returns `99`. The old read normalizer copied its base before evaluating
the index and equated these bodies. The current
[patch](../../tools/patches/creusot-erasure-index.patch) normalizes the indexed
place and then emits its element read, after the index effects.

For `words: [[u64; 1]; 1]`, the place
`words[row][{ *calls += 1; 0usize }]` checks the row before evaluating the inner
index. With `row == 1`, hoisting the inner index before the assignment changes
the observable counter from zero to one when the panic is caught. The old
projection list did not record that intermediate check. Each builtin index now
emits an ordered `IndexCheck` with its array/slice type, base place and evaluated
index, before appending the projection. Recursion therefore retains every check
before later projection effects. ANF's `Borrow` here names a place; the marker
does not copy an array or introduce a Rust reference.

Projection equality still uses `equate_value` and its variable mapping, rather
than comparing compiler-local identifiers directly. The final read, store and
compound assignment remain distinct. Primitive assignment and compound
assignment retain RHS-first evaluation; overloaded `Index`/`IndexMut` and
operators retain their ordinary call identities. Non-array/slice builtin index
nodes fail closed. Other unsupported THIR forms keep the existing rejection
paths; this patch does not establish general equivalence of arbitrary temporary,
raw-reference or lifetime transformations.
Dedicated slice and array-valued temporary fixtures have not been qualified;
the concrete controls below use arrays and existing reference-returning callees.

## Required controls and scope

The [fixtures](../../proofs/toolchain/creusot/indexing.rs) and
[runner](../../tools/creusot_index.py) require eleven logical reports: the five
original read/write/RMW/nested/selected-array functions, two spellings of the
effectful array read, a concrete `[99]` client, and nested effectful read/write/RMW
functions. The effectful array read has no precondition. The nested logical
functions require valid row bounds and a counter that can be incremented.

Seventeen strict-erasure negatives retain the original eleven controls and add
the premature array copy, inner-effect hoists in all three nested access forms,
and replacements of overloaded read/write calls with builtin field indexing.
A separate logical negative changes the concrete client's expected result to
`99`: the runner requires exactly its designated open main leaf, every other
main/imported goal proved, and the matching diagnostic. It independently
enumerates goals before proving. Missing goals, unrelated errors or a green
negative process are not successful controls.

Ten functions remain explicitly translation-only, including ordinary overloaded
calls. Their false preconditions establish no logical producer guarantee. The
[native control](../../proofs/toolchain/creusot/indexing_native.rs) separately
checks the `1`/`99` read difference, caught-panic counters for nested read/write/RMW,
valid nested executions, and RHS-first trace `21` for both assignment forms.
Its source is included in the runner's input inventory; native execution is a
required runner prerequisite before the Creusot cases. Native execution and
logical/erasure qualification retain their separate scopes.

The shared native helper resolves the existing production compiler through
`production_compiler()`, including `EQUALITY_PRODUCTION_RUSTC`. It requires an
already installed executable with the exact pinned production version, records
its resolved path and content hash, and rechecks both version and bytes before
and after compilation/execution and at subsequent proof consumption. It performs
no installation or Cargo setup. Fresh staged sources, native executables and all
compile/run output streams are hashed alongside the complete runner inputs and
exact factory/SDK identities. Compilation and execution must exit zero; stdout
must be exactly the authored sentinel plus one newline. Stderr is captured and
retained: the indexing fixture deliberately emits diagnostics from caught panics.
No old native receipt authorizes a new runner invocation.

Eight synthetic compiler/executable tests exercise identity, source/staging,
artifact and transcript drift, sentinel/process failures, symlink replacement
and runner wiring. They execute no native compiler. Together with the existing
Index, permission diagnostic and fixture-role tests, all 24 focused tests pass.
Fresh Index and permission native/logical qualification of this automation
passes at `2e40898c`; the qualified checkpoint below records its exact scope.

At `9a1ce49d`, the whole-crate inventory correctly refused ten translation-only
Index outputs outside `proof`: selecting a CLI pattern had not prevented those
modules from being translated. Index, permission and for-loop fixtures now mark
their separate translation-only modules with `#[cfg(any())]`. Logical runs use
that authored source unchanged. Dedicated translation, erasure or compiler
cases targeting such a module enable only that module by changing its marked attribute to
`#[cfg(all())]` before staging. Exact module/marker counts are checked; no body,
contract, tool pin or Cargo flag changes. The whole-crate inventory still requires
every generated logical goal, including the frontend's separate Clone producer.

Fresh qualification must also replay the complete frontend, closure and
[immediate permission-place](perm-place-frontend.md) suites, actual allocator
consumers, and the merged proof/control inventory on the new pinned binary.
The initial permission patch rebase changed only context; its subsequent callee
evaluation repair is tracked in the permission note. The
whole-object reference/aliasing question remains a separate frontier; these
index controls add no ownership assumption or broad reference-erasure rule.

## Historical checkpoints

At factory `430ec47887efde032f48b5e6735d3697017f0758`, builtin index syntax was
unsupported. A first extension subsequently accepted an incorrect assignment
order and was refused. Fixture type errors were corrected in `8f34038d`.
Correction `f0b2ba55` preserved primitive RHS-first evaluation. Immutable tool
`/nix/store/savkdbfr09n4m9nk399b2hqfm17k1x7b-creusot-wrapped` passed five logical
indexed reports, eight translation-only functions and eleven altered-source
controls, alongside 22 frontend logical files, 17 frontend rejections, five
frontend translation-only functions, ten closure erasures and eleven closure
rejections. The later `ap3` tool also passed those index controls. These are
historical scoped results, superseded as general index qualification by the two
reproductions above. No solver budget increase or product-code change is part
of this repair.

## Repaired fixture qualification

Factory `a9fc1fa8c58f41e84add5cd02570dfcd0402a0e8`, with unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, passes all four fixture suites on
owner-built immutable tool
`/nix/store/6jsb7a72jzazhdgzpil4sh0w75lk8a70-creusot-wrapped`:

- Indexing: eleven logical reports, thirteen independently printed goals and
  thirteen closed leaves; all seventeen source mutations and the designated
  wrong-result logical control reject. Ten other functions translate separately.
- Immediate permissions: ten logical reports, thirty printed goals and thirty
  closed leaves; all twenty-five source mutations and the designated second-loan
  `E0499` reject. Ten other functions translate separately.
- Existing frontend: twenty-two handwritten logical reports plus the previously
  omitted generated `Clone<Tag>` report prove. All seventeen negative controls
  pass; the five for-loop translation functions retain their separate scope.
- Closures: ten source erasures and all eleven designated rejections pass.
  This remains correspondence qualification, not a logical callback theorem.

The two native evaluation-order fixtures also pass with the SDK's pinned
`rustc 1.101.0-nightly (7df81381d 2026-10-14)`. They establish the observed native
read, panic and call-order differences; they do not prove permission ownership.
Only three frontend binary hashes changed across the final immutable rebuild;
the Rust compiler, solvers and Cargo launcher payload remain unchanged.

The first whole-crate attempt at `9a1ce49d` correctly rejected the mixed fixture
populations; `145e0487` separated their roles. A subsequent permission run
produced the correct `E0499` but its validator selected an earlier warning's
location. `a9fc1fa8` anchors that check at the sole error diagnostic and includes
a warning-location regression. Neither failed attempt counts as a passed suite.

At `6020b7b6`, both actual resource helper controls translate strictly and then
reject at their exact witness: `cloned` imports `clone_Run` and `cloned_Run`;
`from-elem` imports `from_elem_Run`. An initial expected-name guess was refused
by the exact gate and corrected to these printed names. These are admission
rejections, not SMT proofs. The four frontend suites' inputs are unchanged by
that resource-control-only correction; their qualification retains `a9fc1fa8`.

At `2e40898cb197bfd3fe573a7bade318df33d8c675`, fresh Index and permission runs
also pass the automated native admission described above. All three native
witnesses compile and execute with the recorded production compiler, return
their exact sentinels, and remain bound through logical report consumption.
The eleven/thirteen and ten/thirty logical report/goal counts and every
designated control remain unchanged. The frontend and closure checkpoints
retain their `a9fc1fa8` identity because those runners and inputs did not change.

The [parallel report](../../../research/verification/qualifications/batches1-5.md) records the separate final consumer replay
and independent reviews. This fixture checkpoint does not qualify the whole
allocator, built-in Wasm backing, or the twenty original-derived files containing
twenty-five explicitly unproved obligations. No product source, runtime layout
or runtime instruction measurement changed.
