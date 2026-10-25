# Wasm32 and Wasm64: limits and upgrade contracts

Status on 2026-10-18: wasm32 is implemented in the shared modern RSX runtime;
wasm64 remains the default. The [runtime qualification](../2026-10-18-wasm32-option/runtime-qualification.md)
passed actual PocketIC16 KEEP/recovery, sparse high-address retained access and
stable64 offsets above 4 GiB. The [matched typed application comparison](../../archive/benchmarks/reports/bench-2026-10-18-143100-app-targets.md)
passed the same source and workloads on both targets. The separate generated-root
application suites passed on [wasm32](../2026-10-18-wasm32-option/apps32)
and [wasm64](../2026-10-18-wasm32-option/apps64). These do not establish a densely filled
4 GiB object graph or a safe cross-target migration. The 14 MiB transient
allocator is the selected SDK profile, not an IC heap limit.

The local IC checkout is `/srv/shared/ic`, revision `60344996b38c27481445fb45b8f4372cb2673768`. Measured PocketIC 16 instead pins IC `fc21803c3c3a8dd452b3b58b959751c41fecb89c`; implementation links below use that revision. Current [official resource limits](https://docs.internetcomputer.org/references/resource-limits/) agree with its memory ceilings:

| Limit | Wasm32 | Wasm64 |
| --- | ---: | ---: |
| IC main linear-memory hard maximum | 4 GiB | 6 GiB |
| Default configured `wasm_memory_limit` | 3 GiB | 3 GiB |
| IC stable-memory hard maximum, using stable64 | 500 GiB | 500 GiB |
| Rust allocation / slice byte-size restriction | At most `isize::MAX`, approximately 2 GiB minus one byte, per allocation/slice | Same rule with 64-bit `isize`; the IC limit is much smaller |

Pinned constants are in [types.rs, lines 449–460](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/types/types/src/lib.rs#L449); the default setting is in [execution_environment.rs, lines 155–160](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/execution_environment.rs#L155). These are GiB, not decimal GB. Available subnet capacity and canister settings also apply. The Rust limit is separate: [Vec::with_capacity](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.with_capacity) rejects a byte allocation above `isize::MAX`; [from_raw_parts safety](https://doc.rust-lang.org/std/slice/fn.from_raw_parts.html#safety) restricts both slice length and address wrapping. Multiple bounded allocations can use more of a Wasm32 canister's 4 GiB space. A single 2 GiB `Vec<u8>` is therefore not a valid Wasm32 test of that full space.

## Stable memory is independent of main pointer width

Wasm32 does not imply a 2 GiB or 255 GiB stable-memory ceiling. The [system API specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#stable-memory) provides `stable64_size/grow/read/write` on either target; the read/write signatures retain three `i64` parameters. Stable offsets stay 64-bit while buffers in main memory remain bounded by the target's address space. Deprecated `stable_*` APIs use 32-bit offsets and trap when the existing stable memory exceeds 4 GiB. They are not the correct API for the 500 GiB design.

Other system-API pointer/size parameters use `I`, selected by the main memory's bit width. Time, deadline and specified scalar fields remain fixed-width; changing every `i64` to `i32` would be incorrect. See the [official import table](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#overview-of-imports) and pinned [generic linker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L207).

## Upgrade capacity and switching targets

KEEP is not inherently limited to Wasm64. The [upgrade specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades) preserves stable memory and optionally main memory; globals and other Wasm state are recreated. It does not certify Rust object layouts, allocator metadata or pointer validity. A 4 GiB main-memory maximum also does not promise that arbitrary hooks remain upgradeable at that maximum: startup, temporary allocations, configured limits and instruction budgets still apply.

Pinned [upgrade.rs, lines 267–325](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution/upgrade.rs#L267) carries memory into the new execution state. [hypervisor.rs, lines 254–339](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/hypervisor.rs#L254) cheaply clones its page-map backing and validates the new module's target-specific maximum and declared minimum. Its KEEP eligibility check [uses persistence metadata](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution/upgrade.rs#L867), not an old-versus-new pointer-width comparison. Thus the inspected IC path does not itself prohibit carrying raw bytes between widths when sizes fit. This is source evidence, not an executed cross-target test or an application ABI guarantee.

The upgrade instruction budget is 300 billion. Stable access and writes are each limited to 8 GiB per upgrade, versus 2 GiB per regular update. DTS slices distribute an execution across rounds; they do not remove its total instruction/data-access limits. An unchanged 500 GiB stable map need not be copied or scanned during upgrade: retained page maps and bounded format/schema checks are different from a full data conversion. A conversion that actually reads/writes the entire dataset must respect those limits or use an explicit staged design.

## Implemented RSX boundaries and qualification

The shared implementation selects target-correct IC imports, callback addresses,
startup/reset instructions and allocator bounds. Platform physical contracts bind
pointer width and geometry; the startup guard rejects another target's saved ABI
**before reset or allocator adoption**. Existing native layout fingerprints remain
part of the contract. Adding wasm32 did not restore an old CDK storage engine or
replace native layout checks with target detection.

Most significantly, the former retained callback lent one full arena as `&[u8]` / `&mut [u8]`. Merely replacing its end with 4 GiB is invalid on Wasm32 even below `usize::MAX`: that slice can exceed `isize::MAX`. The implemented `RetainedRegion` capability validates a `u64` extent, stores a raw base plus pointer-sized extent and constructs only bounded node/segment windows. Checked physical ranges, lifetime/exclusivity, growth exclusion and private-link ownership proofs must remain. Final windows must not wrap at 2^32. The wasm32 profile reserves the final 64 KiB page while declaring the full 4 GiB IC address maximum.

The [runtime receipt](../2026-10-18-wasm32-option/runtime-qualification.md)
records normal and physically shifted Store collections above 3 GiB, bounded
windows on both sides of 2 GiB and near the reserved final page, and stable64 access above
4 GiB. Successful KEEP, failed updates after growth, sentinel rollback and
cross-target rejection with old-state recovery passed. The high-capacity images
are sparsely initialized. The shifted Store keeps collection-relative offsets
small; it does not exercise compressed private links spanning more than 2 GiB.

Generated-root conversion, query discard, timers and bundled-app lifecycle gates
are separate from that test-only runtime fixture; the [verification record](../../archive/docs/ver1/docs/verification.md)
tracks their integration status. The paired typed-app benchmark checks normal
endpoint behavior and performance, not upgrades. No safe 64-to-32 native-graph
migration or universal full-capacity upgrade guarantee is implied.
