/*
 * Copyright (c) 2016 Thomas Pornin <pornin@bolet.org>
 *
 * Permission is hereby granted, free of charge, to any person obtaining 
 * a copy of this software and associated documentation files (the
 * "Software"), to deal in the Software without restriction, including
 * without limitation the rights to use, copy, modify, merge, publish,
 * distribute, sublicense, and/or sell copies of the Software, and to
 * permit persons to whom the Software is furnished to do so, subject to
 * the following conditions:
 *
 * The above copyright notice and this permission notice shall be 
 * included in all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, 
 * EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
 * MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND 
 * NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS
 * BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN
 * ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
 * CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

#include "inner.h"

/* Public-only specialization. The caller admits exactly a 3072-bit odd
 * modulus, with 100 radix-2^31 limbs. Inputs are below that modulus and the
 * destination is disjoint from all inputs; x and y may alias.
 *
 * The BearSSL recurrence is unchanged: d <- (d + xu*y + f*m) / 2^31.
 * At every outer boundary d < 2*m. Since 2*m < 2^3073 < R=2^3100,
 * its extra carry above the 100 limbs is always zero. No dh word is needed.
 * Its per-limb sum is at most 2^63 - 2^31, so uint64_t is sufficient.
 * The low result limb of the first sum is zero by construction and discarded.
 * Final comparison and subtraction are variable-time on public values only.
 */
static inline void
public31_subtract(uint32_t *d, const uint32_t *m)
{
    for (size_t v = 100; v > 0; v --) {
        if (d[v] < m[v]) { return; }
        if (d[v] > m[v]) { break; }
    }
    uint32_t borrow = 0;
    for (size_t v = 1; v <= 100; v ++) {
        uint32_t z = d[v] - m[v] - borrow;
        d[v] = z & 0x7FFFFFFF;
        borrow = z >> 31;
    }
}

/* Public adaptation of br_i31_muladd_small(x, 0, m), specialized to the
 * admitted 100-limb/3072-bit profile. The quotient estimate and +/-1
 * correction have the same bounds as BearSSL. Unlike the secret-safe helper,
 * this uses native division and only performs the required correction.
 * The previous limb carried in a register combines the radix shift with the
 * multiply/subtract pass; no full-array memmove is necessary. */
void
rsx_rsa_public31_to_monty(uint32_t *x, const uint32_t *m)
{
    const uint32_t top = (m[100] << 28) | (m[99] >> 3);
    for (size_t step = 0; step < 100; step ++) {
        const uint32_t high = x[100];
        const uint32_t a0 = ((x[100] << 28) | (x[99] >> 3)) & 0x7FFFFFFF;
        const uint32_t a1 = ((x[99] << 28) | (x[98] >> 3)) & 0x7FFFFFFF;
        uint32_t q;
        if (a0 == top) {
            q = 0x7FFFFFFF;
        } else {
            const uint32_t estimate = (uint32_t)((((uint64_t)a0 << 31) | a1) / top);
            q = estimate == 0 ? 0 : estimate - 1;
        }
        uint32_t carry = 0, previous = 0;
        for (size_t v = 1; v <= 100; v ++) {
            const uint32_t next = x[v];
            const uint64_t product = (uint64_t)m[v] * q + carry;
            const uint32_t difference = previous - ((uint32_t)product & 0x7FFFFFFF);
            carry = (uint32_t)(product >> 31) + (difference >> 31);
            x[v] = difference & 0x7FFFFFFF;
            previous = next;
        }
        if (carry > high) {
            carry = 0;
            for (size_t v = 1; v <= 100; v ++) {
                const uint32_t sum = x[v] + m[v] + carry;
                x[v] = sum & 0x7FFFFFFF;
                carry = sum >> 31;
            }
        } else if (carry < high) {
            /* The low 100 limbs are the excess above R. This path needs a
             * subtraction even when their standalone value is below m. */
            uint32_t borrow = 0;
            for (size_t v = 1; v <= 100; v ++) {
                uint32_t difference = x[v] - m[v] - borrow;
                x[v] = difference & 0x7FFFFFFF;
                borrow = difference >> 31;
            }
        } else {
            public31_subtract(x, m);
        }
    }
}

/* Instantiate identical arithmetic under the two scheduling controls. */
#define RSX_PUBLIC31_NAME rsx_rsa_public31_montymul
#define RSX_PUBLIC31_FULL 1
#include "public_montmul_impl.h"
#undef RSX_PUBLIC31_NAME
#undef RSX_PUBLIC31_FULL
#define RSX_PUBLIC31_NAME rsx_rsa_public31_compact_montymul
#define RSX_PUBLIC31_FULL 0
#include "public_montmul_impl.h"
