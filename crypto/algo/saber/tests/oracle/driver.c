/* Native-only independent oracle driver. Official protocol sources unchanged.
 * Input: concatenated 128-byte entropy records. randombytes calls consume the
 * exact three keygen seeds plus one encapsulation seed in 32-byte requests.
 * Output per record: pk,sk,ct,ss,decap(ss),bad-first(ss),bad-last(ss).
 * All material is synthetic public test data, never application secrets. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "api.h"
static uint8_t entropy[128];
static size_t position;
int randombytes(unsigned char *out,unsigned long long length) {
    if(length!=32 || position+length>sizeof entropy) return -1;
    memcpy(out,entropy+position,(size_t)length);position+=(size_t)length;return 0;
}
int main(void) {
    uint8_t pk[CRYPTO_PUBLICKEYBYTES],sk[CRYPTO_SECRETKEYBYTES],ct[CRYPTO_CIPHERTEXTBYTES],ss[32],valid[32],first[32],last[32];
    size_t n;
    while((n=fread(entropy,1,sizeof entropy,stdin))!=0) {
        if(n!=sizeof entropy)return 2;
        position=0;
        crypto_kem_keypair(pk,sk);crypto_kem_enc(ct,ss,pk);crypto_kem_dec(valid,ct,sk);
        if(position!=128 || memcmp(ss,valid,32))return 3;
        ct[0]^=1;crypto_kem_dec(first,ct,sk);ct[0]^=1;
        ct[sizeof(ct)-1]^=128;crypto_kem_dec(last,ct,sk);ct[sizeof(ct)-1]^=128;
        fwrite(pk,1,sizeof pk,stdout);fwrite(sk,1,sizeof sk,stdout);fwrite(ct,1,sizeof ct,stdout);
        fwrite(ss,1,32,stdout);fwrite(valid,1,32,stdout);fwrite(first,1,32,stdout);fwrite(last,1,32,stdout);
    }
    return ferror(stdin)||ferror(stdout);
}
