# Reconstruct the flat prototype

The consuming API is not currently installed on main. This source-only patch
contains all six changed SDK files, including full contents of the four new
files, independently of the experiment branch's future availability.

- Base: `1eadee26811bbee62521ae24abee52154adda695`.
- Candidate: `6c8f9990839637badef9fdd8a98ada9b6f39571e`.
- Patch SHA256: `6802da474e32805cfa3d0175faf6c8a2f159913b86eace3ae9dcb39ee4a64f01`.
- Full reconstructed SDK inventory SHA256:
  `1a5bcbac0016e7e64b83063dcc0d90e383d23c45157ed2de82f47edd86918340`.

The patch uses zero context, full object IDs and literal new-file contents. Apply
it only to the pinned base, with `--unidiff-zero`. A temporary Git index was
loaded from that base, patched, and compared with the candidate's complete
`ver1` tree: no difference. The ordinary candidate also passed the reverse-apply
check. [reconstruction.json](reconstruction.json) records that read-only proof;
no current SDK file was changed during reconstruction verification.

From a qualified main checkout containing this research directory, construct a
separate checkout. The commands below reuse its existing pinned toolchain/cache;
they do not require the source candidate branch:

```sh
ORIGINAL_ROOT="$PWD"
DRIVER_RESEARCH="$ORIGINAL_ROOT/research/experiments/2026-10-17-bulk-migration/driver"
PROTOTYPE_ROOT="$ORIGINAL_ROOT/tmp/consuming-flat-reproduction"
git worktree add --detach "$PROTOTYPE_ROOT" 1eadee26811bbee62521ae24abee52154adda695
git -C "$PROTOTYPE_ROOT" apply --check --unidiff-zero "$DRIVER_RESEARCH/source/flat-consuming.patch"
git -C "$PROTOTYPE_ROOT" apply --unidiff-zero "$DRIVER_RESEARCH/source/flat-consuming.patch"
mkdir -p "$PROTOTYPE_ROOT/research/experiments/2026-10-17-bulk-migration/driver"
cp "$DRIVER_RESEARCH/compile-contracts.py" "$PROTOTYPE_ROOT/research/experiments/2026-10-17-bulk-migration/driver/"
ln -s "$ORIGINAL_ROOT/ver1/.cargo-home" "$PROTOTYPE_ROOT/ver1/.cargo-home"
ln -s "$ORIGINAL_ROOT/ver1/.rustup" "$PROTOTYPE_ROOT/ver1/.rustup"
cd "$PROTOTYPE_ROOT"
python3 ver1/tools/source-manifest.py "$PROTOTYPE_ROOT/source.sha256"
cmp "$DRIVER_RESEARCH/evidence/source-flat-final.sha256" "$PROTOTYPE_ROOT/source.sha256"
```

Then run the native/static commands in the [driver report](../README.md), choosing
a fresh evidence directory and a distinct Cargo target directory. The IC lane's
research builder can instead use `--sdk "$PROTOTYPE_ROOT/ver1"`; fixture and
output/source pins are owned by that lane. Do not point a consuming fixture at
unpatched main and infer an SDK failure from the missing research APIs.

This archive is for reproducing the explicitly narrow flat proof. Its presence
is not acceptance of dormant product code, opaque-child support, arbitrary
graphs or a general destructive migration contract. A superseding child design
needs its own source pin and qualification.

## Diagnostic P1

The separate `payload-only.patch` reconstructs
`2c0564e706ca54f64747df37eb055b2535a5506c` directly on the same base; it contains
the full prototype, not an incremental patch on `flat-consuming.patch`. Choose
one patch. For P1, substitute `payload-only.patch` for both apply commands above
and `evidence/source-payload-only.sha256` for the inventory comparison. Its patch
SHA256 is `abbda5dce4d1e8eb8bc1a4a23c7b7073422f8a93eaf1adfb6fbc297d25a7ecf8`;
SDK inventory SHA256 is
`11bbd6e2648a82d6153a415f45c529dc8887677a3c4b59ed97b12dd93cbee41a`.
[reconstruction-payload-only.json](reconstruction-payload-only.json) records its
independent exact-tree verification. See the [P1 report](../payload-only.md)
for the original and targeted gate failures and the precise changed policy.
Both source variants are rejected this round; reconstruct them only for research.
