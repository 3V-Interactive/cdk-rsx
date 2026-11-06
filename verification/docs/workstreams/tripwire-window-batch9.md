# Tripwire windows and initialized publication — batch 9

This B9-9 lane uses SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.
The initial factory is `c4514cacc17823985e10cdf3cbfbc417d093f5ff`.
Runtime-fix counter remains **2**; this lane found no runtime defect.

## Contract and boundary

The [runner](../../tools/tripwire_window.py) stages the **complete unchanged**
actual `Source`, `SliceSource`, `SourceWindow`, `BytesView` and error modules.
Only a Kani proof-module suffix and a separate crate shell are added; there are
no annotations, rewritten algorithms, trusted replacement methods, modular
contract dispatch or product changes. Exact bytes are checked independently of
receipts before accepting a report. An altered source shadow remains rejected
even when its local receipt is resealed.

Eight positive ordinary-Kani callers check:

- Full native64-domain `new`, nested `slice` and `absolute` arithmetic, using
  independent u128 extent predicates and the same original source object.
  Constructors/slicing/arithmetic make no copy calls. Empty/end/maximum,
  reversed, out-of-window and overflow cases have explicit reachable covers.
- A separate explicitly **unadmitted internal arithmetic seed** checks the
  second origin-addition overflow guard. Its malformed windows are not claimed
  reachable from the public constructor. For a valid public window this
  overflow is excluded by its already-proved extent invariant.
- An actual 12-byte SliceSource, a nonzero-origin parent and nested child, and
  full-domain offsets with 0–4-byte requests. Actual initialized/uninitialized
  copies preserve exact original bytes and the destination complement; native
  borrows retain the original pointer. Empty one-past-window calls do not
  dereference or fetch. Initialized destination loans end before the complete
  destination owner's untouched tail is checked.
- Actual `BytesView::read_in(Global)` over an 8-byte SliceSource with 0–4-byte
  requests. A successful Vec has exactly the requested initialized bytes.
  Empty owners return before reading the source, including an explicitly
  unchecked private-view start of `usize::MAX`.
- Nonempty partial-write Err, a safe equal-length initialized **foreign** Box
  slice, and a safe shorter initialized destination prefix. The real caller
  returns `Error::Source` and publishes no successful Vec owner. Foreign
  fixtures explicitly leak their small allocation to supply the returned
  reference lifetime; that fixture is not an allocator-release theorem.

The publication claim concerns the returned API owner. Actual source binding
retains the real early-Err paths and the pointer **and** length checks before
`set_len`; there is no trace-instrumented theorem about every internal Vec
length state or unwinding. Full generic Source behavior remains an author law:
source length/content stability, correct requested bytes, and successful exact
initialization/origin are not inferred from a safe trait implementation.
The caller defensively rejects the concrete safe law violations above.

Kani 0.68.0, its pinned Rust/CBMC, and its ordinary standard-library/allocator
models are explicit TCB. All byte storage is concrete and owned; numeric bounds
are not used to manufacture physical permissions. Global's small successful
allocations are checked under that model; allocator-failure behavior, arbitrary
allocators, resource exhaustion, moving provider memory and destruction histories
are outside this result. This is native64 bounded memory qualification, not
Wasm/IC ABI or `msg_arg_data_copy`, generated Request/Nested/List, UTF-8, parser,
Wire, arbitrary lifetime/compiler or whole SDK correctness.

## Qualification and controls

The [manifest](../../tools/tripwire_window.toml) is authored from proof source,
not successful output. Every declared assertion must be reachable and every
cover satisfied; the complete selected harness population and all compiler
safety properties are checked. Five independent semantic negatives retain true
facts and fail exactly the declared wrong origin, overflow, partial-publication,
foreign-publication or short-publication assertion. Six resealed altered-body
controls cover actual new/slice/absolute, SliceSource read, and the two real
publication guards. They are admission controls, separate from logical proof.

The finite [native caller](../../proofs/tripwire-window/native/main.rs) compiles
these same complete modules with the pinned production compiler. It exercises
nested copying/borrowing/uninitialized storage, an owned nested-window read,
maximum empty boundaries, partial errors, and both wrong-returned-span cases.
It is a separate finite complement, not full crate/generated-code or IC
qualification. Its original native record retains source/checkout/compiler,
stage/executable/log hashes and both exits. The consumer verifies the original
record hash rather than reconstructing a record from current artifacts.

Run from a clean frozen checkout; the integration owner provisions immutable
read-only tools, and no installation/update/product environment is used:

```sh
python3 -B verification/tools/tripwire_window.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_tripwire_window test_kani
```

Every run uses fresh ignored `verification/tmp/tripwire-window-*` outputs,
private Cargo environment/cache, a component lease and original input receipt.
The runner rechecks source, SDK, tool and staged identities after execution.
Generated reports and native tickets stay ignored for review.

## Initial feasibility and refused attempts

At clean `5b0fbede`, the two unchanged-body dyn Source/window callers passed:
`tripwire-window-20261106T151132Z-windows-e97019c6`, child/outer exit 0,
2,921 ms aggregate solver time. At `60e4428d` the first publication attempt
`tripwire-window-20261106T151329Z-publication-e0c4358f` was refused at the
frontend because the proof module omitted its `SliceSource` import; no result
was qualified. Only the proof import was corrected.

At `18deb7a0` the four real publication callers passed in
`tripwire-window-20261106T151407Z-publication-9b4c69fc` (child/outer 0,
8,627 ms), and two real read/frame callers passed in
`tripwire-window-20261106T151438Z-reads-fc26f8cb` (child/outer 0, 6,387 ms).
These identities remain historical; final source/negative/native qualification
is recorded below after the complete cohort runs at its clean freeze.

Draft tool checks also exposed test-local suite registration leaking into the
shared Kani test process. The local test now restores both registries on teardown.
Shared staging tests correctly refused the still-uncommitted draft; the complete
command must run after the clean freeze. Neither event is a product defect or
formal pass.

## Final frozen cohort

Qualified factory **`f02318bbc05bd07f110b50e35acc66c529318549`**, same SDK16.
`python3 -B verification/tools/tripwire_window.py all` completed with outer exit
0. The three positive suites close **8 harnesses, 31 reachable authored
assertions and 21 satisfied covers**; aggregate solver time is 25,160 ms.
Their complete reports also retain 2,404 successful authored/automatic checks
and 32 unreachable compiler-inserted safety sites. Those unreachable sites are
not counted as proved authored claims; no required assertion is unreachable.

All output names below are beneath ignored `verification/tmp/`:

| Suite | Exact output ID (prefix `tripwire-window-`) | Child exit |
| --- | --- | --- |
| Windows | `20261106T152131Z-windows-0a805b28` | 0 |
| SliceSource reads | `20261106T152147Z-reads-18cabec9` | 0 |
| Owned publication | `20261106T152206Z-publication-27dd207c` | 0 |
| Wrong nested origin | `20261106T152241Z-origin-negative-d2142aa7` | 1, exact assertion |
| Missing overflow refusal | `20261106T152252Z-overflow-negative-a823e335` | 1, exact assertion |
| Publish partial error | `20261106T152300Z-partial-negative-7c56d735` | 1, exact assertion |
| Publish foreign bytes | `20261106T152313Z-foreign-negative-ed277f0e` | 1, exact assertion |
| Publish short prefix | `20261106T152330Z-short-negative-3ce75750` | 1, exact assertion |

Six body controls rejected the resealed altered program before proving:
`20261106T152121Z-new-body-control-50a59f74`,
`20261106T152122Z-slice-body-control-68674cab`,
`20261106T152123Z-absolute-body-control-b9128593`,
`20261106T152124Z-pointer-body-control-91f02b54`,
`20261106T152125Z-length-body-control-3edb4a62`, and
`20261106T152126Z-source-body-control-f28e9643` (same prefix).

Production-native output `20261106T152119Z-native-94ede408` compiled and ran
with exits 0/0 and exact `TRIPWIRE_WINDOW_NATIVE_OK` stdout. Original native
record SHA-256:
`f26cbb141ee9bb83a586ccef298eee23ff5a67f15feea014001dd36ce7e91547`.

The clean-freeze combined unit command passed **58 tests** in 26.667 s.
Documentation checked 1,779 links across 283 Markdown files; research indexes
and `git diff --check` passed. No runtime/compiler flag, representation or SDK
implementation changed; there is no product instruction/Wasm-size change.

A post-run **local author reconsumption**, not independent integration approval,
rechecked all source/SDK/tool identities, exact staged modules, complete raw
report inventories, every negative failure and original native hashes. Its
ignored `tripwire-local-reconsumption.json` records all original report, log and
input-receipt hashes, SHA-256
`58818e6321f9f721ffbb89baa7f1d4d4a32b9a048cb9e444f33c03d59998ee09`.
The following commit changes only this result note; it does not relabel the
proof's factory identity.
