# Conventional Rust workflow registration

Source lane: `0363af02`, isolated registration worktree. Main Newstack and the
SDK were read-only. This is build-time authoring work; it changes no runtime,
transport, memory representation, persisted schema, workload or performance
qualification.

## Authoring surface

Applications declare each graph once in their Cargo build script:

```rust
use cdk_rsx_takt_generator::{build_workflows, workflow};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    build_workflows([
        workflow!("src/workflows/local/local.takt.json"),
        workflow!("src/workflows/shared/shared.takt.json")
            .module("Api", "crate::api"),
    ])?;
    Ok(())
}
```

The macro expands to `Workflow::new(document, include_str!(...))`. Cargo tracks
the actual JSON contents, including same-size changes in checkouts with older
mtimes. Ordinary rerun directives remain useful but do not replace that input.

`src/workflows/local/local.takt.json` selects
`crate::workflows::local`. JSON `Modules` values select real Rust modules:

| JSON value | Resolved Rust module |
| --- | --- |
| `./memory/v1` | `crate::workflows::local::memory::v1` |
| `./Rules` | `crate::workflows::local::rules` |
| `./Operations` | `crate::workflows::local::operations` |
| `../HTTPRules` | `crate::workflows::http_rules` |

The resolver supports explicit `.scope("crate::...")` for a different source
layout and `.module(alias, path)` for declared external/shared aliases. It
rejects invalid paths, undeclared overrides and relative paths escaping the
crate. It does not translate `memory/lib`, retarget a frozen schema through a
facade, or infer persisted Rust types from strings. Root-owned graph changes
select concrete `memory/vN.rs` modules and use the new stage-name array format;
the handwritten carrier supplies payload types. Operation Input/Output tags
belong in JSON; there is no separate build-script operation port map.

`Workflow::bindings()` and `Workflow::generate()` are pure build-time forms.
`build_workflows` and `write_workflows` preflight all graphs and reject duplicate
output names or Rust workflow scopes before replacing any output. They emit
ordinary `.rs` code, source maps and the diagnostics lane's `.rs.source.json`
descriptor. Original-file diagnostics include JSON pointers and locations.

The runtime's separate `cdk_rsx_takt::workflow!("local")` macro, integrated by
the root lane, provides the generated module declaration. Registration does
not add another generated wrapper file.

## Scaffolding boundary

`Workflow::scaffold()` returns a reviewable `Scaffold::files` plan.
`Scaffold::write_to(directory)` creates only absent files using `create_new`,
reports created/existing paths, and preserves every existing file. This can
draft a module file, the memory selector, selected version placeholder, pure
Rules module and typed Operations method stubs.

The version placeholder contains a direct compile-time authoring TODO. It
creates no records, variants, fields, payload sizes, contracts or migration
code. The author still writes the complete `memory/vN.rs` contract, including
the carrier derive. Handler stubs retain the generator's actual `Bindings`
signatures, including inferred payload projections. Associated adapter types
remain explicit TODO declarations, and participant safety/identity contracts
are never invented. The scaffolder supports the conventional local layout;
other nested layouts remain manual.

## Verification

`rustfmt --edition 2024` parsed and formatted the new modules and focused tests.
This lane ran no Cargo commands, native tests, Wasm builds, PocketIC work or
shared cache operations; the root lane owns those checks after integration.

Focused tests cover exact manual/conventional generation and source-map
equivalence, compiler-tracked macro input, relative/external path diagnostics,
typed prebuilt operation ports declared in JSON, batch nonreplacement on an
invalid graph or name collision, source descriptors, generated handler stubs,
explicit adapter TODOs, and repeated create-only scaffolding preserving authored
schemas and operations. Passing results must be recorded by the root lane;
these test sources alone are not qualification evidence.
