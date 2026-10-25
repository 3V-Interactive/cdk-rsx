# ML-KEM-512 and ML-KEM-768

This allocation-free `no_std` wrapper pins final-standard `fips203=0.5.0` with
default features disabled. Choose the `mlkem512` or `mlkem768` module. It supplies
KEM primitives, not sender authentication or an application encryption envelope.

```rust
use cdk_rsx_crypto_mlkem::{CryptoRng, Error, RngCore, mlkem768};

fn example<R: CryptoRng + RngCore>(rng: &mut R) -> Result<(), Error> {
    let recipient = mlkem768::keygen(rng)?;
    let (ciphertext, sender_secret) = recipient.public.encapsulate(rng)?;
    let receiver_secret = recipient.secret.decapsulate(&ciphertext)?;
    assert_eq!(sender_secret.as_bytes(), receiver_secret.as_bytes());
    Ok(())
}
```

Callers supply the CSPRNG; no ambient RNG is enabled. Deterministic
`keygen_from_seeds(d,z)` and `encapsulate_from_seed(m)` also exist, but real use
requires fresh uniform cryptographic seed material. Public benchmark entropy
must never provision live keys or messages.

| Parameter | Public key | Secret key | Ciphertext | Shared secret |
| --- | ---: | ---: | ---: | ---: |
| ML-KEM-512 | 800 | 1632 | 768 | 32 |
| ML-KEM-768 | 1184 | 2400 | 1088 | 32 |

Byte imports enforce exact lengths and the upstream key consistency/coefficient
checks. A correctly sized corrupted ciphertext normally produces an
implicit-rejection secret; decapsulation success is not an authentication
boolean. A higher-level authenticated protocol must decide acceptance. Keys and
shared secrets erase on drop; explicit secret-key exports return a zeroizing
copy. This is not a guarantee that every compiler spill or earlier copy erases.

[Provenance](PROVENANCE.json) pins the published archive/source and fixture
origins, with [MIT](LICENSE-MIT) and [Apache](LICENSE-APACHE) licenses retained.
[Tests](tests/vectors.rs) execute all 120 supported NIST keygen/encapsulation/
decapsulation cases in [the vector directory](tests/vectors), plus boundary,
mutation, round-trip and failing-RNG cases. The [research note](../../research/alternatives.md)
describes implicit rejection, protocol limits and pending compiled-Wasm
constant-time/performance qualification.
