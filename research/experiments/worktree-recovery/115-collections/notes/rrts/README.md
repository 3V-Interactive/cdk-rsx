# RRts

RRts is the separate stable-memory port of the current RRT libraries and the
matched Fourcans/Heavy16 application. The native control remains in `rrt/`.
Packages use `cdk-rsx-rrts-*`; Cargo dependency aliases keep the domain import
names while resolving exclusively to this workspace's implementation.

Domain scalars, execution records, nodes, scheduling indexes, transport queues,
publication recipients, block history, replay records, benchmark configuration,
admissions and reducer state are stored in the stable arena. The ordinary Store
directory and fixed module/child descriptors remain small retained kernel
anchors. This is not a heap-independent root format: the current checked KEEP
lifecycle still preserves those kernel anchors and requires a complete drain.

`memory/v1.rs` owns each complete fixed record contract. Native module cells hold
only `Store::stable::Record` descriptors. Stable collections decode individual
records in the caller's actor frame. Immutable workflow payloads use the local
IC Wire 0.5 codec in reference-counted stable blobs; a handler or query decodes
one owned transient payload. Services, call packets and decode buffers are
transient. There is no native cache of all durable application state.

The seven original workflow JSON documents remain the generation source. Build
the Fourcans application with `rrts/tools/build.py`; it delegates to the same
canonical SDK builder and emits the original harness artifact stems. The host
harness and workload auditor remain in `rrt/` and select the artifact directory
explicitly. RRts does not duplicate historical output, archived fixtures or
vendored host dependencies.

This first port includes the three libraries, generator, Fourcans application
and their behavior tests. The native control's chat, rechain-basic and separate
probe application roots have not been copied as purported stable applications.
Qualification and remaining work are recorded in
`research/experiments/2026-10-20-stable-runtime/rrts.md`.
