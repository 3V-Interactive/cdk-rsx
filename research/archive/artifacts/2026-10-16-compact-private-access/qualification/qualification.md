# Private-access correctness qualification

The frozen private-access implementation passed native, build-time contract and
actual PocketIC qualification on 16 October 2026.

| Check | Result |
| --- | --- |
| Workspace, all features | 612 passed; three ignored documentation examples |
| Shop V1 | Four passed |
| Store without derive | 134 passed |
| Collections without derive | 194 passed |
| Native static contracts | 86 invalid programs rejected; five valid controls built |
| Wasm64 static contracts | Three invalid programs rejected; one valid control built |
| Formatting and dependency/source policy | Passed |
| App and async qualification | Ten newly built Wasms installed, called and upgraded |
| Low-level IC qualification | Three newly built Wasms passed upgrades, rollback, DTS, mixed graphs, sparse addresses and bounded cleanup |

The 944 native executions overlap across feature configurations; see
[native-summary.json](native-summary.json). The source archive contains 295 frozen
inputs. [execution-provenance.json](execution-provenance.json) verifies the source,
build guards, 51 artifact/metadata hashes, exact runners and PocketIC binary.
[apps-report.json](apps-report.json), [ic-report.json](ic-report.json) and
[execution.json](execution.json) record successful installation and execution of
all 13 freshly built Wasms. Both host runners exited zero; their owned servers
and temporary state directories were cleaned up.

New tests cover authority-band boundaries, packed keys and fixed value slots,
three-level 100,000-entry Map topology, leaf spare capacity, deletion without
unnecessary ancestor writes, private descent without allocation-header reads,
exact initialized payload bounds, and stale cursor rejection after root
collapse, reexpansion and reuse. Shared private decoding is tested on direct and
copying memories, including nested callbacks, error cleanup and fresh writes.
Existing ownership, reference-bearing values, independent collections and module
upgrade checks remain active.

Actual IC tests restored complete 1,327,616-byte retained and 1,376,256-byte stable
images after a late trap. The actor installation fixture consumed 4,103,743,565
instructions across three observed rounds with production two-billion-instruction
slices; conversion and cleanup finished before queued updates resumed. A late
upgrade failure restored both stores and the old binary. This is one time-sliced
installation execution, not time slicing of ordinary update calls.

The scale fixture opened Store in 241,463–241,568 instrumented instructions. With
1,024 nested children, its complete sampled lookup cost was 1,038,226 instructions
both with 8,192 pending retirements and after reclamation at the same descriptor
geometry. These intervals and their exclusions are recorded in `ic-report.json`;
they are fixture measurements, not general cost guarantees.

Other executed scenarios include typed and semantic root upgrades, four ordinary
application canisters, async transport and callback cleanup, mixed-placement
graphs, pooled sequences, 32 dynamic children sharing an alias, sparse addresses
above 4 GiB, and bounded reclamation. They do not prove arbitrary handwritten
unsafe collection implementations correct.

The separate [complete benchmark report](../../../../bench-2026-10-16-234007.md)
and [comparison](../../../../bench-2026-10-16-234007-comparison.md) retain performance
improvements, regressions and memory tradeoffs. Correctness qualification does
not imply that every benchmark improves. The build uses pinned
nightly-2026-10-15, edition 2024, wasm64, SIMD128 and PocketIC 16.0.0;
[qualify.sh](qualify.sh) records its commands.
