# Minima byte effects and publication: batch 10

This work starts at factory `3ff940dde800ead055103b39dca945593dc9432e`, with
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No SDK source changes.
Running application data preservation is the priority; synchronous upgrades,
IC rollback and retained Nyxus metadata remain separate dependencies.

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
