# Creusot page-control proofs

Run from the factory root:

```sh
python3 verification/tools/creusot.py setup
python3 verification/tools/creusot.py run
python3 -m unittest discover -s verification/tools -p 'test_creusot_report.py'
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

The 4 November 2026 run passes 21 proof files, 72 reported obligations and
235 SMT proof leaves, plus both expected-failure controls. It uses SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`, initially from factory
`a822cdcf8292a394c5fa70d50993652dbb68e0e0`. These are native source proofs; no SDK
source or production build input was changed.

| Implementation | Checked guarantee |
| --- | --- |
| `word`, `set`, `header`, `committed_pages` | Correct control-word addressing, exact writes and preservation of other words |
| `owner`, `bit` | Exact packed owner and boundary-bit queries |
| `boundary` | Exact changed boundary word and summary word, correct target bits and preservation of every other word |
| `free_summary` | Exact summary-word update and the free-bit test for an arbitrary owner word |
| `owners` | Every page in an arbitrary admitted run gets the requested two-bit owner; every other page keeps its owner; words outside the owner and free-summary tables remain unchanged; a valid free-summary table remains valid |
| Public `installed`, `install_store` | Exact installation-header validation and transition; errors preserve the control image; ownership-table words remain unchanged |
| `install_client` | A checked caller derives successful installation and ownership-table preservation from the checked public operation |

The ownership loop uses an inductive invariant over the full production
capacity of 98,304 pages. It does not unroll a reduced arena or a short history.
Its decreasing loop variant is checked. Whole-function termination of `owners`
and `install_store` remains outside the result: the pinned Creusot standard
contracts do not mark `Ord::min` and `Result`'s `Try` operations terminating.
The other checked table helpers and ghost lemmas have termination checks.

The free-summary preservation contract is conditional on consistency before
the operation. It retains the same admitted input domain as the per-page update
contract. A checked concrete all-free logical image witnesses that the
consistency predicate is satisfiable; it does not establish a backing provider's
physical permission. These proofs do not establish the complete run partition,
`claim`, exact-run lookup, `release`, `validate`, recovery, initialization or
arbitrary public allocation histories.

## Source correspondence and trust

The staged original methods retain their exact source bodies and are used only
as erasure targets. The runner adds verification attributes and a `DeepModel`
derive, then removes those additions and requires byte-for-byte recovery of the
complete production file. It does not use the original unverified methods as
proof callees. Each checked shadow is marked `#[erasure(Pool::<B>::...)]` and
the runner requires `--erasure-check=error`. Ghost code, specifications and
additional ghost parameters erase. See the official
[erasure contract](https://guide.creusot.rs/erasure.html).

Only `read_proof` and `write_proof` are trusted application functions. The runner
also compares their raw bodies against the production `read` and `write`
bodies, because Creusot skips erasure checks for trusted functions. Their
specifications assume the raw operations implement exact word access to the
control page, with no reentry, allocation, aliasing writes or side effects on
other words.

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

The installation follows the official
[release installation instructions](https://guide.creusot.rs/v0.14.0/installation.html).
It builds the released source and its pinned dependencies; no global Rust,
Opam or production toolchain configuration is modified.
