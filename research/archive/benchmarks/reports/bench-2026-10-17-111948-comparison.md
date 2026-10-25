# Sequence cursor-window screen

The standalone candidate improves full iteration by **57.66–57.75% retained / 65.43–65.49% stable body instructions** at 100k entries. Across complete Deque, AppendLog and HistoryRing catalogs at 100, 10,000 and 100,000 entries in both placements, **198 cases improve, 264 tie and 126 regress in both intervals**. This is 588 cases with one candidate trial versus three accepted `cf3cede` / `055802` control trials; candidate repeatability is not established. Selected for combined qualification; final acceptance remains pending.

At 100,000 entries, cells show **control body/inner → candidate body/inner instructions**. Each row is one update; prefix rows consume 32 elements and full rows consume 100,000.

| Collection / operation | Retained | Stable |
|---|---:|---:|
| Deque full iteration | 51,802,257/51,717,367 → 21,888,544/21,803,654 | 61,828,151/61,742,925 → 21,339,354/21,254,128 |
| Deque prefix 32 | 112,170/27,280 → 104,632/19,742 | 196,272/111,046 → 185,266/100,040 |
| AppendLog full iteration | 51,702,158/51,617,268 → 21,888,461/21,803,571 | 61,728,052/61,642,826 → 21,339,271/21,254,045 |
| AppendLog prefix 32 | 112,039/27,149 → 104,549/19,659 | 196,141/110,915 → 185,183/99,957 |
| HistoryRing full iteration | 51,702,121/51,617,231 → 21,888,424/21,803,534 | 61,728,015/61,642,789 → 21,339,234/21,254,008 |
| HistoryRing prefix 32 | 112,002/27,112 → 104,512/19,622 | 196,104/110,878 → 185,146/99,920 |

Prefix-32 body gains are 6.69–6.72% retained / 5.59–5.61% stable; inner gains are 27.59–27.63% / 9.88–9.91%. The largest relative regression is retained 100-entry Deque `read_page_end`: 96,365/11,475 → 96,565/11,675 (**+200; +0.208% body / +1.743% inner**). The largest absolute regression is +202 in either interval. [All 126 residuals](../../artifacts/2026-10-17-round7/sequences/comparison/regressions.csv) are retained.

All **35,280 operation-memory and 360 population-memory metrics tie** with control. These are committed snapshots, not transient cursor buffers, allocation traffic or peak memory. The candidate caches initialized bytes in the ordinary sequence cursor and decodes values lazily. [57 native checks passed](../../artifacts/2026-10-17-round7/sequences/native-execution.json); this scalar IC screen establishes no prefix-one, wide-value or variable-width performance result.

Read workloads execute inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs. [Execution/source guards and cleanup completed](../../artifacts/2026-10-17-round7/sequences/completed.json).

[Full instructions](../../artifacts/2026-10-17-round7/sequences/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round7/sequences/comparison/population-memory.csv) · [raw run](../results/2026-10-17-111948/merged/api.json.gz) · [candidate identity](../../artifacts/2026-10-17-round7/sequences/candidate.json) · [source patch](../../artifacts/2026-10-17-round7/sequences/candidate.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/sequences/comparison/summary.json).

Comparison SHA-256: `a562702885d00ed260961522c31edbbced5ffd019453e1ec893b8eee2d2edda8`. Candidate source SHA-256: `010b3621ab6ac68110c20aea6bdd87fc92c6f5bfc39c1b162939f648197bae78`.
