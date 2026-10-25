# Private parallel-result pooling: qualified IC result

Selected main `8b239b71` contains the tested runtime. The candidate uses the
existing NativeMap to store private join outcomes directly, replacing a separate
Cell resource for each branch result. Against qualified cache306, complete
returning-entry instructions fall 5.84% at eight canisters and 5.02% at sixteen;
feed plus drain rounds improve 187→174 and 151→141. Chat remains effectively
unchanged. All scoped behavior and lifecycle gates passed.

## Exact source and build identity

- Production commit: `4cf66eba2b74991bf1b173982d525a335e81f280`.
- Qualified composition: `d117e8519c62a00faffe3370cae05663273db7d8`, exactly selected
  main `ab4c53ac` plus that commit. No mailbox fence, discard, TinyVec or field
  projection change is included.
- Control runtime: `30620aa9ddfb555a5e67c35aa5bb5ecdffc04b30`, previously qualified
  cache306 with Reactor1ee. Its immutable controls are reused by hash.
- All 299 guarded SDK crate inputs match the control. Its broad SDK application
  qualification is reused; this change affects Takt's private representation.
- Fourcans and Chat have fresh canonical native interfaces and raw Wasm builds.
  Both DIDs equal the selected controls. Canonical markers, feature equality,
  final inspection and Candid checks passed. Before/after source guards cover
  565 Fourcans inputs, 521 Chat inputs and 489 outer lifecycle inputs.

The three production files change `Node.results` to
`NativeMap<u32,StoredOutcome<D,E>>`, publish completed outcomes directly, read
them in sorted branch order and adapt typed migration. Result identities remain
private. Immutable Data/Error ValueSlots retain their complete ownership graph
and large-slot Cell fallback. Duplicate guards, checked remaining counts,
child removal, publication order, retry logic and physical-handler accounting
remain in place. Migration lowers converted payloads before publishing entries.

The internal persisted contract changes. KEEP is qualified between binaries
using the new representation; it does not interpret old Cell-result layouts.
There is no prototype-format compatibility adapter or new public workflow API.

## Matched Fourcans measurements

Each full run completes exactly 18,000 root plus 1,200 child workflows, 594,000
visits, 202,800 task attempts, 180,000 endpoint messages and 360,000 wire items.
All failures, rejections, traps and workflow/transport/scheduler tails are zero.
The exact 600 ms rounds, 500M instruction budget, 4,096 concurrency, 40 callbacks,
1,024-item batches, 1.9MB batch bound and arrival settings match within mode.

| Workload | Control instructions | Candidate instructions | Change | Ordinary rounds | Ordinary batches |
| --- | ---: | ---: | ---: | ---: | ---: |
| Short, 8 canisters | 87,191,704,015 | 82,209,534,985 | −5.7140% | 18→18 | 465→470 |
| Full, 8 canisters | 956,011,275,696 | 900,225,108,868 | −5.8353% | 187→174 | 3,477→3,545 |
| Full, 16 canisters | 944,817,411,532 | 897,359,452,401 | −5.0230% | 151→141 | 3,671→3,597 |

Instructions are complete returning-entry Counter0 sums from separately
instrumented artifacts, including runtime, serialization, transport and matched
observer overhead. The instrumenter verifies unchanged original function bodies
and memory/table definitions. Ordinary and observer Fourcans placement and
latency match in both arms. These are whole-workload changes, not isolated
NativeMap attribution.

Full8 ordinary latency p50/p95/max improves 97.2/106.2/108.6 s to
89.4/98.4/101.4 s. Full16 improves 69.6/84.6/88.2 s to 66.6/78.6/82.8 s.
The short result's mixed latency is retained: p50 improves 6.0→5.4 s, p95
increases 7.2→7.8 s and maximum remains 9.6 s. Ordinary cycle debits decrease
5.0074%, 5.2582% and 4.5967% respectively; cycle debits are separate from
instruction counts. Full simulated throughput improves 7.47% and 7.09%.

The heavy mix contains twelve Fanout roots per fifteen roots. Source-derived
counts therefore predict 14,400 joins and 172,800 branch results in each full
run. The removed per-result resources are a concrete mechanism; these counts
are not an additional instrumented allocation trace.

## Chat and lifecycle

Chat passes its original 15 correctness checks and the full 100k-user,
250rps/subnet workload on 8×8 canisters. Both arms perform exactly 79,920
commits, 75,924 channel messages, 3,996 direct messages/copies and 9,037
evictions, with zero errors or tails. Whole instructions are
1,545,927,990,459→1,545,769,574,020 (−0.01025%, effectively unchanged).
Ordinary cycles decrease 0.02556%; 129 total/9 drain rounds and percentile bins
remain unchanged. Ordinary mean latency is 777.654→777.588 ms. Observer
placement differs in both arms and is preserved explicitly in the comparison.

The existing 16-case Takt actual-IC fixture passes on four freshly built
canonical binaries. It covers typed u64→u128 root conversion and KEEP,
namespace/history and absolute waits, same-version changed-graph blocking,
restoration of the original definition, unresolved addressed effects and late
read-only replies, incompatible-contract rejection with old-program preservation,
early handler replies, callback traps and handlers without replies. Its
PocketIC-only runner is reused after exact source, manifest, full lock and
executable hash checks. All 489 outer and 336 inner source hashes remain stable.

The separate [partial-join fixture](../../../../ver1/research/experiments/partial-join-ic/README.md)
passes ten checks at the same runtime (`65beaab1` fixture, `913f628a` evidence).
It adds actual partial and terminal changed-binary KEEP with large fallback
Data/Error and 60 KiB owning bytes, sorted first-error selection and one-unit
cleanup. Its packet remains separate to avoid duplicating unchanged evidence.

## Timing, space and evidence

Canonical Fourcans compilation takes 151.15 s and Chat 49.85 s, each overlapping
native/interface and raw-Wasm stages in separate exclusive targets. The four
existing Takt lifecycle artifacts take 351.74 s, including the target's initial
Wasm standard-library/dependency compilation; execution takes 9.49 s. Chat
correctness takes 31.42 s. Concurrent host walls are not used as throughput
comparisons. All build and PocketIC workers have exited and been reaped.

The [isolated native report](../../native-join-results-2026-10-19.md) records
59 passing native tests, the 18.4% native parallel workflow result and populated
two/twelve-result kernels. Small joins can allocate 1–2 KiB more due to the
minimum private slab, even while removing result resources. Twelve-result
cases reduce resources and allocated bytes. That tradeoff remains explicit;
native byte counts do not predict IC tracking charges.

[`receipt.json`](receipt.json) indexes the archive and source/artifact hashes.
[`raw.tar.gz`](raw.tar.gz) contains new raw runs, canonical artifacts and source
snapshots, exact launchers, lifecycle artifacts and five unchanged independent
audit receipts. Controls are referenced by hash from the
[qualified cache306 packet](../cache-allocator-full-ic-2026-10-19/README.md).
All archive members were verified after writing. The broader Motoko coverage
inventory and remaining performance work continue separately; this packet
qualifies this private storage change against the selected Rust implementation.
