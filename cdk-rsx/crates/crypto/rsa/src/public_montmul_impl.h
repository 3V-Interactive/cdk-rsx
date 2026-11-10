/* BearSSL-derived public-only scheduling body; license in public_montmul.c. */
void
RSX_PUBLIC31_NAME(uint32_t *restrict d, const uint32_t *x, const uint32_t *y,
    const uint32_t *m, uint32_t m0i)
{
    memset(d, 0, 101 * sizeof *d);
#if defined(__clang__) && RSX_PUBLIC31_FULL
#pragma clang loop unroll_count(4)
#endif
    for (size_t u = 0; u < 100; u ++) {
        const uint64_t xu = x[u + 1];
        const uint64_t f = ((d[1] + xu * y[1]) * m0i) & 0x7FFFFFFF;
        uint64_t carry = (d[1] + xu * y[1] + f * m[1]) >> 31;
#if defined(__clang__) && RSX_PUBLIC31_FULL
#pragma clang loop unroll(full)
#elif defined(__clang__)
#pragma clang loop unroll_count(4)
#endif
        for (size_t v = 1; v < 100; v ++) {
            uint64_t z = (uint64_t)d[v + 1] + xu * y[v + 1]
                + f * m[v + 1] + carry;
            carry = z >> 31;
            d[v] = (uint32_t)z & 0x7FFFFFFF;
        }
        d[100] = (uint32_t)carry;
    }
    d[0] = m[0];
    public31_subtract(d, m);
}
