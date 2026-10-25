# Bounded embedded immutable payload experiment

This experiment replaces private payload `Cell<D>`/`Cell<E>` fields with the
SDK's immutable `ValueSlot<D, 384>` and `ValueSlot<E, 64>`. Node, execution,
request and branch-result record identities remain ordinary Cells. Graph
ordering, timeout/recovery rules, callback addresses and admission bounds are
unchanged. This is a representation experiment, not a new workflow contract.

Motoko's execution machinery refers to immutable application objects; its records
do not imply copies of a fixed Rust native slot at every occurrence.
The previous Rust representation allocates a separate resource and owning edge
for every newly returned payload, even when its fixed native slot is tiny. The
corrected fine instruction profile shows substantial allocation, ownership and
reclamation work; no claim attributes all of that work to payload Cells. The
hypothesis here is that copying small native payload slots into already owned
records removes enough resource lifecycle work to offset larger record heads.

The thresholds are a generic engine policy. Measured native slots for the real
Fourcans workflows are 264–320 bytes; Chat Send is 256 bytes and its Error is
40 bytes. Dynamic fields inside those slots retain their exact owning references.
Values above the threshold use the existing Cell path with its full
1,048,512-byte native slot allocation limit. This supersedes the earlier direct
slot draft's unresolved exclusion of very large fixed-inline types. Every
persisted occurrence remains an owning alias; no local lifetime or immediate
freeing rule is introduced.

The engine uses scoped `memory.service(&slot).get()` reads and creates fresh slots
through `memory.create`. Saved control-only transitions copy admitted immutable
slots without lifting or lowering. Typed migration lifts source values and
constructs new target slots; it does not reinterpret the old layout. There is no
adapter for the abandoned prototype layout.

## Native correctness evidence

The mechanical adoption passed 54 native Takt tests on the original SDK wrapper
and again on the final static wrapper at `28d45999`, with no warnings.
The suite includes the four source parity repairs at `89e40564`; the later public
error and late-mailbox fixes are deliberately absent from both native screen
variants. Parent integration holds those fixes for the final combined build.

Two new tests cover 1 KiB Data and 128-byte Error fallback values, immutable
admission input, reopen/recovery, original wait deadlines, success/failure,
bounded expiry and reclamation back to the initial resource count. A real
1,000,000-byte Data/Error memory contract is instantiated and reopened without
putting a megabyte value on the test thread's stack. The SDK separately tests
value operations at its exact maximum allocation bound and alias lifetimes.

The original wrapper carried a runtime tag and a zero-length alignment marker.
Review found that an otherwise accepted huge-alignment fallback slot could
enlarge the wrapper beyond the allocation bound. The SDK follow-up removes that
marker and selects inline/fallback at compile time, including only the reachable
reference graph. The SDK owner reports 869 passing tests in 122 groups on that
exact source. Our independent Takt target passed its 54 tests on the final wrapper.

## Matched native cost screen

`experiments/embedded-payload-screen` is a standalone host-only harness. Both
variants have the same four-fix Takt source, SDK owning-reference proofs,
settings, workflow and outcome checks. Each command uses an ordinary Actor
update, including its existing bounded reclamation prepass. The screen covers
8-byte, representative dynamic-owning, and 1 KiB fallback slots with control and
local transitions. Retained snapshots must preserve the original input and exact
terminal output. All results then expire and bounded reclamation must return the
live resource count to its initial value.

The screen records host elapsed time, committed resource/block/private-slot
counts, allocated bytes, whole pool reservation, logical and physical backing
bytes, and explicit post-expiry reclamation work. These are not IC instruction
counts, total allocation-event counters, or Motoko throughput. Allocated and pool
bytes overlap; physical backing can remain reserved after resources are retired.
Actual IC qualification and matching application measurements remain required.

## Screen result, 18 October 2026

The [receipt](qualification/takt-embedded-payloads/receipt.json) pins control
`08596b1f`, candidate `c4315e47`, identical harness/lock hashes, compiler and
binary hashes. All 84 raw trials pass. The representative payload uses 96 bytes,
which exceeds Native ByteSlot's 32-byte inline extent and therefore exercises a
real owned child resource. Each trial completes 256 executions with 32 transitions
and 8,960 ordinary command scopes. Both variants retain 256 exact terminal results
before expiry. Median host work time over seven trials is:

|Data slot|Mode|Cell baseline ms|Embedded ms|Change|
|---|---|---:|---:|---:|
|8 bytes|Control|102.92|41.53|−59.6%|
|8 bytes|Local|106.73|41.88|−60.8%|
|304 bytes, external child|Control|178.94|112.19|−37.3%|
|304 bytes, external child|Local|186.24|117.46|−36.9%|
|1KiB fallback|Control|108.84|111.21|+2.2%|
|1KiB fallback|Local|111.92|116.63|+4.2%|

The following committed counters are the same in both modes. Resource counts
are ACTIVE resources; RETIRED resources are reported separately below. These
are not cumulative allocation counts.

|Data slot|Store resources before expiry|Allocated blocks|Allocated bytes|Backing bytes|
|---|---:|---:|---:|---:|
|8 bytes|1055→543|3216→1671|1,510,912→1,379,584|2,376,704→2,376,704|
|304 bytes, external child|1568→1055|4252→3218|2,036,480→1,904,640|2,376,704→2,376,704|
|1KiB fallback|1055→1055|3216→3216|2,430,208→2,823,424|3,425,280→3,425,280|

Retired resources at this observation are 1→0 for tiny Data and 1→1 for the other
two shapes. Private slots and pool reservation are zero for these Cell/Map heads.
After expiry and bounded maintenance, every variant has zero retired resources
and the initial 31 resources. Explicit post-expiry reclaim work is 1027→3 for tiny,
2563→1027 for representative and 1027→1027 for fallback. Those figures exclude
the automatic prepass and must not be described as total reclamation savings.

The tradeoff is visible rather than assumed away. Removing two separately owned
payload Cells per retained fitting result reduces resource and block counts.
The containing records are larger: the exact current memory module gives native
Task slots of 1032 bytes, Node 1632, Execution 968 and Outcome 392 for
all three Data shapes with Error u32. The fixed 384-byte wrapper remains present
when Data itself needs Cell fallback. That case retains its original resource
count but uses 16.2% more allocated bytes and is 2–4% slower in this screen. All
three cases reserve the same backing bytes as their controls; no backing-memory
reduction is claimed. These costs warrant matching IC application measurements
for fitting payloads and disclose the fallback overhead.

The [size output](qualification/takt-embedded-payloads/head-layout.csv) was produced
by the archived `head-layout.measured.rs` and `.toml` in that directory. The
portable [layout probe](experiments/embedded-payload-layout) only changes relative
source paths and formatting; no second layout declaration is maintained.

The receipt includes raw [control](qualification/takt-embedded-payloads/control.csv),
[embedded](qualification/takt-embedded-payloads/inline.csv) and
[native test](qualification/takt-embedded-payloads/native.txt) evidence. This
screen does not measure Reactor turns, remote calls, event delivery or rich
history/inspection. The final combined parity source and new storage contract
still require their own canonical Wasm and lifecycle gates.

## Combined-source review

Read-only review of integrated `6f6faa9a94818b3ff5d53538b101edee7dffc541`
found no lost parity repairs. Relative to correctness source `0eb31080`, Engine
changes are the intended payload types, construction, scoped reads and comments.
The merged `signal` keeps its missing/stale distinction, definition gates,
producer-before-phase validation, single immutable input lift and payload bound
before mutation. `receive_address` keeps exact key, attempt, saved address,
request, status, version and signature validation before decoding. It then retires
only the validated completed mailbox, including an ordinary late negative that
cannot settle existing uncertainty. The exact saved input now uses the read-only
ValueSlot service. Adapters retain the earlier resolution-address rules.

The combined memory module and migration code match the embedded source. No
remaining payload `bind` calls were found. Driver Step integration preserves the
deadline-first host call, peek/conditional-pop behavior and a completion result
with `launched=false`. This was source review only; it does not qualify combined
native artifacts or Wasm. The prior four-lib-test run using the correctness
checkout's target is supporting evidence only and is superseded by the final
checkout-isolated build/test gate.

Both cost targets and the 54-test native target are distinct physical directories
owned by their exact worktrees, as pinned in the receipt. Their local-package
artifacts were not shared across checkouts. This matters because the pinned
compiler's relative-path/mtime fingerprints can otherwise reuse a stale local
proc macro when different worktrees share a target. Shared package-cache waits in
the native log do not mean a shared local build target.
