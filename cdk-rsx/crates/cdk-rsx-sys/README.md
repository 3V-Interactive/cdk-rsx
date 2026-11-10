# IC system API bindings

Raw `ic0` imports and thin Rust wrappers for the Internet Computer system API.
The `sys` module exposes the ABI; crate-root wrappers use typed slices and
pointers where possible, including initialized and `MaybeUninit` output forms.
Target-specific import signatures cover wasm32 and wasm64.

This layer supplies system calls rather than persistence or task scheduling.
Applications normally use the higher-level [CDK API](../cdk-rsx/README.md).
See [the binding source](src/lib.rs) and [raw imports](src/sys.rs) for safety and
execution-context requirements.
