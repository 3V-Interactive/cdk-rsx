# Page profiling source markers

`cdk-rsx-page-profile`

Provides opt-in source scopes for the final-Wasm page-touch diagnostic. Source markers alone measure nothing: the artifact instrumenter supplies counters. Without `markers`, scopes call the closure directly. This diagnostic-only package is not published. See [profiling](../../../../docs/profiling.md) for capture and interpretation.

Implementation and crate-local tests live in this package. Shared development
and qualification guidance starts at the [SDK documentation](../../../../docs/README.md).
