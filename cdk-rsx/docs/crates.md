# Crate map

Runtime libraries, compiler generation and artifact tools have separate owners.
Proc macros execute on the build host; their generated endpoint, ownership and
lifecycle code becomes part of the application. Optional libraries are not
required by every canister. SDK crate names below use the `cdk-rsx-` prefix
except the main `cdk-rsx` facade. `ic-wire` is a published registry dependency.

| Crate | Responsibility | Kind and consumers |
| --- | --- | --- |
| `cdk-rsx` | Application endpoints, calls and root lifecycle | Runtime facade for applications |
| `reactor` | Durable delivery, fair scheduling, callback admission and orchestration errors | Optional Nyxus orchestration runtime |
| `rechain` | Typed reducers, history, replay and certification | Optional Nyxus orchestration runtime |
| `takt` | Durable workflows, logical payload admission, coordination and uncertainty | Optional Nyxus orchestration runtime |
| `takt-derive` | Progress payload metadata | Host proc macros reexported by Takt |
| `takt-generator` | Workflow JSON validation, generation and source maps | Build library and host CLI |
| `dcid` | Canonical principal/object identifier encoding | Optional identifier helper |
| `sys` | Low-level IC system bindings | Runtime, executor and timers |
| `executor` | Async tasks, callbacks and transient teardown | Runtime shared by SDK, Store and timers |
| `timers` | Timer scheduling and cancellation | Runtime used by applications and schedulers |
| `management` | Fixed IC management protocol calls | Optional runtime integration |
| `management-types` | Management request/response schemas | Management protocol owner |
| `macros` | Endpoints, services, roots and Wire derives | Host proc macros for SDK applications |
| `store` | Module ownership, attachments, scopes and conversion | Runtime for persistent applications |
| `store-derive` | Private memory declarations and contracts | Host proc macros reexported by Store |
| `memory-abi` | Physical layouts and semantic admission catalogs | Persistence contract runtime and const construction |
| `memory-abi-derive` | Tagged-enum layout recipes | Host proc macros for persisted enums |
| `platform` | Target geometry, page authority and heap allocation | Shared runtime foundation and host artifact geometry |
| `engine-nyxus` | Explicit persistent heap and native-data contracts | Store and native collections |
| `engine-nyxus-derive` | Recursive native-data admission | Host proc macros reexported by Nyxus |
| `engine-hylix` | Stable arena, codecs, ownership and coherent buffering | Store and Hylix collections |
| `engine-hylix-derive` | Codec and HylixValue implementations | Host proc macros reexported by Hylix |
| `engine-minima` | Exclusive stable blocks and borrowed workspace | Optional experimental storage foundation |
| `collections` | Native Nyxus and stable Hylix containers | Persistent application data structures |
| `collections-derive` | Collection-owned field transfers with OwnedRecord | Host proc macros reexported by Hylix collections |
| `collections-minima` | Fixed-width indexes, graphs, filters and sketches | Optional experimental collections |
| `ashroot` | Private typed tables, maintained indexes, relationships and checked migrations | Optional library above Collections; Hylix and Minima backends are feature-selected |
| `graph` | Borrowed logical adjacency and bounded neighbor merging | Shared interface for native and stable graph algorithms |
| `graph-nyxus` | Native exact graph storage and adjacency | Optional persistent graph library |
| `wire` | SDK semantic types, bounds, interface metadata and host adapter | SDK protocol facade |
| `tripwire` | Fixed areas, scoped IC sources and lazy field reads | Explicit compact positional endpoint protocol |
| `tripwire-derive` | Compiled layouts, named accessors and borrowed builders | Host proc macros reexported by Tripwire |
| `ic-wire =0.7.21` | Native Serde/Postcard codec and official TypeScript runtime | Published dependency used by Wire; TypeScript generation is host-only |
| `candid` | Required Candid encoding at fixed external IC boundaries | Optional management integration |
| `candid-derive` | CandidType implementations | Host proc macros for external protocol schemas |
| `const-sha256` | Const-evaluable representation identities | Memory ABI and Minima contracts |
| `source-policy` | Explicit production-source and declaration fingerprints | Host proc macros for interpretation contracts |
| `wasm` | Artifact validation, startup preparation and client generation | Host CLI used by the application builder |
| `page-profile` | Opt-in profiling scopes and generic SDK labels | Diagnostic markers and host instrumentation |

Collection-specific authoring stays with Collections rather than its lower-level
engine. Graph adjacency is reusable product functionality; workload checksums
and diagnostic reductions belong to consumer benchmarks. Profiling labels for
external libraries belong to those libraries, using the generic marker API.

Platform owns bootstrap handoff addresses and marker values shared by the SDK,
Memory ABI and artifact preparation. Source qualification and representation
admission remain independent checks; removing an unused wrapper does not grant
compatibility to an earlier source policy. See [upgrades](upgrades.md),
[runtime memory](runtime-memory.md) and [status](status.md).
