# Kani installation admission

The [foundation review](../reviews/astra-foundation-20261104.md) found that
ordinary Kani runs checked version strings without authenticating the installed
backend/model closure. The source baseline here is factory `f3591f3a` and SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Product source is unchanged.

## Content boundary

The read-only [helper](../../tools/kani_install.py) executes no tool and performs
no installation. Its `capture(temp)` validates three input groups:

- The compressed Kani release is SHA-256 authenticated against `kani.toml`.
  Those exact authenticated bytes supply the complete expected archive tree.
  All **120** installed Kani-owned files, including driver/compiler, CBMC/goto
  tools, libraries and model sources, must match path, type, executable bit,
  length and content. Extra, deleted or symbolic-link replacements fail.
- The native Rust installation is checked against a small authored content pin:
  all `bin`/`libexec` files, top-level compiler/LLVM libraries and the complete
  native target's library/linker trees. This is **85** files in the reviewed
  installation. Rust docs and unrelated targets are excluded; another target
  requires its own reviewed scope and pin.
- Both bootstrap launchers are checked by a separate authored content pin.

The [native/launcher pins](../../tools/kani_install.toml) identify previously
provisioned bytes, including local Nix ELF-loader patches. They are explicit
bootstrap trust anchors; the helper does not claim to reproduce Rust from source
or authenticate that native installation against an upstream distribution.
The Kani-owned release files do match the authenticated published archive without
normalization. Matching version strings never substitute for these content checks.

The proof Rustup home must be a real private directory, its required nightly
must already exist, and its pin must resolve to the same native installation as
Kani's sysroot link. An absent pin or shared-home symlink fails before invoking
a launcher. This prevents the known accidental implicit-provisioning path.

`verify(identity, temp)` rehashes the actual inputs at consumption and requires
the complete typed identity to match. It does not trust a saved receipt or reuse
mtime-based checks. The snapshot also binds the resolved execution locations.
Concurrent hostile replacement-and-restoration during execution is outside this
boundary: tools must remain owner-controlled/read-only between these checks.

## Caller integration

All callers must hash `kani_install.INPUTS` with their other source inputs,
capture before launching and verify again before accepting/consuming results.
Cross-verifier producers retain the identity through consumer qualification.
Root integration commit `3b035cff` wires this protocol into the common runner,
specialized runners and equality bridge. Every comparison producer records the
identity, and the consumer rechecks that identity and its actual installed bytes.

The child environment must select pinned `RUSTC`, `CARGO`, native-bin `PATH` and
`RUSTUP_TOOLCHAIN`, and clear `LD_LIBRARY_PATH`, `LD_PRELOAD` and `LD_AUDIT`
overrides. Otherwise authentic files can coexist with an unpinned executed
compiler/Cargo or dynamic-library override. The helper supplies admission, not
an environment sandbox. Host Python/Rustup/OS behavior, external system/Nix
shared libraries, installation-owner trust and verifier/compiler correctness
remain explicit dependencies. This is not a whole-host closure proof.

## Checks

Seventeen tiny-fixture tests reject same-version backend, model, compiler,
sysroot and launcher changes; extra/deleted inputs; interior symlinks; executable
mode changes; malformed/duplicate/traversing archive entries; private-home/pin
failures; and incomplete or wrongly typed saved identities. One model mutation
preserves size and restores its timestamp, proving that metadata freshness alone
cannot satisfy admission. No shared installed file is changed by these tests.

```sh
python3 verification/tools/kani_install.py
python3 -m unittest discover -s verification/tools -p test_kani_install.py
```

The real installed closure passes admission and rechecking around a fresh
actual-source `ceil32` producer and its designated negative control. This took
6.97 seconds including both content scans and compiler startup; it is verifier
overhead, not an SDK instruction measurement. All **152** verification-tool unit
tests pass at this component checkpoint, including the 17 replacement fixtures.
Documentation and research-index checks pass. No installed tool was modified.

The final fresh [integration](../parallel.md#fourth-batch-integration) uses the
same admission before and after 43 positive native harnesses, their 11 negative
controls, all comparison bridge producers and their page-pool consumers. The
combined runner suite has 169 passing tests. These are verification costs and
checks, not runtime measurements.

Generated probe output stays ignored under `verification/tmp/`. Normal SDK
builds contain none of this helper, its pins or its tests. There is no production
instruction, layout or Wasm-size change.
