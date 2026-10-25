# Build iteration: shared paths and contract evaluation

## Shared dependency paths (measured)

The pinned compiler and Cargo caches are symlinked into the isolated performance
worktrees. `tools/env.sh` originally exported each worktree's literal
`.cargo-home` and `.rustup` paths. Those paths name the same physical files, but
Cargo's source fingerprints distinguish their spelling.

A native canary used one unchanged manifest and target directory, Serde derive
and the existing const SHA dependency. With `CARGO_LOG=cargo::core::compiler::fingerprint=info`,
changing main → SDK → SDK-arena → main caused all eight registry dependencies to
become dirty with **"the path to the source changed"**. The application then
became dirty because dependency information changed. Each switch took
4.37–4.45 seconds; repeating the same environment took 0.032 seconds.

Resolving `CARGO_HOME`, `RUSTUP_HOME`, `RUSTC` and `RUSTDOC` to their physical
paths before those same switches produced nine fresh crates on every run,
zero compilation and 0.031–0.034 seconds wall time. This is a measured canary
result, not a claim about complete Fourcans build time. This registry-path fix
does not establish local-package freshness: a subsequent experiment found stale
procedural-macro reuse across older-timestamp worktrees. The adopted
[content-fingerprint fix](2026-10-18-build-freshness.md) addresses Rust compiler
inputs separately.

The shell environment now resolves the shared Cargo/Rustup directories. The
canonical application builder already resolved Cargo's cache and now also
resolves Rustup and its selected compiler. The pinned toolchain, target flags,
feature sets and contract validation are unchanged. Caller-selected target and
temporary paths remain caller-selected. This also gives build-std a stable path
to the pinned compiler's standard-library sources.

The reproducible source, lockfile, environment receipts and Cargo logs are in
[the archived build evidence](build-iteration-evidence/README.md); the original
SDK-arena worktree has been retired. Regression tests
exercise an explicit checkout with symlinked shared directories, including
spaces in its path. `test-wasm-env.py` and `test-build-app.py` pass 38 tests.

## Contract arithmetic (experiment, not promoted)

The production bounded graph cache already avoids most repeated DAG traversal,
but every computed non-leaf digest still runs streaming const SHA-256. A
standalone cross-crate 512-leaf complete graph was compiled with the pinned
compiler. Alternating two trials measured the original implementation at
23.89/23.42 seconds and an implementation with unrolled SHA rounds at
20.79/20.21 seconds. Every resulting digest was identical. This is approximately
13.3% lower mean wall time for this stress case; it is not a measured application
build improvement and does not justify promotion alone.

The separate fixed-prefix and named-contract reuse experiment below was
qualified on an application and adopted. The unrolled SHA implementation from
this experiment remains unadopted. A later fixed-rotation specialization is
qualified separately below. Graph depth/work bounds, recursive backreferences, local
representations and exact contract bytes remain acceptance conditions. No lint
allowance is counted as a compile-time optimization.

## Complete Fourcans native release (adopted)

At this checkpoint, the selected change kept the existing SHA implementation. It reuses the two
fixed graph-hash prefix states and derives SDK collection/handle `SCHEMA` from
its already named `CONTRACT`. Previously 24 schema declarations independently
called `GRAPH.schema()`, which traverses/hashes that graph again. Derived records
already used the named complete contract. No subtree is replaced by a shallow
signature; every recursive backreference and depth/work check remains.

The same isolated worktree, pinned compiler, release flags, Fourcans source and
four-job target compiled the before/after versions. Baseline complete build wall
time was 385.408s, of which the final application interval after the last dependency
artifact was 302.095s. Candidate wall time was 298.765s and its corresponding
application interval was 237.247s: **21.5% less time in that application interval**.
The baseline's dependency population was cold and took 83.289s; the candidate
rebuilt affected dependencies in 61.494s. Therefore the complete totals are not a
matched warm-dependency speed ratio. This is one native release comparison;
there is no new Wasm build-time or canister runtime performance claim.

Separate consuming binaries evaluated both complete root contracts from each
version. Their value contract, object contract and compact schema were exactly
identical. The root schema remains `62aa6c14d038d4f1`. Store's 94 library tests
passed, including cached/uncached recursive graph equality and whole-graph
bounds. Eight additional recursive/collection/build-contract tests passed.
The source/digest/build/test evidence is archived alongside this note.

The reviewed implementation was adopted in `ffc82ff1`. The archive and all
25 recorded source/build/test/digest hashes were independently verified before
integration. This change moves no validation into runtime.

## Fixed rotations and smaller dependency (adopted subsequently)

The later [fixed-rotation experiment](../../rrt/research/const-sha-four-native-2026-10-19.md)
replaces ten constant rotations with equivalent shifts and OR. One matched native
Fourcans build falls from 273.141 to 139.613 seconds, with byte-identical native
executables and unchanged full contracts, generated code and Candid. This is
separate from the rejected unrolled-round experiment above.

The adopted `cdk-rsx-const-sha256` dependency mechanically retains just the
upstream SHA-256 implementation and these fixed rotations, with provenance and
license records. Its 353 native checks, 101 static rejection checks, fresh small
canonical Wasm build and 96-row populated IC application screen pass. All 2,568
measured endpoint calls retain exact instruction counts, outcomes and reported
memory. The product Wasm is not byte-identical to its control; section sizes and
operator counts match, and functional/performance checks are reported separately.
See the [product qualification](../../rrt/research/const-sha-product-2026-10-19.md).
The 48.89% build reduction belongs to the earlier matched native pair; do not
apply it as a measured percentage for every build or for the final product Wasm.
