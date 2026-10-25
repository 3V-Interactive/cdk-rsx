# Fixed-profile RSA-PSS public verification

This allocation-free `no_std` crate supports exactly RSA-3072, exponent 65537,
SHA256, MGF1-SHA256, and 32-byte salt. It exposes public verification only.
`Baseline` and `Outer4` implement identical policy with different Montgomery
loop scheduling; select the kernel explicitly.

```rust
use cdk_rsx_crypto_rsa::{Backend, PreparedPublicKey, PublicKey};

let key = PublicKey::from_modulus(modulus_bytes)?;
let valid = key.verify(message, signature_bytes, Backend::Baseline);
let prepared = PreparedPublicKey::new(&key)?;
let same = prepared.verify(message, signature_bytes, Backend::Outer4);
```

The modulus is exactly 384 unsigned big-endian bytes, with its high bit set and
an odd low bit. These checks do not establish primality or key strength. The
signature is exactly 384 bytes, represents an integer below the modulus, and
must satisfy the fixed PSS encoding. Verification returns `false` on rejection.
`verify_digest` requires a 32-byte SHA256 array; callers must compute it over the
actual authorized message. There is no ASN.1/PEM policy parser or signing API.

Prepared keys are immutable 824-byte factory-created native values containing no
pointers. They have no serialization interface. Rebuild them from the modulus
after restore unless an owner explicitly pins this implementation ABI. C uses
bounded stack scratch; exact compiled stack peaks require artifact qualification.
The crate installs no allocator or mutable cache and supports native tools and
IC Wasm64.

[Provenance](PROVENANCE.json), the preserved [BearSSL license](vendor/bearssl/LICENSE.txt)
and [local changes](LOCAL_CHANGES.md) identify the public-only source subset.
[Tests](tests/vectors.rs) retain the full 174-case [independent PSS corpus](tests/vectors/corpus.json),
including 108 Wycheproof cases; malformed digest lengths reject at the typed
array boundary. Public fixtures include 500 distinct keys plus independently
signed repeated-key message lengths. The [research note](../../research/alternatives.md)
describes benchmark limits and security scope. Historical results do not qualify
new source or compiled artifacts.
