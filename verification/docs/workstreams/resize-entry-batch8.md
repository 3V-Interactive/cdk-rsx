# Direct resize byte-state fallback (batch 8 B8-6)

The selected direct allocation/release arms and resize suffix now compose over
actual image owners for ordinary `Heap` (`AllocatorHeap<2,1>`) and Nyxus's
`HintedHeap` (`AllocatorHeap<3,2>`). Old logical bytes, old capacity and replacement storage may
all contain uninitialized bytes. Success copies the exact initialization/value
state of the prefix, frames the replacement tail and retires the old loan once
after copying. Refusal preserves the old loan and both images' byte states.

**This is the named fallback, not a full allocation/resize entry theorem.**
The complete classifier and source-extracted early-return guards are checked,
but their composition with the complete SDK entry remains open. The earlier
[N7 checkpoint](resize-success-batch7.md) retains its recorded ordinary-only,
initialized selected-suffix qualification and source identity.

## Checked source and resource composition

[SDK `transient.rs`](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/transient.rs)
contains `allocate` at 150, `release` at 208, `resize_layout` at 259,
`small_class` at 513 and `run_geometry` at 572. The
[checked proof](../../proofs/allocator/creusot/resize_entry.rs) uses native64
fixed layouts `(size=37,align=65536)` to `(size=65537,align=65536)`.
The staged selected allocation/release arms are specialized to
`&mut ResizeSource`; the staged resize suffix takes `priority` as a parameter.
The owning caller supplies `WritePriority(128)`, the SDK's `MIXED` value.

- The complete actual classifier proves `None` for page-aligned layouts; the
  complete actual geometry proves one/two pages and alignment one.
- A source-extracted adapter retains both actual early-return guards and adds
  a null fallthrough sentinel. Its checked result proves these guards do not
  select reuse for the fixed layouts. This adapter is not the whole SDK method.
- Actual source-selected direct arms/suffix, the complete
  [prepared provider callbacks](../../proofs/allocator/shared/resize_entry_source.rs)
  and raw intrinsic bodies pass strict `--erasure-check=error`. Generic receiver
  proofs are consumed by explicit ordinary/hinted owning clients. Source audits
  bind both SDK aliases and control dimensions, preserve all receiver fields,
  and reverse the existing proof-only `partial` → `partial_heads` alpha rename.
- `RunCaps` holds exclusive mutable loans of real noncopy
  `Perm<*const [MaybeUninit<u8>]>` tokens. On success, replacement-available moves
  to new-live; old-live moves to returned-old only after copy. On refusal,
  both original roles remain. Flags/counters alone grant no byte authority.
- Byte observations are sequences of `Option<u8>`: initialized values and
  uninitialized state are copied equally. Current views/keys and the loans'
  ultimate tokens are framed explicitly. Owning clients obtain tokens through
  actual `Perm::from_mut`, keep their original loan holders until role movement
  ends, and rejoin the supplied slices. A checked scalar lemma discharges the
  pointer-alignment operation's power-of-two precondition.

The owning clients accept actual mutable MaybeUninit slices and perform explicit
alignment admission after obtaining their pointers. Unaligned inputs return
`None` with both images unchanged. Admitted inputs return `Some(true)` after
movement or `Some(false)` after refusal, with the image-state theorem above.
No huge concrete array is unfolded. Native witnesses below construct aligned
images matching this admission; the deductive caller does not claim a universal
native-allocation or page-provisioning constructor.

The [owning-caller review follow-up](../../../research/verification/reviews/resize-owning-review-batch8.md) adds separate
post-rejoin refusal/move controls. The original qualification below retains its
historical source and output identities.

## Qualification

Frozen factory: `b87f2acabf21a12953fd6a8f8f4ae398d1425997`; unchanged SDK:
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Creusot revision
`65349025c67e69fcd7479f1f420fa5904f69bc27` and immutable wrapper
`6jsb7a72jzazhdgzpil4sh0w75lk8a70-creusot-wrapped` remain unchanged. Normal
five-second/1000-MB/depth-six solver policy is unchanged. The proof crate uses
the existing core's macro recursion limit of 512; this changes no solver budget.

| Check | Ignored output ID | Result |
| --- | --- | --- |
| Positive | `resize-entry-20261106T012523Z-positive-d867d9ae` | 12 complete reports /96 main-and-imported goals /96 closed leaves |
| Wrong direct-guard fact | `resize-entry-20261106T012543Z-wrong-guard-0244de30` | Same 12/96; 95 closed leaves, exactly 1 designated open |
| Wrong copied-prefix state | `resize-entry-20261106T012621Z-wrong-prefix-7821acfa` | Same 12/96; 155 closed leaves, exactly 1 designated open |
| False old-live role after retirement | `resize-entry-20261106T012722Z-wrong-retirement-6ef74280` | Same 12/96; 155 closed leaves, exactly 1 designated open |
| One-byte-short executable copy | `resize-entry-20261106T012824Z-erasure-84e3fc52` | Exact generic resize strict-erasure rejection; no SMT claim |
| Complete SDK native witnesses | `resize-entry-native-20261106T012826Z-3c9a9231` | All 12 ordinary/hinted × move/refusal × priority cases pass |

The earlier `7d6eec909effdb01f8aab7e3784ffc13e15e76ef` cohort closed the same
population (`resize-entry-20261106T011435Z-positive-816aa893`). The final table
freshly reruns the whole cohort after qualified trust-attribute admission was
hardened; no earlier receipt is relabeled as a fresh result.

Each deductive run independently prints the whole fresh translation's goal
inventory before proving it, rechecks source/staged/checkouts/tool identities,
and consumes only matching reports/imports. Two original fixture-trait
`refines` goals are explicitly unproved and isolated; checked callers invoke
checked inherent shadows, not those original trait targets. These are separate
from the page-pool core's historical exclusions, and overlapping counts are not
added. All nine new/N7 source-admission and control regressions pass.

The [native fixture](../../proofs/allocator/native/resize_entry.rs) compiles the
complete unchanged SDK using production Rust
`1.101.0-nightly (7df81381d 2026-10-14)`. Real disjoint aligned allocations leave
most old logical bytes, old capacity and replacement storage uninitialized.
Only known initialized positions are read. An initialized replacement position
is overwritten from an uninitialized old position and is deliberately never
read afterward. Known tail markers, including provider capacity beyond the new
logical extent, remain unchanged. Provider return poisons the entire old page;
preserved destination values therefore check copy-before-return ordering.
Refusal records the attempted callback, keeps the old run live, performs no
release and preserves known values. Physical buffers are freed at fixture-domain
teardown after all tested client uses. These are finite executions, not a formal
whole-entry or initialization-state detector.

```sh
python3 verification/tools/resize_entry.py all
python3 verification/tools/resize_entry.py native
python3 -B tests/verification/run.py test_resize_entry test_resize_success
```

## Trust boundary, failed approaches and next work

Layout interpretation, the standard permission/slice/pointer model and the raw
intrinsic effects remain explicit trust leaves. The raw copy law requires owned,
disjoint in-bounds regions and preserves initialization state, matching the
[Rust primitive contract](https://doc.rust-lang.org/std/ptr/fn.copy_nonoverlapping.html).
The poison write law initializes exactly the supplied returned region. No whole
allocator-success contract is trusted. Two previously uncontracted std arithmetic
operations in the unreachable classifier suffix have ordinary nonempty valid
preconditions and **no result guarantees**; no result law is used to establish
the direct classifier's early return. Standard pointer-alignment interpretation
and Rust/compiler ownership/provenance remain part of the TCB.

The physical inputs are supplied real image owners and a fixed prepared provider.
General production PageSource provisioning, exclusion of other allocation domains,
moving/native/Wasm providers and their lifetime origins are not newly proved.
These remain conditional native64 little-endian partial-correctness results,
not a general layout/slab/allocation-history, provider-progress or Wasm theorem.

The full-entry probe at `346d7a57` failed strict translation:
`resize-entry-20261106T004336Z-positive-e8c0e464` reports unsupported THIR
`Repeat` for the actual unreachable slab initializer `[0; SLAB_RESERVED]`, plus
generic PageSource/closure correspondence mismatches. That result is unqualified.
No runtime rewrite or verifier extension was used to bypass it. A logical
raw-reference cast in the first owning precondition also reached an unsupported
frontend `RawBorrow`; ordinary checked alignment admission replaced that syntax.
Early owning clients exposed missing ultimate-token frames and original loan
holders; their 84/89 and 85/87 populations were refused before the final proof
closed. No extra premise or trusted algorithm was added to repair them.

Next: separately qualify narrow frontend support and full same-call entry
correspondence, then connect the actual Nyxus backend. The optional nonzero-old
`grow_zeroed` consumer is deferred because that backend bridge is still missing;
it is not replaced with a success stub. Its old-size-zero `allocate_zeroed`
branch remains a separate obligation.

No SDK/runtime/layout change or new instruction/Wasm measurement is claimed.
Upgrade policy remains one synchronous upgrade spanning DTS rounds when needed,
without continuation migrations. Generated outputs remain ignored for review
and cleanup; no evidence is committed.
