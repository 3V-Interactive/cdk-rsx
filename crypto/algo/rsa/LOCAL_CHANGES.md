# Public-only RSA subset

`vendor/bearssl/UPSTREAM.json` preserves the original BearSSL file hashes and
`vendor/bearssl/LOCAL_CHANGES.md` preserves the historical import's notes. Those
notes mention private/signing routines that are not included or compiled here.

`src/adapter.h` contains only the inherited public-key validation, public
preparation, fixed-exponent transforms, SHA256/MGF1/PSS unpadding and verification
function bodies. Export-prefix macros build matched baseline and outer4 kernels.
The selected `src/montmul.c` changes only its exported symbol from the Showtime
outer4 candidate. No private-key parser, CRT arithmetic, signing routine or
generic RSA exponentiation file is shipped in this subset. The required shared
integer helpers remain their original public-verification dependencies.

`PROVENANCE.json` records original source identities and local adaptations.
Every C input is borrowed, all scratch is fixed-size stack storage, and prepared
public contexts are opaque factory-created824-byte immutable native values.
