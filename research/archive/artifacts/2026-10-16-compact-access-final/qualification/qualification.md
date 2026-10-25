# Compact-access candidate correctness qualification

This candidate passed correctness qualification on 16 October 2026, but remains
**experimental**: the complete API matrix found material deletion and allocation
regressions. The directory name reflects the planned final checkpoint; it does
not imply acceptance. Its source and results are preserved before further fixes.

| Check | Result |
| --- | --- |
| Workspace, all features | 607 passed; three ignored documentation examples |
| Shop V1 | Four passed |
| Store without derive | 132 passed |
| Collections without derive | 191 passed |
| Native static contracts | 86 invalid programs rejected; five valid controls built |
| Wasm64 static contracts | Three invalid programs rejected; one valid control built |
| Formatting and dependency/source policy | Passed |
| App and async qualification | Ten newly built Wasms installed, called and upgraded |
| Low-level IC qualification | Three newly built Wasms passed upgrades, rollback, DTS, mixed graphs, sparse addresses and bounded cleanup |

The 934 native executions overlap across feature configurations; see
[native-summary.json](native-summary.json). The source archive includes 295 frozen
inputs. [execution-provenance.json](execution-provenance.json) verifies the source,
build guards, 51 artifact/metadata hashes, exact runners and PocketIC binary.
[apps-report.json](apps-report.json), [ic-report.json](ic-report.json) and
[execution.json](execution.json) record actual installation and execution of all
13 freshly built Wasms. Both host runners exited successfully and their owned
servers and temporary state directories were cleaned up.

New regressions exercise authority-band boundaries and metadata rejection, fixed
value slots, three-level 100,000-entry Map topology and rebalancing, and payload
capacity remaining constant until the next leaf split. Existing ownership,
stale-handle, independent-collection and module upgrade tests remain active.

Actual IC execution covers typed and semantic root upgrades, async transport,
mixed stable/retained rollback, pooled sequences, dynamic shared descendants,
sparse addresses above 4 GiB, deterministic time slicing and bounded access with
1,024 children and 8,192 retired resources. These are tested scenarios, not a
proof for arbitrary handwritten collection code or a performance acceptance.

[The complete benchmark report](../../../../bench-2026-10-16-230515.md),
[comparison](../../../../bench-2026-10-16-230515-comparison.md) and
[staged evidence](../ablation-final.md) retain both improvements and regressions.
No performance numbers from this checkpoint were promoted to the whitepaper.
The source uses pinned nightly-2026-10-15, edition 2024, wasm64, SIMD128 and
PocketIC 16.0.0. [qualify.sh](qualify.sh) records the checks and build commands.
