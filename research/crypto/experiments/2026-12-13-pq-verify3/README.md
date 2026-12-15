# Installed leanVM verification with borrowed Wire inputs

13 December 2026 · Local PocketIC · Protocol 7

**Changing leanSPHINCS proofs for 100 claims took 18.03% fewer instructions
on wasm64 and 17.59% fewer on wasm32.** The new guest index accounts for
most of this gain. With the new index and borrowed Wire packet, median
committed heap fell from 1,456 to 1,100 KiB on wasm64 and from 1,400 to
1,112 KiB on wasm32. Preparation cost more. Two successful
N100 updates covered the extra preparation instructions on both widths.
We found no consistent wall-time improvement.

All proof generation ran off-chain. The benchmark canister receives the
authenticated program once, then the expected claims and complete proof on
every verification. The host independently rebuilds each claim set from
the signed corpus. The [original trust assumptions](../2026-12-13-pq-leanvm/README.md#work-and-trust-boundary)
apply, including the caller's responsibility for membership policy. The
leanXMSS aggregate does not establish safe leaf reservation or reuse.

## Warm estimates and costs of first use

Each configuration got a fresh canister and one guest preparation. We cycled
five times through proofs from five disjoint groups of 100 distinct keys,
without history. The sequence matches the [previous experiment](../2026-12-13-scratch-proof/README.md).
The first verification established the workspace contents. Each entry below
uses the remaining 24 updates. P95 uses nearest rank. Whole instructions
already include page charges. Times are local update round trips in a separate
untraced replay of the same inputs on a shared host, pinned to CPUs 28, 29,
60 and 61. All 168 untraced reports matched the corresponding captured
reports, including body and cleanup counters. Timing variation across runs
was larger than the differences between routes.

| Wasm | Route | Whole median / p95 | Page median | Heap KiB median / p95 | Untraced ms median / p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| 64 | Original | 359,011,395 / 359,310,985 | 20,400,000 | 1,456 / 1,476 | 86.27 / 110.99 |
| 64 | Typed | 294,335,041 / 294,607,439 | 19,920,000 | 1,488 / 1,508 | 77.05 / 99.43 |
| 64 | Scoped | 294,290,090 / 294,566,854 | 20,000,000 | 1,100 / 1,128 | 89.64 / 109.99 |
| 32 | Original | 347,773,324 / 348,039,079 | 19,600,000 | 1,400 / 1,408 | 82.09 / 104.03 |
| 32 | Typed | 286,667,718 / 286,978,535 | 19,200,000 | 1,452 / 1,452 | 89.92 / 105.90 |
| 32 | Scoped | 286,603,120 / 286,908,740 | 19,280,000 | 1,112 / 1,120 | 83.13 / 100.19 |

All routes used Clean with the same 512 KiB opening table. Original used
owned input and the old index. Typed and Scoped ran on **the same new
Wasm**. The [new index](../../../../benches/crypto/lean-vm/execution/src/prepared.rs)
uses short power runs and recovers one group by complement in fully
populated blocks. It prepares the pinned program independently of proofs.
The [structural checks](../../../../benches/crypto/lean-vm/verifier/src/lib.rs)
now precede the opening loan. Typed still decodes owned arguments.
[Scoped](../../../../benches/crypto/lean-vm/canister/src/scoped.rs) copies the
packet once and borrows both slices. It clears the entire packet after
verification. The final query checks the reusable input prefix and the
opening for zeros. No verdict or proof is cached.

**On the same new Wasm**, Scoped saved 380–392 KiB on every paired warm
wasm64 call and 332–344 KiB on wasm32. The wasm64 instruction change ranged
from 9,802 more to 46,316 fewer. Wasm32 saved 54,446–69,795. Scoped paid
one more first-write charge than Typed. Both touched 196 heap regions
on wasm64 and 191 on wasm32. Their respective dirty counts were 54 and
53 on wasm64, 50 and 49 on wasm32. Five wasm32 calls in each route dirtied
one fewer region than those counts. Committed bytes also depend on allocator
placement, previous contents and the verifier's other temporary storage.
An unchanged, repeated proof can make the committed delta look much smaller.

All routes kept 1,505 pages of linear memory. With inputs still live, the
runtime owned 170 pages in Original, 164 in Typed and 167 in Scoped.
The scoped packet reserves seven 64 KiB pages for ordinary frames. Larger
frames retain the same 2 MiB limit and use temporary storage. The packet
reservation and cleanup are independent of the opening loan.

| Wasm | Route | Preparation whole / page / heap KiB | First verification whole / page / heap KiB |
| --- | --- | ---: | ---: |
| 64 | Original | 7,025,113,844 / 193,680,000 / 42,432 | 359,258,890 / 20,400,000 / 2,468 |
| 64 | Typed | 7,129,336,828 / 192,720,000 / 42,324 | 294,581,270 / 19,920,000 / 2,476 |
| 64 | Scoped | 7,129,336,828 / 192,720,000 / 42,324 | 294,795,964 / 20,000,000 / 2,468 |
| 32 | Original | 6,871,531,511 / 193,600,000 / 42,400 | 348,040,849 / 19,600,000 / 2,200 |
| 32 | Typed | 6,968,484,091 / 192,640,000 / 42,464 | 286,945,867 / 19,200,000 / 2,196 |
| 32 | Scoped | 6,968,484,091 / 192,640,000 / 42,464 | 287,096,202 / 19,280,000 / 2,204 |

Preparation took four execution slices in each case. The first verification
saved no committed bytes against Original. Wasm32 Scoped used 4 KiB more.
The prepared index and transient buffers have no KEEP contract.

## Independently generated proof sweeps

The experimental native prover used eight workers. Its outputs for both
schemes, including a real two-child recursive aggregate and a proof with
a false deferred value, went through all three routes on both widths.
Each installation received a no-op, bad guest, unprepared verification,
successful guest preparation and configuration with a separate 4 KiB
history object. The next six calls ran in the order shown. Each row gives
**whole instructions / included page instructions / committed heap KiB**
for one update. The different preceding requests and history explain why
these N100 rows differ from the warm estimates.

| Wasm | Scheme | Claims | Original | Scoped |
| --- | --- | ---: | ---: | ---: |
| 64 | leanSPHINCS | 1 | 330,963,994 / 19,920,000 / 2,264 | 266,366,076 / 19,520,000 / 2,112 |
| 64 | leanSPHINCS | 32 | 345,766,062 / 20,240,000 / 1,848 | 281,061,699 / 19,840,000 / 1,176 |
| 64 | leanSPHINCS | 33 | 345,631,756 / 20,240,000 / 1,344 | 280,908,825 / 19,840,000 / 1,028 |
| 64 | leanSPHINCS | 100 | 358,897,701 / 20,560,000 / 1,880 | 294,250,284 / 20,160,000 / 1,184 |
| 64 | leanSPHINCS | 256 | 365,121,722 / 20,720,000 / 1,972 | 300,203,020 / 20,160,000 / 1,164 |
| 64 | leanSPHINCS | 500 | 372,822,145 / 20,720,000 / 1,620 | 307,870,895 / 20,160,000 / 1,212 |
| 64 | leanXMSS | 1 | 330,835,954 / 19,920,000 / 2,272 | 266,228,152 / 19,520,000 / 2,120 |
| 64 | leanXMSS | 32 | 335,160,739 / 20,080,000 / 1,788 | 270,511,913 / 19,680,000 / 1,108 |
| 64 | leanXMSS | 33 | 335,083,766 / 20,080,000 / 1,268 | 270,425,091 / 19,680,000 / 972 |
| 64 | leanXMSS | 100 | 345,189,479 / 20,240,000 / 1,412 | 280,528,180 / 19,840,000 / 1,140 |
| 64 | leanXMSS | 256 | 347,223,528 / 20,400,000 / 1,844 | 282,618,510 / 20,000,000 / 1,084 |
| 64 | leanXMSS | 500 | 357,244,754 / 20,560,000 / 1,768 | 292,401,653 / 20,000,000 / 1,128 |
| 32 | leanSPHINCS | 1 | 320,546,536 / 19,120,000 / 1,996 | 259,513,122 / 18,800,000 / 1,816 |
| 32 | leanSPHINCS | 32 | 334,803,258 / 19,280,000 / 1,556 | 273,684,364 / 18,960,000 / 1,104 |
| 32 | leanSPHINCS | 33 | 334,661,936 / 19,280,000 / 1,260 | 273,449,406 / 18,880,000 / 1,032 |
| 32 | leanSPHINCS | 100 | 347,679,745 / 19,760,000 / 1,568 | 286,550,705 / 19,440,000 / 1,184 |
| 32 | leanSPHINCS | 256 | 353,829,916 / 19,920,000 / 1,708 | 292,523,565 / 19,440,000 / 1,188 |
| 32 | leanSPHINCS | 500 | 361,338,569 / 19,920,000 / 1,548 | 300,025,043 / 19,440,000 / 1,208 |
| 32 | leanXMSS | 1 | 320,484,364 / 19,120,000 / 1,996 | 259,483,770 / 18,800,000 / 1,828 |
| 32 | leanXMSS | 32 | 324,572,696 / 19,280,000 / 1,500 | 263,567,694 / 18,960,000 / 1,048 |
| 32 | leanXMSS | 33 | 324,520,176 / 19,280,000 / 1,216 | 263,476,998 / 18,960,000 / 1,000 |
| 32 | leanXMSS | 100 | 334,262,928 / 19,280,000 / 1,416 | 273,239,047 / 18,960,000 / 1,096 |
| 32 | leanXMSS | 256 | 336,245,334 / 19,440,000 / 1,560 | 275,237,386 / 19,120,000 / 1,088 |
| 32 | leanXMSS | 500 | 345,996,675 / 19,760,000 / 1,452 | 284,697,828 / 19,200,000 / 1,136 |

### Structural failures, execution failures and recursion

All three routes rejected a changed key, duplicate pair, switched scheme,
changed message, damaged proof, mismatched claim set, high header limb,
extra word and false deferred leaf. The valid N1 recovery and recursive
updates succeeded. The host reconstructed the history page and checked its
17 writes on each installation, including the rejections. Units match
the preceding table.

| Wasm | Scheme | Case | Original | Scoped |
| --- | --- | --- | ---: | ---: |
| 64 | leanSPHINCS | Duplicate | 3,618,113 / 3,040,000 / 180 | 1,537,639 / 1,280,000 / 16 |
| 64 | leanSPHINCS | Damaged proof | 137,538,515 / 7,600,000 / 640 | 137,460,144 / 7,680,000 / 664 |
| 64 | leanSPHINCS | High limb | 3,616,202 / 3,040,000 / 180 | 1,536,524 / 1,280,000 / 16 |
| 64 | leanSPHINCS | False deferred | 330,459,478 / 19,920,000 / 1,284 | 265,864,774 / 19,520,000 / 1,028 |
| 64 | leanSPHINCS | Recursive | 489,196,628 / 20,240,000 / 1,860 | 360,358,338 / 19,840,000 / 1,172 |
| 64 | leanXMSS | Duplicate | 3,612,035 / 3,040,000 / 180 | 1,533,238 / 1,280,000 / 16 |
| 64 | leanXMSS | Damaged proof | 137,279,923 / 7,600,000 / 640 | 137,192,825 / 7,680,000 / 664 |
| 64 | leanXMSS | High limb | 3,610,124 / 3,040,000 / 180 | 1,532,198 / 1,280,000 / 16 |
| 64 | leanXMSS | False deferred | 329,855,788 / 19,920,000 / 1,268 | 265,247,969 / 19,520,000 / 1,020 |
| 64 | leanXMSS | Recursive | 488,792,766 / 20,240,000 / 1,856 | 359,957,799 / 19,840,000 / 1,168 |
| 32 | leanSPHINCS | Duplicate | 3,663,861 / 3,120,000 / 180 | 1,605,267 / 1,360,000 / 20 |
| 32 | leanSPHINCS | Damaged proof | 133,631,207 / 6,640,000 / 656 | 133,726,611 / 6,880,000 / 736 |
| 32 | leanSPHINCS | High limb | 3,662,854 / 3,120,000 / 184 | 1,604,186 / 1,360,000 / 20 |
| 32 | leanSPHINCS | False deferred | 320,069,996 / 19,120,000 / 1,176 | 259,027,049 / 18,800,000 / 972 |
| 32 | leanSPHINCS | Recursive | 471,951,481 / 19,280,000 / 1,576 | 350,391,921 / 19,120,000 / 1,120 |
| 32 | leanXMSS | Duplicate | 3,657,782 / 3,120,000 / 180 | 1,601,067 / 1,360,000 / 20 |
| 32 | leanXMSS | Damaged proof | 133,389,565 / 6,640,000 / 652 | 133,507,540 / 6,880,000 / 736 |
| 32 | leanXMSS | High limb | 3,656,775 / 3,120,000 / 184 | 1,600,045 / 1,360,000 / 20 |
| 32 | leanXMSS | False deferred | 319,516,929 / 19,120,000 / 1,168 | 258,506,575 / 18,800,000 / 976 |
| 32 | leanXMSS | Recursive | 471,561,125 / 19,280,000 / 1,572 | 350,000,972 / 19,120,000 / 1,116 |

Duplicate and high-limb calls borrowed only the scoped input bytes. On
wasm64 the duplicate leanSPHINCS call with Typed cost 2,111,018 instructions,
including 1,760,000 page instructions, and borrowed zero bytes. This isolates
the benefit of avoiding eight opening regions and their cleanup before any
packet change. A damaged proof still passes structural admission and borrows
both buffers. It committed **24 KiB more** on wasm64 and **80 KiB more** on
wasm32 for leanSPHINCS. The wrong-key leanSPHINCS update on wasm64 grew
from 12,763,829 to 12,903,702 instructions. A late failure may save little
or regress. A valid execution with a false deferred value still reaches the
independent evaluation, and the recursive check still evaluates a nonzero
point.

## Additional sizes for direct-verification comparisons

These four fresh Scoped installations used the final 16-worker experimental
prover's outputs, with history and diagnostics off. Each scheme started at
the smallest size shown, then verified one new proof per row in ascending
order. First use includes initializing both workspaces. This is the proof
side of a crossover comparison. Any direct-verification control needs the
same signed prefix. The N500 leanXMSS packet matched the earlier sweep
byte for byte. Its preceding state differs.

| Scheme | Claims | Wire bytes | Wasm64 whole / page / heap KiB | Wasm32 whole / page / heap KiB |
| --- | ---: | ---: | ---: | ---: |
| leanSPHINCS | 50 | 195,255 | 289,654,241 / 19,680,000 / 2,420 | 282,300,019 / 18,960,000 / 2,136 |
| leanSPHINCS | 51 | 193,791 | 288,383,856 / 19,680,000 / 1,044 | 281,039,634 / 18,960,000 / 1,056 |
| leanSPHINCS | 52 | 194,439 | 288,593,512 / 19,680,000 / 1,040 | 281,242,213 / 18,960,000 / 1,052 |
| leanSPHINCS | 53 | 194,799 | 288,704,644 / 19,680,000 / 1,064 | 281,269,242 / 18,880,000 / 1,048 |
| leanSPHINCS | 54 | 194,199 | 288,462,278 / 19,680,000 / 1,044 | 281,109,177 / 18,960,000 / 1,056 |
| leanSPHINCS | 55 | 194,303 | 288,489,517 / 19,680,000 / 1,056 | 281,132,789 / 18,960,000 / 1,060 |
| leanSPHINCS | 56 | 196,567 | 289,032,486 / 19,680,000 / 1,088 | 281,569,667 / 18,960,000 / 1,108 |
| leanSPHINCS | 57 | 197,503 | 289,514,897 / 19,840,000 / 1,084 | 282,047,107 / 19,120,000 / 1,072 |
| leanSPHINCS | 58 | 197,095 | 289,354,981 / 19,840,000 / 1,044 | 281,891,249 / 19,120,000 / 1,056 |
| leanXMSS | 368 | 228,448 | 292,785,009 / 19,840,000 / 2,448 | 285,212,926 / 19,120,000 / 2,164 |
| leanXMSS | 376 | 230,872 | 291,840,611 / 19,840,000 / 1,080 | 284,228,924 / 19,120,000 / 1,080 |
| leanXMSS | 380 | 230,232 | 291,504,658 / 19,840,000 / 1,064 | 283,925,269 / 19,120,000 / 1,052 |
| leanXMSS | 384 | 230,904 | 291,677,439 / 19,840,000 / 1,060 | 284,077,077 / 19,120,000 / 1,064 |
| leanXMSS | 388 | 229,528 | 291,184,973 / 19,840,000 / 1,052 | 283,591,880 / 19,120,000 / 1,052 |
| leanXMSS | 392 | 231,736 | 291,834,798 / 19,840,000 / 1,048 | 284,147,267 / 19,040,000 / 1,060 |
| leanXMSS | 396 | 231,992 | 291,849,162 / 19,840,000 / 1,052 | 284,238,107 / 19,120,000 / 1,064 |
| leanXMSS | 400 | 232,120 | 291,818,279 / 19,840,000 / 1,052 | 284,131,870 / 19,040,000 / 1,060 |
| leanXMSS | 404 | 231,032 | 291,442,285 / 19,840,000 / 1,048 | 283,842,210 / 19,120,000 / 1,052 |
| leanXMSS | 408 | 232,824 | 291,930,681 / 19,840,000 / 1,076 | 284,320,852 / 19,120,000 / 1,068 |
| leanXMSS | 412 | 233,368 | 292,046,339 / 19,840,000 / 1,084 | 284,430,517 / 19,120,000 / 1,052 |
| leanXMSS | 416 | 234,232 | 292,285,030 / 19,840,000 / 1,064 | 284,667,215 / 19,120,000 / 1,056 |
| leanXMSS | 420 | 234,136 | 292,168,641 / 19,840,000 / 1,060 | 284,553,300 / 19,120,000 / 1,044 |
| leanXMSS | 424 | 234,616 | 292,263,593 / 19,840,000 / 1,068 | 284,652,290 / 19,120,000 / 1,052 |
| leanXMSS | 428 | 234,744 | 292,231,537 / 19,840,000 / 1,052 | 284,616,419 / 19,120,000 / 1,064 |
| leanXMSS | 432 | 233,976 | 291,883,508 / 19,840,000 / 1,048 | 284,190,820 / 19,040,000 / 1,036 |
| leanXMSS | 500 | 238,456 | 292,207,057 / 19,840,000 / 1,056 | 284,503,234 / 19,040,000 / 1,060 |

### Additional leanXMSS prefixes

A separate sweep filled the gaps from N381 to N415 on fresh installations,
starting with an unused pair of workspaces at N381. It used the same
settings and signed corpus with four native prover workers.

| Claims | Wire bytes | Wasm64 whole / page / heap KiB | Wasm32 whole / page / heap KiB |
| ---: | ---: | ---: | ---: |
| 381 | 230,016 | 292,187,103 / 19,840,000 / 2,452 | 284,580,786 / 19,120,000 / 2,172 |
| 382 | 231,016 | 291,763,299 / 19,840,000 / 1,044 | 284,157,802 / 19,120,000 / 1,056 |
| 383 | 231,120 | 291,782,552 / 19,840,000 / 1,060 | 284,100,548 / 19,040,000 / 1,064 |
| 385 | 230,784 | 291,626,429 / 19,840,000 / 1,044 | 283,950,464 / 19,040,000 / 1,056 |
| 386 | 231,528 | 291,886,060 / 19,840,000 / 1,044 | 284,194,139 / 19,040,000 / 1,052 |
| 387 | 231,824 | 291,961,442 / 19,840,000 / 1,052 | 284,348,643 / 19,120,000 / 1,060 |
| 389 | 231,744 | 291,896,328 / 19,840,000 / 1,052 | 284,287,041 / 19,120,000 / 1,044 |
| 390 | 231,208 | 291,687,076 / 19,840,000 / 1,052 | 284,084,804 / 19,120,000 / 1,044 |
| 391 | 231,504 | 291,774,253 / 19,840,000 / 1,068 | 284,169,602 / 19,120,000 / 1,056 |
| 393 | 231,424 | 291,704,581 / 19,840,000 / 1,076 | 284,021,069 / 19,040,000 / 1,040 |
| 394 | 232,328 | 292,009,615 / 19,840,000 / 1,068 | 284,400,389 / 19,120,000 / 1,052 |
| 395 | 232,400 | 292,032,006 / 19,840,000 / 1,052 | 284,410,552 / 19,120,000 / 1,060 |
| 397 | 232,032 | 291,839,291 / 19,840,000 / 1,060 | 284,233,248 / 19,120,000 / 1,044 |
| 398 | 232,232 | 291,900,564 / 19,840,000 / 1,044 | 284,295,102 / 19,120,000 / 1,052 |
| 399 | 232,656 | 292,031,613 / 19,840,000 / 1,080 | 284,340,451 / 19,040,000 / 1,060 |
| 401 | 231,648 | 291,633,548 / 19,840,000 / 1,036 | 284,024,142 / 19,120,000 / 1,056 |
| 402 | 232,168 | 291,799,215 / 19,840,000 / 1,064 | 284,189,261 / 19,120,000 / 1,056 |
| 403 | 232,528 | 291,916,964 / 19,840,000 / 1,052 | 284,311,503 / 19,120,000 / 1,048 |
| 405 | 233,760 | 292,325,032 / 19,840,000 / 1,064 | 284,618,774 / 19,040,000 / 1,056 |
| 406 | 233,576 | 292,227,257 / 19,840,000 / 1,056 | 284,533,474 / 19,040,000 / 1,052 |
| 407 | 232,624 | 291,864,769 / 19,840,000 / 1,052 | 284,269,281 / 19,120,000 / 1,044 |
| 409 | 233,760 | 292,227,025 / 19,840,000 / 1,056 | 284,544,770 / 19,040,000 / 1,044 |
| 410 | 233,416 | 292,094,164 / 19,840,000 / 1,060 | 284,481,941 / 19,120,000 / 1,044 |
| 411 | 232,816 | 291,860,652 / 19,840,000 / 1,052 | 284,177,628 / 19,040,000 / 1,040 |
| 413 | 232,256 | 291,614,739 / 19,840,000 / 1,052 | 284,005,663 / 19,120,000 / 1,060 |
| 414 | 233,288 | 291,977,638 / 19,840,000 / 1,040 | 284,361,405 / 19,120,000 / 1,056 |
| 415 | 234,032 | 292,235,689 / 19,840,000 / 1,060 | 284,611,383 / 19,120,000 / 1,056 |

## Accounting and source review

The principal runs covered 432 updates. The additional sweeps covered 124
including setup. All 556 traced updates had one physical attempt and
complete memory coverage. The 328 successful
main-series calls covered 62,384 claims. Diagnostic calls, configuration,
preparation and no-ops are excluded from that claim count. Stable delta
was zero throughout. The [comparison](../../../../benches/crypto/lean-vm/compare.mjs)
replayed the [scheduler and tracker checks](../../../../benches/crypto/profile.mjs)
against the traces. We checked matched request hashes, status and history
across the original and new builds and across the two new routes. Each
additional-size sweep also matched request for request across widths.

The IC source review used local commit
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`, separately from the measured profiler. Local edits
to the IC working copy were excluded. In
`rs/memory_tracker/src/deterministic.rs`, `mark_wasm_page_accessed` and
`mark_wasm_page_dirty` debit each 64 KiB region separately. On the measured
binary, `pocket-ic explain --rule scheduler.page_overhead` and the captured
configuration give 16 × 5,000 instructions per region for each event.
The trace's page charge equalled 80,000 times the sum of accessed and
dirty heap regions on all 556 updates. The sums use both charges even for
a first write. `validate_dirty_page` compares each candidate 4 KiB page
to its original bytes. `rs/embedders/src/wasmtime_embedder.rs` filters
the page list and `rs/execution_environment/src/execution/call_or_task.rs`
accounts for the successful update's dirty pages in bytes. Restoring
scratch can reduce committed delta while still paying both region charges.
The separate large dirty-page copy threshold was never reached.

A separate wasm64 instruction profile repeated the very same N100 request
on a canonical `--debug-artifacts --archive-sources` build. Its **72 KiB**
committed heap illustrates the risk of benchmarking duplicate input.
Its distinct installed hash was
`23562faaae88f964c65c02210539767b5baef5c205c3dd298c94adc8c84fbaf2`.
Bun 1.3.13 loaded the debug archive. The ledger reconciled 270,968,254
static, 2,889,155 dynamic, 208,155 API and 20,000,000 page instructions
to 294,065,564. The exact artifact symbolizer ranked `field::clmul`
at 81,516,435, `Bytecode::evaluate_with` at 57,867,131 and Keccak-p at
49,551,121 attributed instructions. The trace dropped no executions.
Physical stack details were truncated. The symbolizer selected 200 of
3,959 blocks and found archived lines for 488 of 515 queried points.
These are function charges with sampled block boundaries, without a
complete call graph. The 22,567-entry debug build's path-specific source
list hashed to `4bc1687d8de7b2d9fe9a3b43bc013ac11dfa0e8efe2db825e32c33fc857836b6`.

## Reproduction and identities

Follow [the benchmark guide](../../../../benches/crypto/lean-vm/README.md#borrow-the-wire-input)
with a fresh instance per route and population. Use `--delta --mode clean`
and add `--scoped` for Scoped. Use `--ordinary` for untraced controls.
For the diagnostic sweeps select `--batches 1,32,33,100,256,500 --history --diagnostics`
and the matching scheme. For each additional sweep use the corresponding
ordered sizes above without history or diagnostics. The control runner
comes from the original build. The generated `verify` codec handles both
routes. All six leanSPHINCS diagnostic-sweep claims and proofs, both
special proofs and the compressed guest matched prior stable fixtures byte
for byte. The changing N100 sequence used the original first proof and
four freshly generated stable proofs with two workers. Native workspace
release tests passed all 31 cases. Both freestanding wasm32 checks passed
with the experimental inputs.

Original was unified repository `3f616c6422059e05eef9dd518101f0fe7043ce38`.
The measured candidate was local qualification commit
`fdce38df04cb5ce2c4ba735fb8200ded35497619`, combining
`8665f845806068946be47ad7500e18a08ae7b8f0` with the changes from
`87cb2c192dbeb1b477bcfcf72a9d5c3d7e53e064`. The qualification used
the original workspace lock and fixture source. Native prover changes
ran separately. These receipts describe the tested builds only.
The SDK tree was `403f2c30bf8870655307a093b44fc59f5519ad1b`.
Locked leanVM was `05d8a464e96ee79132fdfc3ca9323ea6b427f76f`.
Canonical builds used `--archive-sources`, rustc 1.101.0-nightly
`7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3, SIMD128,
opt level 3, thin LTO, one codegen unit and panic abort. Node 24.22.3
and @dfinity/pic 0.16.1 ran isolated PocketIC 16.1.0 servers with
`LD_LIBRARY_PATH` unset, one application subnet, time slicing enabled and
ordinary instruction limits. No shared allocator, SDK runtime or external
deployment changed. This experiment provides no production upgrade,
whole-heap bound or independent cryptographic audit.

Source closures hash sorted canonical local inputs as lowercase SHA-256,
two spaces, repository-relative path and LF. Request sequences hash the
ordered lowercase SHA-256 strings of every complete verification packet,
including diagnostics where present, each followed by LF.

| Identity | SHA-256 |
| --- | --- |
| SDK inputs, 1,741 | `7db4f9bc37ec064c7333bb6a41fd8ef88e52862e94e7f2e8ae1af6708ba93988` |
| Original inputs, 1,759 | `8c5c611fa63f3db5ce5809c6bb21703817766ac62973e48f116002b5a85f7a80` |
| Candidate inputs, 1,760 | `aeb310ae4e2496a4d97bc8d1f00c153e63ab4b2943208a2c9b1e8607f52e9b2f` |
| Original wasm64, 488,804 bytes | `7576c19c319259d543a41767f1e6d327da3aae54456f2028644b86129cedd199` |
| Original wasm32, 459,372 bytes | `846d50ffab2eae44f9581bb6e29845bd308846d0e8270415dc24915d630dbf66` |
| Candidate wasm64, 499,710 bytes | `c6538af1f399ee14120894ed02127673cbf6efc88f0b6e6f139aa35b08c4965d` |
| Candidate wasm32, 469,488 bytes | `9b3df466ae0cc1d8e0d7bd49d863365100565170a6793430a2105f7abe7c9c2c` |
| PocketIC profiler | `1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5` |
| Compressed guest | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| leanSPHINCS signed corpus | `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319` |
| leanXMSS signed corpus | `5051dddcff7ff10c55b1bf30ae88ff5c730a62220929bd0b1733b6c38f1961ff` |
| Changing N100 requests | `3697601ff3f8e10868ff89b1bcc09bd80fba4cd70fd826bacba0898fde263b22` |
| leanSPHINCS sweep with diagnostics | `b8dd86695f847c50a27bf1894ea45a7aa6a439bf841463739a3f146af252aa40` |
| leanXMSS sweep with diagnostics | `16d7effaa6c7a724c969f0a2727f5f608802b0899a1a34f1083ff885b09277ac` |
| Additional leanSPHINCS requests | `bd1eb66281f7b61daeca29bab98a182b68be2fbba21eafd9eaef0fff7c164fa3` |
| Additional leanXMSS requests | `189d41441c6de56a7a522eec351bc5913075abcabedd88d3b2a3b43a16942ac4` |
| Refinement leanXMSS requests | `dbc6f859dd384b2fcdd13f406a2a1acada8b79c58e02f32d1ebbd177d7935d95` |
