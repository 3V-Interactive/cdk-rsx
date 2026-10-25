# Expanded-suite absolute reporting

These Python tools read frozen evidence; they do not build or execute canisters.
Historical reporters, comparison validators and measured artifacts stay unchanged.

The expanded suite has a changed runner and fixture. **It is absolute-only:**
there is no before/after percentage mode or numeric baseline for any family.
Accepted `014045`, pinned by
`research/artifacts/2026-10-17-new-collections/baseline.json`, is historical lineage
only. Its matched optimization report remains separate.

The new input must be the published, complete 13-family `merged/api.json.gz`,
with archived reporter/catalog, source closure, compiler audit, artifacts and
worker receipts. Preserve its full run root, including `dep-info/` and
`source-manifest.json`. Case totals come from the frozen catalog.

After the final suite is published, from the repository root:

```sh
python3 research/experiments/2026-10-17-new-collections/reporting/report-suite.py summarize \
  --baseline-metadata research/artifacts/2026-10-17-new-collections/baseline.json \
  --candidate bench/results/FINAL/merged/api.json.gz \
  --output research/artifacts/2026-10-17-new-collections/absolute-summary

python3 research/experiments/2026-10-17-new-collections/reporting/report-suite.py report \
  --summary research/artifacts/2026-10-17-new-collections/absolute-summary \
  --full-report bench-FINAL.md \
  --decision-record research/DECISION.md \
  --qualification native=research/artifacts/QUALIFICATION/native-summary.json \
  --qualification ic=research/artifacts/QUALIFICATION/qualification.md \
  --output bench-FINAL-expanded.md
```

Both destinations must be new. Rendering revalidates raw evidence and recomputes
all tables; it refuses stale or modified inputs. Final qualification/decision
links must exist; acceptance is not inferred by this tool.

`instructions.csv` covers every case in all 13 families with absolute body and
inner medians, ranges, units and message counts. `population-memory.csv` contains
every available population metric. `operation-memory.csv` records each case's
committed before/after memory. The Markdown lists every measured case and every
population cohort. The canonical full report/raw retain per-step snapshots and
Bloom false-positive observations.

Counting collections encode `Some(u64)` as a numeric value. Bloom's `None` is
null, not zero or capacity. Missing memory remains unavailable. Gzip hashes
identify stored bytes; the source ledger preserves original and archived bytes.

Archive validation requalifies frozen declarations, classification, catalog and
the trial matrix. Some exclusion-prose documents were not archived; original
coverage receipts attest their publication-time existence. Mutable documentation
is not substituted for those archived checks.

Offline checks use tiny calculation contracts and the read-only baseline archive;
no synthetic measured report is published:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover \
  -s research/experiments/2026-10-17-new-collections/reporting -p 'test_*.py' -v
```
