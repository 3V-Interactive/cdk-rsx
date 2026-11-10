/* Native-only full-guard-bit oracle; official static Toom function unchanged. */
#include <stdint.h>
#include <stdio.h>
#include "poly_mul.c"
int main(void) {
    unsigned char input[1024], encoded[1024];
    uint16_t a[256], b[256], out[512];
    size_t n;
    while ((n=fread(input,1,sizeof input,stdin))!=0) {
        if (n!=sizeof input) return 2;
        for (int i=0;i<256;i++) {
            a[i]=(uint16_t)input[2*i]|((uint16_t)input[2*i+1]<<8);
            b[i]=(uint16_t)input[512+2*i]|((uint16_t)input[513+2*i]<<8);
        }
        for (int i=0;i<512;i++) out[i]=0;
        toom_cook_4way(a,b,out);
        for (int i=0;i<512;i++) {encoded[2*i]=(unsigned char)out[i];encoded[2*i+1]=(unsigned char)(out[i]>>8);}
        if(fwrite(encoded,1,sizeof encoded,stdout)!=sizeof encoded)return 3;
    }
    return ferror(stdin)||ferror(stdout);
}
