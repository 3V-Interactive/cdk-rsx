# Real native Takt head storage screen, 2026-10-19

The actual Engine prototype improves native timed work plus expiry/reclamation
in every screened case, but increases retained allocation in sequential cases.
It is **not promoted**. Baseline is the reviewed primitive/adapter with ordinary
private head Cells plus independent retention fix `32b1b3be`. Candidate uses `729c20e7`
plus the same retention fix and the requested mechanical key-scan cleanup.
Store remains byte-identical to selected phase 4 / `3a2c1606`; rejected cache `26504194` and
singleton-edge changes are absent. NativeMap `e757e488` itself is unchanged.

Seven alternating pairs run **56 fresh processes**, all successful, with exact
input/result, command/expiry counts, zero pending/logical/physical calls and
bounded cleanup to initial live resources. The workload and timing exclusions
are in [README](README.md). Work+cleanup excludes empty actor setup, verification
queries and process startup. It measures a native engine screen, not complete IC
message costs, latency or Motoko throughput. No sample is excluded.

Ratios are pooled / Cell; below 1 means faster. The two columns are control-only
and local-operation scenarios, not different ratio directions.

| Data Native slot | Executions | Work+cleanup ratio, control / local | Allocated bytes, Cell → pooled |
|---|---:|---:|---:|
| 8B | 1 | 0.738 / 0.794 | 48,128 → 53,760 |
| 8B | 16 | 0.759 / 0.735 | 116,480 → 152,064 |
| 8B | 128 | 0.777 / 0.734 | 710,912 → 949,760 |
| 304B (96B body) | 1 | 0.846 / 0.838 | 50,432 → 55,808 |
| 304B (96B body) | 16 | 0.840 / 0.827 | 158,208 → 193,536 |
| 304B (96B body) | 128 | 0.881 / 0.850 | 973,824 → 1,212,416 |
| 1024B fallback | 1 | 0.842 / 0.848 | 55,296 → 58,880 |
| 1024B fallback | 16 | 0.837 / 0.833 | 216,832 → 250,368 |
| 1024B fallback | 128 | 0.817 / 0.789 | 1,433,856 → 1,670,656 |

The four-workflow, three-round, four-branch case has ratio
0.765, with allocated bytes 87,808 → 78,848. The sequential
workloads retain finished executions, while their active node maps are empty.
Native slot widths, immutable payloads and all logical work are unchanged.

The memory increase is structural slack, not a payload leak. At N = 1 / 16 / 128, the
candidate has exactly N live private slots, using 968 × N bytes for Execution
heads. No Node value slot remains. pool.rs retains one warm empty 4096-byte slab per
resource/stride; each finished execution still owns its now-empty Node map.
The measured reserved pool bytes equal 4096 × (N + ceil(N/4)) exactly: 8,192 / 81,920 /
655,360, while used slot bytes are 968 / 15,488 / 123,904. Thus 128 empty node maps
pin 524,288 bytes of the pool backing; the remaining 32 slabs hold Execution slots.
Pool control blocks and ordinary structural allocations also contribute to total
allocated bytes, so reserved bytes must not be added to that total.

After expiry and bounded cleanup, N = 128 tiny allocated bytes are lower for pooled
heads (134,912 vs 186,880), with zero retired resources. Backing highwater still
matters: medium N = 128 native physical/logical backend bytes grow from 1,328,128 to
2,376,704 for the candidate and remain there after cleanup. This is Store backend
extent accounting, not IC Wasm page charging or native RSS. These facts prevent
claiming an unqualified memory win from fewer resources.

The initial adoption passed 52 focused native tests at `729c20e7`. After mechanical
key-scan cleanup and retention fix, the independent out-of-order retention test
passes on this exact pooled representation too: newly completed older result
retained, previous result/expiry removed, counters/reopen/cleanup exact. The
native workload additionally executes 266 result rows with its exact assertions.
The [complete evidence](evidence/untrimmed/) contains all raw outputs, immutable
binary hashes, source receipts (528 control / 529 candidate unchanged guarded
files), content fingerprints and full build/test logs. Builds use 16 jobs and the
exclusive reactor-read target, with both checksum-freshness and content mode.

A separate terminal-only empty-map replacement can retire known-finished pool
backing through normal ownership, without changing generic warm-pool policy or
adding Option checks throughout Takt. It must be measured independently; no
universal free-on-empty policy is proposed. A future flat engine-wide
(executionID,nodeID) map could pool active heads across executions, but changes
key depth, range iteration and aggregate owning degree and is not implemented.

Motoko's shared records suggest reducing private resource indirections, but this
native result does not establish actual IC savings. A tiny IC mechanism/lifecycle
fixture and heavy matched app must still check aliasing, traps, KEEP, bounded
cleanup, complete total instructions and all observable workflow behavior.
