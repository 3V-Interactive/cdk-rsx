# Page-access profiling

Use the pinned PocketIC memory-access tracing for selected production canisters.
It observes actual prepared artifacts without inserting an unguarded startup
path. Record execution/callback identity, total instructions, accessed and dirty
aligned 64-KiB regions, and page-access instructions. Tracking starts fresh for
each execution. A read and write to one new region have separate charges.

The current pinned Linux release charges 80,000 instructions per first accessed
region and again per first-written region. Do not substitute OS 4-KiB pages for
these metered regions or infer source costs from physical allocation size alone.
Use short trace slices for diagnosis and complete drained traces for final
workload accounting. The shared viewer is http://127.0.0.1:8090/.

The current native trace exports **heap regions only**. Its page-access component
does not include stable source/destination mapping or dirty charges, although
those charges remain part of total execution instructions. It also does not
count repeated stable API calls. Stable API counters, copied bytes and any
modeled stable-page events must be reported separately.

Within one execution, reusing an already charged region does not pay another
80,000 on every access. Each nonempty stable read/write still pays `20 + length`
and performs a copy. A short range crossing a 64-KiB boundary can charge two
regions; wholly untouched stable first reads have a separate mapping bypass.
The [fresh five-byte boundary probe](../../../../experiments/2026-10-20-stable-working-set/page-pricing.md)
records these distinctions and the exact measured instruction sequences.

The cdk-rsx-page-profile crate and standalone cdk-rsx-wasm profile-pages command
remain raw instrumentation/calibration tools. Production prepare has one checked
typed-root lifecycle; there is no prepare --page-profile alternate mode. Do not
enable marker features and deploy an untransformed artifact.

See [IC research](../../../../experiments/page-profiling/README.md) and
[the whitepaper](../design/kernel.md) for exact scope and interpretation.
