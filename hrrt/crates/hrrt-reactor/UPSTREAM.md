# Source provenance

This is a Rust/RSX port of Neutrinomic `n-reactor` in the sibling `reactor`
repository, commit `be86e32e6638a2eee7439dfd4a889b654ac651ee` (2026-10-18
research snapshot). Source was inspected read-only. Its mops.toml declares
Apache-2.0; there is no LICENSE text in that checkout. This package retains the
same declared license rather than fabricating an additional upstream notice.

The Scheduler, Transport, Typed, Events and complete memory/v1.mo implementation
informed this crate. The original Rust port documents source-derived tests in `rrt/research/reactor.md`
and finite protocol models in `rrt/crates/cdk-rsx-reactor/spec/`. Those model
checks are not a proof that this heap port refines the models.

HRRT derives from `rrt/crates/cdk-rsx-reactor` in this repository. It retains the
source scheduling/protocol semantics but replaces the persisted representation
with ordinary Rust heap state and current controlled peer encoding with Wire.
Upgrades are unsupported and discard state; reinstall starts fresh. Old Candid
peer readers are absent.
Native source-derived tests here omit persistence/reopen assertions; retained-resource
identity tests are replaced by Rc payload-sharing and native drop tests.
