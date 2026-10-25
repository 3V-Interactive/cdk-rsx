# Page-profile source/tool boundary

Ordinary builds contain no markers, scratch reservation or counters. Internal
hooks expand directly to their original block; the public closure API is separate.
This opt-in diagnostic is not a persistence format.

- `cdk_rsx::page_profile::scope(Label, || value)` labels a synchronous closure.
  Returning a future labels its construction only; never keep a scope over await.
- `declare_scope!(pub const NAME = 32, "app.name")` declares a static label.
  IDs are 1–63: SDK 1–30, reserved 31, application 32–63; 0 means unscoped. Identical duplicate
  records may be merged; conflicting names for one ID invalidate transformation.
- Feature `page-profile` enables markers and platform-specific scratch storage.
  The tiny shared crate's feature is `markers`; it does not depend on the SDK.
- Wasm exports `__cdk_rsx_page_profile_enter(i32) -> i32` and
  `__cdk_rsx_page_profile_exit(i32)` are compiler-retained no-op marker bodies.
  The tool replaces them at the same function indices. Enter returns the previous
  depth; exit restores that token. Tool-owned accesses are excluded.
- Custom section `cdk-rsx:page-scopes` consists of UTF-8 `id\tname\n` records.
- Scratch exports `__cdk_rsx_page_profile_scratch_base/len() -> i64` return fixed
  address/length constants. Length is 2 MiB + 64 KiB, aligned to 64 KiB. Section
  `cdk-rsx:page-reservation` is `v1\t2162688\n`. RRT excludes the scratch and a
  surrounding guard from its runtime heap; HRRT reserves diagnostic-only BSS.
  The tool must validate ownership, bounds and non-overlap. Overlap/overflow
  invalidates coverage rather than silently reporting partial data.
- The instrumenter owns snapshots/reset and supported Wasm memory coverage.
  It must include update/timer entry wrappers, callback and cleanup trampolines,
  bulk operations and relevant IC host-memory ranges, including unscoped work.
- A fresh physical execution resets seen sets; a DTS continuation retains them.
  Initialization/startup is excluded; replicated updates/timers/callbacks/cleanup
  are covered. Enabled-but-untransformed artifacts fail
  the final tool's check, rather than running as though markers measured work.
  Query readout returns previous committed aggregates without counting itself.
  Trap/aborted-attempt counters roll back: persisted totals cover successful
  committed entries, not all attempted execution.
- Heap and stable memory have independent aligned 4 KiB logical page sets and
  independent 64 KiB modeled tracking-region sets. Write implies access.
  Deepest active scope owns each first access/dirty; these owner rows add to the
  whole. Inclusive rows attribute those same first events to each distinct active
  ancestor. They overlap and must not be added across rows; they are not per-scope
  page-use unions. Label zero is exclusive unscoped work, not an implicit ancestor.
- Logical touches and modeled fees are distinct from observed IC instruction
  charges, especially stable PageMap reads. Do not derive 64 KiB sets from 4 KiB
  totals, or claim each scope entry repays an already seen region's first-touch.

The internal block macro preserves outer return, question-mark and loop control
flow in both modes. Its RAII token must not cross await. Profiled artifacts use
fresh installation; retained scratch is not an upgrade-continuous counter store.
