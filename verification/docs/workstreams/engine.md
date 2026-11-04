# Allocation-engine verification

Factory baseline: `ae1719f7`; initial SDK source:
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`, refreshed to
`ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209`. The product algorithm and layouts are
unchanged. This work continues from the arithmetic/pointer-model pilot into the
actual packed buddy metadata in `cdk-rsx-platform/src/transient.rs`.

## Actual primitive checkpoint

The [buddy Kani suite](../../proofs/allocator/kani/buddy.rs) calls the actual
production `tree_index`, `block_bytes`, word/bit masks, `largest_order`,
`set_free` and `clear_free` bodies. The runner stages the complete production
source verbatim and includes the harness as a child module; prefix bytes and
all proof/support/product inputs are hashed before and after verification.
The two existing source files are not rewritten or replaced by a model.

Four harnesses pass on the pinned native64 Kani toolchain:

- Every admitted order 0–7 and node maps to its exact packed-tree bit and a
  page-bounded aligned block; largest-order selection is exact, including empty.
- Setting a node changes exactly its bit, establishes the corresponding word
  and order summary, and preserves every other named header field.
- Clearing a node changes exactly its bit and computes both summaries exactly,
  including full-word levels and the five levels sharing the final word.
- The appropriate set/clear or clear/set pair restores the complete bitmap and
  summaries and preserves links, live-span count and band.

All eight u64 words are symbolic. The initial summaries are computed by an
independent fixed-geometry oracle: literal level starts/masks describe the
256/128/64/32/16/8/4/2-node forest, rather than calling the production masks.
No disjoint/free-forest invariant is assumed by these primitive-effect proofs;
they hold for every packed word image with correctly represented summaries.
The last two padding bits may therefore be arbitrary too. A real allocator's
valid forest is a subset of this admitted domain.

The supplied header is a uniquely borrowed initialized native object. Links
are arbitrary integer-derived raw values that the primitives do not dereference;
their equality is framing, not a claim that they have valid flat addresses or
provenance. Kani also checks accesses through the actual header pointer, array
bounds and arithmetic in its supported memory model. Reference-aliasing rules,
compiler correctness, Wasm layout and the physical page provider remain outside
this result.

Nine mandatory covers reach extreme orders/nodes, empty/full summaries,
idempotent writes and clearing a shared word while another order survives.
The [negative control](../../proofs/allocator/kani/buddy_negative.rs) clears an
order-three node while an order-four node remains in the same word. Exactly
the deliberately false `NEGATIVE_CONTROL_BUDDY_SHARED_WORD` assertion fails;
no unrelated failure or timeout counts as that result.

The first draft's array-equality cover invoked a 64-byte `memcmp`, exceeding its
ten-iteration unwind bound. Replacing that cover predicate with the equivalent
eight-word scalar zero-summary test removed the irrelevant library loop. The
actual primitive/property contracts were not weakened and production code did
not change. All four harnesses then passed in a managed fresh run (12.6 seconds
total), and the named negative control passed its expected-counterexample gate.
This is solver runtime, not an allocator instruction measurement. All 87
verification-tool tests pass, including a missing-primitive producer gate.
Documentation checks pass (1,223 local links in 188 Markdown files) and research
indexes are current.

The SDK refresh documents/tests the backing-provider growth contract elsewhere.
`transient.rs` and `allocation.rs` are byte-identical across these two SDK
revisions (SHA256 `ef8a693319b888f94a88c4d9fa24797a5bd367b06cec1e71bbd8a3ab50dfb291`
and `33c040f095370bfb6c5d205ea264965d000f5bf031ecf006abe470eb840fb268`).
All four primitive harnesses and the named negative were rerun successfully at
the refreshed SDK identity (12.7 seconds for the four positive harnesses).

Reproduce from the owning checkout with installed pinned tools:

```sh
python3 verification/tools/kani.py run buddy --timeout 90
python3 verification/tools/kani.py run buddy-negative --timeout 90
python3 -m unittest discover -s verification/tools -p 'test_*.py'
```

## Intrusive page-bin checkpoint

Three [actual-source bin harnesses](../../proofs/allocator/kani/buddy_bins.rs)
pass for every bin/band coordinate, all empty/head/middle/tail cases and
arbitrary named header payloads. They check `link_page`, `unlink_page` and
`rebin_page`: exact head/neighbor link changes, unchanged payloads, and unchanged
other bins. Rebin covers every previous bin or absent state and every new
availability summary, including exhausted, unchanged and occupied target bins.
The old bin argument is supplied as the current membership; keeping that
membership consistent with previous operations is the caller's obligation.

Selected neighbors are distinct, initialized Rust objects with the required
local adjacency. Other bins and inactive links may contain arbitrary raw
values; these are never dereferenced and their preservation is only a frame
claim. This intentionally requires no unproved global list traversal or
flat-address assumption. These local effects can support an inductive list
invariant, but an arbitrary-history global membership proof has not yet been
checked. Unlinked nodes retain their inactive link fields; the proof captures
that actual behavior. Ten mandatory covers are satisfied. The three harnesses
complete in 34.9 seconds under a 90-second per-harness cap.

The [bin negative control](../../proofs/allocator/kani/buddy_bins_negative.rs)
inserts before an existing head and deliberately claims that head keeps its null
predecessor. Exactly `NEGATIVE_CONTROL_BIN_PREDECESSOR` fails; no other check
fails. The check completes in 0.45 seconds. All 89 verification-tool tests pass,
including incomplete-producer and designated-negative rejection checks. Local
documentation links and research indexes pass. There is no SDK runtime change.

```sh
python3 verification/tools/kani.py run buddy-bins --timeout 90
python3 verification/tools/kani.py run buddy-bins-negative --timeout 30
```

## Unqualified span frontier

The retained [one-page fixture](../../proofs/allocator/kani/buddy_span_support.rs)
owns one real, 64-KiB aligned native allocation. It implements the explicit
`PageSource` contract for these one-page calls: exclusive initialized ownership
state, disjoint pinned writable bytes, no reentry, exact release identity, and
failure without mutating the owned page. Its physical allocation and Kani's
native pointer model remain assumptions/limitations; this does not verify a
production provider or flat Wasm addresses.

The independent partition oracle chooses an arbitrary one of all 256 cells,
counts free ancestors using the literal forest level starts, and adds the
reserved prefix and supplied live intervals. It requires exactly one owner per
cell, exact summaries, exact live count, aligned extents and exact singleton bin
membership. The [span histories](../../proofs/allocator/kani/buddy_spans.rs)
exercise selected two-span orders, exhausted-provider failure, nonfinal release,
survivor bytes, final provider return, and a seven-level split/coalesce with six
other live spans. These are bounded reachable histories, not an inductive
arbitrary-history argument even if they eventually close.

Two fully symbolic order/band histories each exceeded a 90-second cap without
returning property checks or an assertion counterexample. Separating fresh
allocation into eight constant-order cases and selecting six fixed histories
also exceeded 30 seconds for the six histories and sampled fresh orders; later
cases were cancelled after the repeated limits. No completed suite result was
accepted. A further [minimal acquire-only probe](../../proofs/allocator/kani/buddy_acquire_probe.rs)
uses constant order zero and band zero, literal expected header words, pointer
equality and one mandatory cover. It also exceeded 30 seconds with no returned
property checks. This demonstrates that neither symbolic order selection nor
release/header recovery alone explains the remaining solver cost. It does not
identify a product defect.

The minimal probe drops the test heap and deallocates its fixture at the end;
that teardown is explicitly not a call to, or proof of, allocator release.
Research suites are named separately and fail on timeout/incomplete checks;
they are excluded from qualified checkpoint claims. Future work should split
the remaining source-level loops/ownership obligations into checked contracts
rather than silently stubbing operations or extending unbounded solver searches.
All failed-run output remains ignored and can be removed after integration.

A tooling incident occurred at approximately 21:21:47–21:22:09 UTC on 2026-11-04:
invoking the Kani launcher directly for `--help` bypassed `kani.environment()`
and automatically provisioned its default nightly/Kani installation. The exact
trigger, from the engine checkout, was
`verification/tmp/kani-launcher/bin/kani --help | rg -n -A 5 -B 2 'cbmc-args|solver|array'`.
It was reported immediately to the root agent, which owns the process audit and
cleanup. Qualified proofs all used the isolated pinned runner environment;
the proof inputs, SDK and shared verification tool installations did not change.
Never call a launcher directly, including help/version diagnostics, outside the
runner's isolated environment.

## Remaining engine boundary

These are complete one-operation bitmap contracts, not an arbitrary-history
allocator proof. Split/coalesce coverage, live-span accounting, intrusive bin
membership, slab slot ownership and resize/copy/failure preservation still need
checked source-level composition. The existing independent `buddy_state` test
provides a useful cell-coverage specification but is not silently imported as
a proved invariant. No production bug has been found in this primitive scope.

The integration owner audited this second default-tool incident: only the newly
created Kani 0.68.0 directory, default nightly-2026-08-21 toolchain and its new
update hash were removed, after finding no process references. Shared Rustup
settings retained their 2025 modification time; existing installations and
ambiguous caches were left alone. The isolated proof tools and SDK compiler
were unchanged. The runner now provides `tool-help` in its isolated environment,
and verification instructions prohibit raw help/version invocation. Its help
command was checked with default tool locations absent before and afterward.
