# Source provenance

This is a Rust/RSX port of Neutrinomic `n-reactor` in the sibling `reactor`
repository, commit `be86e32e6638a2eee7439dfd4a889b654ac651ee` (2026-10-18
research snapshot). Source was inspected read-only. Its mops.toml declares
Apache-2.0; there is no LICENSE text in that checkout. This package retains the
same declared license rather than fabricating an additional upstream notice.

The Scheduler, Transport, Typed, Events and complete memory/v1.mo implementation
informed this crate. The [original port research](../../../research/experiments/rrt/reactor.md)
was originally recorded at `rrt/research/reactor.md`. The crate retains its
[finite protocol models](spec/README.md); those model checks are not a proof
that the current implementation refines the models.

The current crate retains the scheduling/protocol semantics and uses direct
native retained values in opaque scoped modules. Controlled peers use bounded
Wire with exact saved retry bytes. Shared immutable frame payloads preserve
identity through queue movement and retries without per-message Store resources.

KEEP preserves admitted native state only through the checked closed catalog,
full transport/callback drain and explicit runtime teardown. Native tests and
the actual IC arena/callback fixtures establish separate parts of this contract;
historical port results do not automatically qualify a newly built artifact.
