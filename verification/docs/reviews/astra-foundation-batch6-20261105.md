# Sixth-batch foundation source review: Astra

Independent source review of factory
`fbe880bca20a05e2d968a98035c3a49f48c9ebff`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, on 5 November 2026. Both
checkouts were clean when inspection began. The review used the isolated
`astra-review` worktree and changed only this report. No compiler, prover,
installer, raw Kani launcher, or shared tool state was invoked or changed.

The seven merged increments have appropriately narrow source contracts. I found
no concrete false theorem, vacuous positive, or unchecked replacement algorithm
in those increments. Two qualification-gate defects need repair before making
the strongest receipt-integrity and exact-diagnostic claims. Neither finding is
an SDK defect or evidence that a recorded solver result is false.

This is source review with pure Python admission tests. It does not independently
reproduce solver acceptance, supersede earlier qualifications, or qualify the
three still-active workstreams.

## Findings

### F1 — Medium: several runners do not authenticate their recorded receipt

Locations in the reviewed snapshot:

- `verification/tools/wasm_authority.py:75`: `verify_inputs` checks source and
  staged content, clean SDK status and installed tools, but neither `inputs.json`
  nor the recorded factory/SDK HEADs. `run` writes those identities at line 96.
- `verification/tools/native_provider_growth.py:116`: the receipt is written,
  then both rechecks delegate to `provider_resource.verify_inputs` at
  `verification/tools/provider_resource.py:155`. That helper does not inspect
  the receipt or recorded HEADs either.
- `verification/tools/stable_leases.py:81` and
  `verification/tools/stable_io.py:99`: these runners correctly recheck both
  clean checkout identities, but never compare the original receipt bytes at
  consumption. Their staged-file hash checks also accept a replacement symlink
  resolving to identical bytes.

The effect is provenance drift: a damaged or overwritten receipt can claim a
different source, configuration, or scope while the run still reports success.
For the first two runners, moving to a clean commit that preserves their
listed source bytes also escapes the recorded-HEAD check. The source hashes
still protect the listed compiled contents; this is not a demonstrated change
to those contents or to a theorem's truth.

I reproduced receipt acceptance in pure Python using **actual source paths and
the runners' actual staging**, not an empty fake source inventory. After
`wasm_authority.stage` or `native_provider_growth.stage`, I wrote a receipt with
`factory="wrong"`, `sdk="wrong"` and `scope="unbounded physical proof"`.
Both input rechecks returned normally with current source/staging hashes.
Only installed-tool validation was mocked; no verifier was present or run.
Receipt removal likewise is not referenced by these recheck bodies. The stable
runner omissions follow directly from their complete post-process check blocks.

Minimal repair: retain the exact original receipt bytes or digest, require a
regular nonsymlink receipt and staged files, and compare captured factory/SDK
HEADs plus the applicable clean-status policy at consumption. Add changed,
missing and symlinked receipt tests, identical-byte staged-symlink tests, and
clean HEAD-movement tests. The existing
`allocation_facade.verify_inputs` at `verification/tools/allocation_facade.py:54`
already supplies the relevant pattern. Avoid introducing runtime ownership
state to repair a host-side receipt gate.

### F2 — Medium: unrelated fatal diagnostics can accompany an admitted negative

`verification/tools/native_provider_growth.py:147` accepts its semantic control
after checking exit code one and the complete report population. It never reads
that control's diagnostic log. Thus the designated single-open-leaf report can
coexist with an unrelated compiler/prover failure or panic without rejection.
Its source note's statement that unrelated compiler failure cannot qualify the
control is stronger than this gate.

The shared Kani path has the same class of omission:
`verification/tools/kani.py:222` rejects the known missing-argument backend
warning only. `validate_run` at line 236 does not reject independent fatal
errors or panics. Complete assertion/cover inventories and the exact failed
assertion still matter, but they do not validate the absence of a second failure
in the diagnostic channel.

Pure reproducer for the shared gate: construct the existing
`test_wasm_authority.WasmAuthority().report('wasm-authority-stale-negative')`,
write it as `result.json`, and write the following synthetic `run.log`:

```text
error[E999]: unrelated compiler error
thread panicked at backend.rs:1
```

With the suite's existing expected-harness/negative registrations and exit code
one, `kani.validate_run` accepts it. This is an admission-test witness, not a
claim that Kani actually emitted this combination in a recorded proof run.
The native-growth report validator also accepts the complete existing synthetic
negative fixture; its caller supplies no additional semantic-log check.

Minimal repair: give native growth an exact expected-main-goal and expected-root-
errors check, as already done by `buddy_acquire.require_negative_diagnostics` at
`verification/tools/buddy_acquire.py:77`. Add central Kani rejection of fatal
compiler/backend/crash diagnostics while retaining normal warnings and the
expected assertion-failure presentation. Test each unrelated diagnostic beside
an otherwise complete positive and designated-negative report. Preserve all
existing inventory, reachability and single-failure requirements.

## Source contracts reviewed

The identities below are the component qualification identities recorded in
their authored notes. Counts remain owner-reported solver observations; this
review supplies source inspection only.

| Increment | Source reviewed and retained scope |
| --- | --- |
| Native provider, `83754b54` | The complete `VecBacking::grow_to` shadow is byte-compared and strictly erasure-linked. The explicit multiplication-overflow/already-initialized precondition makes allocating library calls unreachable. Existing dirty bytes and the ultimate Vec loan are framed. Successful growth, provisioning, relocation and live payload transport are still open. |
| Stable leases, `c6b89d40` | Complete actual acquisition/capacity/adapter bodies execute in four finite scalar traces. The two-handle interference cases deliberately violate the unsafe exclusive-domain premise and correctly expose post-growth diagnostics. They do not construct a lease or establish valid concurrent use. |
| Wasm observations, `31441eff` | The actual wrappers are staged in two native profile contexts. One initialized mutable scalar model is carried through bootstrap, interleaved growth and a redundant request; state is not reset between steps. The model has neither physical byte permissions nor a nonduplicable world authority. |
| Slab allocation, `269b8a6b` | The pinned contiguous fragment preserves slot selection, header update, unlink and returned pointer. Both policies, classes 0 and 15, bump/reuse paths, and concrete three-cell chain clients are present. Other heap coordinates are frames, not a globally valid arbitrary heap. Full free-chain validity and issued span ownership remain caller obligations. |
| Buddy acquisition, `ca370268` | The actual split loop and counter increment are preserved. `split_coverage_all` fixes both eight-word snapshots before its checked ghost induction. Its universal conclusion concerns every cell of one transition. Genuine header permissions and useful seven-split/no-split clients are present. Selection, initial removal, bins, payload ownership and returned-pointer construction are excluded. |
| Stable I/O, `9d8bd66f` | Complete actual range/acquisition/adapter bodies use separately generated real native objects and actual native copying in the System API model. Queries compare bytes before/after the same call. Object/write scope remains at most `u32::MAX`; reads are additionally bounded to 255 bytes. Rejected calls cannot reach the panic imports. Research roundtrip/copy roles remain explicitly unqualified. |
| Allocation facade, `112bb458` | Complete actual resize paths execute on a real aligned native page supplied as a pre-existing live direct run. Fixed Layouts cover failed replacement, equal direct geometry and invalid new Layout. The refusing provider observes the real allocation attempt; no-call branches are checked with panic callbacks. The old 37-byte extent is framed pointwise. Initial issue history, successful movement/copy/release, variable Layouts and zeroed allocation remain open. |

The acquisition import chain refreshes the existing numeric, bitmap and
per-cell native producers and checks exact producer staging, source maps,
reports, diagnostics and tool/compiler identities. The checked `free_count`
shadow links the shared ordinary oracle to the logical cell count. The new
universal lifting does not quietly turn the cross-verifier imports into a shared
proof kernel. Its five new reports are a subset of its nineteen-report pipeline;
the fourteen reused producers are not additional distinct coverage.

The selected Kani manifest entries include the semantic assertions in the
relevant helpers and primitive models. Rejection-only I/O imports remain panic
bodies whose nonexecution is checked; they are not broad trusted Memory stubs.
Source-pinned manifest selection remains a reviewed finite helper inventory,
not a general call-graph theorem. Compiler-generated safety checks remain
outside that independent source inventory, as already documented.

## Existing foundation and pending work

The core page-pool proof, frontend pins, report enumerator, equality bridge,
shared Kani validator and source-inventory reader are byte-unchanged from
`c9e82b9d` through this review's `fbe880bc`. The earlier full 180-report,
657-goal, 2,613-leaf result retains its `29d92b04` identity. A new source review
or equal printed theories do not constitute a new solver run. Twenty
original-derived files/twenty-five goals remain explicitly unproved.

The existing metadata permission covers only bytes `[512,65536)`. Root and
payload frames use separate loans; virtual zero padding is not a claim about
root contents. Fixed borrowed-image admission is useful but does not admit
built-in Vec/Wasm providers. Generic raw operations, pinned growth and fresh
growth zeroing remain named physical trust leaves. The new no-growth Vec result
does not discharge allocating-growth assumptions. Clean-page bookkeeping must
still be forgotten before arbitrary external payload writes.

Buddy release, slab release and retained regions were not merged in this
snapshot and are not qualified by this report. The owner reports a live Kani
representation discrepancy in a minimal actual `link_slab` client: typed
slab/typed heap passes, byte slab/typed hinted heap fails the selected-bin
effect, and byte slab/byte-owned heap passes. The owner also reports correct
native behavior under both production and Kani Rust compilers and 38,808 native
class-zero release cases. I did not execute or inspect those pending outputs.

Keep the discrepant cases outside admitted theorems until their cause and
direction are known. In particular, require the opposite false “head unchanged”
property to fail; a passing wrong property would be more serious than a
conservative failed right property. A source-prefix/checked-branch/exact-tail
approach still needs the same initialized owner, unchanged calls/effects,
explicit branch premises and its own reachable controls. Native success alone
does not qualify the verifier's memory representation.

Next obligations should connect existing contracts rather than merely grow
counts: bind selected buddy metadata to one owned physical run; compose complete
acquire/release and bin transitions; establish slab chain/cardinality/live-token
invariants; and admit actual provider growth/relocation or a Wasm world resource.
Stable consumers need one constructed lifetime-exclusive domain shared through
the real Hylix/Minima composition. Successful resize must consume the old owner
exactly once after preserving the copy prefix. No runtime proof checks, journals
or additional persistent state are required by this review.

## Review validation

All **53 focused pure Python tests** passed across `test_native_provider_growth`,
`test_stable_leases`, `test_wasm_authority`, `test_slab_allocation`,
`test_buddy_acquire`, `test_stable_io` and `test_allocation_facade`. Additional
temporary synthetic probes established F1/F2. Test staging used temporary
directories removed on exit. These tests validate source/admission code, not
Rust execution or solver acceptance. Final combined-source qualification and
any repairs remain the integration owner's separate work.
