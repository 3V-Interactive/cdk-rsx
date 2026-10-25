# Page-touch profiling

`cdk-rsx-page-profile` supplies synchronous source labels for a final-Wasm
instrumenter. Both SDKs reexport it as `cdk_rsx::page_profile`. Ordinary builds
leave `page-profile` disabled. Internal hooks expand directly to their original
block before monomorphization; no marker exports, scope metadata or diagnostic
scratch reservation is enabled. The public closure API remains convenient for
application labels.

```rust
use cdk_rsx::page_profile::{declare_scope, scope};
declare_scope!(pub const ADMISSION = 32, "app.admission");

let result = scope(ADMISSION, || engine.send(input));
```

IDs 1–30 belong to shared SDK labels, 31 is reserved, and applications use decimal
IDs 32–63. Zero means unscoped work. The artifact tool rejects conflicting names for one
ID. Enable the SDK's `page-profile` feature and the corresponding Reactor feature
to use its existing synchronous workflow/transport boundaries. Store, Wire,
public endpoint and allocator hooks share the same label map. The feature requires
the page-profile artifact transform: normal final-artifact checks reject an
enabled but untransformed module.

Forward the feature from the application to the SDK and any Reactor dependency:

```toml
[features]
page-profile = ["cdk-rsx/page-profile", "cdk-rsx-reactor/page-profile"]
```

Then add `--page-profile` to the normal `ver1/tools/build-app.py` command. It
selects the feature, prepares retained startup, instruments the final Wasm and
writes a hash-pinned `.pages.json` receipt alongside the ordinary artifacts.
The HRRT plain-heap builder accepts the same option. Both require a fresh install.
The Fourcans runner detects the receipt and saves page snapshots before the
workload, after its primary interval and after the normal publication tail.
For tool-level commands, the raw query schema and validity flags, see
[the artifact profiler reference](../crates/cdk-rsx-wasm/PAGE_PROFILE.md).

A public scope ends when its closure returns. It does not span an await; returning a
future labels only that future's construction, not its later polls. The tool
resets seen sets at each fresh replicated execution, including timer, reply,
reject and cleanup entries. A DTS pause/resume stays in the same execution.
Readout queries are excluded. Persisted aggregates cover successful committed
entries; trap or aborted-attempt state rolls back.

The instrumenter observes whole-Wasm memory instructions and relevant IC memory
copy ranges, so wrappers and unlabelled work remain visible. Heap and stable
memory have separate aligned 4 KiB logical page sets and separate 64 KiB modeled
tracking-region sets. A write also implies access. The deepest active label owns
each first-access/first-dirty event. Inclusive rows attribute that same first event
to each distinct active ancestor; these rows overlap. They are not per-scope
page-use unions. Unscoped is an exclusive owner, not an implicit ancestor.
First-owner attribution is not a savings estimate: removing that section may
simply make later work the first accessor of the same region.

These are logical touches and modeled ownership, not replica fault telemetry.
Repeated scopes sharing an already seen region do not repay its first-touch fee.
Stable PageMap paths can make logical first touch differ from the point where a
tracking fee is charged. Report measured instructions separately from fee
projections; do not infer 64 KiB counts from 4 KiB totals. Tracking fees,
instruction-to-cycle pricing and dirty-copy round scheduling are separate costs.

The diagnostic reserves 2 MiB + 64 KiB of private, 64 KiB-aligned scratch space.
RRT excludes it, its original bootstrap and guard space from the transient heap;
HRRT reserves BSS. This changes diagnostic layout/capacity. The tool excludes its
own accesses and invalidates coverage on scratch overlap, capacity overflow or
scope-stack mismatch. Unsupported imports/operators are rejected. Profiled
artifacts are for fresh installation, with no KEEP/upgrade counter-continuity
guarantee. Their helper instructions, scratch accesses and changed layout can
alter actual instruction budgets and batching; compare them with a matching
uninstrumented control. Native tests, emitted-artifact checks and actual IC
calibration establish different parts of the diagnostic's coverage.

The [IC/PocketIC research](../../research/page-profiling/README.md) records the
current 64 KiB tracking policy and stable-read exception. The
[calibration packet](../../research/page-profiling/calibration-followup/README.md)
contains actual boundary, host-buffer, callback, scope and rollback checks.
The [RRT/HRRT heavy-workload report](../../rrt/research/page-profile-2026-10-19.md)
qualifies both disabled and enabled builds. Enabled profiling raised complete
instructions to 4.35× the HRRT control and 8.64× the RRT control, changing their
scheduling and batch packing. Use these profiles to locate memory-access patterns; judge
performance changes with ordinary builds. Per-entry counts and means accompany
aggregate page totals because the profiler can cause more entries to execute.
