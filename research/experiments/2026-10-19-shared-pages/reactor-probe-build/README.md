# Reactor probe canonical Wasm build

The current Reactor probe passed its canonical build after the borrowed `BatchRef` integration in `19c45248`. The native descriptor and actual wasm64 application compiled, and the final artifact passed preparation, inspection and Wire metadata validation; bindings were generated from the same descriptor. This checks the Wasm-only implementation that native tests exclude. It is a build gate, without a new PocketIC execution.

The build took 58.6 seconds with the leased warm `const-sha` target. All 622 guarded input files were unchanged during the build and match source `be687a22`; the completion commit `ab7cc3dc` adds research evidence only relative to these inputs. The final Wasm is 1,115,363 bytes with SHA256 `7258d1f04107b050bc9aa804d14506d9e72e44594c55ecad3989edb48bef7199`. Its shared-page profile has format 3, 64-bit memory, a 16 MiB bootstrap and a 6 GiB address limit.

[qualification.json](qualification.json) records the command and checked artifacts. The compressed source manifest and build log preserve provenance; the canonical receipt, profile, inspection, Wire schema and complete output checksum list are included. Binaries remain at `rrt/tmp/perf-round9/reactor-wire-build/main-be687a22/`. No SDK or fixture source was changed for this build.
