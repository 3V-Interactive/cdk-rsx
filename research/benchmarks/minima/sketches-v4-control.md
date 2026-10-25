# Minima sketches v4 qualified control — 21 October 2026

The separately populated sketch owner passes independent qualification:
**144 timed series × 32 committed fresh physical updates, nine complete bounded
profiles with zero companion deltas, and four actual lifecycle stages**. These
are 120 read and 24 mutation series. This is a qualified control for the
[selected v5 extension](benchmark-2026-10-21.md). It does not repeat the
original 159-row matrix in the extended actor. The [independent comparison](sketches-v4-control.json)
preserves exact fractions, accuracy totals and storage budgets.

The normal prepared Wasm SHA256 is
`4a78153afe615bfa5a3e3d578811e90bdba81e6bc5addda06613b790ce8697de`;
the results SHA256 is
`9e7b0a957929c279f9980048af51dba7a1d51c900faa389e39a87566f23f6c6a`.
The independent audit SHA256 is
`4b7e38e7f2be64580a259eb455fbad9146ce1184eb4d18335b35f18b4c806ed8`.
The canonical source archive identifies exact compiled bytes; the earlier
Git label alone does not describe the uncommitted new implementation.

## Filter-plus-exact costs

Each row requests 100 keys at realized 99% misses. Means below include the
complete endpoint, hashing, preparation/grouping, allocations and exact-set
follow-ups. Exact-set-only costs **2,871,215.281** instructions per call.

| Filter/path | Endpoint mean | Change versus exact alone | Reserved payload bytes | Observed FP / 3,168 absent |
| --- | ---: | ---: | ---: | ---: |
| Counting Bloom, grouped | 947,344.313 | −67.01% | 2,097,152 | 29 |
| Cuckoo, scalar | 1,239,328.188 | −56.84% | 262,144 | 0 |
| Binary fuse, grouped | 1,084,466.813 | −62.23% | 262,144 | 0 |
| Bloom 128 KiB, grouped | 934,091.469 | −67.47% | 131,072 | 29 |
| Bloom 512 KiB, grouped | 925,487.938 | −67.77% | 524,288 | 0 |

These are different memory/accuracy budgets. Zero observed false positives
does not prove a zero rate. Binary fuse's role here is less reserved space than
the higher-accuracy Bloom control, with slower queries; it does not beat the
small default Bloom on speed or bytes. The separate million-nonmember native
screen observes 19 / 12 false positives for fuse / 512-KiB Bloom, versus 10,092
for 128-KiB Bloom. Those finite inputs do not establish matched FPR guarantees.

Filters can lose on hits: the 128-KiB grouped Bloom plus exact all-hit row costs
2,234,905.719 versus 2,052,349.781 exact-only. The other filters also add cost
on all-hit inputs. Grouped single-item paths lose preparation overhead.
Filter-only rows cannot substitute for exact membership results.

## Frequency updates and precision

Count-Min uses one 64-KiB block for four rows of 2,048 counters. Dense versus
sparse updates start from the same logical weighted baseline:

| Keys per update | Sparse endpoint | Dense endpoint | Dense change |
| --- | ---: | ---: | ---: |
| 32 | 1,107,812 | 1,587,722 | +43.32% |
| 128 | 1,591,785 | 1,657,602 | +4.13% |
| 1,000 | 5,475,626 | 2,293,057 | −58.12% |

The automatic threshold of 128 chooses the slower dense mode at 128 in this
artifact. The measured crossover is bounded between 128 and 1,000; these three
sizes do not identify its optimum. Dense 1,000 also costs less than scalar
1,000 (5,185,734), while copying/staging the full matrix increases heap work.
Counting Bloom's 32-key mutation batches are about 5.24% slower than scalar
updates in these rows, despite useful grouping for its 100-key read rows.

Correct oracle agreement does not imply useful low-count precision. Across
3,200 all-hit requests, Count-Min estimates sum to **535,748** while exact
frequencies sum to **12,816**: means 167.421 versus 4.005. Thirty-two absent
count-one requests produce estimates totalling 5,168, with true total zero.
Positive updates preserve no-underestimation, but the configured sketch is
unsuitable for exact or small-frequency answers in this population. Practical
XXH64 seeds do not establish the paper's independent-hash probability theorem.

## Recovery, storage and scope

The four stages cover same-Wasm KEEP plus legitimate overflow/bounded-Full
edges, incompatible-contract upgrade rollback, trapped add/merge/counting/
cuckoo rollback, and committed changes through KEEP followed by admitted
baseline restoration. Protected source/seed/shape/ownership checks pass.
The independent audit checks every recorded timed receipt and reply against
the C-backed frequency model or exact interval/set oracle. It checks saved
initial/final filter samples, not every possible key or complete IC matrix.

The frozen host report contains one prose error: it permits changed Cuckoo
false-positive answers after balanced exact insertion/removal cleanup. Valid
cleanup restores the fingerprint/unordered-candidate-pair multiset, so every
membership/false-positive answer restores even if physical placements differ.
Counting Bloom restores its counter matrix too. The frozen source and report
remain preserved; this correction does not alter their hashes.

Reserved payload is one block for Count-Min, 32 for counting Bloom, four each
for Cuckoo and fuse, 14 for the exact set and two/eight for plain Bloom. Fuse
stores 237,568 logical fingerprint bytes and builds in one attempt with
3,838,112 requested transient work bytes. Construction, reset, cleanup and
readback are outside timed captures. Reserved blocks exclude retained Root,
authority/directories, free high-water and physical block zero.

Only the sketch owner is populated here. Absolute costs cannot be paired
directly with the [original v3 actor](v3-control.md). Fresh updates reset IC
tracking, not all live engine history; observed heap fees remain included.
Body Counter0 is a separate diagnostic interval, and no no-op baseline is
subtracted. Exact artifacts, raw traces, sources and review notes will be in
the final [evidence packet](../../experiments/2026-10-21-minima-collections/README.md).
