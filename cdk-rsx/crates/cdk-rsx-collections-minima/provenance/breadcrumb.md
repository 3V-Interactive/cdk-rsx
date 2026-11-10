# Breadcrumb implementation provenance

Primary specification: Andrew Krapivin, Alex Conway, Aaditya Rangarajan, Martin
Farach-Colton, Rob Johnson and Prashant Pandey, *Breadcrumb Filters: Fast Fully
Featured Filters*, Proceedings of the ACM on Management of Data 4(1), article
15 (2026), <https://doi.org/10.1145/3786629>. Paper supplied at
<https://prashantpandey.github.io/assets/pdf/uploads/sigmod26_bread.pdf>.
The paper states CC BY 4.0.

Reference repository: <https://github.com/saltsystemslab/BreadcrumbFilter>,
commit `01e651db5bfd8478c28be62247bb58d7b82386c6`, BSD-3-Clause, SALT Systems
Lab, 2026. The repository metadata, license, `PartitionQuotientFilter.hpp` and
`QRContainers.hpp` were reviewed. The accompanying license is preserved as
`LICENSE.breadcrumb-reference`. This is independently written scalar Rust from
the paper, not a line-by-line port or SIMD compatibility wrapper.

Implemented: section 3's primary/overflow organization, C=2 power-of-two CRUMB
mapping with reversible two-bit breadcrumbs, unary mini-filter metadata and
ordered remainders, Algorithm 2's largest-mini-bucket eviction and least-loaded
overflow choice, Algorithm 3's prefix lookup shortcut, and Algorithm 4's
smallest-origin-matching promotion on deletion. Remainder ordering within each
mini-bucket strengthens the prefix property. An enumerable partial-hash multiset
is preserved, including collisions and repeated occurrences. `count` sums both
tiers and reports a fingerprint count, which can exceed an exact key's count.

The physical variant uses 64-byte mini-filters, sixteen mini-buckets, eight-bit
remainders, 48 primary entries, 24 overflow entries, and the paper's simple
power-of-two mapping. Two choices may address the same physical bucket with
distinct invertible breadcrumbs. Geometry is fixed; no resizing, merging,
associated arbitrary values, vector instruction specialization or concurrency
is implemented. Native tests exercise the original CRUMB and prefix invariants,
not just membership: complete enumeration and counts are compared to an exact
multiset after randomized inserts, promotions, deletes and unchanged rejection.

Expected full rejection precedes allocation and writes. At most three fixed
mini-filters are read per scalar operation; scan work has an explicit bucket
limit. The caller's authoritative exact state authorizes each insertion and
removal, with no deletion from a positive filter result alone. Root admission
must include `BreadcrumbFilter::<K>::CONTRACT`, the value-specific
`BreadcrumbConfig::contract()`, and normal Minima/collection policies.
