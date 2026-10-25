# NodeStore single-traversal edit screen

**Root rejected this candidate.** Delegating NodeStore edits to one Map edit traversal improves stable 100k edits but sharply regresses small batch edits. Across all 186 NodeStore cases at 100, 10,000 and 100,000 entries in both placements, **39 improve, 102 tie and 45 regress in both intervals**. This standalone screen has one candidate trial versus three accepted `cf3cede` / `055802` control trials; repeatability is not established.

Cells show **control body/inner → candidate body/inner instructions**. Single and 32-edit batch cases each execute in one update.

| Size / operation | Retained | Stable |
|---|---:|---:|
| 100: single edit | 190,814/105,114 → 211,892/126,192 | 365,207/279,033 → 381,818/295,644 |
| 100: 32 edits | 664,196/578,395 → 1,332,012/1,246,211 | 1,100,628/1,014,454 → 1,625,274/1,539,100 |
| 10,000: single edit | 594,650/508,582 → 613,362/527,294 | 615,772/529,472 → 546,784/460,484 |
| 10,000: 32 edits | 3,499,057/3,412,989 → 4,096,487/4,010,419 | 4,148,756/4,062,576 → 4,498,906/4,412,726 |
| 100,000: single edit | 675,296/589,238 → 694,802/608,744 | 696,490/610,062 → 547,992/461,564 |
| 100,000: 32 edits | 11,583,977/11,497,905 → 12,176,027/12,089,955 | 12,159,710/12,073,400 → 11,063,433/10,977,123 |

Worst relative loss: 100-entry retained batch edit **+100.55% body / +115.46% inner**; stable rises +47.67%/+51.72%. At 100k, retained single/batch body rises +2.89%/+5.11%, while stable improves 21.32%/9.02%. [All 45 residuals](../../artifacts/2026-10-17-round7/nodes/comparison/regressions.csv) remain visible.

All scan/iteration, `len` and `is-empty` controls are unchanged. Point get/contains cases save only 62–114 instructions; their batches save 3,502–3,573. Single insertion adds 32, batch insertion 1,024, and removal/population also regress. The largest absolute increase is 100k population, +3,100,263 instructions in each placement. These extra shifts are measured effects outside the targeted edit path, not an attributed runtime mechanism.

All **11,160 operation-memory and 120 population-memory metrics tie** with control; no observed capacity or allocation change. Committed snapshots do not establish transient peaks, traffic or dirty pages. [20 native checks passed](../../artifacts/2026-10-17-round7/nodes/native-execution.json); [source guards and cleanup closed](../../artifacts/2026-10-17-round7/nodes/completed.json).

Reads execute inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Both exclude Candid/host verification and are not whole billed-call costs.

[Full instructions](../../artifacts/2026-10-17-round7/nodes/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round7/nodes/comparison/population-memory.csv) · [raw run](../results/2026-10-17-112829/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round7/nodes/candidate.json) · [patch](../../../experiments/2026-10-17-round7/nodes/source.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/nodes/comparison/summary.json).

Comparison SHA-256: `51c1f6c0c629b1c477795207187eaa1f8fee5ab171f2be5799da7827dae4a8f4`. Source SHA-256: `accfa314579285dec4fbddd9b6ec572e9cc47c6358a3c923f3660a02f8372368`.
