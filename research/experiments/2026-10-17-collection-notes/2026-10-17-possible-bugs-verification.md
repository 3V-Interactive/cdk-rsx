# Possible-bug verification and next work

Reviewed 17 October 2026 against SDK commit
`28a1d8dcd7bceddf49a771ad3f322eb59994a35c`, format 10. All 404 frozen SDK
inputs retain inventory
`b2adedc802cc78ca6602f2f2705ecbc373388e0d9a6b7b6a8c9fc62fb6d2be05`.
No SDK implementation changed. The original `tmp/possible_bugs.md` remains
unchanged; its SHA256 is
`b3b9390dc2ed244ffc9ce8adbeadfb0ee8fde42c22dbc2c9b400534d66464982`.

Five investigation lanes reviewed all fifteen hypotheses. Executed evidence is
15 distinct passing native Rust tests, three distinct asserted descriptor-cache
scenarios run twice, and two expected compile failures. There was no fresh
Wasm/PocketIC run or IC instruction measurement in this investigation. Three
reviewer turns were interrupted by automatic content filtering; narrower
source reviews and root-owned native probes completed the useful verification.
The API lane's draft fixture failed compilation and executed zero tests. F1,
F2 and F4 were not exercised using malformed codecs or patched saved bytes.

The compact [evidence archive](../../archive/artifacts/2026-10-17-possible-bugs-verification/evidence.json)
preserves probe sources, manifests, scripts, reports and logs as text with
individual hashes. Original working files are in the ignored
`playground/bug-triage-2026-10-17/` directory. Existing SDK tests cited by the
lane reports were inspected, not rerun.

## Verdicts

Priorities below distinguish an application-facing defect from a defect in
trusted collection/lifecycle infrastructure. Opaque application services do not
expose every raw Store operation; that boundary matters to reachability.

| ID | Verified conclusion | Decision |
| --- | --- | --- |
| B1 | Valid independent-collection conversions can exceed the actor driver's fixed per-item allowance and never progress. Original Map example is statically invalid. | P2: fix installation progress policy. |
| B2 | Active target Module works during staged Cleanup, but target Actor cannot bind until Complete. Generated actor installation already drains cleanup first. | P3: optional staged-host contract clarity. |
| B3 | Explicit retirement waits correctly while the caller preserves an alias; its sole pinned ledger item is redundantly reread. Releasing the alias completes cleanup. | P4: small efficiency item; drop permanent typed-upgrade failure claim. |
| C1 | Nil ResourceId round-trips as bytes but is rejected as a live owning reference. Option::None works. | Intended; optional invalid-sentinel API clarity. |
| C2 | Principal always encodes to 30 bytes but lacks exact-width capabilities. Its generated field getter decodes/re-encodes the whole mixed record. Fixed neighboring fields stay narrow. | P2: shared codec performance fix. |
| C3 | Raw Module/ModuleRef snapshot updates can overwrite a successful nested update to the same record. Ordinary bound edit access already rejects reentry. | P2: fix or restrict the raw snapshot callback boundary. |
| C4 | Native Actor errors and nested business results can commit prior writes; a propagated Store error from generated root::with traps. | Intended; original generated-root partial-commit example is false. |
| C5 | Wide variable types accept fitting actual values; oversized actual allocations abort. Oversized fixed object prefixes fail compilation. | Intended actual-size policy; drop correctness claim. |
| D1 | Several mutator preflight failures deliberately abort; Radix has some catchable preflights. Existing tests require the abort behavior. | Optional consistency/documentation decision; preserve post-mutation aborts. |
| E1 | A raw temporary resource can retain the actor anchor; retirement then repeatedly aborts while trying to dispose that anchor. Ordinary Bindings do not expose it. | P2: make raw anchor retention/disposal policy consistent. |
| E2 | New descriptor-page initialization displaces nine of ten warmed descriptors in the fixture; the inline first entry survives. | P3: avoid caching unused descriptors. |
| F1 | Claimed overwrite requires a handwritten Codec violating its exact-width declaration; some paths already check that width. | Author-contract hardening only; no valid-codec defect established. |
| F2 | Claimed out-of-slot access requires invalid persisted offsets; no ordinary writer counterexample found. | Damaged-format hardening only. |
| F3 | Some supported key widths miss the fused cold-stable root read. Fewer calls can still copy more bytes. | P3: benchmark geometry candidates before changing fanout. |
| F4 | No valid-tree underflow demonstrated; current deletion/donor/root-collapse invariants maintain occupancy. | Drop normal-operation bug claim. |

## Findings worth implementing

**C2: a common authorization path performs unnecessary whole-record work.**
The [Principal codec](../../../ver1/crates/cdk-rsx-store/src/codec/principal.rs)
implements FixedCodec with SIZE 30, but inherits FIXED_SIZE=None and
OBJECT_SIZE=None. The [field derive](../../../ver1/crates/cdk-rsx-store-derive/src/memory_contract.rs)
therefore cannot provide a direct offset for Principal. The fallback in
[Object::read_with](../../../ver1/crates/cdk-rsx-store/src/object.rs) decodes the record
and canonically re-encodes it to project the field.

A truthful u64 probe inside an unrelated Summary records one decode and one
encode when generated owner() is read, and two of each when authorization tests
owner then writer. Reading/writing a neighboring fixed count field visits that
probe zero times. Map<Principal,...> also misses fixed-key paths, although its
fixed-value slabs can still apply. The correction belongs in codec capability
declarations and const/layout coverage, with no new per-access runtime checks.
This intentionally changes prototype layouts/contracts; do not retain adapters.

This corrects the earlier Telemetry interpretation: exact/page call
authorization, whose Principal getters indirectly decode/re-encode State,
including Summary. The old trace's claim that those methods avoid Summary work
was wrong. Raw round-three measurements stay unchanged. The observed roughly
159k–161k V2 instruction increases are not yet isolated to this cause; no patched
artifact or counterfactual comparison was run.

**B1: admitted collection types need an installation policy that can progress.**
Map values are limited to 4096 bytes, so the original 40000-byte Map example
fails compilation. The unmodified public custom-collection example supplies a
valid alternative: Stack<BoundedString<40000>> converted to
Stack<(u64,BoundedString<40000>)>. Cursor + old + new bounds charge 80052 bytes,
while the [actor driver](../../../ver1/crates/cdk-rsx-store/src/module/actor.rs)
always supplies 65536 per internal step. Actual values of both 40000 and one
byte save/read correctly, but installation repeatedly aborts BudgetExceeded.
A staged 128 KiB allowance succeeds and preserves the full value; a genuine
16000-bound Stack actor control succeeds. Stock Map/HashMap/Radix item bounds
fit the current allowance. Fix compiled installation progress policy rather
than imposing an undocumented limit on pluggable collections. IC slices do
not enlarge this separate SDK logical allowance.

**C3: raw callbacks can lose updates.** Two supported native probes use public
ModuleRef/Module/Object APIs. A nested update sets a=1 and observes it; the outer
snapshot then sets b=2 and commits a=0,b=2. No malformed bytes, invalid codec or
private call is involved. Restrict/remove reentry or detect it at this raw
snapshot boundary. Ordinary Bindings already hold an exclusive borrow during
edit; avoid adding checks to their existing normal reads.

**E1: raw resource lifetimes can obstruct maintenance.** A public resource lookup
using the current internal catalog kind/schema finds the actor anchor. A raw
temporary resource retaining it is accepted, then retires. Reclamation tries
to recursively dispose the anchor and aborts. Two independent attempts from the
same complete saved image fail identically; Module::update also aborts in its
maintenance prepass before reaching the user callback. A normal unattached
resource control reclaims successfully. This is a trusted-infrastructure
boundary defect, not a demonstrated ordinary service/client attack. Make anchor
retention and immortal-anchor disposal agree at the relevant boundary.

**E2/F3: useful experiments, not measured IC improvements.** E2's page-boundary
fixture makes 65 descriptor writes and later nine extra reads/2160 bytes,
compared with one write/no rereads without a new page. F3 tests six fixed key
widths at one and nine entries: 64/110/128 use one root backing read;
111/112/200 use two. A sparse fused read can copy more bytes than the fallback,
and changing leaf capacity changes fanout and allocation classes. Screen these
with matched IC workloads before accepting them. Neither explains historical
capacity growth by itself.

## Upgrade performance and consuming conversions

These are proposals/source findings, not implementation or benchmark results.
Unchanged collection handles are adopted without reinserting their records.
Changed collections currently keep their source while building a target, then
retire the old graph after activation. This can increase backing extent even
when final allocated bytes are much smaller; backing capacity does not shrink
when blocks become free.

The current Map adapter is **not a sorted bulk loader**. In
[MapConversion](../../../ver1/crates/cdk-rsx-collections/src/upgrade.rs), each entry
uses keys(..., limit=1), a separate get, target contains_key and ordinary put.
The [task loop](../../../ver1/crates/cdk-rsx-store/src/module/upgrade/tasks.rs) groups
budgeted work but still invokes that per-entry insertion. Splits occur as needed;
the tree is not fully rebalanced for every insertion. Even Map::extend loops
ordinary inserts. A streaming source cursor plus a sorted destination builder
could fill leaves sequentially and construct parent levels in batches. This
adapter preserves keys/order, so it has useful information ordinary arbitrary
insertion lacks. Nested child conversion, aliases and bounded continuation must
remain correct. A changed key comparator needs a different strategy.

For entry-local conversions, bounded **consumption** could additionally:

1. Read a bounded chunk and complete the conversions that depend on it.
2. Publish its destination values and transfer their persistent references.
3. Release source blocks that will never be read again.
4. Reuse those blocks as conversion continues.

The target for a similarly sized output is the final dataset plus bounded
working space, index/alias overhead and unavoidable schema growth, rather than
two complete datasets. This is not a universal bound or an implemented promise.
Shared resources cannot be freed while another saved alias needs them. A source
record cannot be consumed while continuation/replay may reread it. Current task
replay does reread unfinished entries. Resource-private pools also mean that a
free hole in a partly occupied source slab is not automatically destination
capacity. Physical handoff/reuse and traversal order need an explicit design;
periodically calling remove is insufficient.

**Performance is an adoption gate.** Prefer migration-only bulk consumption and
block reuse; do not require delete/rebalance per source entry or ordinary-operation
version checks. Compare total upgrade instructions, peak allocated bytes,
retained/stable backing extent, metadata/workspace and representative normal
operations against copy-first conversion. Adopt a candidate only when measured
results justify it without sacrificing the desired speed. Sorted bulk building
is worth evaluating before adding consuming-mode complexity. No default change
or performance gain is claimed here.

Within one IC installation, destructive reuse can rely on
[IC upgrade atomicity](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
for rollback; it needs no SDK journal. However, the current
[resource limits](https://docs.internetcomputer.org/references/resource-limits/#memory-limits)
list 8 GiB stable read and 8 GiB written per upgrade message, alongside a
300-billion installation instruction budget. DTS resumes one finite installation
and resets none of these totals. The pinned replica source accounts distinct
4 KiB accessed/dirty stable pages, and writing also consumes accessed-page budget;
do not budget independently for 8 GiB source plus 8 GiB disjoint destination.
This source account is distinct from qualification of a currently deployed
replica binary.

Consequently, reusing space cannot make a true 200 GB distinct stable rewrite
fit one upgrade. Preserving most bytes unchanged can make an upgrade of a large
collection small; otherwise separate committed migration messages are needed.
Those require durable progress, a deliberate application access gate and forward
recovery semantics: a failed later message cannot restore source chunks consumed
by earlier successful messages. The existing staged API promises unchanged
source/abort behavior, so destructive semantics cannot silently replace it.
Prototype APIs can be redesigned without legacy adapters, but the selected
contract must be explicit. No multi-message consuming migration is implemented.

## Combined work order

1. Fix truthful Principal capabilities and qualify common authorization paths.
2. Evaluate sorted bulk Map upgrade construction and streaming source traversal.
   Measure the current per-entry path before choosing the replacement.
3. Fix valid custom-collection installation progress (B1), and constrain raw
   stale-snapshot/anchor lifecycle defects (C3/E1) at their actual boundaries.
4. Evaluate consuming block reuse under the performance gate above; treat large
   multi-message migration as a separate contract decision, not automatic DTS.
5. Screen descriptor initialization and Map geometry improvements (E2/F3).
6. Retain the previous app-trial UX items: typed client/test-harness recipes,
   discoverable public diagnostics and clearer constructor/derive diagnostics.
   These need no Store hot-path validation.

C1/C4/D1/B2 are optional clarity/policy work, not reasons for another transaction
layer. C5 and F1/F2/F4 do not establish normal-program correctness defects.
No recommendation calls for broad scans, per-access codec revalidation, an undo
journal or prototype compatibility machinery.
