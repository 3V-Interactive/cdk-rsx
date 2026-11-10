# Actual native callback checkpoint

This is N3 of the [seventh batch](../../../research/verification/qualifications/batch7.md). The intended sparse
`VecMemory` → `VecBounds` → retained-callback ownership handoff remains open.
The current dense client derives **safe subloans inside an admitted capability**;
it does not claim external shared references survive whole-buffer mutable admission.

## Dense-client repair and current status

The completed Opus review found a verification-authoring error in the original
mutable client: raw-derived shared slices existed before the actual dense callback
created its whole-buffer mutable loan. Those slices were not valid external
neighbor evidence under Rust's stacked-borrow rules. Kani does not implement that
alias model, so its passing report did not establish the claimed alias validity.
That interpretation is withdrawn. No SDK algorithm defect was demonstrated.

The repaired [dense harness](../../proofs/provider/kani/native_callbacks_dense.rs)
now obtains `cap.get_mut(0..32)` **inside** the actual
`with_retained_region_mut` callback, splits at 8, then splits the remainder at 16.
Shared before/after reborrows remain live while one of the first eight middle
bytes changes. Every split loan ends before `cap.as_region`, callback return and
`current.write`. Final `into_bytes` checks retain the exact arbitrary-query byte
frame and current/ultimate owner rejoin. There is no unsafe alias construction
in this client.

Both dense clients now start from arbitrary `[u8; 32]` data. Read windows check
both the exact pointer offset and `original[start + query]`; a nonuniform cover
and independent wrong-origin control distinguish the requested window from the
buffer origin. Both native result branches and exactly-once closure invocation
remain in scope. This is a bounded client over the actual implementation, not a
general Rust alias/provenance or complete `Memory` theorem.

Repair source `1fa38494662b7e7c8f1d0c481795bbe13cfe5b30` uses SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, unchanged by this work. At that source,
ten runner tests pass, and the production native compiler accepts/executes the
positive context and rejects exactly four designated cases. The new E0502
control attempts a capability reborrow while safely split neighbor loans remain
live; the previous escape/shared/overlap controls remain exact.

At frozen factory `6594b158a9c26e2cc87a7ae2654f6122b2348fc1`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, the complete default
`native_callbacks.py all` run passes with the corrected ordinary backend. The
three positive Kani harnesses discharge **21 required semantic assertions and
seven reachable covers**, with all emitted normal safety checks. Both independent
controls fail only their designated false assertion. The native positive context
and all four exact compiler rejection controls also pass again at this source.

The checked source inventory is:

| Selected source obligations | Assertions | Reachable-cover requirements |
| --- | ---: | ---: |
| Dense read and mutable clients | 17 | 6 |
| Partial-page initialization/reopen rejection | 4 | 1 |
| False neighbor-frame control | 1 designated failure | 0 |
| False window-origin control | 1 designated failure | 0 |

The corrected pinned CBMC SHA-256 is
`19577c12fe9b233a2288519b42b780b2974fd03566e9fd27a1dd98043ca69f85`, with patch
`fe28fc4c0addca30ebd2fd2cbe4080bbdf7fd869cde183e8bbbdc4ad4e80546f`. The ordinary
solver, options, checks and 90-second harness budgets remain unchanged. No solver
qualification was performed with the old installed backend for this repair.
Native compiler checks are complementary evidence, not an alias-model theorem.

Fresh sealed outputs are retained for independent review only in the ignored
`verification/tmp/` of
`playground/verification-20261105-07/callback-repair`; the log is
`callback-corrected-qualification.log` and names all five result directories.
Those receipts identify the frozen factory/SDK above; this documentation follow-up
does not supply a new proof identity or qualify the historical sparse research.

The runner parses a source-sealed local manifest and uses the common explicit
`manifest` keyword API. Production registration no longer changes the global
manifest. Synthetic report tests may temporarily patch it within their own scope.

## Historical checkpoint

The original factory `490b443d1794749f220336cb2355453b543c07d3`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, recorded two positive dense Kani
harnesses with 15 semantic assertions/five covers, partial-image rejection with
four assertions/one cover, and one exact false-frame failure. It also recorded
one sparse native execution, three compiler rejections, the exact Creusot dynamic-
trait rejection, and 444 passing verification-tool tests. Preserve those source
identities as historical model/execution results; the invalid external-neighbor
interpretation above must not be carried forward as a proved Rust contract.

The actual SDK source edges are platform `memory.rs:344` (bounds), `:450` and
`:465` (callbacks), and `memory/region.rs:100` / `:226` (read/mutable projection).
The [runner](../../tools/native_callbacks.py) stages complete unchanged Memory,
region, error and page-pool modules, then appends proof children. It does not
replace the receiver or algorithm. The [local inventory](../../tools/native_callbacks.toml)
pins complete proof files and independently names every required assertion/cover.
Missing checks, unreachable required assertions, unsatisfied covers, unrelated
failures and altered source/staging/tool/checkout receipts are refused.

Returning `Err` from this native primitive preserves the byte effect already
performed by its closure. This is not an IC rollback result. Persistent application
failures still require trap/IC execution rollback; no local journal is introduced.
No loan, guard or view crosses await.

The partial-image client starts from an actual 65,537-byte Vec. Actual initialization
rejects before formatting or changing mode, preserving its pointer, length and
queried bytes; actual `reopen_retained` also rejects the partial image. Normal
harness budget remains 90 seconds with checked loop bound ten and all default
safety/unwinding checks. Std, compiler/verifier and actual raw-pointer producer
semantics remain trusted. No arbitrary allocation history, Wasm RuntimePages
admission, physical-world or IC execution theorem follows.

## Sparse source and frontend frontier

The [native context](../../proofs/provider/native/native_callbacks_borrows.rs)
retains one owned five-page image. Actual initialization/install and three claims
produce Control/root page 0, Store page 1, Runtime page 2, Store page 3 and free
page 4 without growth. Its reviewed-field saved-image fixture is compared byte
for byte against actual initialization, then reopened/validated by production
methods. Native sparse callbacks accept Store/root windows and reject nonempty
provider, Runtime and unclaimed windows. The positive native context now also
executes the repaired dense safe-split pattern using nonuniform bytes.

Those finite executions and compiler rejections are not a formal initialization,
format-admission, sparse ownership or physical provenance bridge. Optional sparse
Kani research cases remain unqualified with their own raw/provenance premises;
this dense repair neither discharges nor broadens them. Root-byte admission does
not validate saved metadata or typed Store roots.

The [Creusot probe](../../tools/native_callback_frontend.py) requests strict erasure
against both actual callback bodies. The historical pinned `6js` frontend rejects
`dyn memory::region::RetainedBounds` before producing a certificate. The runner
accepts only that exact failure, refuses unrelated compiler/backend errors and
recovers original SDK bytes after removing staging annotations. No whole-callback
or complete `Memory` law is assumed. This does not establish whether later closure
or permission-transport obligations would succeed.

Historical five-page Kani diagnostics remain unqualified: `2d88ae5c` crashed
initialization instrumentation at an 8 MiB host stack; `f8387aa2` reached later
execution at 64 MiB but failed with status 139; `7af97652` array exploration was
stopped; `32586bd3` flattened-object bounds exceeded 90 seconds. These older
identities are not measurements or qualification of the corrected backend.

The next deductive connection remains actual `VecBounds::contains`, consuming
exclusive metadata-byte permission and actual Pool query contracts with explicit
page/count/format premises, then actual callback permission transport. Preserve
current/ultimate owner frames and safe client loans. Native byte equality must
not become a formal history bridge or assumed whole-callback axiom.

The [resource admission](provider-resource.md),
[initialization handoff](initialization-handoff.md) and
[retained-region](retained-regions-batch6.md) contracts remain predecessors:
one initialized owner, exclusive controls, validated saved authority, disjoint
live resources, actual zeroing, and explicit raw/Perm/std trust. This work does
not close native growing allocation or Wasm admission, change the single physical
stable domain shared by Hylix/Minima, or supply Minima's Nyxus metadata ownership.

Replay the default checkpoint in a clean isolated checkout provisioned with the
pinned corrected profile:

```sh
python3 verification/tools/native_callbacks.py all
python3 -m unittest discover -s verification/tools -p test_native_callbacks.py
```

`all` selects native contexts, dense positives, both false controls and partial-
image rejection; explicit `*-research` suites stay separate and unqualified.
Each run seals source, helpers, staged files, clean checkout and pinned tools
before/after. Generated output belongs only in ignored `verification/tmp/`.
