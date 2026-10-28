# Build-time persistence qualification

28 October 2026. The exact same-compiler allocator experiment passed populated
old→new→old KEEP, writes in both directions, rejected-contract checks and rollback.
An experiment-only approval then drove an ordinary default-registry build, whose
different Wasm received a separate passing lifecycle run. **The primary SDK's
approved index remains empty.** Heavy16 RRT/RRts regression qualification is
separate and pending; this record makes no new performance claim.

The implementation is SDK
`84bfeb47f509230d073338d75b64bf7e91497359`; the frozen candidate is
`babd5999c0cffce868fbbd2541b264351cf6fa9d`. The harness source receipts identify
`d840e6bb69e055d9daef0d9da8d7d5dd310bfd7e` plus captured working-tree files.
See the pinned [SDK contract guide](https://github.com/Neutrinomic/cdk-rsx/blob/84bfeb47f509230d073338d75b64bf7e91497359/docs/compatibility.md)
and [qualification tool](https://github.com/Neutrinomic/cdk-rsx/blob/84bfeb47f509230d073338d75b64bf7e91497359/ver1/tools/qualify-compat.py).
These historical source pins are independent of future current-documentation pins.

| Stage | Recorded outcome |
| --- | --- |
| Frozen source pair | One Nyxus helper adds `.cast::<u8>()` to an already `NonNull<u8>` pointer; same compiler, standard library, target, flags, features and application sources |
| Exact plan | Two changed raw scopes proposed: compiler/wasm64 and the Nyxus allocator recipe; no application declaration or physical/root-digest alias |
| Baseline native gate | 1,023 passed, 0 failed, 10 ignored across 122 Rust result blocks; 12 builder/helper and 13 coordinator Python checks passed |
| Candidate native gate | The same 1,023 / 0 / 10 Rust totals and 12 + 13 Python checks passed on the separate frozen candidate tree |
| Provisional candidate B | All eight real IC lifecycle checks passed against the distinct baseline executable |
| Missing-IC-gate report | Approval rejected; a serialized rerun against an already approved experimental index records identical before/after index hashes |
| Portable experimental approval | Relocated registry loaded two aliases using only its five local record files |
| Ordinary build C | No candidate flag; experiment registry selected the same 48 effective policy identities as B; whole Wasm bytes differed |
| Ordinary C lifecycle | All eight checks passed again with C's own artifact hash |
| Heavy16 RRT/RRts | Separate regression work pending at this capture; no result imported into these gates |

The candidate's complete production diff is the
[identity-cast patch](evidence/reviews/source-patches/candidate-nyxus-cast.patch).
The compiler scope changes because its conservative tooling closure includes
that allocator source; **no compiler, LLVM or standard-library upgrade was
qualified**. The [review](evidence/review.json) states unchanged read/write
interpretation for both exact scopes and the shared-class invariant. This is a
bounded demonstration of the mechanism, not approval of arbitrary future SDK
optimizations or automatic transitive semantic equivalence.

The [plan](evidence/plan/plan.json), [suite](evidence/suite.json) and
[qualification report](evidence/qualification.json) pin source, helper, tool,
server and artifact inputs. Build-time resolution substitutes an identity only
for an approved exact context/scope/raw tuple. Unknown inputs keep their own
identity. Actual physical graphs, owner declarations/sources/dependencies,
encoded widths and runtime root/slot checks remain outside the aliases. The
producer/declaration split starts a fresh prototype contract frame; this does
not qualify pre-inventory images from the
[earlier kernel preparation](../2026-10-27-kernel-preparation/README.md).

Each raw/prepared inventory contains 48 policy scopes. These inventories record
raw/effective policy inputs, **not the full physical graph or root digest**.
Both roots omit predecessor catalogs and schema conversion. Successful actual
KEEP therefore exercises the unchanged current-catalog admission guard on the
matching target before retained pointers open. Inventory equality alone would
not establish this result.

The [first IC result](evidence/ic-result.json) binds all six artifact roles and
the frozen PocketIC binary. Old code first commits 256 Minima and Hylix entries,
SlotArena/generation state and a 100,000-byte blob. Independent formulas check
all values. Unqualified code, a layout/declaration change and a separate owner
meaning change reject before opening the image. New code then restores, writes
and shrinks the blob to 6,000 bytes. Update and late-restoration traps preserve
the earlier snapshot and complete stable bytes. Original old code reopens those
new writes, makes fresh old-code writes, then the candidate opens them again.
The trusted runner checks the full images; the small result stores hashes,
stages and assertions rather than a second serialized memory snapshot.

The layout probe changes `revision: u64` to `u128` and also changes its frozen
owner declaration. It proves combined physical/owner incompatibility rejects;
it does not isolate which digest dimension differs first. The separate meaning
probe changes an explicit dependency while preserving fields and representation.
Layout, meaning and trap companions retain the qualified SDK inventory; the
unqualified companion retains the raw candidate inventory. Their outcomes are
not accidental feature/context mismatches.

Approval exists only in the third experimental SDK tree C. Its
[portable index and records](evidence/approval/approved.json) retain the exact
reviewed payload and detached evidence. The
[existing-index rejection receipt](evidence/rejected-existing-approval.json)
and [relocation receipt](evidence/registry-relocation-proof.json) are actual
executions, separate from mocked coordinator tests. The
[ordinary-build proof](evidence/default/approval-proof.json) records equal
component policy identities, not byte equality or automatic whole-binary
qualification: B is `792fe56679c55fd2000452a72b6b12e839e32fae49c0e5137c591db20ad44da8`,
C is `661bf073c0ce7a5657f23c20a934618a0e64dc64010d34759f583f47b01325eb`.
C has its own [eight-check lifecycle result](evidence/default/lifecycle-result.json).
The [primary empty-index snapshot](evidence/primary-approved-empty.json) is not
replaced by this experimental approval.

The first smoke build rejected missing inventory because the custom-section
name had an incorrect literal prefix; its failure log is retained. The
preliminary R2 emitter retained 48 records but duplicated their initialized
data. R3 uses `#[used(compiler)]` and the literal private custom-section name.
The recorded [official LLVM section listing](evidence/metadata/smoke-r3-sections.txt)
shows the 31,937-byte private section still present. R2→R3 active DATA segments
drop from four to three, while `data_end` and the startup reset span fall by
31,936 bytes; prepared size changes from 458,004 to 426,010 bytes. Those are
preliminary artifact facts, not application instruction measurements. All final
role bundles retain 48 records and three active DATA segments.

Original [peer reviews and source hashes](evidence/reviews/) are copied without
rewriting their phase-specific pending statements. The later
[default-build peer receipt](evidence/reviews/default-evidence.md) is separate
from the earlier provisional-pair review. Original native,
build, failure and lifecycle logs are deterministic gzip files; the
[capture index](capture-index.json) records compressed and uncompressed hashes.
Six qualification-role bundles plus ordinary C and preliminary R2/R3 metadata
are retained without Wasm, executables or full source archives. Their exact local
paths, sizes and hashes remain in [local references](evidence/local-references.json).
Those paths may be unavailable in another clone and are not a portable rebuild
promise. Verify the captured packet with `python3 -B verify.py`; the index lists
every other file and deliberately excludes itself.
