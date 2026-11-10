# Source configurations and header widths

Baseline factory `430ec47887efde032f48b5e6735d3697017f0758`, with the gate repairs
cherry-picked as `b65b383b` and `18f9dd8c`. SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4` is unchanged. This work addresses F3/F4
from the [Claude review](../../../research/verification/reviews/claude-foundation-20261105.md).

## Configuration admission

The [runner](../../tools/target_configs.py) extracts the actual `POOL_CONFIG`
constant and complete `native_pool_config` function, preserving their bodies.
The latter's expression also supplies a const value; its executable function is
checked against that value by Kani. The exact `config_well_formed` expression is
extracted from the current Creusot validator, rather than maintaining another
predicate. Unsupported predicate syntax and ambiguous anchors fail closed.

Compiler const checks establish that both built-in configurations meet that
precondition. Native64, real wasm32 and real wasm64 compilation each check the
default and `page-profile` variants. Seven malformed configurations must also
fail exactly their designated compiler assertion: no reserved page, reserved
prefix beyond the limit, excessive table capacity, overlapping/empty protected
run, an excessive protected end, and a protected start at `usize::MAX`.
A compiler crash or unrelated error is
not a successful negative control.

These checks discharge the source-known precondition for the current built-ins.
They are verification/build checks, not new runtime checks or a proof that every
custom `Config` is valid. Generic `attach`/validator proofs still require their
configuration precondition. The check is not installed as an SDK compatibility
adapter, and it does not alter the SDK's ordinary build or source identity.

## Formal native checks

Three [Kani harnesses](../../proofs/platform/kani/target_width.rs) check:

- The actual `committed_pages`/raw-read source over every u64 header in an owned
  native control-page buffer. This checks that query only; no saved-validity or
  allocator ownership is asserted for the other zero metadata.
- The scalar relation between a u64 value and its u32 projection, against an
  independent u128 modulo oracle. Narrowing is lossless iff the input fits u32.
  This is a native scalar model, not execution of a wasm32 instruction.
- The actual native config constructor and compiled-profile config satisfy the
  extracted precondition, with agreement between native function/const forms.

All eight named covers are required. The [negative](../../proofs/platform/kani/target_width_negative.rs)
deliberately claims a high-word header narrows losslessly; only
`NEGATIVE_CONTROL_HEADER_WIDTH_LOSSLESS` may fail, with its concrete high-word
witness reachable. Normal source, staged-prefix, obligation, installed-tool and
diagnostic-log admission applies. No function-contract stubbing is used.

## Executed target example

The [shared fixture](../../proofs/platform/targets/header.rs) initializes an
actual 225-page Vec image using complete production `Pool` and `VecBacking`
source. It then queries/scans a canonical header, changes word zero to
`225 | (1 << 32)`, and finally corrupts the complement. The same source is
compiled natively and into a small wasm32 verification canister. Its raw fixed
reply bytes are fixture output, not an application transport.

| Execution | Canonical accepted | High header observed as original u64 | High header accepted | Bad complement rejected |
| --- | --- | --- | --- | --- |
| Native64 | Yes | Yes | No | Yes |
| Actual wasm32 in PocketIC | Yes | No: observed count is 225 | Yes | Yes |

This confirms the review's target acceptance divergence. It does not establish a
memory-safety defect, require a runtime parity change, or qualify the built-in
`WasmBacking`, IC startup, KEEP or all saved images. Native64's raw-word saved
format theorem must not be exported unchanged to wasm32. A future general
wasm32 theorem needs explicit header normalization or a proven losslessness
premise; one executed example cannot supply that theorem.

The production compiler is Rust `1.101.0-nightly (7df81381d 2026-10-14)`.
The observed PocketIC binary SHA-256 is
`9930ca48c613a019fb8d9bda9ffb39c204907e9244ca960508a84eee9e9af1f4`.
That binary observation is distinct from claims about current replica source.
Compiler, standard-library and VM correctness remain trusted.

## Reproduction and boundaries

```sh
python3 verification/tools/target_configs.py all --wasm64 --pocket-ic /path/to/existing/pocket-ic
python3 -m unittest discover -s verification/tools -p test_target_configs.py
```

The existing pinned product compiler is resolved from the factory's common Git
directory, or explicitly selected with `--rustc`. No setup, Rustup, target install
or tool provisioning occurs. Wasm64 source-builds only a private `core` using
the existing product Cargo/rust-src and a prepopulated private
`verification/tmp/target-cargo-home`. Its dependency lock, Cargo binary and full
Rust library source content are rechecked. Cached packages may be copied from
an already prepared registry by the worktree owner; no download is required.
Its target/cache has one owner and checksum/content freshness enabled.
`--wasm64` is optional; omitting it makes no wasm64 compilation claim.
`--pocket-ic` is also optional; omitting it makes no wasm32 execution claim.
The existing Node PocketIC dependencies must be available to the generic host
helper. Every run records separate factory/SDK, input, staged and tool identities.

The first PocketIC attempt failed before instance creation because the nested
worktree state path exceeded Unix `SUN_LEN`. No target result was accepted.
The runner now retains server diagnostics outside its disposable state and uses
a uniquely created short `/tmp` directory. The generic helper owns/shuts down
that server, then the directory is removed. The already identified failed server
and its waiting host were stopped during diagnosis; no unrelated server or state
was touched. An initial offline wasm64 build missed a cached standard-library
dependency; copying the existing global registry into the private Cargo home
resolved it without installing anything. These failed attempts are not proofs.

All authored source remains under `verification/`. Generated Wasm, reports,
translations, logs and caches remain ignored. No SDK implementation change,
instruction-cost claim, layout change or runtime metadata is introduced.

## Qualified checkpoint

Fresh post-commit qualification at factory
`6ed57bdf` and SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4` passes all three
Kani harnesses and eight required covers, followed by its single designated
narrowing counterexample. Source/staged hashes, source-obligation inventories,
installed Kani content and diagnostic logs are admitted and rechecked. The
native64 and PocketIC wasm32 executions produce the table above. Both built-in
configs pass const compilation on native64, wasm32 and source-built wasm64,
each under default and `page-profile`; all seven malformed-config compiler
controls reject exactly as intended. No selective solver retry or increased
budget was used. All 187 verification-runner tests and documentation/index
checks pass. No production bug was demonstrated or SDK repair made.

The final note is a documentation-only follow-up to that qualified code snapshot.
Generated run output remains ignored for the integration owner's checks and
cleanup; no owned verifier, PocketIC server or host process remains active.
