# A Persistence Store for Modular Rust Canisters

The canonical whitepaper is **[Store architecture, implementation and qualification](ver1/design/kernel.md)**.
The public Rust type is `Store`; “kernel” describes the underlying machinery.

The separate [working-set placement whitepaper](memorywhitepaper.md) explores
absolute 64 KiB regions and affinity across collections. It is a research
proposal, not the implemented allocator contract described here. The isolated
[closed static-root experiment](research/experiments/2026-10-20-minimal-runtime/README.md)
implements a direct native module/arena alternative with identical-artifact KEEP
and explicit lifetime/upgrade omissions; it is not the selected Store contract.

The selected next runtime path builds on that direct typed model. Its new
[`srrt-arena` foundation](research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-arena/README.md)
uses explicit retained allocator types while Global stays transient, with a
recursive data whitelist. Native safety checks pass; different-binary ABI,
module/lifecycle integration and actual IC qualification remain separate gates.

One marked actor root owns composable module memory across retained Wasm and
stable64 storage. Opaque child handles carry persistent ownership. Transient
services and shared dependencies bind separately at startup; scoped views let a
module use its memory without knowing its path from the root. Roots contain
attachments, construction/upgrade composition and dependency wiring. Domain
methods belong to modules.

Applications use cdk-rsx on wasm64. The controlled main-memory profile has a
6-GiB address limit, with stable64 storage in the separate stable address space.
Bounded retained windows respect Rust's per-slice limits. A saved retained image
identifies its ABI and geometry; incompatible images are rejected before startup
resets runtime memory. Native builds serve tests and tools.

Generated lifecycle hooks validate the saved root contract, run the compiled
typed upgrade inside IC installation, then rebuild transient services before
ordinary updates resume. The IC supplies execution rollback and deterministic
time slicing within its finite installation budget. Only the attached persistent
graph survives; arbitrary Rust pointers and service instances are not durable.
Normal conversions retain source collections until cutover and cleanup.

`cdk-rsx-store` owns memory, identities, access and lifetimes.
`cdk-rsx-collections` and independent crates implement structures through the same
public author interface. Allocation groups, resource-private pools and bounded
reads let each structure choose its layout. The
[direct retained family](ver1/docs/retained.md) adds native Map, HashMap and Vec
beside explicit stable fields in the same module. Native values use compiled,
pointer-free ABIs. Height-grouped Map pools, tiled HashMap/Vec access and a bounded
coherent control cache reduce work without changing rooted ownership.

Public actor interfaces use Candid; controlled peer messages, Reactor transport
and Rechain payloads use the shared `cdk-rsx-wire` codec through
`cdk_rsx::wire`. Store's object codecs and native ABIs remain separate persistence
contracts. The [Wire guide](ver1/docs/wire.md) describes raw endpoints, private
lifecycle decoders and the checked public/raw export inventory. Old queued Candid
formats are rejected; no compatibility reader is retained.

Performance comparisons distinguish complete generated-endpoint instructions,
body/inner profiling counters and cycle debits. The
[measurement guide](bench/measurement.md) defines their boundaries; no storage
backend is a universal winner. The [wasm64-only change](research/2026-10-18-wasm64-only.md)
removes the temporary target option. The preceding
[integration review](research/2026-10-18-housekeeping.md) corrected cached-read
diagnostics and updated the retained access and measurement contracts. It adds no normal-call
checks or compatibility paths. [Verification](ver1/docs/verification.md) records
executed checks and remaining limits; dated reports preserve exact workloads and
source/artifact receipts.

Start with [application conventions](convention.md),
[composition goals](ver1/design/memory-layout-and-goals.md),
[root setup and upgrades](ver1/design/kernel.md#43-upgrade-sequence),
[saved contract checks](ver1/design/kernel.md#44-persisted-root-signature-and-upgrade-rejection),
and the [collection guide](ver1/docs/collections.md).
[Research](research/README.md) preserves historical designs and rejected
experiments; [benchmark documentation](bench/README.md) identifies current
measurement coverage. Internal prototype formats remain replaceable, with no
compatibility adapters for abandoned iterations.
