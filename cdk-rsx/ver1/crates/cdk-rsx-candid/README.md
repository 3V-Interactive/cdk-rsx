# Candid

[Candid](https://github.com/dfinity/candid/tree/master/spec/Candid.md) is an interface description language (IDL) for interacting with _canisters_ (also known as _services_ or _actors_) running on the Internet Computer.

The Candid crate is a serialization/deserialization library for Candid. You can seamlessly convert between Rust values and Candid in both binary and text format.

# Usage

See [the docs here](https://docs.rs/candid).

The private SDK fork registers its six runtime TLS cache owners with the lower
executor lifecycle. Generated SDK teardown releases them after application,
timer and executor destruction, then checks them again before the real transient
allocator gate. Core SDK and Wire crates remain independent of Candid.

`lifecycle::reset_caches()` also supports an explicit quiescent reset on the
current thread. No builder, deserializer or type-export operation may be active;
other owners must drop their own type/header aliases. Reset is idempotent and
allows later reuse, with fresh type-name disambiguation. It does not change
encoded bytes, decoder limits or the narrower `types::internal::env_clear()`.
