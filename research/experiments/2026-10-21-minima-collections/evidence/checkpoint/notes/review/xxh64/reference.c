#define XXH_INLINE_ALL
#include "xxhash-v0.8.3.h"
#include <stdint.h>
uint64_t check_reference(const void *input, size_t len, uint64_t seed) {
    return XXH64(input, len, seed);
}
