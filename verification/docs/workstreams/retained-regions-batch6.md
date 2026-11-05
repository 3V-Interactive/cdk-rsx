# Retained-region bounds and sparse projections

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. No product implementation changes.
This extends the [physical-memory handoff](../foundation.md) into actual
`memory/region.rs` safe projections.

## Exact source and arithmetic

The [runner](../../tools/retained_regions.py) stages the entire actual region
module verbatim, appending only a proof child. Actual MemoryError source is also
retained. It does not replace constructors, `get`, `get_mut`, `as_region`, Clone
or Index implementations with a model.

The actual `address_extent` is checked for all u64 base, extent and maximum
values against independent u128 addition/comparison. Overflow, empty endpoints,
exact fits and high addresses are arithmetic claims. They do not dereference
fabricated integer pointers or supply physical ownership.

## Real native objects and sparse windows

The other checks use initialized real native owners: all 256 bits of a 32-byte
array are symbolic, with a separate empty-object client. Safe slice constructors
and unsafe raw constructors receive pointers from those same live owners.
Raw construction's ownership/provenance premises are satisfied by the fixture;
successful numeric checks alone do not establish them for arbitrary pointers.

The private RetainedBounds probe admits `[0,8)` and `[16,24)` windows when its
independent permit bit is true. The caller owns/pins the actual array, including
the rejected hole; the probe is a test authority, not production provider
admission. It neither allocates nor reenters, and keeps no reference into another
domain's controls. Its own Cell counters record exact calls/ranges. All accepted
windows are real initialized byte ranges in that same owned object.

| Check | Scope |
| --- | --- |
| Dense readable construction | Actual safe/raw constructors, exact pointer/extent, and accepted range iff using full native start/end values. |
| Sparse read | Exact accepted/rejected range, callback skipped on structural failure, one exact callback otherwise; cloned and indexed views retain authority. |
| Dense mutable view | Actual safe/raw construction and `get_mut`; exact filled bytes and unchanged every other queried owner byte. |
| Sparse mutation | `as_region` and `get_mut` apply identical sparse authority; filling accepted windows preserves a live shared hole loan and final owner bytes. |
| Index projections | Actual scalar, Range and RangeTo reads/writes preserve sparse policy and exact neighboring-byte frames. |
| Empty regions | Actual safe/raw readable/mutable constructors, empty slices and rejected nonempty/reversed requests. |

Start/end operands range over full native usize domains; physical-byte effects
remain explicitly bounded to these native objects. The source's maximum-slice
length guard is not promoted into an enormous owned-object proof. All operations
retain Kani native-memory/compiler assumptions; this is not a general Rust
provenance/alias theorem, arbitrary physical provider bootstrap or Wasm execution.

Three exact controls falsely admit wrapped address arithmetic, falsely grant a
readable ownership hole, or falsely claim that an accepted fill changes the
excluded hole. Each must reach its named witness and fail only its designated
assertion. Full source-derived assertions, helper protocol checks and covers
remain mandatory.

## Native lifetime controls

The runner separately stages the complete actual Memory trait and actual region
module under the pinned production compiler. A private owned-array Memory fixture
supplies a valid context. Its normal callback executes and checks actual borrowed
bytes and mutation frames before any bad lifetime case is accepted.

Three source-specific compile-fail cases exercise the actual public contracts:
returning a region from the Memory callback, mutating while an `as_region` loan
is still used, and creating overlapping mutable windows while both are live.
The gate requires the exact diagnostic/code and primary file/line; unrelated
compiler/setup failures do not qualify. Compiler path/version/hash, sources,
staged bytes, logs/artifacts and exact factory/SDK status are rechecked.

These are compiler checks and one executed native fixture, not additional
formal Rust lifetime theorems or verification of the fixture as a production
provider. The compiler, sysroot and host execution remain trusted.

## Reproduction and status

```sh
python3 verification/tools/retained_regions.py
python3 -m unittest discover -s verification/tools -p test_retained_regions.py
```

The first frozen run at `e1478c3a` closes all seven formal positive harnesses and
all three exact negative controls. Its native valid-context gate refuses a
standalone staging error: child modules resolve under the memory/ directory,
while the copied source files are at the output root. Explicit paths now bind
those module declarations to the exact staged source files. Trait and region
bodies are unchanged. That first run is not a combined native qualification.

## Qualified checkpoint

The full default replay at factory
`860d2392be2b717c5860accc02b844d1382e205b`, SDK identity above, passes
**seven formal positive harnesses and all twenty required covers** in 12.497
verifier seconds. All three exact semantic controls pass, each with its one
satisfied cover and only its designated false assertion failing. Their verifier
times are 0.056, 0.485 and 0.783 seconds. These are solver costs, not runtime SDK
instruction measurements.

The native valid callback context compiles and executes successfully. All three
compiler controls fail at their exact authored primary locations: the callback
escape lifetime error, shared-loan mutation E0502 and overlapping-loan E0499.
The actual production compiler is Rust 1.101.0-nightly
`7df81381d 2026-10-14`, target `x86_64-unknown-linux-gnu`; its recorded/rechecked
executable SHA-256 is
`e0f499c302dd85756cd712f6da9d122937559c320a3d73af073c4433589204c2`.
No compiler installation or shared tool mutation occurs.

All **58 focused/shared admission tests** pass, including nine new source,
callback inventory, diagnostic and tamper regressions. Documentation checks
pass 1,474 local links in 224 Markdown files; research indexes and the complete
`ee1a0883` baseline diff whitespace check pass. Clean exact checkout, product
inputs, staged files, tool/compiler identities and diagnostic/report checks
close for every phase. The later qualification-note commit retains the actual
prover/compiler source identity above. No production defect was found.

The scalar theorem remains full-domain; byte/capability effects remain the
explicit native owned-object scopes, and compiler rejection is distinct from
formal lifetime verification. Generated verifier output, native binaries and
diagnostic records stay ignored. All authored proof/runner source remains
outside SDK builds, adding no runtime state, checks or layout.
