# CDK orchestration crates and the RRT benchmark

The canonical Reactor, Rechain and Takt libraries now belong to the CDK workspace,
with separate Takt derive/generator and common/DCID helper crates. Heavy16 is the
[RRT benchmark](../../../benches/rrt/README.md). Chat and lifecycle probes belong to
[tests](../../../tests/README.md). The RRts and HRRT source trees, their builders
and artifact readers are removed. Historical findings and Git history remain.

## Source identity

- Unified base: `287cd3a360a6cd4c4bacef11ee748651e940da8f`.
- Final SDK Git tree: `6d5233694db3868d9c6b919b55a562876531ab16`.
- Final fresh-build closure: `8860524b82cbf11153eda1d1cc4a34dac085fca73758a7a6247b0334c0788842` across 899 files.
- Installed RRT Wasm: `d0e2d9777e46539880c5690b76b38e3e5fa9e3fffe227d15dbad4ea3c36f2c98`.
- Frozen PocketIC: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The final rebuild matches the audited Wasm byte for byte. The measured source
closure was `217696a38012eeb8ebe4ef974a5ed23e2fa7c90d8c7f4a5c1be4ff70c3dae3cc` across 904 files; native test
consolidation removed an obsolete standalone module wrapper afterward. Its six
useful state tests now run inside Takt. No runtime algorithm or workflow JSON was
changed: the relocated Rust matches the original after pinned formatting except
for seven benchmark source-registration paths and test integration.

## Validation and limits

Native SDK/fixture tests passed (1,519 cases before test consolidation); all 16
final Takt unit tests, including the six moved state checks, passed. The benchmark
workspace passed 19 native cases and Tripwire workload compilation. RRT and Chat
host tests, generic Wire/PocketIC host tests, 17 generator fixtures, eight workflow
build-input mutations, local-work KEEP compile contracts, workspace metadata,
formatting, documentation links and research navigation passed. The independent
Wire authoring fixture's stale Tripwire lock entries were refreshed and tested.

Fresh RRT install/KEEP checks preserved history, peers, counters and replay;
pending-work KEEP rejected without losing the original work. Complete Heavy16
passed its source, graph, exact-work, canonical block, certificate, queue,
reclamation and full-trace audit: 18,000 roots, 1,200 child workflows, 594,000
steps, 202,800 task attempts, 180,000 endpoint messages, 27,600 dispatches,
360,000 Wire items and no rejections or traps. Primary completion took 48
simulated 600 ms rounds, followed by one normal maintenance round. This is fresh
relocation validation, without a before/after performance-equivalence claim.

The first tracing attempt used an older local server and rejected its compressed
module-hash contract. The frozen qualified server required clearing this host's
inherited `LD_LIBRARY_PATH` so it could use its own pinned libraries. Trace/hash
checks were preserved. An optional region diagnostic was restored to its optional
status after a full-run check caught an overstrict host cleanup.

An optional Chat IC build was stopped because its existing Ashroot dependency
closure included ignored experiment output; no Chat IC qualification is claimed.
Old ignored RRT logs/caches were preserved under root `tmp/`, after checking that
no process or worktree used those paths. Raw artifacts, logs and traces remain
local run output and are removed after retaining these findings.
