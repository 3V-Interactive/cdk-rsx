# Minima byte effects and publication: batch 10

This work starts at factory `3ff940dde800ead055103b39dca945593dc9432e`, with
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No SDK source changes.
Running application data preservation is the priority; synchronous upgrades,
IC rollback and retained Nyxus metadata remain separate dependencies.

The final complete cohort passed at factory
`23366436434204d9793b195ff944cedf4988e5b6`. Root independently reconsumed the
original formal, protocol, body-control and native artifacts before this
notes-only closure. These are conditional component results with the explicit
source normalizations below, not a whole-engine or IC semantics proof.

## Owning byte theorem

The Creusot component supplies one exclusive initialized native slice. Its
concrete Image writer checks the complete requested range before mutation and
copies the source at its actual origin. The checked body is byte-identical to
the supplied implementation and passes strict erasure. Its contract describes
every destination byte, all unchanged bytes, exact success/refusal and rejoining
the original mutable slice. The pinned standard `copy_from_slice` contract is
an explicit library leaf; there is no assumed page-clear callback.

A source specialization executes the complete sixteen-node Minima clear loop
with production 4,096-byte nodes and 65,536-byte pages. Quantified postconditions
cover every byte and the complete exterior frame. This is not inference from
one zero byte. The same exclusive Image is then passed through the actual
single reused-page branch, its full-width slot generation change and Hylix's
actual Vec destination push. The theorem preserves the other slot, existing
mapping and every byte of the header and neighboring live page. A dirty owning
caller rejoins the original allocation after publication and reads arbitrary
positions in all three pages. Separate callers check nonuniform copy origin
and out-of-bounds refusal without changing any original byte.

The source seam admits two metadata rows, physical page one on the free list
and one existing live mapping to page two. It excludes fresh growth, collection
directory publication and arbitrary allocator histories. The complete original
claim_pages body is selected independently for fresh bounded Kani protocol
checks with both actual destinations and ordinary capacity refusal. Those
recorders own no physical bytes and do not import the new byte theorem.

## Explicit source and ownership boundary

The pinned frontend rejects an actual local static reference (`StaticRef`), a
local array-repeat expression under erasure (`Repeat`), and a captured abort
closure under this generic specialization (`UpvarRef`). Those failed translation
attempts are not proofs. The source map therefore performs exactly these steps:

1. Specialize the generic receiver and Memory writer to the supplied Image.
2. Replace only local static ZERO construction by a separately proved node
   constructor with the same complete `[0; NODE_BYTES]` expression.
3. Replace the aborting Result extraction by standard unwrap. The successful
   writer result is proved at every call; this theorem supplies no abort effect.
4. Wrap exactly the selected reused branch, then inline the actual linear
   destination's one-statement push body.

Strict erasure compares checked bodies to that explicit staged specialization,
not to the complete unchanged production clear/claim_pages functions. The runner
seals original source, transformed source, exact mapping and proof inputs. A
resealed destination mutation must fail canonical source admission; a separate
changed shadow must fail erasure. Logical controls falsely claim a changed
neighbor byte and wrong nonuniform copy origin, with every other generated goal
still required. Complete authored assertions and all emitted/imported Coma goals
are inventoried independently before proof search. Original-derived erasure
methods and Clone producers remain explicitly classified as unproved, and no
checked client may call them.

The Image is an actual native slice owner, not construction of the IC stable
world. Rust borrow, Vec/slice, compiler and the pinned verifier/library laws are
premises. Global represents only the Nyxus allocator parameter. No retained
Rc/RefCell binding, Nyxus allocation origin, engine-wide invariant, Wasm mapping
or System API theorem is inferred. In particular, a separately instantiated
allocator may not acquire the same backing bytes.

## Native and failure complement

A fresh complete-SDK native client checks both Collection and Hylix dirty reuse,
all 65,536 bytes, all sixteen actual copy ranges, unchanged full header/neighbor
frames and exactly one final provider destruction. A failure after seven successful writes traps
through actual Shared::clear before the new mapping is published. The native
host inspects required old frames and discards that failed execution. Slot
metadata may already have changed: this is quarantine evidence, not rollback
or an ordinary returned Err. IC whole-execution restoration remains an explicit
host law. No write continues on the failed arena.

The native helper also requires the existing exact duplicate-view panic and
source-bound owner-move E0382 rejection. Toolchains, offline dependencies,
compiler/environment, executables, original receipts and actual exit statuses
are freshly bound. Kani never sources the product compiler environment.

```sh
PYTHONPATH=verification/tools python3 -m unittest test_minima_bytes
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/minima_bytes.py all
```

Normal prover budgets and Kani safety/unwind checks remain enabled. Generated
translations, reports, receipts and binaries stay ignored for independent root
review. No production layout, registry, scan, journal or runtime check is added.

## Reviewed qualification

The final `all` driver exited 0. Its original artifact map is
`verification/tmp/minima-bytes-final-all.log`, SHA256
`1a4e19be900e7a333aa8012f4245ecf25277ffde80737c65fc5cc3ee31da9149`.

| Component | Original output | Result |
| --- | --- | --- |
| Byte theorem | `minima-bytes-20261106T180932Z-positive-968e50dd` | Seven reports; all 37 complete goals close, including eleven authored assertions |
| Neighbor control | `minima-bytes-20261106T180941Z-neighbor-b0603a0c` | Same complete goal identities; exactly one designated open leaf |
| Copy-origin control | `minima-bytes-20261106T181037Z-origin-dfd28130` | Same complete goal identities; exactly one designated open leaf |
| Erasure control | `minima-bytes-20261106T181128Z-erasure-644f0379` | Exact designated changed-writer rejection |
| Canonical body control | `minima-bytes-20261106T180847Z-body-control-00675cfb` | Resealed altered clear destination refused |
| Collection protocol | `minima-publication-20261106T180850Z-collection-5a873f4c` | Actual generic source passes |
| Hylix protocol | `minima-publication-20261106T180903Z-linear-37207234` | Actual generic source passes |
| Capacity refusal | `minima-publication-20261106T180916Z-rejected-934ed726` | Actual generic source passes |
| Ordering control | `minima-publication-20261106T180925Z-ordering-39f4a638` | Only the designated false assertion fails |
| Complete-SDK native | `stable-authority-20261106T180839Z-native-d4ca1158` | Accepted compile/run, exact duplicate-view panic and E0382 move refusal |

Root checked every original source/stage/tool/library/fragment binding, actual
formal process exits and logs, complete generated goal inventories and original
reports. A temporary exact copy of the original Coma files allowed independent
goal enumeration without changing the already completed producer or rerunning
proof search. All seventeen explicitly unproved goals in five original-derived
files remain classified separately. Native review covered 397 source bindings,
1,217 dependency files and thirteen sealed artifacts, compiler/Cargo/environment,
exact output and the helper's required process outcomes. The audit ran no
compiler, verifier search or native witness.

The 27 focused new/shared tool tests and documentation/index checks passed.
Earlier translation-only StaticRef/Repeat/UpvarRef failures led to the declared
specialization. Initial frozen `e95fec44` stopped at the independently complete
original-goal inventory gate; no logical result from that stopped attempt was
admitted or substituted for this final cohort. Jobs ended and the lane lease
was released. Evidence remains ignored until root cleanup; these historical
identities do not require permanent generated-output retention. The confirmed
runtime-fix counter remains **2**.
