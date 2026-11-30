# Support operations dashboard

Astra 6.2 Max used the packaged creation skill, typed-root examples, and the
Minima engine and collections guides. The prototype has member-only Billing,
Fulfillment, and Technical queues, retry-safe intake, six hourly windows,
and rollups over up to four compatible sealed windows. Nyxus owns the private
index and Minima stores DDSketch counters and HLL registers. The lock selected
72 registry packages, including 26 SDK archives. The agent checked 2,260
staged file hashes. Source and the runnable demo stay in `playground/xx13-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

The original and cold README builds both passed on fresh local PocketIC.
The final runner accepted 18,810 observations, made 25 exact-host
comparisons, and checked 38 expected refusals. Across 5,068 Billing tickets,
DDSketch p95 was 2,809.77 seconds against exact 2,758, a 1.88% error within
the configured 2%. HLL estimated 1,640.98 requesters against exact 1,670,
a 1.74% error within the trial's 4.875% bound. A two-window merge matched
direct ingestion of the same 1,620 observations. Full windows, incompatible
merges, access, retirement, and frame bounds were also checked. The lane
covers this seeded fresh-install population. KEEP and performance were
outside the exercise.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `9285bbda4a0f2dfa06e0cafe6d43226d89b7e32681416447fd75d466f4505024` |
| Original prepared wasm64 | `490913992580278154fc58a94dd4b98ee4283057940c56ebb7d98666c20c21c6` |
| README replay prepared wasm64 | `e5fbf050a1217406fa2467e70de767ba53db65d8e1d8c052ffd9eda0aa0322eb` |
| Generated TypeScript client in both builds | `beb9a74dd8bac28c375880b84385f1a869dc9883410ad7a742a3f0767d59893d` |

## Authoring findings

- The packaged Minima README lists `DDSketch::new(config)`. The actual
  constructor takes `storage` before `config`. A focused compile probe
  reproduced E0061 for the one-argument call and accepted the two-argument
  form. Correct the existing table row. The local app used the correct
  signature in its first build. [Minima README](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/README.md#paper-collections) · [Constructor definition](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/ddsketch.rs#L57)
- The new Cargo paths in the cold README run changed the wasm64 compiler
  policy and prepared image. The client bytes matched, and each fresh
  install verified its own receipts. This reproduced the documented
  build-path behavior without testing upgrade compatibility.
