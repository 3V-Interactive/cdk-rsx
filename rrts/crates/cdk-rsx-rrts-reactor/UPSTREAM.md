# Source provenance

This is a Rust/RSX port of Neutrinomic `n-reactor` in the sibling `reactor`
repository, commit `be86e32e6638a2eee7439dfd4a889b654ac651ee` (2026-10-18
research snapshot). Source was inspected read-only. Its mops.toml declares
Apache-2.0; there is no LICENSE text in that checkout. This package retains the
same declared license rather than fabricating an additional upstream notice.

The Scheduler, Transport, Typed, Events and complete memory/v1.mo implementation
informed this crate. The original Rust port documents source-derived tests in `rrt/research/reactor.md`
and finite protocol models in `rrt/crates/cdk-rsx-reactor/spec/`. Those model
checks are not a proof that the current implementation refines the models.

The stable RRts crate retains the scheduling/protocol semantics and stores
domain records and collections in the stable arena. Controlled peers use bounded
Wire with exact saved retry bytes. Shared immutable frame payloads preserve
identity through queue movement and retries without per-message Store resources.

KEEP preserves the small native Store/module anchors and stable arena through
the checked closed catalog, full transport/callback drain and explicit runtime
teardown. Native tests and actual IC application/SDK lifecycle fixtures establish
separate parts of this contract;
historical port results do not automatically qualify a newly built artifact.
