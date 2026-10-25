#include "cardinality_estimation.hpp"
#define XXH_STATIC_LINKING_ONLY
#define XXH_IMPLEMENTATION
#include "../../filters/oracle/xxhash-v0.8.3.h"
#include <array>
#include <iomanip>
#include <cstdint>

static std::uint64_t fingerprint(const std::vector<std::uint8_t>& registers) {
    std::uint64_t result = 0xcbf29ce484222325ULL;
    for (auto byte : registers) result = (result ^ byte) * 0x100000001b3ULL;
    return result;
}

static double estimate(int p, const std::vector<int>& counts) {
    ImprovedRawEstimator estimator(p, 64-p);
    int small, large;
    return estimator.estimate_on_demand(counts, small, large);
}

int main() {
    std::cout << std::setprecision(17);
    for (int p : {12, 14, 16}) {
        const int m = 1 << p, max_rank = 65-p;
        for (std::uint64_t seed : {0ULL, 1ULL, 0x123456789abcdef0ULL}) {
            std::vector<std::uint8_t> registers(m, 0);
            std::uint64_t next = 0;
            for (std::uint64_t count : {0ULL, 1ULL, 10ULL, 1000ULL, 4096ULL, 10000ULL, 100000ULL}) {
                for (; next < count; ++next) {
                    std::array<std::uint8_t, 8> bytes;
                    for (int lane = 0; lane < 8; ++lane) bytes[lane] = next >> (8*lane);
                    const auto hash = XXH64(bytes.data(), bytes.size(), seed);
                    const auto index = hash >> (64-p);
                    const auto suffix = hash << p;
                    const auto rank = suffix == 0 ? max_rank : std::min(max_rank, __builtin_clzll(suffix)+1);
                    registers[index] = std::max(registers[index], static_cast<std::uint8_t>(rank));
                }
                std::vector<int> counts(max_rank+1, 0);
                for (auto rank : registers) ++counts[rank];
                std::cout << p << ',' << seed << ',' << count << ',' << estimate(p, counts)
                          << ',' << std::hex << fingerprint(registers) << std::dec << '\n';
            }
        }
    }
    for (int p : {12, 14, 16}) {
        const int m = 1 << p, max_rank = 65-p;
        for (int pattern = 0; pattern < 4; ++pattern) {
            std::vector<int> counts(max_rank+1, 0);
            if (pattern == 0) { counts[0] = m-1; counts[1] = 1; }
            if (pattern == 1) counts[1] = m;
            if (pattern == 2) { counts[40] = m/4; counts[max_rank-2] = m/4; counts[max_rank-1] = m/4; counts[max_rank] = m/4; }
            if (pattern == 3) counts[max_rank] = m;
            std::cout << "hist," << p << ',' << pattern << ',' << estimate(p, counts) << '\n';
        }
    }
}
