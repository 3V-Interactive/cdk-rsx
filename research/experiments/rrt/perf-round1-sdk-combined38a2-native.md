# Combined SDK native gate at 38a2a499

The combined candidate `38a2a499c6578acd79050c6714b8d139e0d292da`
passed one complete native SDK workspace gate: 1,017 tests and doctests across
170 result groups, zero failures and three ignored documentation examples. The
ignored examples are the two SDK README snippets and the upgrade-plan example;
none is a failed test or an ignored behavior regression.

The candidate includes immutable inline values, ranked graph publication,
reference-free native Cell old-load elision and the Cargo content-fingerprint
fix. This gate tests the combined source, rather than adding results from
separate candidates. It does not establish IC lifecycle qualification, RRT
integration success or application performance.

The exact command was:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round1/targets/reactor-read
export CARGO_BUILD_JOBS=4
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml --workspace --locked --verbose
```

It completed in 225.38 seconds of wall time. This run retained four jobs
throughout; the subsequent authorization for 16 jobs did not change or restart
it. The exclusive target was reused deliberately under the corrected checksum
feature gate and `CARGO_BUILD_FINGERPRINT=content`. This qualification built only the requested native workspace tests; it did
not build Wasm or run an IC application.

All 679 tracked `ver1` files were hashed before and after the gate and remained
identical. The recorded environment pins the compiler and uses physical Cargo
and Rustup cache paths. The verbose rustc commands identify the exact derive
library used: `b4a422020b83707e`. Its actual Cargo dependency fingerprint records
`content`; the Store and Collections artifacts used by the run also record
`content`. Its DWARF compilation directory is this worktree. Every derive
source file matches the frozen source guard, and an immutable copy of the used
library is retained in the raw evidence directory.

The [audit](qualification/perf-round1-sdk-combined38a2-native-audit.json) records
source head/tree, complete environment and compiler versions, test counts,
derive hash/origin/content fingerprint, actual Store/Collections content
fingerprints, archive hashes and source guard hashes. The compressed full log,
run receipt and both source manifests use that prefix in `qualification/`.
Raw evidence and the immutable derive library copy remain under
`rrt/tmp/combined-sdk-38a2/` in the `reactor-read` worktree. Only this report and
qualification records were added after success; no code changed and no tests
were repeated after documentation-only changes.
