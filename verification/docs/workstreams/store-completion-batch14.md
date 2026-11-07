# Complete selected Store finalization — batch 14

Work begins at factory `4776fd2a4`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Product code is unchanged and the
runtime-fix counter remains **2**. This note defines the new scoped consumer;
final qualification is pending the common admission/tool changes and independent
review. Development passes below are diagnostics, not exported results.

## Source and lower boundaries

The [runner](../../tools/store_finalization.py) consumes the retained-directory
[conversion](store-conversion-batch10.md) and [records](store-records-batch11.md)
source builders. It retains complete production Context, Active, execute_write,
pending retirement/release, FrameRecords finalization and Buffered flush bodies.
Nothing truncates the pending loop or final cleanup, forgets Context, or replaces
its destructor. Context and its Vec/Box owners end naturally.

One explicit homogeneous carrier replaces `FrameEntry.value`'s
`Box<dyn BufferedValue>` with `Box<Buffered<Row>>`. The actual BufferedValue
implementation remains selected; its one Row instance has a pure two-byte codec
and inert durable Drop. Ordinary Drop only records transient cleanup observations.
The carrier and monomorphized cache-take/publication transformations have exact
inverse source checks. This is syntactic correspondence for a fixed instance,
not a proved unrestricted erased-vtable or ABI refinement.

Dirty finalization threads one caller-owned exclusive `&mut dyn Storage`
through execute_write, Context::finish, FrameRecords::finish and Buffered::flush.
The callback's provider entry is replaced by that supplied capability; signatures
and call/callback arguments are threaded reversibly. Inverse checks recover each
complete production body. The reuse caller also receives
that capability while its callback runs. Actual `with_storage`, provider entry
and `using` are not imported as proven contracts by that substitution. No
Storage capability can escape these fixed synchronous callers.

Image is an executable four-slot Storage contract instance owning an initialized
Box of bytes, with checked live/generation lookup, allocation/deallocation and
write/retirement observations. It is not the production Arena or a physical
Wasm lease. A valid live cache key and decoded Row are supplied at the exact
production publication suffix following decode. Public module guards, cache
miss/codec admission and the path establishing those key/native-pin premises
remain outside this consumer. Initial cache capacity one is supplied by an
actual std reserve operation, not an assumed pointer or allocation axiom.

The retained Store receiver excludes native Core/destructor-map code, as in its
lower component; Global provides actual typed allocations instead of Nyxus.
Native TLS, std/Any/TypeId, compiler/verifier models and the homogeneous carrier
refinement remain explicit leaves. Kani does not establish a general Rust alias
model, Wasm layout or IC execution theorem here.

## New callers

| Caller | Checked target |
| --- | --- |
| `clean` | Complete unchanged execute_write and Context/records finish for one clean boxed snapshot, ordinary success/Err and natural Context destruction. No provider is entered. |
| `dirty` | Complete Storage-threaded finalizer writes one dirty snapshot exactly once, frames a stable neighbor, drops the snapshot inside actual Store Active and naturally completes Context; ordinary Err still publishes. |
| `pending` | Actual Scope::create allocates a typed native module containing Box<u8>; a forgotten Detached ticket leaves it in the actual pending list. Complete finalization destroys that owner once and makes its binding stale before the dirty write. A separate real Box<u64> and stable neighbor retain their values. |
| `reuse` | Actual cache take/Any downcast moves the current Row before lawful fixture deallocation/reissue at the same slot/new generation. Complete finalization writes only the new cached generation and drops its current snapshot once; the stable neighbor and live/free partition remain intact. |

The pending caller starts with an empty Store and has unit child groups. Its
retired owner is **native module data**, not a retired Hylix Record. Its exterior
Box is an independent physical owner, not a second installed module. The reuse
caller selects actual FrameRecords::take, but does not prove Record::into_value,
Record::new, real Arena reuse or ownership of the durable descriptor. These are
four separate finite contracts, not one combined arbitrary Store history or a
complete heterogeneous frame/provider theorem.

All four callers quantify their scalar over every u8 and ordinary callback
success/Err. The source inventory declares 18 positive semantic assertions and
four mandatory reached covers. Two semantic negatives share the exact positive
helpers and assert the opposite retirement ordering or omitted dirty write;
only the designated final assertion may fail. Two separately resealed body
controls reorder pending drain after record finalization or omit the actual
write callback; canonical reconstruction must reject each before execution.

Kani keeps default pointer, allocation, overflow and unwinding checks, global
unwind4 and its existing 90-second harness cap. `memcmp.0:36` is the established
bound for the SDK's exact 32-byte contract comparisons; it does not enlarge
module/cache populations or disable a check. The outer process has a separate
180-second lifecycle cap. Every formal run records complete argv/cwd/environment,
source/product/proof pins, independently authored obligations, actual exit and
original artifact seal. Audit reconstructs the canonical stage and reconsumes
those original reports. The CLI closes its ambient helper environment before
imported native production or audit, as the lower native runner requires. The
separate public SDK/Arena native complement reuses
[the dirty-Store fixture](../../proofs/store-dirty/native/main.rs) and its exact
three process tags. It has no thin carrier or direct-Storage substitution and
remains finite native evidence, not a refinement proof.

The final source consumes batch 14's shared token-aware item selector, premise
audit and complete authored-obligation registration. These six proof files need
no unchecked-premise permits. The neutral process helper records and rechecks
the actual child command, complete environment, budget, exit and streams; the
separate native fixture consumes the shared product-environment/dependency
helper through its lower runner. All six staged programs remained byte-identical
across the common A/I helper merge; only the separately committed temporal
assertion strengthening changes proof semantics.

## Development findings and remaining frontier

The new homogeneous clean complete Store-only caller passed at `adf90f92c`
(1,325 checks and one reached cover), and the Storage-threaded dirty caller at
`7c497764e` (1,617 checks and one cover). The one-pending-owner composite passed
at `e6fd5c5b1` (2,107 checks and one cover), while its cache-take/reuse extension
passed at `bba15533d` (1,934 checks and one cover). These prototypes predate the
final runner/inventory/common-tool freeze; they are not current qualification.

The larger two-module installed-root composite had one near-cap diagnostic pass
at `acda2aa34`, then distinct-type/scalar-exterior variants capped at
`67441cb16` and `be0a42062`. No timeout or population was raised. The accepted
work target remains the smaller single-pending-owner contract above; no
installed-root or general recursive-retirement guarantee follows from it.

Adding actual provider `using` to the homogeneous cache caller failed in the
normal profile before semantic covers, including the clean no-writeback
reduction at `214d37551`. The primary failures are Vec pointer validity and an
unsupported `same_allocation` on unallocated memory, not the earlier missing
heterogeneous drop-glue diagnostic. A reserved cache, explicit provider-entry
prestate and private provider-TLS alpha rename did not close that boundary.
The cause is not established; this is no confirmed SDK runtime defect. No
pointer/undefined-function/deallocation check was suppressed. Superseded
prototype source remains in Git history; no unqualified provider caller is
registered as an accepted suite.

Full provider entry/exit, actual erased heterogeneous cache, native Core/global
allocation authority, recursive module trees, retired Hylix Record reuse and
installed upgrade publication remain open. Ordinary returned Err is not undo;
consuming conversion, retirement-invariant and provider publication failures
still require the fatal boundary. IC rollback is an execution assumption.
Migrations remain one synchronous upgrade under DTS, without journals,
continuation messages or denial modes. No performance measurement is claimed
from these proof-only sources.

## Reproduction and final status

After the common tool merge and a clean source freeze:

```sh
python3 -B verification/tools/store_finalization.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_finalization
python3 -B verification/tools/store_finalization.py audit \
  --output /original/output --seal-sha256 ORIGINAL_SEAL
```

The `all` command has four positive suites, two semantic negatives, two canonical
body controls and the separate three-tag native run: nine original artifacts.
Complete qualification and independent original-artifact audit remain pending.
Generated diagnostics/results stay ignored until reviewed, then are removed;
only authored source/configuration/tests/findings enter Git.
