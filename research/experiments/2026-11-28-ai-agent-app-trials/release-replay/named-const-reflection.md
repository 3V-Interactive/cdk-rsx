# Named const generics reached through reflected fields

The Wave 5 rental maintenance build crashed in `DeclaredMemory::__CDK_RSX_ABI`
when an Ashroot Hylix row field used `Text<MAX_DETAILS>`. The literal
`Text<3072>` built and passed the installed rehearsal. The original
rehearsal used SDK revision `1c29a9069366f181132c536c70254059b7e9d501`.
[Rental maintenance report](../wave-5/xx4-rental-maintenance.md)

The reduction below reproduces `expected a computed const, got AliasConst`
with the pinned Rust compiler on both wasm64 and native. It needs just
`core` and the `type_info` feature. The reported phase is const evaluation
in `write_type_id_generics`, at
`rustc_const_eval/src/const_eval/type_info/adt.rs:85:51`. The separate
native duplicate drop-glue symbol fails in code generation.
[Native drop-glue reduction](../wave-2/codegen-reduction.md)

## Reproduce and check the literal control

Run the commands with the toolchain pinned by unified revision
`bdda7f978289761e6ddf89f31bc12f83fbace3bf` (SDK tree
`53a9d2ef80ceaa3e3050a303c96e49eaedefa4b4`). The compiler is
`nightly-2026-10-15`, Rust `7df81381d027710708209f36b98d11b1c88f8d2e`
with LLVM 23.1.3. Cargo is `1.101.0-nightly (3960fa69b 2026-10-12)`.

- `rustc` executable SHA-256 `e0f499c302dd85756cd712f6da9d122937559c320a3d73af073c4433589204c2`.
- Cargo executable SHA-256 `49b12c98ea43e275d034d12f5e6541903db5a26e66bb5dd2ed50625026e020a4`.

From the repository root, create a standalone scratch crate.

```sh
repro="$(mktemp -d /tmp/rsx-reflected-const.XXXXXX)"
export CARGO_HOME="$repro/cargo-home" CARGO_TARGET_DIR="$repro/target" TMPDIR="$repro/temp"
export RUSTC_ICE="$repro"
source tools/env.sh
mkdir -p "$repro/crate/src"
cd "$repro"
cat > crate/Cargo.toml <<'EOF'
[package]
name = "reflected-const"
version = "0.1.0"
edition = "2024"

[workspace]

[features]
literal = []
EOF
```

Save this as `crate/src/lib.rs` inside the scratch directory.

```rust
#![no_std]
#![feature(type_info)]
#![allow(dead_code)]

use core::any::TypeId;

const WIDTH: usize = 1;

struct Text<const N: usize>;

#[cfg(not(feature = "literal"))]
struct Row(Text<WIDTH>);
#[cfg(feature = "literal")]
struct Row(Text<1>);

pub static ARGUMENT_COUNT: usize =
    TypeId::of::<Row>().field(0, 0).type_id().generics().len();
```

The named-width commands fail during analysis. The literal controls produce
libraries. Cargo builds the wasm64 `core` from the pinned `rust-src` sources.

```sh
rustc --edition=2024 --crate-type=rlib --emit=metadata --crate-name reflected_const \
  crate/src/lib.rs --out-dir "$repro"
rustc --edition=2024 --crate-type=rlib --crate-name reflected_const --cfg 'feature="literal"' \
  crate/src/lib.rs --out-dir "$repro"

cargo check --manifest-path crate/Cargo.toml -Zbuild-std=core --target wasm64-unknown-unknown
cargo build --manifest-path crate/Cargo.toml -Zbuild-std=core --target wasm64-unknown-unknown \
  --features literal
```

| Reproduction and control | Native x86-64 | wasm64 |
| --- | --- | --- |
| Reflected field with `Text<WIDTH>`. Emit metadata. | `AliasConst` ICE | `AliasConst` ICE |
| Reflected field with `Text<1>`. Emit a library. | Pass | Pass |
| Direct `TypeId::of::<Text<WIDTH>>()` with `.generics().len()`. Emit a library. | Pass | Pass |
| Reflected field with `Text<WIDTH>` and `.size().unwrap()`. Emit a library. | Pass | Pass |

The direct and size controls replace the reflected `TypeId` expression and
the `.generics().len()` call respectively. The first reduction also failed on
both targets with `WIDTH = 3072` and a `Text<WIDTH>` containing a `u32` length
and inline `[u8; N]`. The shorter reproduction needs only a zero-sized
const-generic field.

## Deferred evaluation control

The full maintenance app passed its earlier check-only build. To reproduce
that timing in the small crate, replace the static with this generic
associated constant and a function that uses it.

```rust
struct Table<R>(core::marker::PhantomData<R>);

impl<R: 'static> Table<R> {
    const ARGUMENT_COUNT: usize =
        TypeId::of::<R>().field(0, 0).type_id().generics().len();
}

pub fn argument_count() -> usize {
    Table::<Row>::ARGUMENT_COUNT
}
```

The wasm64 `cargo check` passed for the named width. Running `cargo build`
without the `literal` feature failed in the associated const with the same
`AliasConst` ICE. Running `cargo build` with `literal` passed. The production
builder evaluates the corresponding ABI constant when it compiles the
canister that uses it.

The separate Wave 2 native reproduction was rerun with the same compiler.
Metadata emission passed and the rlib build failed with duplicate
`drop_glue`. Replacing its retained field with `Map<Key>`, where
`#[repr(transparent)] struct Key([u8; WIDTH]);`, passed. The Wave 5 signed
release registry already exercised this named key shape in an installed app.
[Signed release registry](../wave-5/xx8-signed-release-registry.md)
