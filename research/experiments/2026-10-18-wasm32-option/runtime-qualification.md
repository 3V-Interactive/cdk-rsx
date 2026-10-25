# wasm32 runtime and retained-window qualification

The shared wasm32 runtime candidate `5d673a2` passed the actual PocketIC16
qualification on 18 October 2026. This is the same SDK tested by the matched typed
application comparison; it introduces no alternate storage engine. wasm64 remains
the default. The physical profile intentionally rejects cross-target KEEP images.

The [raw receipt](final-2026-10-18-143230/results.json) and
[audit](final-2026-10-18-143230/audit.json) and
[independent IC review](final-2026-10-18-143230/ic-review.md) record three freshly built Wasms,
274 source inputs equal before build, after build and after execution, and the
exact compiled SDK revision. Native Store, Collections and platform tests passed
807 cases in 115 groups, including the new capability lifetime compile-fail tests.
The [native receipt](native-receipt.json) records the commands and compressed logs.

| Actual IC case | Result |
|---|---|
| Ordinary Store: native Map, HashMap, Vec and stable Map | All 1,200 records in each verified after upgrades and recovery |
| Same four collections in a test Store starting at 3 GiB | Same exact data, repeated KEEP and recovery checks passed |
| Large retained capability | Eight-byte windows at 2,147,483,640; 2,147,483,665; 3,221,225,504; 4,294,901,728 verified |
| Stable64 from wasm32 | Read/write at 4,294,979,641, above 4 GiB, preserved through KEEP |
| Failed update after collection growth | Old lengths, all data and main/stable capacities restored |
| Failed high-window and stable64 writes | Committed sentinel values restored |
| Retained growth into excluded final page | Capacity rejection, previous data/capacity intact |
| wasm32→wasm64 and wasm64→wasm32 KEEP | Early `unreachable` rejection; old executable/data intact, fresh writes succeed |

The normal and shifted Store each populated 1,000 records, trapped after 1,024
additional insertions, installed a different business-V2 Wasm, committed 100 new
records, rejected the opposite target, committed another 100 records and repeated
KEEP. No fake retained reader for the other target was added.

| Fixture state | Main-memory capacity | Stable-memory capacity |
|---|---:|---:|
| Ordinary Store |18,153,472 bytes|1,376,256 bytes|
| Store with 3 GiB physical bias |3,239,378,944 bytes|1,376,256 bytes|
| Large capability / stable64 probe |4,294,901,760 bytes|4,295,032,832 bytes|

Each canister explicitly set its main-memory limit to 4 GiB. The declared wasm32
module maximum is 4 GiB; retained allocation stops 64 KiB earlier so bounded Rust
slices cannot have a one-past pointer that wraps the address space. These are
sparse initialized capacities, not claims of a densely populated 4 GiB graph.
The reserved runtime prefix and 64-byte bootstrap anchor also consume space.

The shifted adapter is trusted test infrastructure: it places actual collection
payloads above 3 GiB without writing gigabytes of padding, while their Store-relative
addresses remain small. The separate large retained-capability case exercises
relative offsets above `isize::MAX` and crossing the 2 GiB boundary. Together they
cover the platform/borrowed-region boundary and high physical collection access;
they do not simulate a collection whose compressed private links themselves span
more than 2 GiB. Source review separately checks those paths' u64-to-usize conversion,
selected-node bounds and nonwrapping final windows.

This fixture has explicit test-only lifecycle exports. Generated-root startup,
module conversion, query discard, timers and ordinary app ergonomics belong to
the separate completed [wasm32](apps32) and [wasm64](apps64) bundled-app
qualification suites. This receipt makes no performance claim;
the paired application benchmark measures generated-endpoint instructions under
the same SDK on each target.

Source is in [canister](canister/src/lib.rs), the test-only address bias is in
[shifted.rs](canister/src/shifted.rs), and the official typed PocketIC16 client is
in [runner](runner/src/main.rs). [build.sh](build.sh) records exact source inputs
and prepares the artifacts with the canonical transformer. The initial 143000
preflight failed only because the client decoded a multi-value Candid reply as a
single record; it is preserved as a rejected preflight and is not an SDK failure.
The final 143230 archive rebuilt all three artifacts after correcting the client.
