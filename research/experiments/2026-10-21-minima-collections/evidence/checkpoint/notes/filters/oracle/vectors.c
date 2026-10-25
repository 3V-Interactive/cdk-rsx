#define XXH_STATIC_LINKING_ONLY
#define XXH_IMPLEMENTATION
#include "xxhash-v0.8.3.h"
#include <stdio.h>
#include <stdint.h>
#include <inttypes.h>
int main(void) {
  unsigned char b[4096];
  for (int i=0;i<4096;i++) b[i]=(unsigned char)i;
  size_t lengths[]={0,1,3,4,7,8,15,16,31,32,33,63,64,65,100,512,4096};
  uint64_t seeds[]={0,1,UINT64_C(0x123456789abcdef0)};
  for (unsigned s=0;s<3;s++) for (unsigned i=0;i<sizeof(lengths)/sizeof(lengths[0]);i++)
    printf("length %zu seed 0x%016" PRIx64 " hash 0x%016" PRIx64 "\n",lengths[i],seeds[s],XXH64(b,lengths[i],seeds[s]));
  uint64_t keys[]={0,1,2,7,42,12345678,UINT64_MAX};
  for (unsigned k=0;k<sizeof(keys)/sizeof(keys[0]);k++) {
    for(unsigned j=0;j<8;j++) b[j]=(unsigned char)(keys[k]>>(8*j));
    uint64_t h=XXH64(b,8,0);
    printf("u64 %" PRIu64 " 0x%016" PRIx64 "\n",keys[k],h);
    uint32_t salts[8]={0x47b6137bU,0x44974d91U,0x8824ad5bU,0xa2b7289dU,0x705495c7U,0x2df1424bU,0x9efc4947U,0x5c6bfb31U};
    printf("block129 %" PRIu64 " %" PRIu64,keys[k],((h>>32)*129)>>32);
    for(int i=0;i<8;i++) printf(" 0x%08" PRIx32,1U>>0 << (((uint32_t)h*salts[i])>>27));
    printf("\n");
  }
}
