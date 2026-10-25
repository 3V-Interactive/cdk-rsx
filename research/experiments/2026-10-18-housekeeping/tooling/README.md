# Build and qualification target propagation

Source commit `bebeccbc06dbc75eac6f61c361596183f7a8fa04` fixes active
build/test paths after the wasm32 option. It changes no SDK runtime or collection
implementation. Historical experiment reports and assertions remain untouched.

The canonical application builder and bundled application driver already agreed
on the selected target. The remaining problems were:

- Older benchmark builders loaded wasm32 linker flags from
  `CDK_RSX_WASM_TARGET` but still compiled/read `wasm64-unknown-unknown` artifacts.
  That combination produces a 64-bit module with the 4-GiB maximum and is rejected
  by the transformer, which requires the 6-GiB wasm64 profile. Generic builders
  now use the selected target for both Cargo and artifact paths.
- The external standalone integration test inherited wasm32 correctly, then
  compared its flags against the wasm64 profile. It now asserts the selected
  target, exact flags, pointer width and ceiling. Its actual wasm32 result below
  would fail the old flag assertion because the maximum is 4 GiB instead of 6.
- The shell environment left higher-priority `CARGO_ENCODED_RUSTFLAGS` inherited,
  allowing it to override explicit builder flags. The pinned shell entrypoint now
  clears that stale setting. The Python application builder already normalized
  both flag forms and needed no change.
- Native benchmark reuse compared source files but not the selected target.
  New receipts bind the target and all four copied memory profiles; switching
  target requires rebuilding. Receipts without an explicit target require a
  rebuild rather than a compatibility fallback.
- Authoring contract checks compiled only wasm64. The same read/write boundary,
  lease-across-await and synchronous-runtime rejection cases now compile on both
  targets, followed by a valid scoped-access case.

The deliberate raw >4-GiB retained-memory smoke and custom-allocator heap-noop
experiment remain wasm64-specific. They now reject wasm32 at entry, before
building or creating output, and explain the supported qualification route.
Raw memory-demo can still be built for wasm32; this change makes no claim that
its >4-GiB scenarios run there. Raw smoke's old expected error strings were
updated to require the early bootstrap guard's exact `CanisterTrapped` and
`unreachable` result; recovery assertions were retained. SIMD builds now select
the requested target and their runner checks/records its memory profile.

## Validation

| Check | Result |
| --- | --- |
| Existing build-app unit/concurrency suite | 37 passed |
| Shell flag/target and explicit-scope checks | 3 passed |
| Matching/cross-target/profile/source reuse checks | 4 passed |
| Authoring compile checks | 4 wasm32 + 4 wasm64 passed |
| Raw IC test drivers, all native targets | Release check passed |
| External standalone wasm32 final artifact | 918,509 bytes; 32-bit/4-GiB profile |
| External standalone wasm64 final artifact | 960,899 bytes; 64-bit/6-GiB profile |

The standalone builds exercised an independent workspace, a custom library
name, all features, literal path spaces/metacharacters, hostile ambient compiler
flags, untouched application inputs, exact Candid, cleanup and artifact hashes.
`wasm32/` and `wasm64/` retain their build receipts and input hashes. Exact Wasms
remain under the ignored paths in `receipt.json`. Source stayed frozen for both
builds. These are build/authoring checks, not PocketIC lifecycle or performance
measurements. The prior independently reviewed dual-target lifecycle campaign
is separate evidence.

One initial run of the unchanged concurrency suite exceeded an eight-second
orphan-writer exit wait at the prepare stage. The process had exited when
inspected; its isolated rerun and the complete 37-test rerun passed. No builder
or concurrency assertion was changed. The final passing log and the initial
failure description are preserved.

The IC researcher reviewed these build and raw-guard changes without a blocker.
**The builder patch alone is not a fully target-correct benchmark path:** the
parallel runner patch must validate actual artifact widths and replace stale
wasm64/6-GiB report labels. In particular, retained-native and the older API,
collection and map runners previously reported fixed widths/limits. That patch
has separate implementation and qualification evidence.

Reproduce the lightweight checks with `test-wasm-env.py`,
`bench/retained-native/test-reuse.py` and `test-build-app.py`. With the pinned
local compiler, run `check-wasm-contracts.py`; run
`test-build-app-integration.py` once with each `CDK_RSX_WASM_TARGET`. Use
repository-local Cargo/temporary directories. The exact compiler, flags,
artifact digests and build output are retained beside this note.
