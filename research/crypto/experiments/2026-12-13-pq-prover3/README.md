# Faster off-chain aggregate proofs

The [native worker](../../../../benches/crypto/lean-vm/fixture/README.md)
proved 100 leanSPHINCS signatures in **1.13 s** and 100 leanXMSS signatures
in **0.28 s** at the median, including both verification passes. The matched
stable worker took 4.37 and 0.87 s. Use a warm process for latency-sensitive
workloads. Reserve memory for it before enabling heap reuse.

The IC only verifies. [Installed verification](../2026-12-13-pq-verify3/README.md)
is a separate measurement. The prover, compiler and signature inputs stay
off-chain. The guest IV, protocol 7, inverse-rate log 2, both complete proof
checks, independent expected set and full signature checks are unchanged.
The experimental proof system still needs independent review.

## Latency at 100 distinct keys

All rows used the same executable, hardware, affinity and 12 physical cores.
The stable control also benefited from parallel signature checking and
overlapping setup. Fast selects the pinned experimental backend. Retained
adds the [opt-in glibc policy](../2026-12-13-pq-tuning3/README.md) to Fast.
The selected allocator applies only to the proving subprocess.

| Scheme | Worker | Cold s | Warm median / p95 s | Prove only median / p95 s | Signatures/s | Peak MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| leanSPHINCS | Stable | 6.575 | 4.366 / 7.195 | 4.334 / 7.156 | 20.8 | 2,062 |
| leanSPHINCS | Fast | 3.788 | 1.765 / 2.104 | 1.732 / 2.070 | 57.0 | 1,704 |
| leanSPHINCS | Retained | 3.556 | 1.130 / 1.894 | 1.098 / 1.847 | 84.7 | 1,761 |
| leanXMSS | Stable | 3.061 | 0.866 / 1.536 | 0.840 / 1.491 | 98.6 | 510 |
| leanXMSS | Fast | 2.654 | 0.460 / 0.628 | 0.427 / 0.590 | 223.4 | 521 |
| leanXMSS | Retained | 2.785 | 0.279 / 0.574 | 0.250 / 0.539 | 270.7 | 474 |

Three blocks rotated the order of the three configurations. Each cell has
three fresh processes, one cold job per process and five warm jobs per
process. Each warm group partitions the same 500 records into five disjoint
sets. The last warm set repeats the cold set. Cold is the median of three.
The warm p95 uses nearest rank and is the largest of 15. Throughput divides
1,500 signatures by the sum of those 15 client intervals. Peak is the largest
GNU time maximum RSS across the three process trees, in MiB. The retained
worker can hold most of that memory **while idle**. A separate alternating
eight-core test found about 1.61 GiB resident after SPHINCS replies.

Client time starts before writing the request, includes encoding the expected
set, source signature checks, computation, upstream deserialization and
verification, specialized verification, pipe I/O and exact claim checks.
Cold time also includes process creation and setup with an authenticated
guest transport. Both modes exclude reading the corpus from disk, hashing
the timing receipts, network, IC preparation and IC verification.
`prove_us` times the upstream aggregate operation alone.

The shared host was an AMD Ryzen Threadripper PRO 3975WX, Linux x86-64,
glibc 2.42. Background load varied. The retained SPHINCS warm medians by
block were 1.062, 0.931 and 1.449 s. In a separate five-job screen using
8, 12 and 16 workers, medians were 1.377, 0.998 and 0.972 s for SPHINCS
and 0.424, 0.305 and 0.316 s for XMSS. Twelve threads are a starting
point for this machine. Remeasure on the target host.

## Memory and proof identity

With 12 threads and the normal allocator, the same SPHINCS prefixes
1, 100, 500 took 6,698,440 KiB peak RSS. `--low-memory` reduced this to
3,502,480 KiB. N500 aggregation took 6.798 and 6.860 s respectively,
one observation each. All output files were identical. The smaller WHIR
codeword retention threshold can trade recomputation for peak memory.
At N100 neither scheme exceeds the lower threshold on this host.

| Scheme | N | Signed input B | Canonical claims B | Proof B | Proof SHA-256 |
| --- | ---: | ---: | ---: | ---: | --- |
| leanSPHINCS | 100 | 571,800 | 7,217 | 196,632 | `f491b6ec0e6c39a5c4ebefeee954844b0d1f947bb79bf0f6c7052d03600fc7c7` |
| leanSPHINCS | 500 | 2,859,000 | 36,017 | 215,360 | `8d1bd6ca537d6c10c9ec9888cc9f6f02eb42096263e8fb62a170a19c7984106c` |
| leanXMSS | 100 | 196,600 | 7,217 | 163,720 | `8e471d4d1cadba0f163e14ac218b8a48529c48a0f5df80ee00fd1400febb3078` |
| leanXMSS | 500 | 983,000 | 36,017 | 202,432 | `748518c222959b8a184575e0e974cefbaba2f441f5f471ec6a41e1debf33e7e5` |

Across 108 timed successes, all corresponding record, claim and proof
hashes matched. Each process also rejected a duplicate claim and a changed
signature before the first warm job. A separate stream alternated SPHINCS,
XMSS and SPHINCS, checked rejection and recovery, and returned an error on
an incomplete final frame. Corrupt and oversized guest transports failed.

The full eight-thread sweep covered 1, 32, 33, 100, 256, 500 and diagnostics.
The original four-thread stable control matched byte for byte at the four
common sizes 1, 32, 100, 500 and on the two-child recursive and false-value
controls. The latter passes execution and fails the final evaluation. The
fast recursive root alone took 0.737 s for SPHINCS and 0.910 s for XMSS in
a single sample per scheme. The comparison establishes fixture compatibility.
Applications should verify proofs instead of relying on deterministic output.

## Reproduce

Measured source `de7e91cb15022868ebf98c4e6c36a0223475a81e`, leanVM bench
tree `faeb77fbf208932b089dfb3be56ab95f22b9a9cf`, SDK tree
`403f2c30bf8870655307a093b44fc59f5519ad1b`. The native worker uses
leanVM `05d8a464e96ee79132fdfc3ca9323ea6b427f76f` and pinned nightly
`7df81381d027710708209f36b98d11b1c88f8d2e`. Lock SHA-256
`480f1f31b446ddb28f037b3b85369d0ece76ff5755ec40d0c08dbdb4344b2dcd`.
Executable SHA-256 `a9e65a63ef0bf049fc20d024d0d319e656a3e97e0c8a1b0826b479f1afd75792`.
The 34 release workspace tests passed with the feature, as did three
stable-only fixture tests and fixture Clippy. Both Wasm dependency trees
for `lean-vm-bench` exclude the prover backends and aggregation crate.

Build as in the [worker guide](../../../../benches/crypto/lean-vm/fixture/README.md).
Use the [upstream generators](../../../../benches/crypto/lean-vm/README.md#reproduce-from-the-repository-root)
to create `$D/distinct` and `$D/xmss.bin`, both with 500 records. Their SHA-256
digests are `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319`
and `5051dddcff7ff10c55b1bf30ae88ff5c730a62220929bd0b1733b6c38f1961ff`.
The XMSS inputs use pruned test keys. The compressed guest SHA-256 is
`4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1`.

```bash
G="$D/first/guest.deflate"
TM=$(type -P time)
for order in 'stable fast retained' 'fast retained stable' 'retained stable fast'; do
  for policy in $order; do
    flags=(--prover fast)
    case $policy in
      stable) flags=(--prover stable) ;;
      retained) flags+=(--retain-heap) ;;
    esac
    for scheme in sphincs xmss; do
      raw="$D/distinct"
      if [[ $scheme == xmss ]]; then raw="$D/xmss.bin"; fi
      out=$(mktemp -d "$D/$policy-$scheme.XXXXXXXX")
      taskset -c 0-7,12-15 "$TM" -f 'real=%e peak_kib=%M faults=%R' \
        python3 "$B/fixture/worker.py" "$F" "$scheme" "$raw" \
        "${flags[@]}" --workers 12 --guest "$G" --check-rejection \
        >"$out/client.jsonl" 2>"$out/worker.log"
    done
  done
done
for mode in regular compact; do
  flags=()
  if [[ $mode == compact ]]; then flags+=(--low-memory); fi
  taskset -c 0-7,12-15 "$TM" -v "$F" --prover fast "${flags[@]}" \
    --guest "$G" "$D/distinct" "$D/$mode" 12 1 100 500
done
diff -rq "$D/regular" "$D/compact"
```

Match jobs by scheme and sample. Compare all three SHA-256 fields before
computing timings. Keep sample −1 separate and omit the first `prove_us`
line of each process from the warm population.
