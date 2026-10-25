# Parent-scoped raw lifecycle limits

Custom init/upgrade limit expressions previously expanded only inside the generated child module. Bare parent constants therefore failed to resolve in Wasm. The macro now emits typed `usize` constants beside the attribute on every target; generated entries refer to those constants through `super`. Decoder wrappers and bounds now share the attribute's lexical scope. Roots without custom hooks retain their declared Candid defaults.

Eight focused macro tests passed. The archive, using bare parent constants for both unchanged limits, passed native and actual wasm64 compilation. All 421 source pins stayed unchanged. The [receipt](receipt.json) records the exact commands, pinned flags, logs and guard. These are compile checks, not an IC KEEP or performance qualification; frozen Wire heavy/profile artifacts are unchanged.
