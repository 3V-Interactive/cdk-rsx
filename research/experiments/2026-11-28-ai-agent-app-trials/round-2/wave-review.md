# What to carry forward from the first two app waves

Both rounds passed all six installed app slices. The forum, maintenance desk,
and archive exercised generated V1 clients against live V2 replies with present
extensions. The second round used returning agents and seeded dependency caches.
Those runs verify behavior and identify authoring friction. A fresh-agent
comparison can test how much guidance helps on a first encounter.
[Wave 1 findings](../app-trials.md#wave-1-results) · [Round 2 results](overview.md)

## Fixes already in this branch

| Finding | Implemented response |
| --- | --- |
| An offline build could fail at either application or SDK metadata. | The builder reports the appropriate locked fetch command. The build guide shows how to prepare both manifests. |
| Retained enums, named child slots, and Ashroot declarations caused compile retries. | The Store guide links a compiled tagged enum. Quickstart uses `module_memory!` for named slots. Ashroot reports the expected `table!` field order. |
| Evolving DTOs, named payload codecs, and Rust allocation limits were easy to misread. | The Wire guides show `Fixed<T>`, `createPayloadCodec`, the actual encode/decode budget, and how to assert fields of generated JavaScript records. |
| Equal-length source prefixes could change the order of remaps and cause KEEP rejection. | The builder orders ties deterministically. A populated forum upgrade passed with distinct Python hash seeds at the same physical paths. |
| Registry packaging stopped on internal manifests and build inputs. | Local external rehearsals verified 23 Quickstart crates and 27 for mixed Ashroot, then ran both apps on PocketIC. |

[Rehearsal and replay](../release-replay/packaged-quickstart.md) ·
[Authoring and package follow-up](follow-up.md)

## IC Wire in new apps

Use IC Wire 0.34.0 for public endpoints and peer calls. Use Tripwire for the
explicit field-ingest performance experiment in the portfolio with an IC Wire
baseline and equivalent work. [Wire guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) ·
[Tripwire experiment](../app-trials.md#application-portfolio)

The active dependency graph pins one registry `ic-wire` package and its
matching derive at 0.34.0. The SDK adapter supplies the endpoint framing,
interface tooling, and generated client integration. In a handwritten
evolving DTO, an app can declare `ic-wire = "=0.34.0"` and use
`#[derive(ic_wire::Wire)]`. In an SDK-only app the alternative attribute
`#[wire(crate = "::cdk_rsx::wire::upstream")]` gives the upstream derive a
compile-time Rust path to that same package. The SDK supplies the path on
its generated method tuples. [Evolution guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md#declare-evolving-types-in-v1) ·
[SDK lockfile](../../../../cdk-rsx/Cargo.lock)

At base `db2ce5ce9775d3361882d57b47859d5fde8aca49`, native standalone
probes compiled both forms. A checkout consumer compiled a typed
`#[evolve]` request and `evolve_reply` using the direct derive, encoded the
same bytes as the reexported form, and let the older DTO skip a present
tag. A consumer against the local release archives also encoded and
decoded identical bytes in both forms with a nested `Fixed<Option<u64>>`.
Removing the path override from the SDK-only variant reproduced
`E0433` for `::ic_wire`; a local `use` alias reproduced it. Cargo resolved
one codec and one derive package when the app declared the direct edge.
This check covers dependency resolution and native DTO compatibility.

## Next work

1. **Make the marketplace the workflow reference.** Use the maintained
   Heavy16 ledger and Takt registration patterns. Record completion in the
   Sales owner so paid orders survive Takt result expiry. Exercise execution
   ID zero, a ledger debit followed by an unusable response, and
   reconciliation with the original authenticated receipt. Assert one
   effect and one attempt independently. Check pending KEEP refusal,
   drained KEEP, and the order query after expiry. Link the smallest
   working path from Takt authoring. [Marketplace](xx3-marketplace.md) ·
   [Takt guide](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md) ·
   [Heavy16 ledger](../../../../benches/rrt/canister/src/ledger/memory/v1.rs)
2. **Strengthen the existing app acceptance cases.** Freeze the forum's
   reply-ID and next-counter rules with board memory and exercise actual
   method request limits. Keep the three V1/V2 installed client replays
   with the original descriptors and runtime files. Extend the DAO to
   verify a certified tip when it exposes one. Use the Hylix fixture's
   rejected upgrade and rollback cases when changing the archive's
   provider or record representation. [App-specific follow-up](follow-up.md#how-the-trial-apps-follow-the-conventions)
3. **Continue with apps 7–12.** This cohort covers sealed procurement,
   signed releases, timers, Nyxus graph, a frozen Minima index, and
   resumable graph traversal. Give fresh agents a pinned starting point
   and one day-two feature change. Record whether each recipe came from
   the owning convention, maintained canister, or the site and films.
   Use matched inputs if comparing checkout-only guidance with
   site-assisted guidance. [App portfolio and trial method](../app-trials.md#application-portfolio)
4. **Qualify the next release scope explicitly.** Before publishing the
   workflow libraries, reuse the package rehearsal for Reactor, Takt, and
   Rechain. Their workspace dependencies still include path-only edges.
   Verify the Rechain certification dependency with a resolved external
   consumer. If release builds are expected to KEEP across workspace
   locations or packaged and checkout sources, exercise that pair
   separately. Compiler identity currently hashes the full ordered Rust
   flags, including physical remap roots. [Workspace manifest](../../../../cdk-rsx/Cargo.toml) ·
   [Compiler identity](../../../../cdk-rsx/crates/cdk-rsx-memory-abi/build.rs) ·
   [Compatibility qualification](../../../../docs/compatibility.md)
