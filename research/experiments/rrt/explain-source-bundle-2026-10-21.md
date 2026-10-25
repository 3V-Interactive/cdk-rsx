# Exact optimized source bundles

The canonical `ver1/tools/build-app.py --debug-artifacts` keeps release optimization,
thin LTO, one codegen unit and the existing Wasm flags. It adds full DWARF and
path remapping for Wasm only. The pinned compiler's `rust-objcopy --strip-debug`
runs before normal SDK preparation; the Wasm tool rejects changes to any
non-DWARF bytes. Both RRT/RRts build packagers forward this option.

The bundle contains the raw DWARF Wasm, stripped raw Wasm, a per-body SDK origin
map and hashed source archive including dependencies, standard-library Rust and
the exact Wasm build's generated Rust and workflow line maps. Offsets include
local declarations and the Code payload's function-count LEB. Appended startup
functions are explicitly SDK-generated. Tests cover the 125→128 count boundary,
import indices, locals and mismatched bodies.

`ver1/tools/wasm-symbolize.py --artifact <canonical.manifest.json> --trace
<trace.json.gz> --output <report.json>` checks artifact/source hashes and the
installed uncompressed execution hash, then batches raw Code-relative PCs through
the recorded LLVM symbolizer. It works from original block coordinates even if
PocketIC omitted its large module dictionary. Results retain inline frames,
columns, discriminators and line-zero/unavailable sources. Static block boundary
locations are hints attached to whole prepaid blocks; costs are never assigned
to the first line. Dynamic bulk sites identify the original operation. Complete
execution ledgers retain API, page and unexplained costs.

An earlier debuginfo-zero artifact cannot borrow these symbols. Profile the
newly built stripped Wasm unless full installed-byte equality is established.

The first real RRts bundle/capture is under `rrt/tmp/explain-20261021/`:
`stable-debug/` is the canonical artifact and `debug-on-turn/source-profile.json`
is the offline result for its exact installed hash `fac30ed5…`. The two captured
executions total 508,024,127 instructions with reconciled ledgers and no unexplained
cost. Of 600 selected points, 566 resolve to archived source and 34 remain
unmapped. This prefix is diagnostic, not complete Heavy16 qualification.

In that window `WorkingSet::read` has 23,010,600 static and 23,281,672 bulk
instructions. The bulk operation resolves through `copy_nonoverlapping` and
`copy_from_slice` to `working_set.rs:382`. Zeroing allocations contributes
27,010,524 bulk instructions, through `write_bytes` and `transient.rs:38`.
Reallocation copies contribute 8,402,336 at platform `transient.rs:216`.
The full inline chains and exact source text/hashes are retained in the report.
Static charges remain associated with whole blocks even when a boundary names
one of these lines.

LLVM 19's default linkage-name lookup can choose a nearby Wasm symbol while
keeping the correct source coordinate. The analyzer requests DWARF short names
and obtains qualified physical names separately using exact `ElementIndex` and
Rust demangling. `symbolizer-smoke-short.json` and independent `lookup-*.txt`
checks preserve the verified locations; the original discrepancy is retained
in `symbolizer-smoke.json`.
