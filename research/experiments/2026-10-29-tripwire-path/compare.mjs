// Recompute report summaries from preserved result JSON, without building/running.
import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const load = async path => JSON.parse(await readFile(path, 'utf8'));
const [zero, fast, storage] = await Promise.all(['run1', 'uninit1', 'storage1'].map(name => load(join(here, 'evidence/results', name, 'result.json'))));
const preservation = await load(join(here, 'evidence/preservation.json'));
const sizes = [0, 32, 128, 512, 4096, 32768, 262144, 1048576];
const storageSizes = [32, 4096, 32768, 262144, 1048576];
const pick = (run, profile, size, codec) => run.cohorts.find(row => row.profile === profile && row.bodyBytes === size && row.codec === codec);
const stats = row => Object.fromEntries(Object.entries(row).filter(([key]) => !['firstRecorded', 'firstInsert'].includes(key)));
const percent = (candidate, baseline) => (Number(candidate) / Number(baseline) - 1) * 100;
const delta = value => `${value >= 0 ? '+' : ''}${value.toFixed(2)}%`;
const number = value => Number(value).toLocaleString('en-US', {maximumFractionDigits: 0});
const exact = value => Number(value).toLocaleString('en-US', {maximumFractionDigits: 6});
const table = (head, rows) => [head, head.map((_, index) => index ? '---:' : '---'), ...rows].map(row => `| ${row.join(' | ')} |`).join('\n');
const full = sizes.map(size => {
  const wire = pick(zero, 'compute', size, 'wire');
  const baseline = pick(zero, 'compute', size, 'tripwire');
  const candidate = pick(fast, 'compute', size, 'tripwire');
  return {bodyBytes: size, wire: stats(wire), zeroedTripwire: stats(baseline), fastTripwire: stats(candidate),
    zeroedChangeVsWirePercent: percent(baseline.instructions.mean, wire.instructions.mean),
    fastChangeVsWirePercent: percent(candidate.instructions.mean, wire.instructions.mean),
    fastChangeVsZeroedPercent: percent(candidate.instructions.mean, baseline.instructions.mean)};
});
const selective = sizes.map(size => ({bodyBytes: size, profiles: Object.fromEntries(['reject', 'prefix16'].map(profile => {
  const wire = pick(fast, profile, size, 'wire');
  const tripwire = pick(fast, profile, size, 'tripwire');
  return [profile, {wire: stats(wire), tripwire: stats(tripwire), changeVsWirePercent: percent(tripwire.instructions.mean, wire.instructions.mean)}];
}))}));
const stored = Object.fromEntries(['nyxus', 'hylix'].map(engine => [engine, storageSizes.map(size => {
  const wire = storage.cohorts.find(row => row.engine === engine && row.size === size && row.codec === 'wire');
  const tripwire = storage.cohorts.find(row => row.engine === engine && row.size === size && row.codec === 'tripwire');
  return {bodyBytes: size, wire, tripwire,
    firstInsertChangeVsWirePercent: percent(tripwire.firstInsert.instructions, wire.firstInsert.instructions),
    replacementChangeVsWirePercent: percent(tripwire.replacements.instructions.mean, wire.replacements.instructions.mean)};
})]));
const artifacts = [['zeroed-compute', zero.artifacts], ['fast-compute', fast.artifacts], ['storage', storage.images]].flatMap(([cohort, images]) => Object.entries(images).map(([codec, image]) => ({
  cohort, codec, sdkRevision: preservation.sdk[cohort === 'zeroed-compute' ? 'run1' : cohort === 'fast-compute' ? 'uninit1' : 'storage1'], ...image,
})));
const comparison = {format: 'tripwire-path-comparison-v1', status: 'PASS', sdkRevisions: preservation.sdk,
  serverSha256: zero.serverSha256,
  measuredComputeUpdates: zero.rows.length + fast.rows.length, excludedComputeStartupUpdates: zero.warmupPhysicalUpdates + fast.warmupPhysicalUpdates,
  measuredStorageUploads: storage.measuredUploads, storageFirstInserts: storage.firstInserts, storageReplacements: storage.replacements,
  excludedStorageStartupUploads: storage.excludedStartupUploads, storageLifecycleChecks: storage.lifecycle.length,
  controlProof: preservation.controlProof, fullCopyCompute: full, supplementarySelectiveAccess: selective,
  storage: stored, artifacts,
  completeComputeCohorts: {zeroed: zero.cohorts, fast: fast.cohorts},
  storageLifecycle: storage.lifecycle,
  scope: 'Whole replicated calls. Page fees are already included; subtracting recorded heap fees is not a CPU-only measurement. Exact rational totals/min/max retained. No RRT, throughput or cross-SDK KEEP claim.'};
assert.equal(comparison.measuredComputeUpdates, 768);
assert.equal(comparison.measuredStorageUploads, 180);
assert.equal(comparison.storageLifecycleChecks, 12);
await writeFile(join(here, 'comparison.json'), JSON.stringify(comparison, null, 2) + '\n');

const fullTable = table(['Body bytes', 'Wire', 'Zeroed Tripwire', 'Δ vs Wire', 'Fast Tripwire', 'Δ vs Wire'], full.map(row => [number(row.bodyBytes), number(row.wire.instructions.mean), number(row.zeroedTripwire.instructions.mean), delta(row.zeroedChangeVsWirePercent), number(row.fastTripwire.instructions.mean), delta(row.fastChangeVsWirePercent)]));
const selectedTable = table(['Body bytes', 'Reject: Wire', 'Reject: Tripwire', 'Δ vs Wire', 'Prefix16: Wire', 'Prefix16: Tripwire', 'Δ vs Wire'], selective.map(row => [number(row.bodyBytes), number(row.profiles.reject.wire.instructions.mean), number(row.profiles.reject.tripwire.instructions.mean), delta(row.profiles.reject.changeVsWirePercent), number(row.profiles.prefix16.wire.instructions.mean), number(row.profiles.prefix16.tripwire.instructions.mean), delta(row.profiles.prefix16.changeVsWirePercent)]));
const storageTable = engine => table(['Body bytes', 'First: Wire', 'First: Tripwire', 'Δ vs Wire', 'Replace: Wire', 'Replace: Tripwire', 'Δ vs Wire'], stored[engine].map(row => [number(row.bodyBytes), number(row.wire.firstInsert.instructions), number(row.tripwire.firstInsert.instructions), delta(row.firstInsertChangeVsWirePercent), number(row.wire.replacements.instructions.mean), number(row.tripwire.replacements.instructions.mean), delta(row.replacementChangeVsWirePercent)]));
const heapTable = table(['Body bytes', 'Compute Wire heap fees', 'Compute Tripwire heap fees'], full.map(row => [number(row.bodyBytes), number(row.wire.heapPageFees.mean), number(row.fastTripwire.heapPageFees.mean)]));
const sizeTable = table(['Image', 'Measured SDK', 'Raw Wasm bytes', 'Prepared Wasm bytes'], artifacts.map(row => [`${row.cohort} / ${row.codec}`, `\`${row.sdkRevision.slice(0, 7)}\``, number(row.rawWasm.bytes), number(row.preparedWasm.bytes)]));
const large = full.at(-1), nyxus = stored.nyxus.at(-1), hylix = stored.hylix.at(-1);
const report = `# Tripwire input preparation and final-storage paths

**All 768 compute calls and 180 storage uploads passed.** For the 1 MiB full-copy compute profile, mean complete instructions fell from ${exact(large.wire.instructions.mean)} for published IC Wire 0.7.21 to ${exact(large.zeroedTripwire.instructions.mean)} for zero-initializing Tripwire and ${exact(large.fastTripwire.instructions.mean)} for direct initialization: reductions of ${(-large.zeroedChangeVsWirePercent).toFixed(2)}% and ${(-large.fastChangeVsWirePercent).toFixed(2)}% versus Wire.

The full-copy compute profile prepares every body byte, then returns length and first/middle/last bytes through the same consumer. It performs no FNV, full-body application scan or storage. Native tests separately check every copied byte and source range. These results isolate input preparation plus a small consumer; they do not establish a general application, RRT or throughput improvement.

## Full-copy compute

Eight recorded updates per size/codec. Totals include normal entry, argument handling, allocation, copying, selected work, reply, cleanup and recorded page charges. Means below are rounded to the nearest instruction; exact totals, rational means and min/max are in [comparison.json](../experiments/2026-10-29-tripwire-path/comparison.json). Negative Δ means fewer instructions than Wire. All eight calls, including the first, remain included.

${fullTable}

The zeroed cohort used SDK \`392ad8626d4167fec3d5c0eef7b8b658300174a1\`; the fast cohort used \`78fa70be4f30663a993804c944f2c03675e966b9\`. Fast Tripwire copies the IC field directly into reserved final capacity, verifies the initialized span's exact pointer and length, and publishes Vec length only afterward. Custom sources retain a safe zero-initializing default. The public schema and selected work did not change.

Removing the explicit zeroing pass reduced the 1 MiB Tripwire total by ${number(Number(large.zeroedTripwire.instructions.mean) - Number(large.fastTripwire.instructions.mean))} instructions (${(-large.fastChangeVsZeroedPercent).toFixed(2)}%). Its heap-page charge stayed at 2,880,000. The rebuilt Wire raw/prepared images are byte-identical across cohorts, and **all 192 Wire samples** have identical input/reply bytes and hashes, instructions, cycle debits and heap-page charges. Small full-copy cases remain close: at 32 bytes fast Tripwire costs ${full[1].fastChangeVsWirePercent.toFixed(2)}% more than Wire.

### Included heap-page instructions

These charges are already inside the complete totals above; do not add them again. They describe metered heap regions, not allocated buffer bytes.

${heapTable}

Subtracting the recorded heap subtotal does not produce a pure CPU measurement: API, allocation, reply and other charged work remain.

## Supplementary rejection and prefix access

These operations intentionally leave most or all payload unread in Tripwire. They are separate from full-copy compute. Reject uses user zero; prefix16 inspects only min(length,16) bytes. Both Tripwire profiles are unchanged sample-for-sample across the zeroed and fast cohorts (128 matched calls). Header-only paths retain 160,000 heap-page instructions.

${selectedTable}

## Final-storage uploads

Storage used SDK \`fe0bd48d72c939c81a5babd545b6d72027561d87\`, which also contains the later lazy slicing helper. That revision is not the measured compute candidate. Each image owns private Nyxus and Hylix children beneath the same Store root. Every upload's complete stored bytes were verified afterward by bounded queries outside its trace window.

First insert means the target ID is absent, with one observation per codec/engine/size. Allocator, provider and codec history may already be warm. Replacement columns average eight varied uploads at that ID, including disposal of the displaced owner. The two first/replacement populations are never pooled. Two startup uploads are excluded.

### Nyxus

Tripwire selects Nyxus for the final field allocation and adopts it with \`nyxus::Vec::from_std\`, without a second payload copy. Wire first owns decoded transient bytes and moves their contents into a new retained vector. Both use normal owner insertion and replacement.

${storageTable('nyxus')}

At 1 MiB the replacement mean improves by ${(-nyxus.replacementChangeVsWirePercent).toFixed(2)}%. Included heap-page instructions average ${number(nyxus.wire.replacements.heapPageFees.mean)} for Wire and ${number(nyxus.tripwire.replacements.heapPageFees.mean)} for Tripwire.

### Hylix

Both codecs use the same \`Blob::from_reader\` constructor and reusable 4 KiB scratch. Wire fills it from its decoded body; Tripwire copies selected IC argument chunks into it. Stable writes and the engine's existing bounded heap cache are included. This is streaming into stable memory, not a direct IC-argument-to-stable-pointer transfer.

${storageTable('hylix')}

At 1 MiB the replacement mean improves by ${(-hylix.replacementChangeVsWirePercent).toFixed(2)}%. The 32-byte replacement is a small regression: +${stored.hylix[0].replacementChangeVsWirePercent.toFixed(5)}%. At 1 MiB, the recorded heap-page subtotals average ${number(hylix.wire.replacements.heapPageFees.mean)} and ${number(hylix.tripwire.replacements.heapPageFees.mean)}. **Stable-memory charges are not all represented by \`page_access_instructions\`.** Complete instruction totals include them; neither the heap subtotal nor total-minus-heap should be labelled CPU-only or all memory fees.

All 180 uploads passed complete readback. Twelve additional checks passed: same-artifact KEEP, a real replacement followed by a post-Store-frame trap with old bytes preserved, and business rejection preserving the old owner, for each codec/engine. These support the exact candidate's storage/lifecycle behavior; they are not cross-revision KEEP or RRT qualification.

## Artifact sizes and provenance

Uncompressed full images; no empty control is used here, so these are not isolated codec-code-size estimates. Prepared metadata differences also contribute.

${sizeTable}

The measured server is PocketIC 16.1.0, SHA-256 \`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6\`; compiler/settings are pinned in the canonical receipts. Compute excludes four physical startup updates across its two cohorts; storage excludes two. Servers were shut down and owned temporary directories removed. Current SDK changes do not inherit these measurements.

The baseline's 19 actual host pins are preserved from its verified snapshot, including its original zeroing descriptions. The fast cohort has its own 19-pin closure. Storage's 17-pin actual host closure includes the null-prototype record fix and expanded source pins made after canonical guest archives froze, before its first run. Guest images did not change. Both the older archived host sources and actual run sources are retained without rewriting metadata.

[Reproduction, native-check scope and preserved evidence](../experiments/2026-10-29-tripwire-path/README.md), [exact machine comparison](../experiments/2026-10-29-tripwire-path/comparison.json), [compute runtime audit](../experiments/2026-10-29-tripwire-path/review/runtime-review.md), [storage runtime audit](../experiments/2026-10-29-tripwire-path/review/storage-runtime-review.md), [API/ownership review](../experiments/2026-10-29-tripwire-path/review/code-review.md), and [IC memory-boundary review](../experiments/2026-10-29-tripwire-path/review/ic-review.md).
`;
await writeFile(resolve(here, '../../benchmarks/bench-2026-10-29-tripwire-path.md'), report);
console.log(`Generated comparison and report: ${full.length} full-copy rows, ${selective.length} selective rows, ${storageSizes.length} rows per storage engine.`);
