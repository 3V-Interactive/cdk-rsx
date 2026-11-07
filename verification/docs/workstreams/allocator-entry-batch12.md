# Nyxus allocator entry, batch 12

Factory baseline `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No product code changes.
This extends the [fixed direct fallback](resize-entry-batch8.md) with separate
zero-size entry, owned result-tail and finite actual SDK checks. Complete
nonempty initialization/resize dispatch and its backend ownership composition
remain open.

The [runner](../../tools/nyxus_allocator_entry.py) selects complete exact Nyxus
Allocator allocate/deallocate/grow/grow_zeroed/shrink and private resize items,
plus complete native backend allocation/deallocation/resize function bodies.
Its Kani stage retains the full actual platform Heap and priority source. It
does not supply a resize-result stub or alter the copy/classifier/zeroing code.
Staging an item does not qualify every path through that item.

The zero-size suite constructs two real, noncopy empty owners using actual
allocate and allocate_zeroed, changes their zero-size layouts through grow and
grow_zeroed, directly calls legal equal-size shrink, and drops them through
actual deallocate. Independent symbolic initial and next alignment powers cover
all 64×64 valid native zero-size pairs, including the highest bit, before
shrinking back to the initial layout. Positive assertions check returned
alignment and raw slice metadata after every resize as well as for both final
owners; the caller completes with no installed physical context. Separate
covers reach alignment one, maximum alignment and both cross-extreme pairs. The metadata
negative observes the actual returned length before asserting the wrong value;
the compiler control tries to reuse an owner consumed by resize.

The deductive suite selects exactly the private resize suffix after
`backend::resize(...)?`. Its input is a supplied real allocation, not an assumed
backend result. A checked shadow takes its exact ultimate `Perm` from an actual
`&mut [MaybeUninit<u8>]`, runs the source-selected conditional zeroing and slice
construction, and rejoins the original owner. For arbitrary valid Layout sizes
within that supplied image, it proves slice pointer/length metadata and an
exact `Seq<Option<u8>>` frame: only `[old.size(), new.size())` becomes `Some(0)`
when zeroing is requested and the new size is greater. The entire prefix and
spare image retain their exact previous Some/None states. Old layout size need
not fit the image in branches which perform no writes. Reachable owning
witnesses cover sparse initialized bytes, overwriting a previously initialized
tail byte, uninitialized spare storage, ordinary growth, shrink and empty input.
This rejoins the caller's supplied image loan, not a newly established physical
allocator authority. It does not export a typed initialized slice over
uninitialized bytes.

Four complete, hash-pinned lower standard declarations are trusted: Layout size
observation, byte-pointer add, write_bytes and raw slice metadata. The complete
Layout extern-spec block, including the witnesses' alignment-one constructor,
is pinned separately. The raw laws require the actual supplied permission,
object-size/address bounds, an in-bounds or one-past offset and a bounded write
interval. The standard pointer/provenance, permission and compiler models remain
TCB; these laws do not grant an allocation or a resize outcome. Strict erasure
checks the original suffix against the checked shadow. The original slice and
suffix remain untrusted, uncalled erasure targets with five separately
inventoried, unproved goals. The six checked functions and their independently
enumerated goals constitute the export. No new-layout alignment, dispatch,
backend-preserved prefix or old-owner consumption theorem is claimed.

Four semantic negatives retain the target body and lower laws while claiming
an incorrect start byte, end byte, spare state or prefix state. Two strict
erasure controls change the checked tail start/end. A child process separately
rejects a changed selected original body. Default Kani safety and unwind checks
remain enabled, with 90 seconds and unwind 20 for zero entry. Creusot uses
strict erasure and Why3's five seconds, depth six, one job. Tool/compiler caches
are private and the provisioned verifiers are read only.

The separate native fixture compiles against the complete actual SDK. It checks
all empty alignment powers, sparse initialized prefixes, same-class and
same-run growth, moving and alignment-changing growth, required new zero bytes,
shrinking, release to zero, a live neighbor frame, ordinary growth and refusal
retaining the old owner. It reads only known initialized bytes; uninitialized
spare bytes are not read to infer their state. These finite native outcomes do
not establish a universal resource theorem.

Complete canonical commands, working directories, per-mode environments,
scopes, targets and budgets are independently reconstructed during production
and audit, together with every staged source/configuration. Authenticated tool
identity, original factory/SDK identity, whole authored/import closure, actual
exits, assertion/cover manifests, complete freshly printed Why3 goals, reports
and aggregate child seals are bound into the original receipts. Resealed drift
tests exercise command, scope, environment, directory, target, budget and full
stage admission. Physical source trees are also reconstructed, rejecting
unlisted native project files, tail source files, Cargo build scripts, local
configuration and automatically discovered targets, even when omitted from
the staged metadata. Audit reprints original Coma goals into a fresh ignored
directory and does not mutate the sealed original outputs. Canonical Cargo
profiles require config/config.toml to be absent from the private Cargo home
and every working-directory ancestor. This is checked before and after each
producer and again during audit; private-temp resealed controls cover both
configuration names and ancestor/home discovery.

An earlier exact-source nonempty caller obtains genuine Global-owned runs
through a sole local UnsafeCell context, then performs symbolic same-run resize
with sparse initialized bytes. This preserves the full Heap implementation,
but replaces native global lock/TLS/BTreeMap representation with a local
authority seam. At producer `d53a8813a9dcce1fe805068ba19d837fc20fad4b`, the
nonempty caller reached the ordinary 90-second cap without property results;
it is unqualified and excluded from the default cohort. The separate zero
caller succeeded there. Producer `682265ec5a1155bb8e380300c8314e6bebaf79c0`
closed 47 checked tail goals with strict erasure; those historical results do
not qualify later source. No cap increase or removed check was used. Full
backend ownership, old-prefix preservation and Rust alias/provenance refinement
remain open; Kani pointer/bounds success alone cannot close them.

The complete cohort at `10ace12b3fc087e3ce930ac2973137e3e05c93b2`
returned all intended outcomes, including native exits 0/0/0, but is historical:
a subsequent probe admitted an unlisted Cargo build script. Physical input-set
reconstruction and resealed unlisted-input controls were added before final
source qualification. That cohort is not relabeled under the repaired runner.
Producer `19a6a98ea921e4a759617a37dffd7736250d4875` also completed all twelve
components after strengthening the positive zero observations. It remains
historical because canonical absence of ancestor/private-home Cargo
configuration was not yet enforced.

Reproduce from a clean producer checkout with
`python3 -B verification/tools/nyxus_allocator_entry.py all`. The default cohort
contains twelve components and excludes the capped same-run experiment. The
runner prints the aggregate map directory and seal. Reconsume originals using
`nyxus_allocator_entry.audit(output, seal_sha256, factory=producer, sdk=sdk)`
with an absolute original output path and independently supplied identities and
seal.

## Independently reviewed result

Qualified producer `eec2e979835fff9375876cc869dcf89c8217ef05`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Root independently reconsumed
the aggregate and all twelve original components, freshly printed complete
checked/original Coma goals, and checked source, clean checkout, canonical
profiles/configuration/physical stages, map and seals before and after review.
The source producer and audit both exit 0. This closure changes only these notes.

Zero entry closes 15 independently required assertions and four reachable covers
over all 64×64 initial/next alignment pairs, including immediate method outputs
and both final owners. Its report has 1,292 properties: 1,010 passed, 278 ordinary
unreachable checks and four satisfied covers, with no failed, undetermined or
solver-error properties. The metadata negative exits 1 at its designated wrong
length, retaining its reachable pre-failure cover and all other checks.

The positive tail translates/proves with exits 0/0: six complete reports,
47 independently enumerated goals and 47 closed leaves. Each of the four
semantic controls translates/proves 0/1, with exactly one intended owning-witness
goal open and all other goals closed. Both strict-erasure controls exit 1 at
the selected suffix, and the E0382 owner-move and source child controls each
exit 1 at their designated rejection. Actual full-SDK native metadata, build
and execution exit 0/0/0. These finite outcomes retain the native scope above.

The original aggregate is
`verification/tmp/nyxus-allocator-entry-20261107T031540Z-cohort-a8106aef/`.
Its `cohort-map.json` SHA256 is
`ea7a9bec694d109231075495f09e5d51a183d9124f08db829b4a84ed31e1e772`;
its checkpoint-seal SHA256 is
`9cf9a53bc65102858df983a764833de973c393b4103801cef8abfded71b952b2`.
The map records all original actual exits and child seals. Original component
paths below share prefix `verification/tmp/nyxus-allocator-`.

| Component | Original path suffix | Checkpoint seal SHA256 |
| --- | --- | --- |
| Zero | `entry-20261107T030807Z-zero-a8454d10` | `7ddc4be3aeb6929aea57f7da02abc184bb04e02ee72fd1c0b9579247c2022ff3` |
| Zero negative | `entry-20261107T030823Z-zero-negative-1049a202` | `58dd799f7de54d0fbefbfa20d11ee15a133f814c877329bf78f7b26fa34ebc91` |
| Tail | `tail-20261107T030836Z-positive-7ff3a47d` | `3d161040d5827ffc00e8727698e668bc0d533f8ef2d77e3f7108767292144fe8` |
| Start state | `tail-20261107T030855Z-tail-start-negative-aa0aae2f` | `c6394f3a73f78b832692b52f5eb496a570ef1d40f8329775f190819ad7ec71a1` |
| End state | `tail-20261107T031033Z-tail-end-negative-3ecdc7c3` | `7f5b23dc300d06c078d682eec6926e37df4ea6f3c2bf13be0a6436506f22dbab` |
| Spare state | `tail-20261107T031210Z-tail-spare-negative-c1fae47e` | `2afd075200bb09434b337d0f5a231c06403bc3037eaabe06643f17bf26f571b9` |
| Prefix state | `tail-20261107T031347Z-tail-prefix-negative-6b81f047` | `ad98906068823c7d444aa1e243c779fc7d5b708693659a3d38ee1f16abcc9ad1` |
| Start erasure | `tail-20261107T031523Z-tail-erasure-start-4d40efaa` | `f8de75a1863cf3f38eccdae8524ba7f48045411641e3452d9f16db210c21b48a` |
| End erasure | `tail-20261107T031524Z-tail-erasure-end-d9e590cd` | `dc358f16e425794eca68b79fb5b0fab0cda31f61534869b0a9a3640792b2462b` |
| Empty move | `entry-20261107T031527Z-empty-move-ad4aff9d` | `f769d0d7ca12fbeeb6b3d0e228605af3f9822a53e99767659d2fb3b4258448cc` |
| Source child | `entry-20261107T031529Z-source-control-75aa9a49` | `5159ef1fa6b87631931a1d2432fac62f6f77e00fa75bb99b6e702346064e7d3f` |
| Native SDK | `entry-20261107T031530Z-native-21c15b98` | `740966103dfc92719b8972489a05737787a55863559c5ead66bf82ed5ef12839` |

All 178 focused tests and documentation/index/whitespace checks passed at the
producer. The four raw/std leaves and complete Layout extern block remain TCB,
including valid supplied-object bounds and one-past assumptions. The five
original unproved targets, historical nonempty 90-second cap and admission
preparations remain explicitly separate. This establishes no complete backend
prefix, owner transfer, nonempty new-layout alignment, Rust alias/provenance, Wasm or IC
theorem. No product or verifier changed; the runtime-defect counter remains 2.
Original evidence is preserved for integration cleanup. No owned lane jobs or
held allocator-entry lease remain. Historical producer/artifact identities are
authoritative after this notes-only closure.
