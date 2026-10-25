# Portable qualification evidence

This directory preserves about 4.5 MiB of metadata and costs for the exact
qualified control and candidate. It contains no Wasm/native executables or
PocketIC server copies. Run the portable cost/hash check from any checkout:

```sh
python3 research/experiments/2026-10-22-rrt-exact-drivers/evidence/verify-evidence.py
```

| File | Retained evidence |
| --- | --- |
| [Control audit](control-heavy16-audit.json), [candidate audit](candidate-heavy16-audit.json) | Original complete auditor PASS outputs, exact work, latency, memory and entry totals |
| [Complete comparison](comparison.json) | Both audits' cost data, per-entry comparisons and all 64 fresh-ingress rows per artifact with source-shard hashes |
| [Control canonical manifest](control-canonical-manifest.json.gz), [candidate canonical manifest](candidate-canonical-manifest.json.gz) | Exact original manifests, including all source/output hashes and compiler/startup contracts |
| [Control execution costs](control-execution-costs.jsonl.gz), [candidate execution costs](candidate-execution-costs.jsonl.gz) | All 44,272 original execution rows per run, exact decimal strings, page ranges, outcomes, phases and original raw/compressed shard hashes |
| [Qualified implementation patch](qualified-implementation.patch), [source boundary](source-boundary.json) | Scheduler/host-fixture patch against Main `a65d1b80`, source hashes and post-build noncompiled edit boundary |
| [Native receipt](native-receipt.json), [native log](native-workspace.log.gz) | Full native workspace command, source hash and reported checks |
| [Lifecycle result](lifecycle-result.json), [startup attempt](lifecycle-startup-attempt.json) | Actual five-check Fourcans KEEP result and aborted deep-temporary-path attempt |
| [Heavy process receipt](heavy-process-receipt.json) | Successful process and unchanged guarded inputs |
| [Independent review](independent-review.json) | Read-only code review PASS; it performed no additional builds or runs |
| [SHA256SUMS](SHA256SUMS) | Portable file integrity, including the verification script |

The execution ledgers use JSON lines. A run header pins the artifact, server and
audit; each shard header pins the exact source bytes and marks primary versus
later completion work; subsequent lines contain original execution rows.
Export verified original compressed/raw shard hashes, server identity, complete
recording flags and row count before copying. The portable verifier rechecks
every file hash, page charge/range, replicated/query classification, per-shard,
phase and function totals against the saved audits.

These are derived cost ledgers. They omit raw-trace module/runtime dictionaries,
instruction profiles, runtime scheduler records, and other shard-level fields.
The raw traces, prepared/raw Wasm, native verifier, full source/debug capsules,
complete original run packets and build logs remain in the ignored directories
named in the [experiment report](../README.md). The original audits verified all
executable output bytes and exact business work there. This compact directory
alone cannot rerun those binary/source-capsule checks, block/certificate checks,
or rebuild the original artifacts. It can independently reconcile the complete
execution-cost evidence and preserve the original qualification receipts.
