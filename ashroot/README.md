# Ashroot

An optional Rust table, secondary-index and relationship layer above the
[cdk-rsx SDK](https://github.com/Neutrinomic/cdk-rsx/blob/7500a65998c1e8798822a7af94905444d2ae5213/README.md). Applications may continue to use SDK
collections directly. Ashroot adds no dependency or runtime registration to them.

The crate provides private primary tables, automatically maintained ordered,
descending, composite, sparse and unique indexes, and foreign keys with restrict
or bounded cascading deletion, plus `SetNull`. Applications read rows and indexes through
borrowed capabilities; writes go through the database. Separate transient
business services can share a database without receiving its private memory keys.

Each table selects Nyxus, Hylix or hybrid Minima. A database can mix them.
Explicit checked migrations rebuild indexes or move populated tables between
engines; changing an alias alone does not admit incompatible persisted bytes.
See [engine selection and changes](docs/engines.md).

Start with the [authoring guide](docs/authoring.md),
[authoring obligations](docs/convention.md) and runnable
[leaderboard example](examples/leaderboard.rs). Declaration macros are ordinary
Rust conveniences; there is no external schema generator or runtime registry.
Hylix and Minima are optional Cargo features, with neither enabled by default.

Schemas use static `list!` declarations with no fixed table/index arity cap.
Writes include upsert, owned update factories, bounded prefix batches and
atomic-or-trap composition. Lazy primary/index row iterators support ordinary
Rust map/filter/take/fold operations within a borrowed read scope.

Migrations add/remove fields and tables, reorder tables, and change relationships
and indexes in one synchronous upgrade. DTS may span rounds; application-level
continuation messages and background migration state machines are deliberately
excluded. See the [single-upgrade policy](docs/convention.md).

```sh
# From the factory root, using the pinned compiler.
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export CARGO_TARGET_DIR="$PWD/ashroot/tmp/target-local"
export TMPDIR="$PWD/ashroot/tmp/temp-local"
source tools/env.sh
cargo test --manifest-path ashroot/Cargo.toml --all-features --offline --locked
cargo run --manifest-path ashroot/Cargo.toml --example leaderboard --offline --locked
```

The [first-generation qualification](research/2026-11-02-design/100-qualification.md)
records that frozen implementation's checks and measured limits: 46 all-feature native tests,
13 canonical canister images, mixed-engine upgrades and three actual IC cohorts.
That historical matched native screen used 2.43–3.60% more instructions excluding bulk seed
calls, with 57,945 additional prepared Wasm bytes (25,359 executable bytes).
The [expanded implementation qualification](research/2026-11-02-evolution/60-qualification.md)
records that source generation separately. The [current authoring qualification](research/2026-11-02-authoring/qualification.md)
covers the concise domain-owned layout, public generic helpers, policy-capture
regression and diagnostic changes with fresh native/IC/size evidence. The
[upgrade-budget research](research/2026-11-02-evolution/10-ic-upgrade-budget.md)
distinguishes one upgrade's total budget from an ordinary update and DTS slice.

The [second simplification](research/2026-11-03-concise/qualification.md) adds
direct borrowed point reads, concise Wire declarations, generated service reuse
and a tracked [Hylix-only treasury example](examples/treasury/main.rs). It records
fresh native, actual IC, exact protocol and size checks separately from earlier
workloads.

The [core simplification](../research/experiments/2026-11-03-ashroot-core/README.md)
adds key-only presence, bulk domain clearing, streamed migration validation and
inline table validators. Its qualification includes matched before/after IC
workloads and separate Nyxus RRT and Hylix RRts SDK regression controls.

The [structural overhead bench](../bench/ashroot-overhead/README.md) compares
logical operation counts, prepared collection work and independent direct
integrity controls across Nyxus, Hylix and Minima. Its
[qualification](../research/experiments/2026-11-03-ashroot-overhead/qualification.md)
records retained-entry mutation and proven bulk table clearing, with explicit
remaining primitive and control limits.

The [research brief](research/2026-11-02-design/00-brief.md) links the initial
design reviews. The [closed-ownership decision](research/2026-11-02-design/70-closed-ownership.md)
and [initial implementation review](research/2026-11-02-design/80-implementation-review.md)
record first-generation decisions and constraints. Current APIs follow the
[authoring guide](docs/authoring.md) and evolution research, which supersedes the
old arity, migration-graph and reference-staging restrictions. Actual Wasm
lifecycle, migration and cost qualification uses the
[probe and its V3 evolution fixture](../tests/canisters/ashroot-probe/README.md).
An unrun research matrix cell is not a performance claim.
