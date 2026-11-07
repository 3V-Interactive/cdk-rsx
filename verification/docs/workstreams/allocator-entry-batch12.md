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
This does not export a typed initialized slice over uninitialized bytes.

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
with independently supplied identities and seal. Final source qualification and
root independent readmission are pending.
