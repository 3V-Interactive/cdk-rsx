# Nyxus and Hylix engine naming qualification

The current SDK names its two engines throughout package/API names, application
code, build tooling and maintained documentation. Archived research and
historical benchmark reports keep their original terminology.

| Engine | Crates | Collections | Module authoring |
| --- | --- | --- | --- |
| Nyxus: persistent heap | `cdk-rsx-engine-nyxus` and `-derive` | `cdk_rsx_collections::nyxus` | Default memory engine; `NyxusData` |
| Hylix: stable memory | `cdk-rsx-engine-hylix` and `-derive` | `cdk_rsx_collections::hylix` | `#[memory(..., hylix)]`; `Codec` and `HylixValue` |

Store exposes `hylix` and `with_hylix`; source-policy constants and generated
contracts use the engine names. Memory ABI remains a shared platform contract.
Physical `ic0.stable64_*` operations and stable-capacity statistics keep their
IC terminology. No previous crate aliases, collection reexports or selector
spellings remain. Names change compiled source certificates; old prototype
images are not admitted through a compatibility reader.

## Full workload and lifecycle

| Complete Heavy16 metric | Hylix, 96fb4fa8 | Nyxus, 2a939027 |
| --- | ---: | ---: |
| Instructions | 513,930,901,471 | 105,264,785,076 |
| Rounds including maintenance | 85 | 49 |
| Admission p50 / p95 / max | 32.4 / 41.4 / 45 s | 4.8 / 11.4 / 18.6 s |
| Root receipt p50 / p95 / max | 33.6 / 42.6 / 46.2 s | 4.8 / 12.6 / 19.2 s |
| Physical calls | 2,570 | 2,434 |
| Exported heap-page instructions | 67,241,760,000 | 61,367,040,000 |
| Fleet-grown heap capacity | 269,484,032 B | 269,484,032 B |
| Fleet-grown stable capacity | 288,882,688 B | 0 B |

Both complete the exact 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint messages, 360,000 frames and 27,600 blocks with zero traps,
rejections or reoffers. Both pass all five exact-artifact lifecycle checks.
Nyxus retains all 14 protected audit vectors, 67 workload vectors and 25,091
replicated execution rows except sequence IDs; individual query rows are outside
that claim. Hylix's 45,294 raw rows and Nyxus's 44,272 rows are audited.

Hylix uses 146,463,473 fewer instructions (0.02849%) than its pre-naming main,
but admission median/max rise 0.6/1.2s and receipt p95/max rise 0.6/1.2s.
Stable capacity increases 262,144 B and exported heap fees rise 170,160,000.
Naming is not a performance optimization or a universal win. It changes compiled
identity/static layout; the full bill and latency are the next experiments'
control. Nyxus measured instruction, latency, memory and relative cycle vectors
remain exact. Hylix remains 4.88 times its instruction cost. Its largest complete entry is
511,421,889 instructions; the unchanged 500M cooperative body threshold is not
a finalization cap.

The fresh Hylix SDK probe separately passes ten conversion/lifetime/rollback
checks and seven expected rejections, including codec and semantic mismatches.
All six variants have identical frozen sources; V1-to-V2 moves unchanged
carriers without advancing the stable high-water mark. Focused SDK/ABI tests,
RRT/RRts behavior tests, 19 memory-authoring fixtures and 39 builder tests pass.
These suites overlap and are not summed into a project-wide test count.

## Reproduction and limits

Implementation commit: `a093354c`. Canonical archives pin 604 Hylix and 672
Nyxus inputs. The [receipt](receipt.json) links exact hashes,
commands' output directories, guards, full results, raw audits and lifecycle
checks. Recorded build HEAD may precede the naming commit; frozen source bytes
are authoritative. Same-binary comparisons use pinned `1fc9e6f5` and the frozen
v1 host. Totals include finished replicated entries and normal maintenance;
queries, aborted DTS and scheduler-only entries are excluded. Heap-page fees
are exported separately; the residual is not pure CPU or isolated stable fees.
Capacities are grown logical memory, not live allocation or RSS.

An initial Nyxus build and Hylix run were rejected by source guards when the
probe README changed. The SDK tool metadata pins that otherwise unrelated
package too. Those attempts are preserved and excluded; final builds and runs
use all frozen source/documents. No guard was weakened.

Cleanup removed 35.04 GB of unused compiler targets, preserving current
worktrees, artifacts, controls and viewers. A documentation script also reached
ignored historical worktree copies; all 2,538 contents were restored. Of those,
2,531 have independent original-byte proofs; seven use the exact single-token
inverse with recorded candidate hashes and byte-identical round trips. The
ignored recovery receipts retain modified backups and this distinction. Original
filesystem timestamps are unavailable; content freshness remains hash based.
No historical research changes are included in the naming commit.
