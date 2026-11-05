# Sixth verification batch

Starting factory `b8a2c210feec5d7d08a313abcb389d2e38842f7c`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, 5 November 2026. This batch
extends the [foundation map](foundation.md) through ten independently scoped
workstreams. The table is a work allocation, not a claim of qualification.

| Area | Concrete target | Current status |
| --- | --- | --- |
| Native providers | Actual native image admission, empty provisioning and growth/frame boundaries | Qualified no-growth/overflow frames at `83754b54`; allocating growth and provisioning remain open |
| Wasm memory authority | Actual observation/growth wrapper composition; explicit mutable VM model and remaining physical authority | Qualified finite scalar histories at `31441eff`; physical authority remains open |
| Buddy acquisition | Actual selection/splitting loop and acquired metadata, reusing checked primitive contracts | Qualified universal split-loop/counter contract at `ca370268`; selection and physical ownership remain open |
| Buddy release | Actual release/counter/bin composition around checked coalescing; exact ownership premises | Active |
| Slab allocation | Extend selected slot checks toward general free chains and additional classes/policies | Qualified local free-head/chain effects for both policies, classes 0 and 15, at `269b8a6b` |
| Slab release | Actual slot return, list transitions and final-span release boundary | Active |
| Allocation facade | Actual zeroing/resize/failure behavior and preservation of live bytes | Active |
| Stable leases | Actual caller-supplied stable-domain authority, cached-count mismatch diagnostics and update ordering | Qualified finite scalar traces at `c6b89d40`; physical exclusivity remains a caller obligation |
| Stable I/O | Extend bounded byte checks with general range/frame contracts and actual adapter correspondence | Qualified writer/reader/rejection at `9d8bd66f`; writes through 4 GiB minus one, reads through 255 bytes, explicit native/System API assumptions |
| Retained regions | Actual checked address arithmetic, sparse bounds and safe loan projections | Active |

At most four workers run alongside the integrating agent, respecting the
repository's five-agent limit. Each area has its own Git worktree and private
mutable compiler/solver outputs; installed pinned tools remain immutable.
Workers do not install or update tools, change shared caches, add runtime
ownership machinery or introduce assumed high-level algorithms. The SDK remains
unchanged unless a real implementation defect requires a separately reviewed
repair and the normal product checks.

Acceptance requires actual source correspondence, complete freshly derived
report/goal populations, reachable valid cases, exact designated negative
controls, source/tool/configuration rechecks and an authored scope note. A
separate model, finite window, native target or conditional primitive contract
retains that limit. An unsuccessful wider attempt is not a qualified theorem.
Each contribution receives source review before integration and affected checks
are repeated on the combined source. Shared runner changes are coordinated by
the integrating agent. This work adds no proof machinery to production builds.

The first reviewed contributions are [native provider frames](workstreams/native-providers-batch6.md)
and [stable adapter sequencing](workstreams/stable-leases-batch6.md). Their
qualification notes retain the actual frozen proof identities, required negative
controls and precise remaining boundaries. In particular, verifying an unsafe
constructor's diagnostic behavior does not construct its caller-supplied
exclusive physical authority.

The next reviewed contributions check [changing Wasm observations](workstreams/wasm-authority-batch6.md)
and [partial-slab allocation](workstreams/slab-allocation-batch6.md). The former
has two native wrapper harnesses and twenty covers under explicit scalar VM
semantics; the latter has ten harnesses and sixty-six covers over exact selected
source bytes, real native objects and two representative classes. Their scope
does not extend to actual VM authority or general slab histories. Root source
review and focused tests pass. Independent worker reviews additionally found no
material issue in the admitted native-provider/stable-lease scopes or in the
candidate acquisition universal-lifting design; proof acceptance remains
separate from those source reviews.

Integration preserves every existing source pin, suite and exclusion in the
shared Kani manifest. Independent additions are merged structurally and parsed
before commitment; complete merged-source checks remain required. The SDK is
unchanged.

[Acquisition](workstreams/buddy-acquire-batch6.md) now exports conservation for
every cell of the same actual split-loop execution. Its five new reports close
36 freshly inventoried goals and 117 leaves within a 19-report/109-goal/304-leaf
pipeline; all three fault controls pass. The old fourteen producers are included
in those totals, not added again as distinct coverage. Root and a separate worker
reviewed the fixed-snapshot ghost induction and exact source boundary.

[Stable I/O](workstreams/stable-io-batch6.md) checks four positive native
harnesses/ten covers and three exact controls. Its same-execution frames use
real symbolic native objects, capped at 4 GiB minus one; reads additionally cap
the copied count at 255. The complete actual adapter and range-checker bodies
remain unchanged. Wider failed attempts and optional research retain their
unqualified status, and no actual VM or exclusive-domain admission is inferred.

The first combined-source regression run passes 354 tests at `ece9d4f1`, before
the acquisition and symbolic-I/O merges. Later combinations require their own
checks; that earlier result is not relabelled as testing later source.

Authored proofs, reusable tests and concise findings stay under `verification/`.
Generated output stays ignored and is removed after its findings are preserved.
Before cleanup, check exact repository roots, clean SDK/source, merged ancestry,
free leases and process references. Never remove another process's state.
