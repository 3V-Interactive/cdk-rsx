/* Public-verification subset of the fixed-profile BearSSL adapter.
 * PSS/MGF1 adaptation Copyright (c) 2018 Thomas Pornin.
 * MIT permission notice: vendor/bearssl/LICENSE.txt.
 * No private-key arithmetic, signing, mutable globals, or allocations.
 */
#include "inner.h"
#ifndef RSX_RSA_NORMAL_BASE
#define RSX_RSA_NORMAL_BASE 0
#endif
#define NBYTES 384
#define INVALID_PUBLIC -2
#define INVALID_DIGEST -3
#define INVALID_SIGNATURE -5
static const unsigned char exponent[] = {1, 0, 1};
typedef struct { uint32_t n[102], r2[102], n0i, reserved; } prepared_public;
_Static_assert(sizeof(prepared_public) == 824, "prepared public layout");
_Static_assert(offsetof(prepared_public, r2) == 408, "prepared R2 offset");
#define rsa_impl_validate_public_key RSX_RSA_NAME(validate)
#define rsa_impl_prepare_public_key RSX_RSA_NAME(prepare)
#define rsa_impl_verify RSX_RSA_NAME(verify)
#define rsa_impl_verify_prepared RSX_RSA_NAME(verify_prepared)
static void clear(void *p, size_t n) {
    volatile unsigned char *q = p;
    while (n --) { *q ++ = 0; }
}

static uint32_t less(const unsigned char *a, const unsigned char *b, size_t n) {
    uint32_t borrow = 0;
    while (n > 0) { n --; borrow = ((uint32_t)a[n] - b[n] - borrow) >> 31; }
    return borrow;
}

static uint32_t public_key(const unsigned char *bytes, size_t len, br_rsa_public_key *pk) {
    if (len != NBYTES || (bytes[0] & 128) == 0 || (bytes[NBYTES-1] & 1) == 0) { return 0; }
    pk->n = (unsigned char *)bytes; pk->nlen = len;
    pk->e = (unsigned char *)exponent; pk->elen = sizeof exponent;
    return 1;
}

static uint32_t public_65537(unsigned char *x, size_t len, const br_rsa_public_key *pk) {
    if (len != NBYTES || pk->nlen != NBYTES) { return 0; }
    uint32_t modulus[102] = {0}, base[102] = {0};
    uint32_t left[102] = {0}, right[102] = {0};
    br_i31_decode(modulus, pk->n, NBYTES);
    uint32_t inverse = br_i31_ninv31(modulus[1]);
    uint32_t valid = (inverse & 1) & br_i31_decode_mod(left, x, len, modulus);
#if RSX_RSA_NORMAL_BASE
    /* Keep the final multiplier outside Montgomery form: the final multiply
     * then returns x^65537 directly and needs no separate exit reduction. */
    memcpy(base, left, sizeof base);
    br_i31_to_monty(left, modulus);
#else
    br_i31_to_monty(left, modulus); memcpy(base, left, sizeof base);
#endif
    uint32_t *current = left, *next = right;
    for (size_t i = 0; i < 16; i ++) {
        /* montymul zeroes its destination: it cannot alias either input. */
        br_i31_montymul(next, current, current, modulus, inverse);
        uint32_t *swap = current; current = next; next = swap;
    }
    br_i31_montymul(next, current, base, modulus, inverse);
#if !RSX_RSA_NORMAL_BASE
    br_i31_from_monty(next, modulus, inverse);
#endif
    br_i31_encode(x, len, next);
    clear(modulus, sizeof modulus); clear(base, sizeof base);
    clear(left, sizeof left); clear(right, sizeof right);
    return valid;
}

static void prepare_public(prepared_public *out, const unsigned char modulus[NBYTES]) {
    br_i31_decode(out->n, modulus, NBYTES);
    out->n0i = br_i31_ninv31(out->n[1]);
    br_i31_zero(out->r2, out->n[0]); out->r2[1] = 1;
    br_i31_to_monty(out->r2, out->n);
    br_i31_to_monty(out->r2, out->n);
}

static uint32_t public_65537_prepared(unsigned char x[NBYTES], const prepared_public *key) {
    uint32_t base[102] = {0}, left[102] = {0}, right[102] = {0};
#if RSX_RSA_NORMAL_BASE
    uint32_t valid = br_i31_decode_mod(base, x, NBYTES, key->n);
#else
    uint32_t valid = br_i31_decode_mod(left, x, NBYTES, key->n);
#endif
    if (!valid) {
        memset(x, 0, NBYTES);
#if RSX_RSA_NORMAL_BASE
        clear(base, sizeof base);
#endif
        clear(left, sizeof left);
        return 0;
    }
    /* x * R^2 / R converts to Montgomery form in one multiplication. */
#if RSX_RSA_NORMAL_BASE
    br_i31_montymul(left, base, key->r2, key->n, key->n0i);
#else
    br_i31_montymul(base, left, key->r2, key->n, key->n0i);
    memcpy(left, base, sizeof left);
#endif
    uint32_t *current = left, *next = right;
    for (size_t i = 0; i < 16; i ++) {
        br_i31_montymul(next, current, current, key->n, key->n0i);
        uint32_t *swap = current; current = next; next = swap;
    }
    br_i31_montymul(next, current, base, key->n, key->n0i);
#if !RSX_RSA_NORMAL_BASE
    br_i31_from_monty(next, key->n, key->n0i);
#endif
    br_i31_encode(x, NBYTES, next);
    clear(base, sizeof base); clear(left, sizeof left); clear(right, sizeof right);
    return valid;
}

static void digest(const unsigned char *message, size_t len, unsigned char hash[32]) {
    br_sha256_context context;
    br_sha256_init(&context); br_sha256_update(&context, message, len); br_sha256_out(&context, hash);
    clear(&context, sizeof context);
}

static void mask_xor(unsigned char *out, const unsigned char seed[32]) {
    unsigned char block[32], counter[4] = {0};
    br_sha256_context context;
    for (size_t offset = 0; offset < 351; offset += 32) {
        counter[3] = (unsigned char)(offset / 32);
        br_sha256_init(&context); br_sha256_update(&context, seed, 32);
        br_sha256_update(&context, counter, 4); br_sha256_out(&context, block);
        for (size_t i = 0; i < 32 && offset+i < 351; i ++) { out[offset+i] ^= block[i]; }
    }
    clear(block, sizeof block); clear(&context, sizeof context);
}

static void pss_hash(const unsigned char hash[32], const unsigned char salt[32], unsigned char out[32]) {
    const unsigned char zero[8] = {0};
    br_sha256_context context;
    br_sha256_init(&context); br_sha256_update(&context, zero, 8);
    br_sha256_update(&context, hash, 32); br_sha256_update(&context, salt, 32);
    br_sha256_out(&context, out); clear(&context, sizeof context);
}

static uint32_t pss_unpad(const unsigned char hash[32], unsigned char em[NBYTES]) {
    uint32_t bad = (em[0] & 128) | (em[383] ^ 0xbc);
    mask_xor(em, em+351); em[0] &= 127;
    for (size_t i = 0; i < 318; i ++) { bad |= em[i]; }
    bad |= em[318] ^ 1;
    unsigned char expected[32]; pss_hash(hash, em+319, expected);
    for (size_t i = 0; i < 32; i ++) { bad |= expected[i] ^ em[351+i]; }
    clear(expected, sizeof expected);
    return EQ0(bad);
}

int64_t rsa_impl_validate_public_key(const unsigned char *key, size_t len) {
    br_rsa_public_key pk;
    return public_key(key, len, &pk) ? 1 : INVALID_PUBLIC;
}

int64_t rsa_impl_prepare_public_key(const unsigned char *key, size_t len, unsigned char *out) {
    br_rsa_public_key pk;
    memset(out, 0, sizeof(prepared_public));
    if (!public_key(key, len, &pk)) { return INVALID_PUBLIC; }
    prepare_public((prepared_public *)out, key);
    return sizeof(prepared_public);
}

int64_t rsa_impl_verify(const unsigned char *key, size_t key_len,
    const unsigned char *message, size_t message_len, const unsigned char *signature,
    size_t signature_len, uint32_t prehash)
{
    br_rsa_public_key pk; unsigned char hash[32];
    if (!public_key(key, key_len, &pk)) { return INVALID_PUBLIC; }
    if (prehash && message_len != 32) { return INVALID_DIGEST; }
    if (signature_len != NBYTES || !less(signature, key, NBYTES)) { return INVALID_SIGNATURE; }
    if (prehash) { memcpy(hash, message, 32); } else { digest(message, message_len, hash); }
    unsigned char encoded[NBYTES]; memcpy(encoded, signature, NBYTES);
    uint32_t valid = public_65537(encoded, NBYTES, &pk);
    valid &= pss_unpad(hash, encoded);
    clear(encoded, sizeof encoded);
    clear(hash, sizeof hash);
    return valid;
}

int64_t rsa_impl_verify_prepared(const unsigned char *bytes, size_t key_len,
    const unsigned char *message, size_t message_len, const unsigned char *signature,
    size_t signature_len, uint32_t prehash)
{
    (void)key_len;
    const prepared_public *key = (const prepared_public *)bytes;
    unsigned char hash[32], encoded[NBYTES];
    if (prehash && message_len != 32) { return INVALID_DIGEST; }
    if (signature_len != NBYTES) { return INVALID_SIGNATURE; }
    memcpy(encoded, signature, NBYTES);
    if (!public_65537_prepared(encoded, key)) {
        clear(encoded, sizeof encoded);
        return INVALID_SIGNATURE;
    }
    if (prehash) { memcpy(hash, message, 32); } else { digest(message, message_len, hash); }
    uint32_t valid = pss_unpad(hash, encoded);
    clear(encoded, sizeof encoded); clear(hash, sizeof hash);
    return valid;
}
