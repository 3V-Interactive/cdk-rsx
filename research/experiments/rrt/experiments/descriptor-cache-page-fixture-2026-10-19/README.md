# Descriptor-page cache fixture correction

This changes only tests. The selected `dbda97a1` runtime already has the bounded cross-scope 64-entry direct cache. Its old `new_descriptor_page_keeps_live_scope_admissions` fixture still expected eleven entries in a fresh write-local cache; the unchanged control fails with actual 64 versus expected 11. The next descriptor page also legitimately collides with the first old resource at the low-six-bit cache index.

The corrected fixture primes noncolliding `ids[1..11]`, verifies the same directory allocation and exact bounded occupancy 64, and retains all ten admitted entries through page initialization. A separate test exercises the expected first-slot collision and refetches each complete key, verifying both kinds and each cache replacement. No count allowance or skipped assertion hides a collision.

The exact unchanged-control negative and the two passing corrected tests are preserved in `before.txt.gz` and `after.txt.gz`. Both use pinned compiler, release native Store tests, exclusive contract-pair target and checksum/content freshness. The corrected pair compiles in 36.18 seconds and executes in less than 0.01 seconds. Final source is rustfmt-only equivalent to the tested correction. The independently proposed internal-descriptor runtime reuse is excluded from this commit.
