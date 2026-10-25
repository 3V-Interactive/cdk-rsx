# Native rlib-only descriptor build experiment

Tooling candidate based on MAIN `3e3215ded04e7cbec57bfdfd2d3ca3baac404f0b`,
branch `experiment/native-rlib-builder-20261021`. There are no Rust application,
runtime or manifest changes.

The canonical native interface step consumes Cargo's reported rmeta and rlib
and links a temporary `root::wire_interface()` printer. It does not consume
the native application shared library. This candidate selects only that
application's rlib with the pinned Cargo's supported
`cargo rustc ... --lib --release --target <host> --crate-type rlib` command.
The common helper accepts a Cargo subcommand; preparation-tool, verifier and
Wasm invocations continue to use `cargo build`.

Compiler, host, release profile, native unwind mode, feature arguments,
build scripts, full locked metadata resolution and descriptor execution are
preserved. The application manifest still declares cdylib and rlib. Wasm flags,
source guards, physical output locks, feature equality, transformation,
interface checks and completion publication are unchanged. Host layout
certificates are not reused for Wasm.

All **42 builder contract tests** and **nine process-boundary concurrency
tests** pass. Added coverage checks command/argument preservation, rlib-only
artifact metadata, native diagnostics, missing/ambiguous rmeta or rlib, native
compilation failure, printer/Wasm suppression after failure and preservation of
previous outputs without a completion marker. Concurrency fixtures require
`rustc --crate-type rlib` only for native app emission. Existing source mutation,
feature mismatch, publication, cancellation and inherited-lock tests still pass.
SDK/RRT/RRts full locked offline metadata resolves 138/180/175 packages;
canonical and port CLI entry points execute `--help` from this sparse checkout.
An initial missing RRT examples directory was materialized before final metadata.

No Rust compilation, canonical artifact build or benchmark ran here. Avoiding
the unused native cdylib/LTO step may save time, but native checking, const
evaluation, rlib codegen and printer linking remain. Historical Fourcans phases
were 57.12 s native and 55.67 s Wasm; neither is a saving measured by this change.

The next gate is an actual control/candidate pair using the same fixed physical
checkout and leased warm target to avoid package-path cache churn. Record each
Cargo phase and CPU time, resolved features and artifact addresses; verify freshly
printed Wire JSON and prepared Wasm bytes, plus normal final checks and source
guards. This candidate remains an experiment until that comparison passes.

Raw commands, test logs, pinned Cargo help and source hash receipts are outside
the checkout at
`/srv/shared/code/icrustmem/rrt/tmp/build-iteration-20261021/native-rlib/`.
