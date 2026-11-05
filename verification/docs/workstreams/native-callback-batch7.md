# Actual native callback checkpoint

This is N3 of the [seventh batch](../parallel-batch7.md). The intended sparse
`VecMemory` → `VecBounds` → retained-callback ownership handoff remains open.
This checkpoint qualifies its **actual dense callback branch and partial-image
rejection**, preserves a genuine frontend blocker, and adds complementary native
coverage of the actual sparse branch. These are distinct results.

Qualified source: factory `490b443d1794749f220336cb2355453b543c07d3`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Product source and shared core
proofs/inventories are unchanged. The actual SDK edges are
`ver1/crates/cdk-rsx-platform/src/memory.rs:344` (bounds), `:450` and `:465`
(callbacks), and `src/memory/region.rs:100` / `:226` (read/mutable projection).
A documentation-only follow-up does not create
a new proof identity; integration must repeat source/receipt gates after merging.

## Checked results

| Check | Result at that source |
| --- | --- |
| Actual dense read/mutable callbacks | Two positive Kani harnesses; 15 required semantic assertions, five reachable covers |
| Actual partial-page initialization/reopen rejection | One positive Kani harness; four required assertions, one reachable cover |
| Dense neighbor-frame false control | Exactly its one designated assertion fails; no unrelated failed check |
| Complete actual sparse native context | One valid execution, exact full-image comparison and saved-image reopen |
| Actual sparse callback lifetime contexts | Three exact compiler rejections: escape, shared/mutable conflict, overlapping mutable loans |
| Actual callback Creusot frontend | Exact `dyn RetainedBounds` rejection; **BLOCKED_FRONTEND**, no theorem/erasure certificate |
| Runner regressions | Eight new tests; all 444 verification-tool tests pass |

The [Kani runner](../../tools/native_callbacks.py) stages complete, unchanged
`memory.rs`, `memory/region.rs`, `memory/error.rs` and `memory/page_pool.rs`, then
adds a proof child. It does not replace the callback, receiver, bounds method or
page-pool algorithm. A component-local [source inventory](../../tools/native_callbacks.toml)
pins complete proof files and enumerates required assertions/covers independently
of results. Missing checks, unreachable required assertions, unsatisfied covers,
extra failures and changed source/tool/staging/checkout receipts are refused.

The [dense proofs](../../proofs/provider/kani/native_callbacks_dense.rs) use an
actual initialized 32-byte `VecMemory`. Read range arithmetic spans native `usize`;
valid byte queries span that object. The mutable proof uses arbitrary byte values,
eight possible mutation offsets and both closure-result branches. It holds live
shared neighbor loans from the same owner, checks the write through a readable
reborrow, returns to the current mutable owner, mutates again, consumes the
ultimate owner and proves the exact final value for every queried byte. The
callback runs exactly once and propagates its result.

Returning `Err` from this native primitive preserves the byte effect already
performed by its closure. This is **not** an IC rollback result. Persistent
application failures still require a trap/IC execution rollback; no local journal
or new recovery mechanism is introduced. No loan, guard or view crosses await.

The partial-image proof starts from an actual 65,537-byte Vec. Actual initialization
rejects before formatting or changing mode, preserving its pointer, length and
all queried bytes. Actual `reopen_retained` also rejects that partial image.

These are native64 bounded checks under Kani 0.68.0/CBMC 6.11.0 and its pinned
Rust/sysroot/model closure. The normal harness budget is 90 seconds and the checked
loop bound is ten; no default safety or unwinding check is disabled. Standard
allocation, slice, raw-pointer and verifier/compiler semantics remain trusted.
This is not a generic Rust provenance, arbitrary native allocation/history,
Wasm RuntimePages admission, physical-world or IC execution theorem.

## Sparse source and frontier

The [native context](../../proofs/provider/native/native_callbacks_borrows.rs)
uses one owned five-page image. Actual initialization/install and three actual
claims produce Control/root page 0, Store page 1, Runtime page 2, Store page 3
and an unclaimed page 4, without growth. The complementary saved-image fixture
is authored from reviewed format fields, not a committed binary snapshot. Its
Vec is created by safe `Vec<[u8;8]>::into_flattened()`; the complete actual
initializer image is compared byte for byte, then the saved image is reopened
and validated by production methods.

Actual sparse callbacks admit root/Store windows, reject nonempty provider,
Runtime and unclaimed windows, preserve neighboring bytes, and permit mutation
after callback/owner rejoin. This native execution and the exact borrow diagnostics
are finite runtime/compiler checks. **They do not supply a formal initialization,
format-admission, alias/provenance or sparse ownership bridge.** The fixture is an
explicit proposed predecessor state in the optional sparse Kani research cases.
Root-byte admission itself does not validate saved metadata or typed Store roots.

The [frontend probe](../../tools/native_callback_frontend.py) requests strict
erasure against both actual callback bodies and supplies concrete closure clients.
The pinned Creusot `6jsb7a72jzazhdgzpil4sh0w75lk8a70` frontend rejects the actual
`dyn memory::region::RetainedBounds` type before producing a certificate. The
runner accepts only that exact failure and refuses unrelated compiler/backend
errors. Original methods are annotated as unverified syntax/erasure targets in
ignored staging; removing those attributes recovers original SDK bytes. No
high-level callback or complete `Memory` law is assumed. This probe does not
establish whether later closure/pointer-permission obligations would succeed.

Full five-page Kani attempts also remain unqualified. At factory `2d88ae5c`,
actual initialization alone crashed CBMC instrumentation at the normal 8 MiB
host stack. The separately recorded 64 MiB diagnostic at `f8387aa2` reached
later execution but still failed with status 139. Narrowed
saved-image/query attempts reached SAT encoding but exceeded the 90-second budget
or grew large enough to stop; array-abstraction exploration at `7af97652`
was stopped, and the safe flattened-object bounds probe at `32586bd3` exceeded
90 seconds. These historical diagnostic source identities differ from the
qualified dense/rejection source above. These are tooling/feasibility observations, not demonstrated
SDK bugs or accepted counterexamples. Explicit research suites remain excluded
from the default qualified run; their source is a reproducible next-step fixture.

The next smallest deductive step is actual `VecBounds::contains`, using the
existing exclusive metadata-byte permission and actual Pool query contracts,
with full range arithmetic and explicit page/count/format premises. It can be
staged without the `RetainedRegion` dynamic-object field. Then close real callback
permission transport once frontend support permits it, preserving both current
and ultimate owner frames. Do not replace this connection with a whole-callback
axiom or promote native byte equality to a formal history bridge.

The [resource admission](provider-resource.md),
[initialization handoff](initialization-handoff.md) and
[retained-region](retained-regions-batch6.md) contracts remain predecessors:
one initialized owner, exclusive controls, validated saved authority, live disjoint
root/payload resources, actual zeroing, and their explicit raw/Perm/std TCB. No
native growing allocation or Wasm provider admission is closed here. This work
does not alter the single physical stable-memory domain shared by Hylix/Minima,
Minima's additional Nyxus metadata ownership, or higher-layer integrity/upgrade
obligations.

## Reproduce

From a clean, provisioned isolated worktree, run:

```sh
python3 verification/tools/native_callbacks.py all
python3 verification/tools/native_callback_frontend.py
python3 -m unittest discover -s verification/tools
```

`all` runs the native contexts, dense positives, false-frame control and
partial-image rejection. Optional `*-research` suites are deliberately separate
and remain unqualified even if a future experimental invocation succeeds. Their
receipts record object representation, unwind overrides and host-stack limits.
All runs seal source, staged files, complete helper inputs, checkout and pinned
tool identities before and after execution. Generated output belongs only in
ignored worktree-local `verification/tmp/`; no raw evidence is committed.
