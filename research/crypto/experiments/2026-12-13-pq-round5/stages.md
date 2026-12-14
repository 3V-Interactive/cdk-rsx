# Which native changes saved CPU?

The benchmark builds local alternatives to five pinned experimental prover
packages. The verifier, transcript format, guest, signature checks and
claim semantics remain fixed. For the source, compiler flags and hashes
see [reproduction](reproduce.md). For elapsed time including queues and
both verification passes see the [pool results](README.md).

## Separate changes

* **A, [commitment and opening](../2026-12-13-pq-pcs5/README.md)** uses
  aligned encoder output, in-place finishing on this CPU and smaller
  projection tiles. At N256 the dedicated paired study saved 3.00% of
  checked process CPU, then 2.85% on repeat. Projection requests fell
  from 81.19 to 27.76 MiB. Default-heap N282 and compact N400 regressed.
  All 273 root pairs matched.
* **B, [Keccak reduction](../2026-12-13-pq-gkr5/README.md)** changes
  product packing and skip staging on the AVX2 path. At N256 the
  changing-size study saved 2.18% of checked process CPU. All 124 worker
  responses and 100 layer claims matched. N32 and N500 elapsed medians
  increased. GFNI compiled, but the host lacks the instructions to test it.
* **C, [padding and layout](../2026-12-13-pq-layout5/README.md)** reuses
  weights and skips redundant evaluations of constant blocks. Across 204
  warm jobs per arm, total CPU increased 0.015%. Keep the diagnostic.
  Leave this change out of the next speed candidate. The combined
  qualification had already started with all three changes enabled.

A separate comparison used the same six fresh N256 groups for every
worker, plus a separate cold group, then repeated the entire experiment
in reverse order. Each trial used one retained process on CPUs 24–27
at 875 offered signatures/s. All 98 responses matched across builds,
including warm-ups. CPU here includes the whole cgroup after warm-up.
The order-dependent variation is large compared with the estimated gains.

| CPU-ms/signature | Forward | Reverse | Mean |
| --- | ---: | ---: | ---: |
| Stock fast worker | 12.961 | 12.897 | 12.929 |
| Same source staged without patches | 13.465 | 12.658 | 13.062 |
| A | 14.263 | 11.853 | 13.058 |
| B | 15.023 | 11.993 | 13.508 |
| C | 12.887 | 13.157 | 13.022 |
| A + B | 12.553 | 12.077 | 12.315 |
| A + B + C | 12.731 | 12.652 | 12.692 |

## Combined phase measurements

The [phase subscriber](../../../../benches/crypto/lean-vm/fixture/src/phase.rs)
runs on the driving thread. Each full path records monotonic elapsed and
Linux process CPU including helpers. Exclusive cost subtracts inclusive
time of direct children only. The [driver](../../../../benches/crypto/lean-vm/tuning/phases.py)
checks both clocks and every proof against ordinary builds. Layer Product
and Skip belong to Keccak reduction. Base NTT includes leaf hashing.
Projection and extension commitments belong to PCS opening.

We ran one four-thread retained worker at a time, first ordinary stock
and ABC, then profiled ABC and the unpatched overlay. Each had one
warm-up followed by three 500-record sets per family, taking a prefix
at each listed size. All 112 jobs agreed on proof and claim bytes,
memory, cycles and heights. These samples overlap other work on the host.

Pairs give **control / ABC** in milliseconds. Service is median wall time
through the ordinary checked reply. The other columns are mean process
CPU in inclusive diagnostic spans. Each column has three samples per arm.
Rounding and scheduling can mask changes of a few milliseconds.

| Family and N | Service | Prove | Commit | PCS open | Keccak | Bus |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| XMSS 32 | 286 / 262 | 732 / 739 | 174 / 173 | 221 / 216 | 158 / 155 | 140 / 154 |
| XMSS 100 | 642 / 554 | 1,740 / 1,723 | 549 / 524 | 531 / 523 | 411 / 416 | 169 / 181 |
| XMSS 256 | 824 / 970 | 2,841 / 2,843 | 758 / 735 | 619 / 606 | 999 / 1,005 | 316 / 338 |
| XMSS 281 | 1,054 / 1,204 | 2,991 / 2,927 | 762 / 740 | 632 / 614 | 1,079 / 1,041 | 356 / 369 |
| XMSS 282 | 1,267 / 1,748 | 4,053 / 3,975 | 1,208 / 1,141 | 1,039 / 1,035 | 1,128 / 1,105 | 486 / 501 |
| XMSS 400 | 1,687 / 1,390 | 5,020 / 4,937 | 1,448 / 1,385 | 1,120 / 1,103 | 1,535 / 1,511 | 678 / 690 |
| XMSS 500 | 1,834 / 1,690 | 5,462 / 5,321 | 1,451 / 1,376 | 1,157 / 1,138 | 1,931 / 1,854 | 657 / 676 |
| SPHINCS 32 | 858 / 836 | 2,704 / 2,654 | 706 / 672 | 588 / 579 | 915 / 898 | 366 / 372 |
| SPHINCS 100 | 2,636 / 2,688 | 8,440 / 8,224 | 2,497 / 2,364 | 1,990 / 1,964 | 2,764 / 2,700 | 794 / 803 |

At N256 the combined Prove span was nearly flat. Product fell from 310.5
to 296.9 CPU-ms, while Skip rose from 481.3 to 495.6. Base NTT fell from
738.9 to 716.9, while extension NTT rose from 278.7 to 288.8 and projection
rose from 165.5 to 170.5. This is why the selection uses the full ordinary
worker in addition to isolated measurements.

The [40-size study](../2026-12-13-pq-layout5/README.md) found the Keccak
table doubled its padded height from 32,768 to 65,536 at 281 → 282 here.
The stack log went from 23 to 24 and the WHIR codewords grew from 368 to
624 MiB. In that control, commitment and opening accounted for 79% of
the CPU increase. A SET transition already occurred at 96 → 97 for two
of three windows. A universal 281-signature cutoff would ignore input
dependence and the cost of the second proof and verification. Applications
own their ordering and deadlines.
