# Creusot page-control proofs

Run from the factory root after the pinned SDK compiler setup in `tools/env.sh`:

```sh
python3 verification/tools/kani.py setup
python3 verification/tools/creusot.py setup
python3 verification/tools/creusot_frontend.py
python3 verification/tools/creusot_closures.py
python3 verification/tools/creusot.py run
python3 verification/tools/equality_bridge.py controls
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

The runner installs Creusot separately from the production compiler, stages the
production `page_pool.rs`, checks erasure as errors, proves the complete selected
scope, and runs two expected-failure controls. `controls` reruns the controls;
`run --translate-only` checks compilation and erasure without claiming a proof.
One runner owns the dependency cache under an exclusive lock. Every run has a
fresh ignored output directory and records the factory and SDK revisions and
input hashes. The committed manifest, lockfile and prover configuration are
copied into that directory; generated translations and solver reports stay
under `verification/tmp/`.

## Checked implementation

The 4 November 2026 parallel continuation passes 101 proof files, 362 reported
obligations and 1,485 SMT proof leaves, plus both standard negative controls.
Twenty production Pool methods have bodies connected by enforced erasure. The
final integration run uses factory `3055228a61f24a93713692ddbf7b514c91df0c51`
and unchanged SDK `757bf506bb84c6487d6b367d56bb7f7bed96aea3`.
The preceding 52-file continuation started from factory
`43a1b3cda55e833c600c4519877ffe476658a889`; the initial 21-file qualification
used `a822cdcf8292a394c5fa70d50993652dbb68e0e0`. The
[parallel report](../../../docs/parallel.md) records component source identities,
merged scope and cleanup. These are native64 source proofs; no SDK source or
production build input changed.

| Implementation | Checked guarantee |
| --- | --- |
| `word`, `set`, `header`, `committed_pages` | Correct control-word addressing, exact writes and preservation of other words |
| `owner`, `bit` | Exact packed owner and boundary-bit queries |
| `boundary` | Exact changed boundary word and summary word, correct target bits and preservation of every other word |
| `free_summary` | Exact summary-word update and the free-bit test for an arbitrary owner word |
| `owners` | Every page in an arbitrary admitted run gets the requested two-bit owner; every other page keeps its owner; words outside the owner and free-summary tables remain unchanged; a valid free-summary table remains valid |
| Public `installed`, `install_store` | Exact installation-header validation and transition; errors preserve the control image; ownership-table words remain unchanged |
| `install_client` | A checked caller derives successful installation and ownership-table preservation from the checked public operation |
| Public `contains` | Exact ownership coverage for an admitted range, true for admitted empty ranges, false for invalid ranges |
| `first_occupied` | Exact earliest nonfree page, with `None` if and only if the whole admitted interval is free |
| `mark` | Exact owner/head/end updates, unrelated metadata preservation, and conditional free/boundary-summary consistency |
| `mark_preserves_partition` | A checked caller of production `mark` preserves the concrete packed partition when the nonempty target interval is free |
| `next_free` | Exact first free page in the full-capacity suffix when `from` is below the configured limit; otherwise `None`; whole-function termination |
| `next_free_limit_client` | A checked caller establishes that searching from page 69 with limit 70 can return free page 70 |
| `adjacent_boundary` | Nearest inclusive boundary in either direction with whole-function termination |
| `containing` | Exact committed allocation for the requested owner, including adjacent allocations with equal owners |
| `initialize` | Exact initial headers, Control runs, partition/summaries, Store-root frame and error/count scope |
| `validate` | Ok iff complete saved-format invariants hold, from arbitrary words and an independent physical count |
| `release` | Exact live non-Control run acceptance iff; precise removal/frame and unchanged rejection |
| `initialized_is_saved_valid` | Checked compatibility of the initializer and validator contracts |

The ownership loop uses an inductive invariant over the full production
capacity of 98,304 pages. It does not unroll a reduced arena or a short history.
The ownership and range-query loops have checked decreasing variants.
Whole-function termination of `owners`, `contains`, `first_occupied`,
`install_store`, `containing`, `initialize`, `validate`, `release` and the composing
`mark` remains outside the result: the pinned standard max/min, iterator and Try
contracts do not supply every required termination guarantee. `next_free` and the other checked table helpers and ghost lemmas
have whole-function termination checks.

The free-summary preservation contract is conditional on consistency before
the operation. It retains the same admitted input domain as the per-page update
contract. A checked concrete all-free logical image witnesses that the
consistency predicate is satisfiable; it does not establish a backing provider's
physical permission. `mark` also preserves both initially correct boundary
summaries. The concrete partition predicate describes free-page boundary bits,
run endpoints and adjacent-page owner/boundary agreement. Its checked marking
client preserves distinct adjacent runs even when their owners match.
`contains` can span those runs and does not provide exact-run authority.

`next_free` requires a consistent free summary and a configuration limit within
the production capacity. The source checks that limit only for the starting
page. A successful result can equal or exceed the configured limit, or exceed
committed pages; `claim` separately checks fit and growth. The proof preserves
this behavior. Concrete scalar and complete control-image examples check empty
queries, wrong owners, last-slot searches and the page-69/page-70 limit case.

The [lookup continuation](../../../docs/workstreams/lookup.md) verifies the
nearest boundary in both directions and the exact committed containing run.
`adjacent_boundary` has checked whole-function termination; `containing` inherits
the standard Option/Try termination gap. These results do not establish
the public allocation history, `claim` or recovery. Initialization, saved-image
validation and exact release are now checked; the lifecycle lemma connects
the two independently defined format contracts.

The proof modules keep distinct responsibilities: `control.rs` owns word and
multiword updates, `bit_queries.rs` owns scalar bit facts, `queries.rs` connects
range predicates/search to production, and `updates.rs` composes run marking and
boundary-summary preservation. `partition.rs` checks the packed partition and
its marking client. `free_bits.rs` supplies free-pair and summary-bit selection
facts; `free_queries.rs` connects the hierarchical free search to production.
`boundary_bits.rs` and `lookup.rs` add boundary minimality and exact-run lookup.
`provider.rs` declares the conditional physical-resource interface; `equality.rs`
checks model/oracle mapping and clients of explicit comparison imports. All
registered proof sources and erasure fixtures are staged and input-hashed.

## Source correspondence and trust

The staged original methods retain their exact source bodies and are used only
as erasure targets. The runner adds verification attributes and a `DeepModel`
derive, then removes those additions and requires byte-for-byte recovery of the
complete production file. It does not use the original unverified methods as
proof callees. Each checked shadow is marked `#[erasure(Pool::<B>::...)]` and
the runner requires `--erasure-check=error`. Ghost code, specifications and
additional ghost parameters erase. See the official
[erasure contract](https://guide.creusot.rs/erasure.html).

The raw-memory leaves are `read_proof` and `write_proof`. The runner compares
their raw bodies against production `read` and `write`, because Creusot skips
erasure checks for trusted functions. Their
specifications assume the raw operations implement exact word access to the
control page, with no reentry, allocation, aliasing writes or side effects on
other words. The [physical interface](../../../docs/workstreams/initialize.md)
adds separately audited count/growth, control-pointer/add and exact metadata
zeroing primitives bound to the unique control permission. Initialization
requires a live pinned full control page before growth, disjoint from pool/config
fields; empty-memory provisioning and relocating permission transport are open.
Correct resource provisioning and primitive implementations remain provider trust.
Six [comparison imports](../../../docs/workstreams/equality.md)
are qualified by fresh Kani proofs and compiler/model correspondence; they are
explicit cross-verifier leaves, not Creusot proofs of comparison bodies.

The bridge requires a nonforgeable Creusot `Perm<*const [u64]>` token. Its contents
supply the logical words; an explicit `bound(pool, permission)` precondition
ties its pointer to the pool's opaque backing identity. Writes preserve that
identity and the permission's pointer. An arbitrary logical sequence cannot be
passed as a substitute for control memory. Establishing this permission and its
binding to `Backing::control_ptr` remains a provider obligation, assumed by the
two raw bridges. This scope admits aligned control-word storage on the native
little-endian target. It does not prove arbitrary unaligned backing providers.

Creusot/Why3's logic, standard-library specifications, permission primitives,
SMT solvers and native compiler are also trusted. There is no checked bridge to
Wasm physical addresses, IC memory growth, payload zeroing/preservation,
pinning, quiescence, KEEP or deployed machine code.

The source audit rejects additional trusted proof functions, literal
`requires(false)` preconditions, explicit assumption calls, the current direct
and static call patterns to original Pool methods, and extra raw backing access.
The runner also rejects changed inputs and incomplete proof trees.
The strict report validator requires every selected function's main obligation
and every reported imported obligation to be closed. Its regression suite
rejects missing, duplicate, malformed, open and unexpected results.

The erasure control changes the actual owner-query expression and requires an
erasure error. The semantic control adds a false owner-word postcondition and
requires the designated failed proof. Neither failure counts as verification.

## Tool pin

[The tool configuration](../../../tools/creusot.toml) pins Creusot 0.14.0 at
`65349025c67e69fcd7479f1f420fa5904f69bc27`, its Cargo/Nix lock hashes, and installed
compiler/prover binary hashes. The official release's free Nix package supplies
rustc 1.99.0-nightly (`11177f223`, toolchain `nightly-2026-08-03`), Why3
1.8.2+git, Why3find 1.3.0+dev, Alt-Ergo 2.4.3-free, Z3 5.1.0, CVC4 1.8 and
CVC5 1.4.1. All prover commands resolve through that isolated package. The
reproduction pin covers `x86_64-unknown-linux-gnu` only.

The frontend includes [five pinned patches](../../../docs/creusot-toolchain.md)
for unit-enum casts, exact continue/closure/literal correspondence, and
compiler-shaped for annotations. Production source remains unchanged. The
independent frontend command proves twenty files and rejects fourteen designated
faults; five further for functions check strict translation/lifetimes/patterns.
`python3 verification/tools/creusot_closures.py` separately checks ten positive
erasures and eleven expected rejections. These qualify selected cases of the
trusted toolchain; they do not formally verify the compiler or verifier.

The installation follows the official
[release installation instructions](https://guide.creusot.rs/v0.14.0/installation.html).
It builds the released source with the tracked, hash-pinned patches and its
pinned dependencies. Tool and solver caches are isolated; compiler targets are
keyed by the installed verifier identity. No global Rust, Opam or production
toolchain configuration is modified.
