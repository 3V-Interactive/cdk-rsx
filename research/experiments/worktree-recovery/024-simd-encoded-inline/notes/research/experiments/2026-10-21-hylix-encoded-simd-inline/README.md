# Encoded moves plus inlined SIMD workspace wrapper

21 October 2026. Follow-up source experiment based on encoded-moves
`b5b4cf05429f1b37ae68bd365d70934df2b8582a`. It imports only the four Hylix runtime
files changed by SIMD candidate `0cf7d1a3ef6a83b62c230eb6fa808fb996368d07`:
`build.rs`, `src/lib.rs`, `src/working_set.rs` and new `src/workspace.rs`.
The sole further runtime change is `#[inline]` to `#[inline(always)]` on the safe
outer `workspace::copy`. No package README is changed.

The first SIMD candidate's sealed Fourcans artifact (`556f750a...`) retained the
fixed vector helpers, but its out-of-line safe copy wrapper stored both slice
lengths in a 16-byte stack frame for `assert_eq!` formatting on every call.
Forcing that wrapper to inline makes caller equal-length proofs available to
LLVM. Eliminating those stores is a hypothesis for the central linked-artifact
check, not a result established by this source change. Inlining the larger
loop/tail body may also increase code size or alter prepaid blocks.

The equality assertion, disjoint initialized-slice API, exact vector/scalar
tails, initialization-before-slice/Vec-length rules and source-policy inclusion
are identical to the first SIMD implementation. The fixed 64/128/256-byte copy
helpers and 64-byte zero helper remain out of line. Encoded moves retain their
separate overlapping-move implementation and direction checks. No new
ownership edge, schema, provider, cache policy, application behavior or workload
setting is introduced.

Native qualification passes **133 unit/integration tests and 18 doc tests**
across Hylix and Collections, including byte-copy overlap/cross-segment/one-slot
cache cases, ownership, rollback/reopen and the SIMD loop/tail/sentinel tests.
The pinned compiler, Native A lease and content-freshness environment ran:

```text
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml --offline --locked -p cdk-rsx-engine-hylix -p cdk-rsx-collections --features cdk-rsx-engine-hylix/working-set-profile
```

Test build: 1.87 seconds. Full dependency metadata resolves with `--locked
--offline` for both `ver1/Cargo.toml` and `rrts/Cargo.toml`; no `--no-deps` was
used. Raw test log, dependency metadata and exact runtime patch are outside the
sparse worktree in `rrt/tmp/hylix-round1-20261021/simd-encoded-inline/`.

No Wasm build or complete benchmark is run by this lane. Central qualification
must inspect actual linked callers, assertion-frame removal, exact helper
lowering and code size before measuring the unchanged Heavy16 workload. Stable
transport/API copying and access/dirty page charges remain. No combined IC
instruction or latency saving is claimed from source or opcode counts.
