#define XXH_INLINE_ALL
#include "xxhash.h"
#include <stdint.h>
uint64_t reference_hash_integer(uint64_t value) {
    unsigned char bytes[8];
    for (unsigned int i = 0; i < 8; ++i) bytes[i] = (unsigned char)(value >> (i * 8));
    return XXH64(bytes, 8, 0);
}
