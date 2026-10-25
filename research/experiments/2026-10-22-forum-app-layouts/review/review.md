# Independent forum publication review

**PASS — no outstanding must-fix findings.** The frozen staging tree is ready
for the parent's explicit file copy and publication. This review changed only
files in `publication-review/`; it ran no builds, PocketIC calls or experiments
and touched no targets, locks, viewers or SDK source.

Freeze identity:

- Root `SHA256SUMS`: `41860110944eb7ddcc1c7b46b0135fded596318b40856eabc3db5acc62da7205`
- `publication-files.json`: `306ea228f3655b58a15f51a5eface1d5ecc01061905ca27ed6e29bbb0cca7d97`
- `copy-plan.json`: `63d7a5a0872966b88afcc542e3f14016bb4687a8f5614f86669b48e34192db52`
- Benchmark report: `a1bf8d79c8505608e11728b56d4f40539bfca2f2d4ee3264a2f0dc19b7c5cd96`
- Experiment README: `62c72ca8dd4df1f7927c09ee0564b90bf8324b07a8676b3e6f12cb1f32d9916c`

The portable verifier passed independently: 27 artifacts, 20,830 execution rows,
804 complete-cost/normalized-fee audits and 609 exact digest comparisons. My
separate checks validated all nine report tables (230 numeric cost cells), all
25 copy-plan files, 13 relative links, and 12,277 canonical source entries by
exact path, size and hash. The staged manifest totals 5,982,511 bytes; the copy
set excludes the staging generator, SDK trees, Wasm binaries, targets and raw
traces. Frozen input hashes and machine results are in
[independent-publication.json](independent-publication.json).

The separate raw finalist check validates all 29 full-API response digests,
heavy work/windows, final counters and population identity against the recorded
64-call baseline. The baseline and selected full-API `api.rs` are byte-identical
(`cf595b3f…`, 4,423 bytes). The selected app source is `561f3213…`, Wasm
`8d39b6d5…`; all finalists share the same 426 SDK inputs and pinned server
`2e1dae35…`, Node v24.11.1 and @dfinity/pic 0.16.1. The source/host capsules and
canonical manifests preserve exact identities rather than relying on the
current checkout. See [independent-finalists.json](independent-finalists.json).

Conclusions and boundaries checked:

- The exact candidate has 26 lower instruction means, two ties and one
  regression: category creation +0.6208%. Discussion is 10.806858M→7.131901M;
  content audit is 155.018884M→116.828708M. The report preserves that regression,
  the rejected split/lazy choices and all four early cold-layout heavy regressions.
- The exact counts4/Bloom pair shares the relaxed append-only API. Unlike and
  `liked_by_me` are explicitly removed. Balanced add is
  1,035,090.21875/1,035,168.03125 instructions; Bloom is not credited with a
  balanced instruction win. Its four suppressed first admissions out of 300,000,
  worse growth error and independent accepted-command model remain explicit.
- The final hot64 supplement is separate: Bloom improves add by 12.0994% and
  retry by 8.5596% relative to counts4. All 64 admissions/retries pass in that
  supplement. Grown heap is 114.6875→100.3125 MiB for the full API and 93.3125 MiB
  for Bloom; these are capacity/high-water observations, not live allocation.
- Discussion instructions and heap fees use the same interaction denominator:
  baseline/exact heap fees are 10.2175M/6.6025M per five-call interaction. Public
  call means are separate. The six-call analytics denominator is likewise
  explicit. Complete instructions include fees; body counters and heap fees
  overlap and are not added or subtracted as universal overhead. Cycle debit
  and local RPC latency retain their own units.
- Authoritative query/mixed dirty-page fields are null, and unavailable separate
  stable fees remain null. Unchanged original finalist/historical reports retain
  raw zero fields only under explicitly labelled provenance roles.
- Final64, dashboard32 and heavy16 counts are verified; exploratory16 and the
  new analytics contracts remain separate. Cold A/B isolates metadata and B/C
  isolates the body engine. The historical Rust/Motoko comparison preserves the
  tracked CSV by hash and discloses compiler, codec, layout, dates and heap-upgrade
  differences. No storage-engine-only cause or no-op subtraction is claimed.
- KEEP evidence covers same-code restore, sampled large-state checks and the
  populated hot-post overflow/retry checks. The reply probe finalizes its Store
  frame before trapping; the like probe traps inside its scope after the
  ordinary like succeeds. Host assertions check the stated counters, rows,
  indexes, body/membership and retry effects. This is not a
  schema-conversion, exhaustive large-state or broader SDK/RRT proof. Failed
  provenance/compiler attempts and their source-byte limitations remain visible.

The initial query-dirty ambiguity was corrected before this freeze. No further
measurement is required for the publication's stated scope. Any subsequent
change to the staged files invalidates this freeze identity and needs a review
delta.
