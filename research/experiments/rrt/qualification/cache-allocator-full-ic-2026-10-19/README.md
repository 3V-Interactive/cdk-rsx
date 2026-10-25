# Grouped descriptor cache and aligned allocator: full IC gate

Frozen runtime `30620aa9` passes the full Fourcans 8/16-canister and Chat gates against the qualified Reactor `1ee070bf` controls. The controls are reused unchanged by hash. All runs use fresh PocketIC instances, the same workload/settings and the same complete returning-entry observer boundary. No control or unchanged candidate artifact was rebuilt.

The candidate is selected main `142dab0e` plus the net grouped descriptor cache, startup derived-cache release and 4096-aligned transient allocator controls. The four SDK runtime/test files are byte-identical to SDK-qualified `d2ff07d2`. Selected const SHA, Reactor saved-completion, root migration checks, workload limits and ordinary ownership/reclamation behavior remain present.

## Results

| Workload | Control whole instructions | Candidate | Change | Ordinary rounds |
| --- | ---: | ---: | ---: | ---: |
| Fourcans short 8 | 97,966,146,463 | 87,191,704,015 | −11.00% | 19 → 18 |
| Fourcans full 8 | 1,069,409,637,158 | 956,011,275,696 | −10.60% | 193 → 187 |
| Fourcans full 16 | 1,060,797,334,266 | 944,817,411,532 | −10.93% | 167 → 151 |
| Chat full | 1,602,735,916,714 | 1,545,927,990,459 | −3.54% | 129 → 129 |

Each full Fourcans run completes exactly 19200 workflows, 594000 visits, 180000 logical endpoint messages, 27600 blocks, 360000 wire frames and 202800 task attempts. Rejections, traps, failures and every workflow/transport/scheduler tail are zero. The short run has exactly one tenth of that work. Certificate checks remain 512 for eight canisters and 1024 for sixteen. Per-canister/global instruction sums and callback closure are checked independently.

Full8 ordinary batches fall 4186 → 3477; p50/p95/maximum admission-to-completion latency is 97.8/109.2/111.6 → 97.2/106.2/108.6 seconds. Simulated feed plus complete drain falls 115.8 → 112.2 seconds: completion throughput rises 165.80 → 171.12 workflows/second, about 3.21%. This is smaller than the instruction saving. Full16 ordinary batches fall 4161 → 3671; p50/p95/maximum falls 78.6/93.0/97.2 → 69.6/84.6/88.2 seconds. Its ordinary duration is 100.2 → 90.6 seconds. Ordinary cycle charges fall 9.99% and 10.20% respectively.

The full16 control observer perturbs scheduling: 171 rounds and 4156 batches, versus ordinary 167/4161. Candidate ordinary and observer both use 151/3671. This difference remains explicit; whole observer instructions are a separate metric from ordinary throughput and cycles. Short and full8 ordinary/observer placements match exactly.

Chat passes all 15 API correctness checks and completes exactly 79920 admitted workflows/commits, 75924 channel messages, 3996 direct messages/copies and 9037 evictions, with all tails/errors/traps zero. Its offered load, 100000-user population, 120 feed rounds and complete drain are unchanged. Both ordinary runs use 129 total rounds, nine drain rounds and 42.957 simulated seconds: no throughput increase is claimed at this fixed offered rate. Ordinary batches rise 111450 → 111491 (+41, about 0.037%). Ordinary all-load mean commit latency is 778.220833 → 777.654167 ms; histogram percentile bounds are unchanged. Measured-window sample counts differ slightly (53255 → 53242), while final work is exact. Ordinary cycles fall 2.22%. Both control and candidate have slight ordinary/observer placement differences; the raw distributions are retained.

These are complete-pipeline results. They include any resulting changes in batching, callbacks and scheduling as well as descriptor access; they are not attribution of all savings to one getter. Concurrent host execution time is not used as a speed comparison. The results do not establish Motoko parity or the requested two-times-Motoko throughput goal.

## SDK and lifecycle limits

The separate [SDK packet](../../experiments/allocator-control-page-2026-10-19/README.md), commit `32b01d05`, preserves all 96 populated rows and all 1024 complete-endpoint collection cases. Final composition's 288 populated samples are identical to `d2ff07d2` in instructions, no-op, cycles, behavior and memory. The known five positive heap rows remain: three N100 rows +449 instructions, preview-distributed32 +14368, and N100000 transfer-distributed32 +80000. The broad API has 96 positive cases, including six stable radix full-cursor cases around +2.02% whole-endpoint cost (+24498 each), despite improved aggregate instructions. No positive row is omitted from the decision.

The independent [17-case lifecycle packet](../../../../ver1/research/experiments/allocator-cache-alignment-ic/README.md), commit `8b737921`, pins exactly the same SDK bytes. It covers warm returned-cache/collision/current-root behavior, late trap without reopening, two KEEP upgrades, incompatible saved contract rejection, stale/incarnation reuse, ValueSlot aliases/fallback and bounded reclamation. No new journal, deferred cleanup policy, ownership exception or workload change is introduced.

## Build and evidence

Canonical native Candid and raw Wasm stages run in parallel with two exclusively owned warm targets, 16 Cargo jobs and both content-freshness settings. Fourcans takes 185.584 seconds with 567 unchanged guarded inputs; Chat takes 56.277 seconds with 520 unchanged inputs. Fresh native DIDs equal the selected controls. Final canonical markers, observer preservation, tool/server/harness hashes and all source guards are verified. These build times are recorded receipts, not matched cold-build speedup claims. Two discarded preflight setup failures occurred before Rust compilation and are preserved separately.

`receipt.json` records exact source/artifact identities and every archive member hash. `raw.tar.gz` contains raw control/candidate results, build/publication receipts, exact reproduction scripts and independent IC reviews for short, full8, full16 and Chat. Immutable ordinary/observer Wasms remain at the recorded artifact paths with their hashes; this packet avoids duplicating those binaries or already archived SDK controls. All builds and PIC runs have exited; targets are released.
