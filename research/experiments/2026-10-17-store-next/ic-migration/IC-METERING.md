# Interpreting the measured IC costs

These are source reviews and interpretations of other lanes' recorded samples,
not independent reruns of their fixtures. The runtime artifact is the verified
PocketIC 16.0.0 release, IC source `fc21803c…`, as recorded in
[provenance.json](provenance.json). The nearby read-only checkout `60344996…`
is newer and its cost model must not be substituted for the measured release.

For stable memory, both reviewed revisions enforce the upgrade's distinct
accessed/dirty sets at 4 KiB granularity. A write also marks access. The 8 GiB
access allowance is therefore the union of touched source, destination and other
stable pages, not independent 8 GiB source and 8 GiB destination allowances.
Wasm growth still uses 64 KiB units. Logical payload bytes, allocator live bytes,
reserved pool/group bytes, backing extent and tracked stable pages are different
measures. Neither fewer native calls nor fewer copied bytes alone proves lower
IC instructions.

For retained Wasm memory, release 16's deterministic memory tracker charges a
whole 64 KiB tracked region at once: it records all sixteen 4 KiB OS pages and
charges 5,000 instructions per OS page on first access, and again on dirtying.
Thus a new accessed region contributes 80,000 instructions and an accessed plus
dirty region can contribute 160,000. See pinned
[tracker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L331),
[subnet configuration](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs#L141)
and [hypervisor injection](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/hypervisor.rs#L364).
The additional source hash is in
[fc21803c-metering-source.json](fc21803c-metering-source.json).
This 64 KiB retained tracking rule is separate from the 4 KiB stable-limit rule.
The newer nearby source instead has a different dirty-page cost and Wasm64
multiplier; that is not an explanation of release 16 measurements.

This gives a concrete interpretation of the Principal lane's retained 1,024-key
samples. The untouched u64 hit falls by exactly 80,000 instructions for both one
and 32 reads; replacement falls by 160,001. Principal hit delta is exactly:

```text
one read:    +148,957 = 160,000 -  1 * 11,043
32 reads:    -193,376 = 160,000 - 32 * 11,043
```

A changed one-time retained-region footprint plus a per-read saving is an exact
affine fit to those samples. It is a source-supported **inference**, not measured
page telemetry. The actual one-shot regression remains a real IC cost; it must
not be normalized away to pass the user's performance gate. Batch sizes and an
experiment-only placement/padding control can help isolate the two components.
Fixed-key branch geometry is another independent implementation variable. Both the
broad fixed-key branch policy and its narrower 17–32-byte tier were rejected
after real ordinary-operation regressions, including stable reads at 600 keys.
The later Principal proposal advertises only `OBJECT_SIZE = Some(30)` while
leaving `FIXED_SIZE` unset; its parent-object access and Map behavior must be
qualified independently. In the reviewed HashMap implementation, object-inline
key plus value width is limited to 16 bytes. A Principal object width of 30
cannot activate that path, and external slots continue to use canonical
`FIXED_SIZE` widths. This is a source argument, not another IC rerun.
The object-only lane subsequently reports 152 matched authorization/Map rows
with no increases and identical memory measures, plus 304 activated sequence
rows with three samples each: 172 lower and 132 equal, none higher. Its sequence
IC values have eight Principal payload bytes; native tests separately cover all
Principal lengths. Lower allocated, private-slot and pool bytes overlap and
must not be added. Unchanged backing extents remain a separate capacity result.

The metadata E2 lane's direct descriptor initialization has stronger isolated
evidence: four identical native backing images, preserved descriptor writes,
all 5,850 matched normal-operation instruction samples exactly equal, and a
three-trial page-boundary scope reduction from 1,787,481 to 1,489,638. That is a
16.663% measured saving in that scope. Its broader next-page constructor saves
0.873%. Descriptor metadata is retained even when values are stable; these
samples do not establish a stable-page reduction or mainnet latency gain.

The F3 leaf-budget clamp is rejected: sparse stable reads and several deletion
cases regress even though fewer root calls or lower capacity occur. Fanout,
copying, splits, rebalancing and placement all affect the real cost. Capacity
savings and instruction performance must remain separate adoption gates.

The upgrade lane's transient source scan is compatible with one finite
installation. A transient session must flush before a bounded staged
return; active nested entries still replay by their durable cursor against the
frozen source. An installation-only first-item admission from checked static
codec bounds fixes logical progress without changing strict staged budgets or
expanding IC execution limits. A later consuming experiment needs a separate
contract that does not replay freed source bytes; IC atomicity only supplies
whole-installation rollback, never rollback of earlier successful messages.
The experimental sorted builders were rejected after ordinary-operation
regressions, including a known payload-slab growth boundary. The selected
implementation streams source entries into ordinary target insertion. Restoring
logical tree shape or final byte counts alone did not establish equal future
operation cost.

The lifetimes lane's raw snapshot conflict must trap the complete IC execution,
including a nested write already performed in that execution. Its actual
PocketIC artifact checks four `Busy` failures against old values, both arena
capacities and an executable marker; native tests separately restore complete
backing arenas after a caught abort. A record revision mismatch alone can also
mean metadata-only retention, so the exceptional-path encoded-value comparison
is necessary to distinguish that from a conflicting value write. Ordinary
bound field access remains outside this raw snapshot check. Treating disposal
of the immortal actor anchor as a boundary leaves explicit anchor retirement
forbidden; actual duplicate inbound-edge release and queue draining are the
relevant lifetime checks. These are reviews of that lane's evidence, not extra
independent IC trials in this harness.

The final combined ordinary suite has no positive residual to excuse. I checked
the published instruction and per-message CSV hashes against its summary and
recounted them: 2,940 rows contain 2,850 exact equals and 90 reductions of exactly
22 instructions, in both body and inner scope. Its 10,634 message steps contain
10,544 exact equals and the same 90 reductions. These are construction/copy/set
operations in six families; 22 instructions does not establish a meaningful
general throughput gain or a page-tracking reduction. All 177,696 available
committed-memory comparisons are equal; 324 retained metrics are unavailable.
This establishes the measured ordinary-operation gate, not equality of
intra-call peak memory, dirty pages or mainnet latency. The durable source is
the parent lane's [full comparison](../full-comparison/summary.json), with
baseline merged input SHA256 `08c1c9e476711fad0aea29fa17ecba5f9ccc0e50089a27fd03f6c117e7e8a32b`
and candidate `bc2d39e444f4c5af58d835ad66d0fc0bb3883896faa9a1cfc9a5e2601f080ca8`.
