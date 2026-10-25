#define XXH_INLINE_ALL
#include "xxhash.h"
#include <stdio.h>
int main(void) {
 unsigned char bytes[8192];
 for(size_t n=0;n<=8192;n++) {
  for(size_t i=0;i<n;i++) bytes[i]=(unsigned char)(i*37+n*11);
  printf("%zu %016llx\n",n,(unsigned long long)XXH64(bytes,n,0));
 }
 return 0;
}
