# Candid codec fork

The SDK's private fork of the Candid binary codec, used for fixed external IC
protocols such as [management calls](../cdk-rsx-management/README.md). The package
name is `cdk-rsx-candid`; its Rust library name remains `candid`. Ordinary
application and peer interfaces use [Wire](../cdk-rsx-wire/README.md).

`encode_one`/`encode_args` and `decode_one`/`decode_args` convert typed Rust
values and Candid bytes. Optional value and printer features support dynamic
values and textual output. See [the local API source](src/lib.rs) and
[source provenance](UPSTREAM.md). Upstream API documentation is a reference for
the imported codec, rather than a description of this fork's lifecycle changes.

The private SDK fork registers its six runtime TLS cache owners with the lower
executor lifecycle. Generated SDK teardown releases them after application,
timer and executor destruction, then checks them again before the real transient
allocator gate. Core SDK and Wire crates remain independent of Candid.

`lifecycle::reset_caches()` also supports an explicit quiescent reset on the
current thread. No builder, deserializer or type-export operation may be active;
other owners must drop their own type/header aliases. Reset is idempotent and
allows later reuse, with fresh type-name disambiguation. It does not change
encoded bytes, decoder limits or the narrower `types::internal::env_clear()`.
