# Store decoded-record ownership — batch 11

Work starts at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The reviewed cohort is frozen at
factory `f66760dc82bdce10e2472bd8840a8117e7ae5db5` with that unchanged SDK.
These are native64 conditional source results, not a full Store/Hylix theorem.

## Checked boundaries

| Caller | Production behavior selected | Explicit handoff |
| --- | --- | --- |
| `any` | BufferedValue borrowed and owning Any downcasts; Box address; live/completed RefCell borrow | One initialized concrete Buffered<Row> |
| `pilot` | get's Box construction/publication suffix, real Vec growth and cached-hit prefix | Decode has produced a lawful Row; distinct live record identities and their pin are supplied; miss continuation omitted |
| `take` | Complete FrameRecords.take: borrowed-value refusal, swap_remove, owning downcast and exact Row movement | Two actual boxed entries constructed by the publication suffix; records are live and no returned raw-derived reference is used after removal |
| `cleanup` | finish's exact post-flush mem::take/drop suffix outside the entries loan | The preceding flush loop has returned successfully |
| `flush` | Buffered.flush: dirty test, RefCell borrow, actual with_encoded/codec/write and dirty clearing | Only with_storage's callback entry is replaced by the caller's existing exclusive Storage borrow |
| `transfer` | Actual take_buffered/with_current against borrowed real Context/Active; into_value's ManuallyDrop, cache removal, match and record deallocation | Only the provider callback entry receives an existing exclusive Storage borrow; a unique typed descriptor owns initialized codec bytes and its current dirty snapshot |
| `retire` | Actual take_buffered/with_current, cached Row movement and Record.Drop retirement/deallocation statements | Same exclusive Storage handoff; the descriptor stays in ManuallyDrop and is never reused after its teardown statements |

The get prefix changes only its result wrapper to Option and returns None at
its decode boundary. The publication suffix receives the decoded T. The flush,
into_value and Drop projections preserve their callback bodies, error mapping,
ordering and typed ownership operations; only provider callback dispatch is
replaced by the actual exclusive borrow. Complete original production bodies
also remain staged. Admission tests reverse these projections byte-for-byte;
canonical staging and an exact resealed omitted-flush control reject drift.
Staging a complete body does not prove unexecuted branches or callers.

The two-byte Row has a scalar and an optional nested Block owner. Its codec is
pure, exact-size and inert under ordinary Drop. Its explicit retire deallocates
that owner. Image is a concrete lower Storage contract instance with one owned,
initialized four-slot byte allocation, checked ranges/liveness/generations,
first-free reuse and exact read/write/retirement counters. It is not the
production Arena or installed IC storage authority. The cache-only callers
supply valid distinct keys and record liveness rather than manufacturing a
public module guard. Transfer/retirement callers construct one unique typed
descriptor for an actual initialized Image allocation, plus a nested allocation
and unrelated neighbor. There is no cloned descriptor or owning Box substitute.

Transfer proves that the edited cached scalar and nested handle move together,
the old cache entry disappears before record-address reuse, only the small
record allocation is freed, fresh reuse has a different checked generation,
and the moved nested allocation remains available for one explicit retirement.
The retirement caller proves cached teardown needs no stale decode and retires
its nested owner and record once while preserving the neighbor. These ownership
claims consume the stated codec, storage and unique-descriptor premises.

Borrowed Context/Active bodies are actual production native source using the
existing retained-directory projection; no fake Context/cache table or boolean
ownership state replaces them. Context is retained in ManuallyDrop. The active
callback ends before Store/directory release, and the retained Context is never
used again. Complete natural Context Drop, pending retirement, public module
admission/guards, Record.new, get-miss/decode integration, provider TLS and a
complete nonempty finish remain outside the admitted claims. Global/std/Any,
compiler and verifier models remain leaves; no Wasm/IC refinement is inferred.

## Bounds, controls and reproduction

Rows range over all u8 scalar values; flush ranges over both dirty states.
Cache growth explicitly reserves capacity1 before publishing two distinct
entries. Qualified general unwind domains are4 for publication/take/cleanup,
5 for flush/transfer/retire, and16 for direct Any ownership. Image has four
2-byte slots; transfer/retire use one nested owner, one record and one neighbor.
All default Kani safety and unwinding checks stay enabled, with normal90-second
harness caps and no stubs or suppressed properties.

Every source-authored assertion and cover, including shared protocol helpers,
has an independent obligation selector. Three semantic negatives call the
byte-identical positive helpers and must fail only their designated false
moving-address, dirty-after-success or old-block-survival assertions; their
reachable covers and all helper assertions remain required. The separate
exact omitted-flush source control checks canonical source admission.

The unqualified `pipeline-research`, `lifecycle-research` and `finish-research`
callers retain reproducible approaches that reached their normal90-second caps
without a completed safety result. A combined transfer/full empty-cache finish
at `c4f45de6` also capped; its cleanup suffix is the qualified handoff.
They are excluded from `all`; increasing a
bound or treating a cap as success is not the decomposition used here.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/store_records.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_records
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

The runner requires a clean frozen checkout, exact canonical staging, pinned
immutable tools, independently inventoried assertions/covers, actual process
exits/reports and sealed original artifacts. Audit reconsumes those originals
and rechecks source, command, environment, scope, tool and obligation bindings.
Translations, binaries, logs, reports, receipts and maps remain ignored.


## Reviewed qualification

The original `all` driver exits0. Seven positive harnesses pass all28 authored
assertions and eight mandatory covers. Each semantic negative exits1 only at
its designated false assertion; all13 shared helper assertions and three
negative covers remain admitted. The separate exact omitted-flush body control
rejects the canonical source change without a proof search. Default safety and
unwinding checks, the normal90-second caps and the4/5/16 domains above remain
unchanged.

These are original ignored outputs under `verification/tmp/store-records-`:

| Check | Original suffix | Child exit; authored assertions/covers |
| --- | --- | --- |
| Omitted flush body | `flush-body-17f0903b` | Exact source rejection |
| Publication/cached-hit prefix | `pilot-aebae4a7` | 0; 4/1 |
| Complete take | `take-a1c4cfee` | 0; 4/1 |
| Post-flush cleanup suffix | `cleanup-eec5dfae` | 0; 2/1 |
| Exclusive-storage flush projection | `flush-f64f9432` | 0; 4/2 |
| Context/cache transfer projection | `transfer-45d12cfb` | 0; 6/1 |
| Cached nested retirement projection | `retire-db68161d` | 0; 3/1 |
| Actual Any ownership | `any-5c229d1a` | 0; 5/1 |
| False moving-address claim | `move-negative-78e6a9cd` | 1; 4/1 |
| False dirty-after-flush claim | `dirty-negative-9d249e27` | 1; 5/1 |
| False old-block-survival claim | `reuse-negative-d306127b` | 1; 7/1 |

Original `store-records-final-map.json` binds all11 exact directories and
completion seals, SHA256
`15c65d297f9fc255838f6abbbed5dfa291ff4187917669aac3cb389ba834aed5`.
`store-records-final-driver.log` retains the original driver output. Each run
retains its source/tool/input record, canonical stage, complete report, actual
process exit and completion seal. Integration independently rebuilt the exact
selected bodies/mutation and readmitted all11 originals, checking their source,
fragment, scope, manifest, command, environment, tool and report bindings. This
was an audit of original results, without a new compiler/solver run. Historical
producer identities remain authoritative after this notes-only closure; output
retention is not promised.

All11 lane admission tests, documentation/index checks and whitespace checks
pass. Factory and SDK were clean at qualification; the final process/lease audit
found no owned proof jobs and a free lane lease. The worktree and ignored
original artifacts remain for integration cleanup. No runtime defect or SDK
change was required; the runtime-defect counter remains2.

These conditional results consume the supplied decoded-value/liveness, codec
and four-slot Storage contracts. They cover the exact cache suffixes and
exclusive provider-callback projections specified above, excluding complete
provider TLS, public guards,
nonempty frame finalization, pending retirement or natural Context destruction.
