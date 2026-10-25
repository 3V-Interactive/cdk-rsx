# IC source and measurement review

Review base: `c2e3b59ef24e4b793353635820b1d734eace31bf`. Sources remain read-only; this directory contains review evidence only.

## Exact executable and source boundary

`source-audit.py` rechecked the selected `/home/devbox/.local/bin/pocket-ic`: SHA256 `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`, version 16.1.0. Its `explain --compact` output is byte-identical to the prior independently reviewed catalog. All 31 unique catalog-listed IC working-file hashes match. The embedded catalog identity is distinct from the serialized catalog hash. See `source-audit.json` and `computation-catalog.json`.

This is a custom profiling executable. The official 16.1.0 binary in the older release receipt has a different hash, `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`. Neighboring IC HEAD `ee8086a9773725fd1058832a9400297cf0990112` alone does not identify the custom executable; the working tree contains profiling changes. Catalog hashes establish the listed source files, not full source-to-binary build provenance.

The existing servers at 42653/viewer8090 and 42654/viewer8091 are externally owned and were untouched. No IC/guest build or new benchmark was performed by this reviewer.

## Pricing and first reads

The checked Linux IC implementation separates 64-KiB growth, 4-KiB stable logical access bookkeeping, and aligned 64-KiB native charged regions. `rs/config/src/subnet_config.rs:142` sets the normal source-default page price to 5,000 instructions per OS page. `rs/memory_tracker/src/deterministic.rs:341` charges all sixteen OS pages when first marking a Wasm region accessed; first dirty tracking adds the same charge. Thus the checked update configuration charges 80,000 for first read and another 80,000 for first write. Further native touches within that region do not repeat those transition charges.

`rs/embedders/src/wasm_utils/system_api_replacements.rs:491` implements `stable64_read` with `len + 20` instruction debit, then counts the untouched overlapping logical pages. It calls the first-read helper only when the entire requested range is untouched. It marks the requested pages accessed before either branch. One previously touched page makes the whole request take the native stable-memory copy path. The helper in `rs/embedders/src/wasmtime_embedder/linker.rs:957` copies saved PageMap bytes through `stable_read_without_bounds_checks`; the latter still writes the heap destination (`system_api/stable_memory.rs:30`). The helper avoids native stable source mapping, not API/copy or heap charges.

Consequences for collection APIs:

- Fetch an aligned node once. Fetching a header then the rest loses eligibility for the full logical page.
- Keep ownership/allocator metadata and hot descriptors outside source node pages. 64-KiB exclusive source blocks enforce a stronger useful separation than a relative 4-KiB offset alone.
- A full-page fetch is not always cheaper than a direct fixed record read: it copies 4,096 bytes even for one 8-byte value. Measure scalar and grouped methods separately.
- A grouped method can partition by logical page, fetch each page once, then answer all items from workspace. Repeated scalar calls in the same execution may otherwise make native source charges. Grouping must preserve input order and duplicate semantics.
- Bloom probes that independently reread one logical page can force fallback; either fetch once or group probes by page. A Bloom negative is approximate; compare against the same exact lookup plus Bloom only when both perform equivalent work.
- Workspace caching must be invalidated on writes and keyed by collection ownership plus allocation generation. An execution-local cache is not a persistent first-read guarantee.

Fresh trackers are constructed for a new physical update/timer/callback. A function call, workflow step, or future poll inside that execution does not reset them. DTS pauses retain that tracker; a restarted attempt has its own state. Query cache hits can skip execution, so matched instruction measurements should use updates or unique query callers and require the expected physical row count.

## Reusable harness and fair matrix

The host harness at `playground/forum-comparison-20261021/measurement/client.mjs` supplies pinned `@dfinity/pic` 0.16.1, owned auto-port server/instance lifecycle, single-submission polling, exact binary/catalog receipts, bounded `traceCall`, cycles, and installed-module hashes. It never uses a viewer. It creates a temporary directory beside the old measurement checkout; a copy should move that path into an explicitly owned short location. Do not point it at either existing user server. `traceCall` serializes capture windows and profiles at most one physical execution. Population belongs before tracing.

One canonical SDK artifact can contain all Minima candidates and Hylix/Nyxus controls. Every method should return an oracle checksum plus measured counter interval, without dumping values in only one baseline. Set up 100k records with committed prior calls and retain a deterministic independent oracle. Keep payload/value widths and hit/miss keys identical across candidates; compare source layouts within their declared operation domain.

| Phase | Inputs and execution boundary | What it resolves |
| --- | --- | --- |
| Fresh scalar | One prior warm call; 32 separate update calls, varied hit keys and separate misses | Complete fresh-call cost; each call regains source helper eligibility |
| Same execution, repeated | One update with 32 identical keys | Scalar repeat fallback versus page-local batch/cache benefit |
| Same execution, neighboring | One update with 32 keys sharing pages; include a logical-page and a 64-KiB boundary case | Useful grouped fetches and alignment behavior |
| Same execution, distant | One update with 32 deterministic distinct-page keys | Batch overhead where grouping offers little reuse |
| Mutation | Bounded append/pop, set/clear and slot remove/reinsert, each with oracle checks | Real write/source metadata costs, stale generation rejection, capacity recovery |
| Scan | Bounded equal output count at page/boundary positions | Sequential layout and output-copy costs |
| Lifecycle | Exact prepared artifact install, mutation trap rollback, drained KEEP, restored read/mutate/drop | Store/retained ownership and remapped stable allocator continuity |

Record complete execution instructions as the primary number, counter-0 body intervals as a separate diagnostic, observed heap page charges, stable read/write counts and bytes, and one bounded profile for representative fresh/repeated/grouped/mutation paths. The full-call remainder after subtracting observed pages is not pure CPU or a universal no-op subtraction. Profiling on/off should retain equal totals for the selected artifact. No microbenchmark establishes production Store-engine completeness or all-workload superiority.

## Bounded cleanup review

Main `ver1/target` was empty. The prior rsx canonical cache at `playground/rust-page-control-20261021/worktrees/rsx/target-page-probe` is 1.4 GiB and includes the canonical Wasm tool, wasm64 std, and host descriptor builds. Root chose instead to preserve/lease the more recent `playground/transient-allocator-20261021/results/compact/target` (4.1 GiB), used for latest main qualification.

Only the obsolete build directories `playground/transient-allocator-20261021/results/boot/target` (6.0 GiB) and `.../results/measurement/target` (3.8 GiB) were recommended for root cleanup. Their top levels contain only Cargo/build cache trees; no active cargo/rustc/build-app processes or process references to either target were found. Published startup and dense-v2-heavy16 packets and verifiers exactly match their published manifest hashes, and recorded offline audits pass. The startup verifier was rerun successfully in this review (`verify-startup.json`). The portable Rust page-control verifier also passed all nine areas and 162 frozen source checks. No files were deleted by this reviewer. Sources, frozen artifacts, traces, receipts, .rustup, .cargo-home, current targets and live servers are outside that cleanup recommendation.
