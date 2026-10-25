# Thirty-two consecutive actor calls: 18 October 2026

Repeating the same lookup in 32 separate actor calls did not reduce its instruction cost at 10,000 or 100,000 entries. Every call had the same body count, hot count and observed cycle debit in all 15 controls at those sizes. The native collections retain their data between calls, but the warm-loop speed measured inside one call does not carry over as a cheap public call. At 100 entries there are small first-versus-later differences, documented below; they do not show the large saving of an admitted loop inside one message.

Full comparison run `2026-10-18-101324` passed 45 cohorts: 1,215 existing isolated measurements plus 8,640 consecutive update calls (15 controls × three sizes × three trials × two sequences × 32 calls). All outcomes and unchanged saved state were verified. IC lifecycle qualification passed again. The native-only `BENCH_MODE=consecutive` selector also passed a separate one-kind smoke.

## Matched comparison: 100,000-entry Map

The latest follow-up measures the exact same middle key using one ordinary lookup, 32 separate actor calls, and 32 ordinary public lookups inside one actor call. There is no untimed warmup. Instructions below cover the endpoint body, including root access/finalization; they exclude Candid decoding and reply encoding. Each column uses three identical trials.

| Storage/control | First lookup | 32 separate calls, total | 32 ordinary lookups in one call, total | One-call average per lookup |
|---|---:|---:|---:|---:|
| Native retained Map | 256,398 | 8,204,736 | 345,315 | 10,791.09 |
| Stable Map | 111,077 | 3,554,464 | 829,693 | 25,927.91 |
| Rust heap BTreeMap | 81,988 | 2,623,616 | 111,500 | 3,484.38 |

The ordinary-loop column calls the public lookup 32 times. The separate admitted-reader optimization is also measured: native retained Map takes 284,552 instructions total (8,892.25 per lookup) when the 32 lookups share one reader admission. It is excluded from the plain-loop table above.

This matched follow-up passed 99 isolated measurements, 576 consecutive calls and the same IC lifecycle gates. Canonical Wasm bytes are unchanged. [Raw matched results](../../archive/benchmarks/retained-results/2026-10-18-101731/results.json), [all matched tables](../../archive/benchmarks/retained-results/2026-10-18-101731/report.md), and [reuse lineage](../../archive/benchmarks/retained-results/2026-10-18-101731/build-lineage.json) retain the evidence.
Latest matched source-manifest SHA-256: `ab11e0dd6afafa79403fff4407d6fd0053624e64c08e20e3ef5b4176573961b9`.

## Same key at 100,000 entries

Every sequence restores the populated snapshot once, then performs 32 ordinary `measure(Get)` update calls for the middle existing key. No canister query, status, snapshot, stop or start runs between those updates. The client encodes the request once and checks every returned value. Call 1 columns average three first calls; later columns average only calls 2–32 across those trials (93 calls). All first/later values below are exactly equal; every later range is the displayed value.

Body and hot columns are IC instructions within the endpoint; Candid decoding and reply encoding are outside these timers. Hot for these public single lookups includes collection admission. Cycle columns are the observed canister cycle-balance debit for the complete paid update, including ingress and execution charging and any other charged debits. They are not whole-call instruction counts, and no cycles-to-instructions conversion is used.

| Control | Call 1 body | Calls 2–32 body | Call 1 hot | Calls 2–32 hot | Call 1 cycles | Calls 2–32 cycles |
|---|---:|---:|---:|---:|---:|---:|
| native-map | 256,398 | 256,398 | 166,844 | 166,844 | 9,140,554 | 9,140,554 |
| stable-map | 111,077 | 111,077 | 21,155 | 21,155 | 8,847,180 | 8,847,180 |
| encoded-retained-map | 418,616 | 418,616 | 329,052 | 329,052 | 9,464,012 | 9,464,012 |
| heap-native-map | 162,254 | 162,254 | 161,197 | 161,197 | 8,941,452 | 8,941,452 |
| heap-btree-map | 81,988 | 81,988 | 81,230 | 81,230 | 22,160,412 | 22,160,412 |
| native-hash | 335,985 | 335,985 | 246,431 | 246,431 | 9,292,980 | 9,292,980 |
| stable-hash | 103,129 | 103,129 | 13,197 | 13,197 | 8,828,210 | 8,828,210 |
| encoded-retained-hash | 257,630 | 257,630 | 168,066 | 168,066 | 9,142,688 | 9,142,688 |
| heap-native-hash | 321,872 | 321,872 | 240,620 | 240,620 | 9,268,328 | 9,268,328 |
| heap-hash-map | 161,195 | 161,195 | 160,426 | 160,426 | 8,943,910 | 8,943,910 |
| native-vec | 175,664 | 175,664 | 86,110 | 86,110 | 8,979,512 | 8,979,512 |
| stable-deque | 175,732 | 175,732 | 86,294 | 86,294 | 8,973,866 | 8,973,866 |
| encoded-retained-deque | 255,006 | 255,006 | 165,816 | 165,816 | 9,135,696 | 9,135,696 |
| heap-native-vec | 161,583 | 161,583 | 80,382 | 80,382 | 8,946,776 | 8,946,776 |
| heap-vec | 81,101 | 81,101 | 80,341 | 80,341 | 8,782,494 | 8,782,494 |

The std BTreeMap control has a low timed body but an unusually high total debit: 22,160,412 cycles per call. This is reproducible and shows why body counters alone are insufficient for whole-application cost. The present run does not attribute that extra debit to a particular allocation or decoder function; profiling is separate work. Other standard-library controls use different algorithms/layouts/hashers from RSX, so their comparisons are holistic.

## Spread keys at 100,000 entries

The second sequence starts at the same middle key, then advances through existing indices by 7,919 modulo the population size. Requests are encoded before the sequence. Different paths and memory regions can produce different costs; a lower or higher later average here is not evidence of warming the same lookup.

| Control | Call 1 body | Calls 2–32 avg body | Calls 2–32 body min–max | Call 1 cycles | Calls 2–32 avg cycles |
|---|---:|---:|---:|---:|---:|
| native-map | 256,398 | 460,606 | 336,326–497,132 | 9,140,554 | 9,548,969 |
| stable-map | 111,077 | 111,038 | 110,811–111,131 | 8,847,180 | 8,847,101 |
| encoded-retained-map | 418,616 | 403,093 | 338,398–418,670 | 9,464,012 | 9,432,965 |
| heap-native-map | 162,254 | 356,143 | 242,178–402,808 | 8,941,452 | 9,329,230 |
| heap-btree-map | 81,988 | 17,596 | 1,787–82,178 | 22,160,412 | 22,016,144 |
| native-hash | 335,985 | 335,965 | 335,934–336,138 | 9,292,980 | 9,292,941 |
| stable-hash | 103,129 | 102,945 | 102,439–103,904 | 8,828,210 | 8,827,842 |
| encoded-retained-hash | 257,630 | 290,966 | 257,032–417,534 | 9,142,688 | 9,209,360 |
| heap-native-hash | 321,872 | 321,852 | 321,821–322,025 | 9,268,328 | 9,268,289 |
| heap-hash-map | 161,195 | 158,614 | 81,195–161,195 | 8,943,910 | 8,938,749 |
| native-vec | 175,664 | 175,664 | 175,664–175,664 | 8,979,512 | 8,979,512 |
| stable-deque | 175,732 | 137,022 | 95,732–255,732 | 8,973,866 | 8,896,447 |
| encoded-retained-deque | 255,006 | 291,135 | 175,006–415,006 | 9,135,696 | 9,207,954 |
| heap-native-vec | 161,583 | 159,002 | 81,583–161,583 | 8,946,776 | 8,941,615 |
| heap-vec | 81,101 | 78,520 | 1,101–81,101 | 8,782,494 | 8,777,333 |

## Small-population differences

At 10,000 entries, same-key call 1 and calls 2–32 are identical for all controls, as at 100,000. At 100 entries, the following small changes appear in the normal application paths; full raw rows also include the heap controls. These effects are measured rather than asserted away.

| Control, 100 entries | Call 1 body | Calls 2–32 body | Call 1 cycles | Calls 2–32 cycles |
|---|---:|---:|---:|---:|
| native-map | 176,022 | 176,019 | 8,910,780 | 8,920,668 |
| stable-map | 185,736 | 185,733 | 8,927,476 | 8,937,364 |
| native-hash | 95,937 | 95,934 | 8,743,862 | 8,753,750 |
| stable-hash | 99,810 | 99,831 | 8,752,550 | 8,762,486 |
| native-vec | 95,667 | 95,664 | 8,750,496 | 8,760,384 |
| stable-deque | 175,415 | 175,170 | 8,904,210 | 8,913,614 |

## Execution and provenance

- PocketIC 16.0.0, 12 independent instances in parallel, fixed populated state before each trial. Auto-progress was disabled. The runner never advanced time manually. Every 32-call sequence advanced virtual time by 32 ns through ordinary update rounds; before/after timestamps are recorded.
- `cycle_balance` is a direct PocketIC host inspection that does not execute a canister or an IC round. Only that inspection occurs between measured updates. Every call had a positive debit, and the complete before/after balances are retained.
- All four canonical Wasms are byte-identical to the qualified `093804` artifacts. The reuse gate verified every compiled SDK/canister/protocol input, checked Candid again and recorded exact copied hashes. Only the native runner and report script changed.
- Before-build, after-build and after-run source manifests match. The final default `BENCH_MODE=all` path includes both the original nine isolated cases and these sequences. The earlier frozen archive/report remain unchanged.
- An initial fixture incorrectly expected virtual time to remain exactly fixed. Archive `101223` records that failed expectation; actual PocketIC advanced 1 ns per update round. The final runner records monotonic time instead. This was not an SDK failure.

Source manifest SHA-256: `f875a8eeed8920adcd6c9a2b6166ffc4b01e2e962bb99a20798e341bdda604dd`.
Runner SHA-256: `48fc5e047c788db460dc1e9a76cd5f092f088eb69a93aca005ed212e3c494250`.
V1 Wasm SHA-256: `ffd5edea646052e7d48677661df1ff20aa8716da4174ab803a516a2111bc8753`.

Raw evidence: [all tables](../../archive/benchmarks/retained-results/2026-10-18-101324/report.md), [results](../../archive/benchmarks/retained-results/2026-10-18-101324/results.json), [artifact lineage](../../archive/benchmarks/retained-results/2026-10-18-101324/build-lineage.json), and the three source manifests beside them. [README](../../archive/docs/bench/retained-native/README.md) gives the reproduction commands. [Earlier single-call and admitted-loop comparison](benchmark-2026-10-18.md) explains the controls and memory figures.
