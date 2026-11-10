# Domain layout and provider setup

Design review following the eight-app study on 2 November 2026. This note
records the intended simpler authoring path; the current guides and runnable
starter are the API authority. The study's archived apps and receipts stay
unchanged.

## Put the contract inside its owner

The application has three roles: persistent owner contracts, optional managed
integrity inside those contracts, and transient business services. Ashroot does
not need another application-wide layer or folder. A small DAO should fit this
shape:

```text
src/
  lib.rs                         # Wire endpoints call governance methods
  root/
    mod.rs                       # install/restore, attachments and binding
    storage.rs                   # provider setup when required
    memory/
      mod.rs                     # version declarations/current selector
      v1.rs                      # exact governance::memory::v1 child
      v2.rs                      # exact child + complete root converter
  governance/
    mod.rs                       # propose/vote/execute and read views
    memory/
      mod.rs                     # version declarations/current selector
      v1.rs                      # Data, Children, rows/tables/indexes/rules
      v2.rs                      # target contract + complete local converter
```

An optional `memory/v2/` directory is appropriate only after the version file
becomes hard to read. Its rules, row or conversion submodules must be explicit
source/dependency inputs of the owning declaration. A root V4 can attach a
governance V2; numerical lockstep adds changes without meaning. A preserved
parent always selects the exact child type and converter, never a mutable
`current` alias.

The smallest intended managed domain uses today's small Rust helpers. This
source-shape sketch omits business validation and lifecycle wiring; the runnable
canister supplies the complete tested example:

```rust,ignore
// governance/memory/v1.rs
const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("v1.rs");
ashroot::record! {
    pub struct Proposal { pub(in crate::governance) votes: u64 }
}
ashroot::projection! {
    pub ByVotes for Proposals [ashroot::I0] -> u64 {
        dependencies: [POLICY], project: |row| Ok(Some(row.votes)),
    }
}
// SAFETY: scalar immutable rows and a pure bounded field projection.
ashroot::table! {
    unsafe pub Proposals {
        key: u64, row: Proposal, backend: ashroot::backend::Nyxus,
        position: ashroot::I0,
        indexes: ashroot::list![ashroot::Descending<ByVotes>], policy: POLICY,
    }
}
ashroot::database! {
    pub Governance { key: u64, tables: [Proposals], policy: POLICY }
}
pub type Memory = ashroot::Memory<Governance>;

// governance/mod.rs
// one bound transient Governance service over this owner's memory and database
// propose/vote/execute preflight business rules, then compose checked writes

// governance/memory/v2.rs
// complete target declarations and exact v1 -> v2 owner-local converter
```

The final runnable starter should show that complete layout with real APIs.
The useful sugar is small: accounted child declaration, resource-free row
contracts, direct field projection. Each expands to the existing static ownership
or integrity interfaces. No extra runtime service, registry or schema object is
needed. Do not replace explicit business proofs with a more elaborate DSL.
When a domain also owns ordinary counters or SDK children, use the SDK's
`module_memory!` with `Data` and named opaque attachments, including its managed
database. The direct type alias above avoids an empty persistent wrapper when
the database is the whole domain state.

## Make complete interpretation capture visible

Every app's behavior tests passed before source review found missed semantic
inputs. The recurring omissions were converters placed in selector `mod.rs`,
unwired policy constants, and mutable helpers interpreting IDs, time or state.
Co-location fixes the common source-file omission without runtime work. It does
not infer arbitrary Rust helper dependencies or prove purity.

The starter should use the actual versioned helper from business methods and
wire its policy into the selected contract. Force source-known range,
injectivity and overflow assertions from an evaluated associated contract;
unused `const` assertions are not a check. Capture the meaning needed to read
saved values, not the complete endpoint implementation. This keeps ordinary DTO
and query changes independent from memory admission.

## Keep provider composition explicit and local

The apps used three distinct setups:

| Storage used | Physical setup |
| --- | --- |
| Nyxus | No byte provider |
| Hylix only | Direct Hylix arena, attached with `Store::with_hylix`; default Ashroot resources |
| Minima with optional Hylix | One Minima arena owns physical memory; Hylix uses its `hylix_memory()` virtual image; matching Minima root/provider supplies resources |

Start with a small app-local `root/storage.rs` in the runnable starter. Factor
native/Wasm physical-memory selection and the repeated `format`/`open` setup
there. Keep source-version selection and reading the saved opaque Minima root
in the root restoration code: the exact source owner type is required before
conversion and differs between applications. Only acquire one physical stable
authority. Preserve exact header/layout policy and root/provider admission.

Two or three-line constructors do not justify a general registry. Hylix-only
code must remain usable without the Minima feature or a Minima allocator. A
future product helper is justified only if a shared typed constructor removes
real repetition after these distinctions stay explicit; there is no such new
helper promised by this review.

## Rejected complexity

- A crate-global `schema/`, `policy/` or parallel `ashroot/` domain hierarchy:
  separates interpretation from its memory owner and makes source closure hard
  to review.
- One version number across all domains: creates unrelated churn and can hide
  exact-child selection behind aliases.
- A provider registry, lifecycle state machine or automatic stable repartition:
  hides physical authority and adds runtime/configuration state to save a few
  constructor lines.
- Runtime purity guards or per-call schema reconstruction: cannot prove arbitrary
  helper meaning and adds cost to every operation.
- Persistent migration cursors, admission-denial modes or continuation messages:
  outside the one-upgrade design. DTS already slices that one execution; apps
  qualify its complete budget.
- Local rollback journals or savepoints: expected rejection is preflighted;
  failure after mutation traps the whole IC execution. Native tests restore or
  discard the complete Store and providers after such a failure.

This is a readability/source-contract review, not a performance or Wasm-size
measurement. Static declaration sugar should generate the same underlying work;
measured runtime claims still require matched application evidence.
