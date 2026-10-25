# Bounded sequence affinity qualification

The candidate shares index/chunk pool classes only for chunks between 256 and
512 bytes inclusive. Six codecs were measured at 32,000 entries in retained and
stable storage. The excluded 7/16-byte and wide-value cases exactly match
production statistics and ordered read traces. Wide values also match the
original archived production experiment.

| Object width | Chunk bytes | Allocated bytes, production → bounded | Read regions, 4 KiB |
|---|---:|---:|---:|
| 7 | 240 | 290,304 → 290,304 | 37 → 37 |
| 8 | 272 | 327,168 → 322,816 | 37 → 61 |
| 15 | 496 | 617,984 → 625,920 | 37 → 64 |
| 16 | 528 | 617,984 → 617,984 | 37 → 37 |
| Fixed 64 | 2,064 | 4,132,352 → 4,132,352 | 37 → 37 |
| Variable 64 | 2,320 | 4,132,352 → 4,132,352 | 37 → 37 |

These columns match across placements. Every case performs 155 backend reads for
32 distributed queries. The 64 KiB region unions are unchanged. Eligible 8/15-byte
cases still increase 4 KiB region transitions from 117 to 138; this remains an
explicit locality tradeoff. No timing or IC mapping costs are inferred.

All 72 empty/full/drained snapshots, 24 ordered traces and value assertions pass.
The full accounting, radix-only counts, ordered repeat definitions, codec
distinctions and limitations are in [report.txt](report.txt).

- [comparison.json](comparison.json): exact allocation statistics and differences.
- [indexed-summary.json](indexed-summary.json): operation and reopen/admission regions.
- [ordered-summary.json](ordered-summary.json): radix ranges, repeat counts and ordering.
- [manifest.json](manifest.json): source, fixture, compiler and binary provenance.
- [compiled-source](compiled-source): pinned Store and derive package inputs.

Production stayed read-only during this diagnostic. The pre-integration source
pins and native binaries remain authoritative if production later changes.
The universal-affinity artifacts in `../affinity-footprint/` remain untouched.

Rebuild the archived packages and compare reproduced CSVs with the originals:

```sh
bash /srv/shared/code/icrustmem/research/artifacts/2026-10-16-store-sessions-pools/diagnostics/affinity-bounded/run.sh
```

That wrapper uses separate reproduction binaries and outputs. It was authored
after the measured run and has not itself been executed. The measured original
commands are recorded in the manifest. To recompute summaries from existing CSVs:

```sh
python3 analyze.py
python3 analyze-order.py
```
