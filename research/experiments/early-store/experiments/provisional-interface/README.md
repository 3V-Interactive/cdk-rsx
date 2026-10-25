# Provisional Wasm performance screens

This research entry skips the native application build and temporary Candid
descriptor driver for a performance screen whose interface inputs are frozen.
It reuses the canonical builder's compiler, release profile, Wasm contract checks,
transformation, artifact capture and validation. No application cfg, dummy
contract hash, native validation exception or canonical CLI shortcut is added.

The result is **unqualified**. A selected candidate must still pass the ordinary
native/Wasm build, byte-identical freshly generated DID and the required behavior
and lifecycle checks. The screen may help reject a slow candidate sooner.

## Reviewed inputs

Start from a canonical control's complete six-file artifact set and its
`NAME.SHA256SUMS` completion marker. A reviewed format-1 JSON manifest records:

```json
{
  "format": 1,
  "control": {
    "directory": "control",
    "name": "app",
    "hashes": {
      "wasm": "SHA256", "did": "SHA256", "memory.json": "SHA256",
      "inspect.json": "SHA256", "toolchain.txt": "SHA256",
      "build.json": "SHA256", "SHA256SUMS": "SHA256"
    }
  },
  "inputs": {
    "app/Cargo.toml": "SHA256",
    "Cargo.lock": "SHA256",
    "app/src/lib.rs": "SHA256"
  }
}
```

`control.directory` is relative to that manifest. `inputs` paths are relative to
`--source-root`; replace the illustrative paths/digests with the complete reviewed
list. Include all endpoint and constructor declarations, DTO definitions and
their transitive type/serializer dependencies, relevant build-script/generated
inputs, Cargo feature definitions and the dependency lockfile. The helper also
requires the invocation and selected application manifests, workspace lockfile,
and SDK interface emitters `cdk-rsx-macros/src/{export,root}.rs` and
`cdk-rsx/src/interface.rs`. These required files do **not** infer the remaining
dependency closure. A lockfile identifies dependencies; it does not hash modified
local dependency source. Custom codecs/manual replies need the same review.

Review the manifest against the canonical control before changing the runtime.
Do not regenerate its hashes from an already changed candidate as a way to pass
the guard. Matching exports proves names/modes, not Candid argument/result types.
The canonical completion marker establishes build completion, not IC behavior
qualification; the researcher selects an otherwise qualified control.

```sh
source ver1/tools/env.sh
CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR=/absolute/exclusive/target \
  python3 ver1/research/experiments/provisional-interface/build-screen.py \
    --manifest-path /absolute/app/Cargo.toml --package app --name app \
    --locked --offline --out-dir /absolute/screen \
    --frozen-interface /absolute/frozen-interface.json \
    --source-root /absolute/reviewed-source-root
```

Use the control's exact feature options. The helper checks those options, the
resolved Wasm features and package/library names. It checks all recorded source
and control hashes before compilation, after Wasm compilation and before
publication, including the manifest itself. Keep build inputs fixed during the
build, as required by the canonical builder. Screens cannot overwrite their
control, and a screen receipt cannot become the next canonical control.

The screen publishes the usual six files with an explicit unqualified receipt
and `NAME.SCREEN_SHA256SUMS`, never `NAME.SHA256SUMS`. Under the destination lock,
either builder removes both prior completion markers before rebuilding. Failed
builds leave no current completion marker. A failed preflight guard does not
replace prior artifacts. Consumers must check the matching completion marker and
receipt together; selected deployment artifacts come from the canonical builder.

## Actual tiny Wasm proof

The standalone application fixture was built canonically, then screened with all
application Rust sources, Cargo files and the three SDK interface emitters frozen.
The prepared artifacts were byte-identical:

| Artifact | SHA-256 |
| --- | --- |
| wasm64, 753,982 bytes | `cade35d67f5b215609ce75dec78e5fa7115fac2de53a3d6d9addbf853f92faaa` |
| DID | `1d2bc209fabd15957a1d8a18fde5866323bb20b0bb83ab4552eb5538290f02fe` |

The screen log contains the native SDK Wasm-tool build and the ordinary wasm64
application build, with no native application build or descriptor driver.
A valid same-length endpoint return-type change (`u32` to `u64`) and changed
feature selection were rejected. The successful builds left source bytes exact.

Canonical wall time was 88.572s while populating cold native/Wasm dependencies;
the unchanged warm screen took 0.627s. Those timings are **not** a matched speedup
ratio. Native descriptor work is omitted by construction; changed large-runtime
screen savings remain unmeasured. There is no IC performance claim.

`proof.tar.gz` preserves the fixture, scripts, control and screen artifacts,
source hashes, raw build/rejection logs, commands and receipts. `receipt.json`
hashes every archived file and records the focused gates: 35 canonical builder
tests, 9 process/concurrency tests, and 10 research guard/publication tests.
The fixture's runtime ancestor is incidental to this compile-only pair; only the
Python builder refactor and research helper are proposed for integration.

Independent review found that merging the control/source hash maps could let an
overlapping source entry mask a required control digest. The follow-up verifies
the two maps separately; an additional focused regression changes the control
DID and supplies its new digest only as a source input, then requires rejection.
All 11 research tests pass. The archived actual tiny proof remains the original
tooling revision; this guard-only correction does not claim a new Wasm build.
