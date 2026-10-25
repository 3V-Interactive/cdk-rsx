# Harbor Forum: current SDK against unchanged controls

Matched fixture: 10,000 users, 64 categories, 10,000 topics, 100,000 posts and 300,000 likes. All four applications retain the original 23-method business API. The three control implementations were independently authored; their source and artifacts are unchanged.

Rust heap, Rust stable structures and Motoko columns reuse measured **21 October 2026** controls verified against their published artifacts and source inventories. They are historical controls, not new runs. The RSX column is a fresh **22 October 2026** run.

RSX uses bounded Wire on wasm64/Nyxus. Other arms use Candid; upstream Rust uses wasm32, Rust 1.99.0/ic-cdk 0.20.3 (stable: ic-stable-structures 0.7.2). Motoko uses moc 1.16.1/core 2.6.2/EOP. This is a complete application comparison across compilers, layouts and codecs.

Instructions include decode, application work, reply, cleanup and memory-page charges. Pages shown below are the exported heap-page fees already included in those totals. The pinned server does not export separate stable-source fees. RPC timings are local sequential PocketIC times and include tracing/client overhead. No-op is not subtracted.

RSX uses the fewest complete instructions in 24/25 ordinary phases and both heavy maintenance operations. Rust stable structures wins category creation; Rust heap wins the content audit. The five-call interaction costs 10.807M instructions.

[Exact CSV](comparison.csv) · [Memory CSV](memory.csv) · [Machine audit and results](comparison.json)

Frozen SDK source: `c5c905dc2b3b7da6b9888336bd084d38c244cad3`. Prepared Wasm SHA-256: `7dc866dd3c065c0f28928b383ba6697255c442b25bbb5b70346fd395c2512471`. SDK/app sources were fixed during compilation; actor runs use only the frozen artifacts.

SDK source qualification: **accepted**. The measured frozen SDK maps to Main `d69f9fce9c9559ef3c7bfca6958b98f308587bbc`; [accepted-source-mapping.json](accepted-source-mapping.json) links the published source proof and records two later noncompiled prose corrections. Original build and measurement receipts remain unchanged.

The canonical manifest commit field records the enclosing app repository HEAD `904f811d1ee35693267eb85229d629210eb165ab`; `build-attribution.json` separately proves all 426 SDK dependency/tool inputs are the exact frozen source above. Raw canonical receipts are preserved.

## Mean complete instructions, millions per call

| Operation / samples | Rust heap | Rust stable structures | Motoko | RSX Nyxus (accepted SDK) |
| --- | ---: | ---: | ---: | ---: |
| noop (U, 64) | 2.008 | 0.567 | 0.805 | 0.163 |
| stats-read (Q, 64) | 3.573 | 0.372 | 0.498 | 0.250 |
| register (U, 64) | 14.669 | 2.959 | 3.268 | 2.211 |
| profile-update (U, 64) | 12.268 | 2.036 | 2.705 | 1.948 |
| category-create (U, 64) | 11.431 | 1.594 | 2.831 | 1.679 |
| topic-create (U, 64) | 15.430 | 6.317 | 7.848 | 3.661 |
| reply (U, 64) | 12.681 | 5.197 | 7.159 | 3.179 |
| post-edit-grow (U, 64) | 11.502 | 3.145 | 3.886 | 2.076 |
| like-add (U, 64) | 9.124 | 3.837 | 5.620 | 1.806 |
| like-idempotent (U, 64) | 9.021 | 2.970 | 5.208 | 1.568 |
| like-remove (U, 64) | 9.420 | 4.890 | 5.488 | 1.816 |
| watch-add (U, 64) | 8.676 | 2.019 | 3.763 | 1.483 |
| read-advance (U, 64) | 8.430 | 3.005 | 4.826 | 1.830 |
| watch-remove (U, 64) | 7.860 | 2.024 | 3.947 | 1.499 |
| topic-lock (U, 64) | 7.828 | 1.739 | 3.876 | 1.160 |
| topic-unlock (U, 64) | 7.828 | 1.739 | 3.875 | 1.160 |
| post-hide (U, 64) | 7.917 | 2.703 | 3.973 | 1.117 |
| post-unhide (U, 64) | 7.917 | 2.703 | 3.975 | 1.117 |
| user-get (Q, 64) | 7.607 | 0.822 | 1.346 | 0.632 |
| post-get (Q, 64) | 7.755 | 2.383 | 4.903 | 1.531 |
| topic-read (Q, 64) | 11.040 | 4.292 | 7.089 | 2.256 |
| category-feed (Q, 64) | 7.763 | 2.133 | 8.508 | 1.849 |
| global-feed (Q, 64) | 7.473 | 1.458 | 1.932 | 0.965 |
| author-posts (Q, 64) | 11.660 | 10.555 | 14.867 | 5.147 |
| dashboard (Q, 32) | 11.896 | 4.368 | 16.302 | 4.051 |
| Five-call discussion (32 interactions) | 53.764 | 18.995 | 30.121 | 10.807 |

Q = nonreplicated query; U = replicated update. The discussion interaction includes two queries and three updates. Its cost is per five-call interaction.

## Mean included heap-page fees, millions per call

| Operation | Rust heap | Rust stable structures | Motoko | RSX Nyxus (accepted SDK) |
| --- | ---: | ---: | ---: | ---: |
| noop | 2.001 | 0.560 | 0.800 | 0.160 |
| stats-read | 3.520 | 0.320 | 0.480 | 0.240 |
| register | 14.508 | 0.560 | 3.179 | 2.131 |
| profile-update | 12.144 | 0.560 | 2.651 | 1.896 |
| category-create | 11.330 | 0.560 | 2.788 | 1.646 |
| topic-create | 15.193 | 0.560 | 7.680 | 3.567 |
| reply | 12.526 | 0.560 | 7.029 | 3.110 |
| post-edit-grow | 11.338 | 0.560 | 3.794 | 2.000 |
| like-add | 9.034 | 0.560 | 5.537 | 1.786 |
| like-idempotent | 8.934 | 0.560 | 5.165 | 1.552 |
| like-remove | 9.329 | 0.560 | 5.412 | 1.796 |
| watch-add | 8.605 | 0.560 | 3.723 | 1.465 |
| read-advance | 8.360 | 0.560 | 4.777 | 1.811 |
| watch-remove | 7.790 | 0.560 | 3.906 | 1.481 |
| topic-lock | 7.759 | 0.560 | 3.836 | 1.145 |
| topic-unlock | 7.759 | 0.560 | 3.835 | 1.145 |
| post-hide | 7.848 | 0.560 | 3.931 | 1.104 |
| post-unhide | 7.848 | 0.560 | 3.933 | 1.104 |
| user-get | 7.503 | 0.320 | 1.319 | 0.606 |
| post-get | 7.603 | 0.320 | 4.827 | 1.479 |
| topic-read | 10.441 | 0.320 | 6.364 | 1.830 |
| category-feed | 7.459 | 0.320 | 8.129 | 1.615 |
| global-feed | 7.159 | 0.320 | 1.666 | 0.735 |
| author-posts | 11.117 | 0.320 | 14.154 | 4.734 |
| dashboard | 11.495 | 0.320 | 15.785 | 3.752 |
| Five-call discussion | 52.682 | 2.320 | 29.052 | 10.217 |

## Local RPC latency, p50 / p95 milliseconds

| Operation | Rust heap | Rust stable structures | Motoko | RSX Nyxus (accepted SDK) |
| --- | ---: | ---: | ---: | ---: |
| noop | 36.09 / 38.40 | 35.86 / 39.82 | 36.35 / 39.40 | 28.15 / 29.93 |
| stats-read | 18.42 / 21.27 | 17.20 / 19.45 | 17.80 / 19.93 | 14.58 / 15.95 |
| register | 48.91 / 53.03 | 39.88 / 43.89 | 41.76 / 46.07 | 30.49 / 32.65 |
| profile-update | 47.27 / 51.42 | 38.86 / 42.05 | 40.72 / 49.15 | 31.66 / 35.59 |
| category-create | 47.27 / 50.71 | 39.49 / 42.17 | 41.02 / 44.13 | 32.49 / 34.72 |
| topic-create | 52.56 / 55.84 | 44.48 / 49.12 | 45.76 / 50.71 | 34.28 / 37.04 |
| reply | 53.03 / 59.29 | 45.52 / 50.78 | 47.53 / 51.70 | 34.61 / 37.14 |
| post-edit-grow | 53.37 / 57.13 | 45.98 / 49.89 | 48.07 / 53.91 | 35.82 / 37.94 |
| like-add | 52.70 / 57.78 | 48.69 / 53.19 | 49.65 / 52.91 | 35.83 / 38.74 |
| like-idempotent | 53.05 / 56.28 | 47.88 / 50.81 | 49.40 / 52.30 | 35.74 / 37.34 |
| like-remove | 53.93 / 57.75 | 49.57 / 52.85 | 49.92 / 53.77 | 36.59 / 40.04 |
| watch-add | 53.60 / 56.49 | 47.50 / 52.02 | 49.64 / 54.57 | 36.81 / 39.97 |
| read-advance | 54.46 / 58.02 | 49.31 / 53.31 | 52.40 / 56.41 | 38.93 / 40.91 |
| watch-remove | 55.16 / 59.32 | 49.33 / 52.63 | 51.75 / 55.25 | 38.14 / 41.85 |
| topic-lock | 55.00 / 59.13 | 49.34 / 53.27 | 52.24 / 56.24 | 38.15 / 40.50 |
| topic-unlock | 55.39 / 59.11 | 50.02 / 54.25 | 52.34 / 56.38 | 38.13 / 40.26 |
| post-hide | 56.39 / 60.87 | 51.22 / 54.49 | 52.15 / 56.19 | 38.62 / 41.38 |
| post-unhide | 57.55 / 62.82 | 52.20 / 57.00 | 52.90 / 57.24 | 38.70 / 40.61 |
| user-get | 22.58 / 24.93 | 18.16 / 20.69 | 18.51 / 21.05 | 14.62 / 15.86 |
| post-get | 23.03 / 25.15 | 19.86 / 22.68 | 21.02 / 23.31 | 16.21 / 17.65 |
| topic-read | 29.82 / 33.47 | 24.89 / 28.21 | 26.71 / 30.00 | 19.97 / 22.23 |
| category-feed | 30.70 / 34.29 | 28.48 / 31.13 | 31.69 / 36.04 | 22.85 / 24.62 |
| global-feed | 32.72 / 35.88 | 30.01 / 33.09 | 30.65 / 32.60 | 23.58 / 26.29 |
| author-posts | 40.31 / 43.33 | 40.29 / 44.13 | 42.62 / 46.88 | 31.27 / 33.96 |
| dashboard | 39.96 / 43.94 | 39.79 / 43.09 | 43.42 / 46.50 | 32.04 / 34.84 |
| Five-call discussion | 269.39 / 281.59 | 256.77 / 264.28 | 257.31 / 269.66 | 199.96 / 208.02 |

## Heavy analytics and maintenance

Before capture, real UTF-8 edits, moderation, likes, watch/read activity and eight replies modify the seeded database. Audits read complete stored bodies and join actual topics/users. Maintenance scans indexes and rewrites complete persistent summaries. Each phase has 16 distinct complete calls.

| Operation / samples | Rust heap | Rust stable structures | Motoko | RSX Nyxus (accepted SDK) |
| --- | ---: | ---: | ---: | ---: |
| content-audit: complete instructions, M | 121.128 | 533.366 | 1687.105 | 155.019 |
| content-audit: included heap-page fee, M | 12.165 | 0.480 | 214.935 | 10.625 |
| content-audit: RPC p50 / p95, ms | 37.44 / 38.77 | 152.74 / 161.01 | 490.83 / 502.22 | 62.77 / 63.95 |
| topic-reconciliation: complete instructions, M | 45.728 | 114.240 | 947.031 | 36.413 |
| topic-reconciliation: included heap-page fee, M | 15.700 | 0.560 | 241.785 | 4.075 |
| topic-reconciliation: RPC p50 / p95, ms | 50.67 / 52.42 | 66.07 / 73.35 | 500.51 / 1909.13 | 56.88 / 59.89 |
| author-rollup: complete instructions, M | 78.996 | 223.213 | 2093.188 | 74.104 |
| author-rollup: included heap-page fee, M | 18.710 | 0.720 | 472.045 | 8.970 |
| author-rollup: RPC p50 / p95, ms | 65.12 / 67.99 | 104.35 / 108.15 | 668.52 / 2022.27 | 70.74 / 74.56 |

Exact equal work per call:

| Operation | Mean posts | Mean body bytes | Mean summary writes |
| --- | ---: | ---: | ---: |
| content-audit | 4,096.000 | 2,141,882.125 | 0 |
| topic-reconciliation | 1,280.500 | 669,682.125 | 128 |
| author-rollup | 2,560.500 | 1,339,076.062 | 256 |

## Same app, previous RSX SDK versus this SDK

The earlier RSX reference used SDK `e3a34291` on 21 October. Business Rust files and the full generated 23-method Wire schema are byte-identical. Values compare complete application calls on independently populated fresh installations. Negative percentages are reductions. All operations and regressions are shown.

22 sequences use fewer complete instructions; 7 use more. The phase mix is synthetic, so no aggregate production score is inferred.

| Operation | Previous M instructions | New M instructions | Change | Included heap-page fee M |
| --- | ---: | ---: | ---: | ---: |
| noop | 0.483 | 0.163 | -66.23% | 0.480 → 0.160 |
| stats-read | 0.331 | 0.250 | -24.42% | 0.320 → 0.240 |
| register | 2.206 | 2.211 | +0.22% | 2.127 → 2.131 |
| profile-update | 1.938 | 1.948 | +0.50% | 1.890 → 1.896 |
| category-create | 1.760 | 1.679 | -4.61% | 1.729 → 1.646 |
| topic-create | 3.570 | 3.661 | +2.54% | 3.480 → 3.567 |
| reply | 3.165 | 3.179 | +0.45% | 3.098 → 3.110 |
| post-edit-grow | 2.076 | 2.076 | -0.01% | 2.001 → 2.000 |
| like-add | 2.121 | 1.806 | -14.86% | 2.100 → 1.786 |
| like-idempotent | 1.888 | 1.568 | -16.96% | 1.871 → 1.552 |
| like-remove | 2.129 | 1.816 | -14.69% | 2.107 → 1.796 |
| watch-add | 1.607 | 1.483 | -7.74% | 1.589 → 1.465 |
| read-advance | 1.980 | 1.830 | -7.55% | 1.960 → 1.811 |
| watch-remove | 1.598 | 1.499 | -6.22% | 1.580 → 1.481 |
| topic-lock | 1.320 | 1.160 | -12.08% | 1.304 → 1.145 |
| topic-unlock | 1.320 | 1.160 | -12.08% | 1.304 → 1.145 |
| post-hide | 1.439 | 1.117 | -22.35% | 1.424 → 1.104 |
| post-unhide | 1.439 | 1.117 | -22.35% | 1.424 → 1.104 |
| user-get | 0.717 | 0.632 | -11.87% | 0.689 → 0.606 |
| post-get | 1.613 | 1.531 | -5.07% | 1.560 → 1.479 |
| topic-read | 2.315 | 2.256 | -2.52% | 1.901 → 1.830 |
| category-feed | 1.910 | 1.849 | -3.19% | 1.696 → 1.615 |
| global-feed | 1.025 | 0.965 | -5.82% | 0.816 → 0.735 |
| author-posts | 5.218 | 5.147 | -1.36% | 4.817 → 4.734 |
| dashboard | 4.122 | 4.051 | -1.72% | 3.853 → 3.752 |
| content-audit | 150.965 | 155.019 | +2.69% | 10.625 → 10.625 |
| topic-reconciliation | 36.355 | 36.413 | +0.16% | 4.115 → 4.075 |
| author-rollup | 73.911 | 74.104 | +0.26% | 9.000 → 8.970 |
| Five-call discussion | 11.403 | 10.807 | -5.22% | 10.825 → 10.217 |

## Grown capacity and persistence

Cells show heap / stable MiB. These are grown Wasm/stable capacities, not live allocation or host RSS. Each suite begins from the same seeded logical state; the new run uses an IC snapshot to restore that state between ordinary and heavy suites. Snapshot storage is accounted separately.

| Measurement boundary | Rust heap | Rust stable structures | Motoko | RSX Nyxus (accepted SDK) |
| --- | ---: | ---: | ---: | ---: |
| Installed | 1.12 / 0.00 | 1.19 / 15.06 | 5.12 / 0.00 | 16.06 / 0.00 |
| Populated | 82.75 / 0.00 | 1.19 / 98.06 | 576.00 / 0.00 | 114.69 / 0.00 |
| Ordinary end | 83.00 / 0.00 | 1.19 / 98.06 | 576.00 / 0.00 | 115.00 / 0.00 |
| Heavy ready | 82.81 / 0.00 | 1.19 / 98.06 | 576.00 / 0.00 | 114.75 / 0.00 |
| Heavy end | 83.75 / 0.00 | 1.25 / 98.06 | 704.00 / 0.00 | 115.81 / 0.00 |
| Same-code upgrade retains state / summaries | no / no (expected) | yes / yes | yes / yes | yes / yes |
| Guest upgrade hook M instructions: ordinary / heavy | 0.000 / 0.000 | 2.400 / 2.400 | 2.606 / 2.606 | 20.408 / 20.408 |

Upgrade counters cover guest lifecycle hooks; compilation and management work are outside this capture. Zero heap-arm hooks accompany deliberate state loss.

| Deployment | Rust heap | Rust stable structures | Motoko | RSX Nyxus (accepted SDK) |
| --- | ---: | ---: | ---: | ---: |
| Prepared Wasm bytes | 945,109 | 1,080,595 | 753,936 | 683,600 |
| Common-host gzip bytes | 260,082 | 285,312 | 179,854 | 145,425 |

| Latest RSX boundary | Heap MiB | Stable MiB | Snapshot MiB | Total IC accounting MiB |
| --- | ---: | ---: | ---: | ---: |
| Ordinary ready | 114.69 | 0.00 | 114.83 | 229.70 |
| Ordinary end | 115.00 | 0.00 | 114.83 | 230.01 |
| Heavy ready | 114.75 | 0.00 | 0.00 | 114.93 |
| Heavy end | 115.81 | 0.00 | 0.00 | 116.00 |

## Validation and scope

Verified 5336 complete historical execution rows against compact receipts. Verified 1782 new execution rows and compressed/raw trace hashes. All 25 ordinary response digests, the interaction digest, all heavy digests, exact work windows, work counts and final states match across the four arms. New same-code KEEP checks preserve base state and sampled persisted summary folds.

Large population verification samples 32 users, 32 topics and 320 posts. Full Small conformance separately checks every Small user/topic/post and business rules on the exact new artifact. Summary persistence checks sample first-three topic and author previous-row folds plus an audit; they do not exhaustively inspect all 2,048 topic and 4,096 author summaries. Control latency was recorded on a different date and host load; instruction comparisons are stronger than cross-date wall-time comparisons.

Pinned PocketIC SHA-256: `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`. No diagnostic-server totals are mixed in. `comparison.json`, `controls-audit.json`, final build receipts, Small conformance and new run receipts retain exact identities.
