# App-only graph optimization: full Small qualification

**Full Small PASS: 21 cheaper, 64 tied, 0 costlier primary scenarios; exact protocol and returned replies match.** This is the complete suite, not the graph-only screen. Each run contains 101 rows: 85 primary rows, 1,315 primary samples and 1,811 physical calls; 16 diagnostic/profile rows stay separate.

The seeded Small forum contains **100 users, 16 categories, 200 topics, 2,000 posts and 6,000 likes**. Graph seeding adds 792 follows, 800 topic-tag edges, 1,800 reply parents and 800 citations. These results establish this fixture's behavior and costs; they do not establish a 300,000-user/1,000,000-post speedup.

The app change batches scoped read-only Board/Accounts projections, avoids discarded biography/title copies and small feed allocations, and selects bounded ranked results before copying payloads. Persistent layouts, public Wire schemas, graph windows, scores/reasons, cursors, authorization and visibility are unchanged.

## Complete guest instructions

The table shows rounded whole instruction means per scenario sample, including Wire, reply, cleanup and page fees. Every example below has 16 samples and 16 physical calls. [rows.csv](rows.csv) contains all 85 primary scenarios with exact rational means and physical denominators; [functions.csv](functions.csv) gives exact per-function totals and per-call means. Scenario suffixes denote query limits, not guaranteed response sizes. Unlike scenarios are not summed into throughput.

| Scenario | Before instructions/sample | After instructions/sample | Reduction | Included heap fees/sample, before → after |
| --- | ---: | ---: | ---: | ---: |
| network-following-page-50 | 572,241 | 466,593 | 18.462% | 495,000 → 415,000 |
| network-followers-hub-50 | 761,941 | 581,741 | 23.650% | 480,000 → 400,000 |
| following-feed-50 | 978,828 | 871,019 | 11.014% | 730,000 → 730,000 |
| people-suggestions-20 | 911,244 | 766,342 | 15.902% | 600,000 → 520,000 |
| tagged-topics-50 | 2,454,612 | 2,445,709 | 0.363% | 2,170,000 → 2,170,000 |
| related-topics-10 | 1,611,121 | 1,539,696 | 4.433% | 1,225,000 → 1,225,000 |
| post-backlinks-hub-50 | 405,049 | 402,773 | 0.562% | 340,000 → 340,000 |
| conversation-context-8-64-256 | 699,628 | 695,851 | 0.540% | 320,000 → 320,000 |

The original ordinary forum scenarios and follow/citation/reply mutations remain tied in instructions. Topic-tag validation/projection also gets cheaper. Included heap fees are already part of the instruction column: do not add them again. Separate stable-page-fee counters are unavailable, not zero.

## Population and capacity tradeoffs

| Recorded admission phase | Calls each | Before instructions | After instructions | Included fees, before → after |
| --- | ---: | ---: | ---: | ---: |
| Ordinary forum seed | 19 | 687,532,532 | 687,532,532 | 49,040,000 → 49,040,000 |
| Exact graph seed | 12 | 38,443,218 | 37,549,824 | 13,600,000 → 13,120,000 |

These are complete recorded committed seed calls, including preparation. Other setup, hidden-prefix and lifecycle work remains separately recorded; these two phases are not a total run-cost estimate.

| Bytes | Before | After |
| --- | ---: | ---: |
| Prepared Wasm | 2,159,007 | 2,174,962 |
| Gzip installation payload | 438,273 | 443,377 |
| Main canister total capacity: installed | 17,537,654 | 17,542,758 |
| Main canister total capacity: populated | 20,879,990 | 20,885,094 |
| Main canister total capacity: graphPopulated | 21,273,398 | 21,278,502 |
| Main canister total capacity: beforeLifecycle | 25,336,630 | 25,341,734 |
| Main canister total capacity: afterLifecycle | 25,336,822 | 25,341,926 |

The compressed payload and reported total capacity grow **5,104 bytes**. Heap capacity remains 16,842,752 bytes; stable capacity is 3,801,088 after graph population and 7,864,320 after the later lifecycle fixture for both artifacts. Capacity is reserved/grown memory, not live application allocation. The gzip identity is distinct from prepared Wasm; the recorded installed module hash matches the gzip payload hash.

## Correctness and timing limits

Native gates pass 106 tests before and 110 after. Both complete IC runs pass all graph checks, the first-follow directory-growth trap/restoration, five graph mutation traps, five ordinary mutation traps, a 131-hidden/3-visible advancing-cursor fixture, populated same-code KEEP with fresh work, partial archive continuation, rolling expiry, long resolution and category-capacity checks. Graph oracle checks sample 17 users, topics and posts per run. Five graph profile/unprofiled pairs have identical replies and zero complete-instruction/page-fee delta. This does not establish arbitrary cross-version upgrades.

Host timing is diagnostic and includes transport/oracle/trace work; sessions overlapped other host workloads. It is not simulated IC latency or evidence of a latency speedup. For example:

| Host wall p50 milliseconds | Before | After |
| --- | ---: | ---: |
| following-feed-50 | 17.872 | 18.975 |
| people-suggestions-20 | 8.789 | 10.648 |
| tagged-topics-50 | 10.661 | 10.050 |
| conversation-context-8-64-256 | 7.673 | 8.484 |

## Identities and reproduction

Baseline source commit: `8169121f6b8f3073d25b568ce82259f7f4037bcb`. Measured candidate source commit: `0cad1fcdc8e3a21c17df3ada15da395340e5ceff`; the app change was later merged as Main `b3f634d8`.

Prepared Wasm SHA-256 before: `da78b88be894a8e017df650f1289de360aa72ff7c33c04e07cf012f7102fe675`. After: `eead156c3f0c7b9054a902a37336eb4d681e67b8311fb22dfb7aa84157de8dce`.

Both use server `pocket-ic-server 16.1.0`, SHA-256 `360cc26cccf9d90d38070ed8d7104f4b4a2ca4e586b197af6f1cdd47e9c9fd67`, and Wire SHA-256 `9623ccc25a8f7797d6493009c4fe9dd391bf2254405335c5a848297b76b2eb6e`. [qualification.json](qualification.json) pins manifest/source-inventory/gzip identities, compiler/build class, all host-input hashes, sample/function totals and individual recovery outcomes.

Both measured guests include **identical local SDK inputs** (446 captured inputs matched). The packet omits their unpublished contents, source archives, binaries and raw traces. Its tables can be reproduced independently; rebuilding the exact guests requires those separately retained receipt-pinned inputs. Exact unchanged Nyxus/Hylix RRT control inventories allowed reuse of the already-qualified Heavy16 controls; no second RRT build/run or RRT speedup is claimed.

Regenerate and check the compact packet without building or running a guest:

```sh
python3 extract.py --check
sha256sum -c SHA256SUMS
```

To select the same primary rows directly from the original comparison, use its recorded file as input:

```sh
python3 extract.py --comparison /path/to/comparison-app-small-01/comparison.json --check
```

The recorded full-run commands, from the frozen harness checkout, were:

```sh
node bench/forum-analytics/run.mjs --artifact ../results/artifacts-forum-baseline-01 --out ../results/forum-baseline-small-04 --pocket-ic ../results/server/pocket-ic --fixture small --samples 16
node bench/forum-analytics/run.mjs --artifact ../results/artifacts-forum-app-candidate-01 --out ../results/forum-app-candidate-small-01 --pocket-ic ../results/server/pocket-ic --fixture small --samples 16
```

The matched build class used the canonical builder with `--features rollback-probe --offline --locked --debug` for `bench/forum-analytics/Cargo.toml`, target `wasm64-unknown-unknown`, toolchain `nightly-2026-10-15`, thin LTO/codegen-units 1/opt-level 3, panic abort, SIMD128, content fingerprints and the same canonical integration path. The debug sidecar retained DWARF; the deployed artifact records `deployed_debug=false`. These commands are provenance, not a claim that an unpinned checkout recreates the recorded binaries.

The packet was extracted from existing JSON only. No guest instructions were remeasured or invented.
