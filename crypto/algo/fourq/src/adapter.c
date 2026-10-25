/* Research-only cofactor ECDH adaptation of FourQlib kex.c, Microsoft, MIT.
 * Upstream license is preserved in LICENSE-MIT. No RNG, heap, or OS calls.
 * Every byte input is copied to aligned bounded scratch before word accesses.
 */
#include "FourQ_internal.h"
#include <string.h>

_Static_assert(__BYTE_ORDER__==__ORDER_LITTLE_ENDIAN__,"FourQ encoded coordinates require little-endian tools/Wasm");
_Static_assert(sizeof(digit_t)==8,"portable64 digit layout");
_Static_assert(sizeof(felm_t)==16,"field component layout");
_Static_assert(sizeof(f2elm_t)==32,"quadratic field layout");
_Static_assert(sizeof(point_affine)==64,"affine point layout");

static void wipe(void *p,size_t n) { volatile unsigned char *q=p;while(n--)*q++=0; }
static bool neutral(point_t p) {
    return (p->x[0][0]|p->x[0][1]|p->x[1][0]|p->x[1][1])==0
        && p->y[0][0]==1 && (p->y[0][1]|p->y[1][0]|p->y[1][1])==0;
}
static bool checked_decode(const unsigned char *bytes,point_t p) {
    digit_t aligned[4]; unsigned char canonical[32] __attribute__((aligned(8)));
    memcpy(aligned,bytes,32);
    /* Each encoded field component is127 bits. The only out-of-range value
     * after checking bit127 is p itself; roundtrip alone cannot reject it,
     * because upstream decode retains the supplied y-coordinate bytes.
     */
    const digit_t high=UINT64_C(0x7fffffffffffffff);
    bool noncanonical=(aligned[0]==UINT64_MAX && aligned[1]==high)
        || (aligned[2]==UINT64_MAX && (aligned[3]&high)==high);
    bool ok=!noncanonical && ((((unsigned char*)aligned)[15]&128)==0)
        && decode((const unsigned char*)aligned,p)==ECCRYPTO_SUCCESS;
    if(ok) {encode(p,canonical);ok=memcmp(canonical,aligned,32)==0 && !neutral(p);}
    wipe(aligned,sizeof aligned);wipe(canonical,sizeof canonical);return ok;
}
int rsx_fourq_validate(const unsigned char *bytes) {
    point_t p;bool ok=checked_decode(bytes,p);wipe(p,sizeof p);return ok;
}
int rsx_fourq_public(const unsigned char *secret,unsigned char *out) {
    digit_t scalar[4];point_t p;unsigned char encoded[32] __attribute__((aligned(8)));
    memcpy(scalar,secret,32);
    bool ok=ecc_mul_fixed(scalar,p) && !neutral(p);
    if(ok) {encode(p,encoded);memcpy(out,encoded,32);} else memset(out,0,32);
    wipe(scalar,sizeof scalar);wipe(p,sizeof p);wipe(encoded,sizeof encoded);return ok;
}
int rsx_fourq_agree(const unsigned char *secret,const unsigned char *peer,unsigned char *out) {
    digit_t scalar[4];point_t p;memcpy(scalar,secret,32);
    bool ok=checked_decode(peer,p);
    if(ok)ok=ecc_mul(p,scalar,p,true) && !neutral(p); /* upstream cofactor clearing */
    if(ok)memcpy(out,p->y,32);else memset(out,0,32);
    wipe(scalar,sizeof scalar);wipe(p,sizeof p);return ok;
}

/* Frozen upstream ecc_tests.c 1000-doubling known-answer check, portable64.
 * It has no random input or host print dependencies and is linker-dead in apps.
 */
int rsx_fourq_upstream_doubling_test(void) {
    point_t a;point_extproj_t p;eccset(a);point_setup(a,p);
    for(unsigned i=0;i<1000;i++)eccdouble(p);
    eccnorm(p,a);mod1271(a->x[0]);mod1271(a->x[1]);mod1271(a->y[0]);mod1271(a->y[1]);
    const uint64_t x[4]={0xC9099C54855859D6,0x2C3FD8822C82270F,0xA7B3F6E2043E8E68,0x4DA5B9E83AA7A1B2};
    const uint64_t y[4]={0x3EE089F0EB49AA14,0x2001EB3A57688396,0x1FEE5617A7E954CD,0x0FFDB0D761421F50};
    return memcmp(a->x,x,32)==0 && memcmp(a->y,y,32)==0;
}
