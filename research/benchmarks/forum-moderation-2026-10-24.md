# Forum moderation and anti-spam — 2026-10-24

[Scoped acceptance](forum-moderation-2026-10-24/acceptance.json) qualifies three separate scopes; **the original Large run remains FAIL overall**.

| Scope | Primary rows / logical samples / RPCs | All saved rows / RPCs | Recovery evidence |
| --- | --- | --- | --- |
| Small 03 | 122 / 1,907 / 2,451 | 189 / 2,856 | Full 25-stage PASS |
| Original Large | 121 / 1,906 / 2,450 | 188 / 2,855 | 24 supported stages; not a full protocol PASS |
| Separate bounded follow-up | One idle row / one sample / one RPC | One saved row / one RPC | Four-stage bounded PASS |

Saved-row counts exclude some setup, oracle and management calls. The earlier 107-operation coverage is retained with current independent semantics in Small. Original Large saved 106 of those rows and all 15 new rows; its missing `transition-first-post-after-idle-expiry` stays missing in that run. The bounded fixture does not retroactively supply its row, counts or full PASS. No old/new-schema cost comparison is claimed.

| Initial fixture | Users | Categories | Topics | Posts | Likes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Small | 100 | 16 | 200 | 2,000 | 6,000 |
| Original Large | 300,000 | 64 | 100,000 | 1,000,000 | 3,000,000 |
| Bounded wide-ID follow-up | 65,537 | 64 | 6,554 | 65,540 | 196,620 |

Ordinary graph/private-message and moderation fixtures follow population. The [live backend guide](https://github.com/Neutrinomic/forumx/blob/main/docs/moderation.md) explains roles, private evidence, grouped cases, claims, immutable actions/retries, advisory votes, appeals and finite Abuse policies. An external AI worker uses authenticated staff APIs; the canister makes no AI-vendor call.

## New-operation costs

Each Small/Large row has **16 measured logical samples**. Complete endpoint costs include Wire, reply/cleanup and charged page fees. Table means round to the nearest instruction; [operation CSV](forum-moderation-2026-10-24/operations-small-large.csv) preserves exact totals, means, ranges, RPC counts and **already included heap fees**. Do not add those fees again. Separate stable-fee breakdowns are unavailable. Different fixture scales do not establish an optimization ratio or aggregate throughput.

| Scalar operation | Execution | Small mean instructions | Large mean instructions¹ |
| --- | --- | ---: | ---: |
| Private case and report evidence | query | 1,218,570 | 1,755,521 |
| Current staff content/body | query | 1,235,314 | 1,684,854 |
| Author’s action reasons | query | 1,311,625 | 1,677,805 |
| Author’s appeals | query | 1,064,925 | 1,601,084 |
| Staff case audit and notes | query | 1,398,155 | 1,824,860 |
| Staff case appeals | query | 1,144,767 | 1,666,514 |
| Accepted reply under default rate policy | update | 5,648,398 | 7,789,513 |
| Rate-rejected reply | update | 828,520 | 1,399,349 |
| Accepted private message under default policy | update | 3,154,931 | 4,147,288 |
| Rate-rejected report | update | 975,213 | 1,219,362 |
| Canonical-host content assessment | query | 975,588 | 1,341,162 |
| Own content-rate status | query | 664,268 | 1,100,130 |
| New private message after KEEP | update | 2,805,716 | 4,641,236 |
| New reply after KEEP | update | 5,668,799 | 7,703,170 |

Each scalar sample is one RPC: 16 measured RPCs per row per fixture. ¹ Large values are complete saved primary rows from the original failed run, with scoped acceptance.

| Five-RPC logical workflow | Small mean instructions | Large mean instructions¹ | RPCs across 16 samples per fixture |
| --- | ---: | ---: | ---: |
| Page → claim → private detail → action → exact retry | 10,106,488 | 12,466,361 | 80 |

Each workflow sample is **two query + three update RPCs**. [Endpoint data](forum-moderation-2026-10-24/endpoint-executions-small-large.csv) separates complete query/update costs. The `act_on_case` endpoint combines the first action and exact retry; its per-RPC mean is not first-action-only cost. Across all 15 new rows each fixture records 240 samples and 304 RPCs (160 query, 144 update). Moderation rows exclude one warmup; Abuse rows retain their recorded sequences without an added warmup. Independent checks cover 32 cases, private evidence/notes, opaque identity links, votes, appeals, stale claims/revisions and privacy. No rate cap is raised for fixture throughput.

## Recovery scopes

**Small:** all 25 stages pass, including valid finalized-frame Delete and RestrictAuthor traps. Recorded body/case/private/account state rolls back; after same-artifact KEEP, the original trapped Delete request accepts once and exact retry returns its receipt. All **9,830,400 exported stable bytes** match across KEEP, SHA-256 `cd9cda91499ef69238046fef4d92d5c5b6f7c276b850eaca824a45a215b9826e`, alongside bounded owner snapshots.

**Original Large:** raw traces and immutable awaited control flow support 24 completed stages, including both finalized-frame case traps, KEEP and Delete acceptance/retry. Its final graph fixture used actor 65,536, deliberately permanently restricted by Abuse; `Restricted` was the correct denial. The function threw before returning its accumulated lifecycle array, which remains empty. The final graph work, idle row and later long-resolution/separate-capacity tail are not completed in that original protocol. Its overall FAIL is preserved.

**Bounded follow-up:** the same guest/PIN passes four separate stages. After KEEP, actor 65,536 remains permanently restricted (mask 63) and its follow is denied. Unrestricted actor 65,535 completes the graph workflow—follow, staff-authorized tag replacement, reply-to and citation—with new post ID 65,541. The separate idle-expiry reply costs **7,479,231 whole instructions**, including 5,360,000 heap fees, for one sample/one update RPC ([data](forum-moderation-2026-10-24/bounded-recovery.csv)). This qualifies the uncovered path on the stated fixture, not the entire 300k protocol. Large and bounded full stable exports are **NOT_RUN**; no cross-artifact KEEP is claimed.

## Allocated capacity and source binding

| Status snapshot | Wasm linear heap bytes | Stable bytes | IC total accounting bytes |
| --- | ---: | ---: | ---: |
| Small before lifecycle | 16,842,752 | 9,830,400 | 27,564,931 |
| Small after lifecycle + fresh work | 16,842,752 | 9,895,936 | 27,630,659 |
| Original Large before lifecycle | 1,214,119,936 | 1,694,040,064 | 2,909,051,779 |
| Original Large after lifecycle + fresh work | Not recorded | Not recorded | Not recorded |

These are allocated IC capacity/accounting values, not live allocations or host RSS. The final Small snapshot follows KEEP **and fresh work**. IC total accounting includes components beyond heap plus stable memory. **These runs configured a 3 GiB Wasm linear-heap limit**, distinct from the platform’s [6 GiB address range](../../docs/runtime-memory.md). Prepared deployable Wasm is **3,075,239 bytes**; IC binary accounting is a different metric.

[Source bindings and SDK reuse](forum-moderation-2026-10-24/source-bindings-and-sdk-reuse.json) distinguish compiled guest `61fc00f0` / `8baf0600…be59d7`, native-qualified source `d9fa3d6d`, original executed host `900155c4` and bounded host `116d0445`. The 366 normalized native/build inputs match; original hosts seal 30 inputs and the bounded host seals 35. Saved default/rollback native gates each pass 185 tests; actual compiled policies bind 69 source inputs. Whole Git-tree equality is not asserted.

Prior unchanged Nyxus/Hylix Heavy16 evidence on PIN `6a9a75ad…b2f8e6` is reused through 705/637 matching reachable records and 146-package closures. No fresh Heavy16 or original current-live verifier PASS is claimed. Post-primary origin/source profiles are **NOT_RUN**; ordinary complete endpoint/page totals do not imply attribution completeness. [Qualification](forum-moderation-2026-10-24/qualification.json) and [input hashes](forum-moderation-2026-10-24/inputs.json) preserve exact scopes and local evidence paths. Raw SDK archives, huge traces and duplicated replies remain local.
