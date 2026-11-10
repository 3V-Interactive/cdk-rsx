# Memento implementation provenance

Primary specification: Navid Eslami and Niv Dayan, *Memento Filter: A Fast,
Dynamic, and Robust Range Filter*, arXiv:2408.05625v3 (27 October 2024),
<https://arxiv.org/abs/2408.05625v3>, sections 3 and 4, especially Figure 4's
three keepsake cases and the base-(2^r-1) list-length code.

The author's reference repository is
<https://github.com/n3slami/Memento_Filter>, licensed GPL-3.0. Its repository
metadata and license were inspected; its implementation source was not used or
ported. This Rust module is an independent implementation from the published
algorithm and uses the surrounding crate's license. No upstream code is copied.
The arXiv license link is CC BY-SA 4.0; the paper is referenced for its algorithm,
without reproducing its text, figures or source code.

Implemented: integer partitioning; canonical quotient runs with occupied and
runend metadata; sorted keepsakes and mementos; one/two/compressed keepsake
cases, zero-fingerprint handling, base counter; bounded point and inclusive
range probes; multiset-preserving insertion and exact-presence-authorized
deletion. The low-bit quotient convention follows Memento section 3.

Initial scope: fixed capacity, with no section 5 fluid fingerprints, expansion,
contraction, chaining, rejuvenation, concurrency or variable-width keys. Slots
round their fixed bit width to bytes. Rank/select scans metadata instead of
using per-block offset shortcuts. Updates decode and stage a bounded proposed
image, then publish aligned nodes; this is not an undo journal. All decoded
keys, slots and metadata are bounded by explicit instance and hard limits.
For range lengths one and two, compressed-counter encoding is unavailable;
keepsakes use repeated fingerprint/memento pairs. Query endpoints use direct
integer arithmetic with checked bounds, including u64::MAX.

Configuration is retained and has a value-specific `MementoConfig::contract()`;
owners must include it and `MEMENTO_POLICY` with the normal Minima policies in
root admission. Ordinary Global vectors exist only in bounded transient
decoding/proposed images, never in retained Nyxus data.

Native tests use explicit Figure 4/base-counter byte fixtures and an exact
ordered-set range oracle. They cover every supported encoding width,
multiplicity, configured limits, unchanged rejection, owner isolation and
provider reopen. Native evidence does not establish IC cost or KEEP behavior.
