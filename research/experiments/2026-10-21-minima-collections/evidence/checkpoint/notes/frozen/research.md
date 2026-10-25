# Frozen collection design notes — 2026-10-21

Source base: `c2e3b59e` in the assigned `frozen` worktree. These are design
hypotheses pending native correctness tests and matched PocketIC measurements.

## Primary research

* Rasmus Pagh and Flemming Friche Rodler, *Cuckoo Hashing*, journal preprint
  (2003): <https://www.rasmuspagh.net/papers/cuckoo-jour.pdf>. Sections 2 and
  2.2 give the two candidate locations and full-key equality lookup, bounded
  displacement followed by rehash, and the value of primary-location bias for
  successful lookups. Section 2.3 explicitly assumes keys independent of hash
  choices for its randomized insertion analysis. This implementation must not
  infer construction success from those probability bounds: it must verify all
  input keys before publication and bound all attempts for adversarial inputs.
* Martin Dietzfelbinger, Michael Mitzenmacher and Michael Rink, *Cuckoo Hashing
  with Pages* (2011): <https://arxiv.org/pdf/1104.5111>. Sections 1–2 motivate
  primary and backup pages to reduce page access while avoiding the load limit
  of isolated one-page hash tables. Its reported load/access results are
  experimental and use a different cell-placement scheme; they do not qualify
  this full-bucket design. The paper also distinguishes searching an entire
  bucket from hashing individual cells inside a page.

## Candidate choices

`FrozenHashMap` will use two aligned 4 KiB bucket choices inside collection-
exclusive aligned 64 KiB stable blocks. A bucket holds fixed-width full keys and
values, with an occupancy count rather than per-entry lengths/tags. Keys in each
bucket are sorted so full-key equality can follow bounded binary search after a
single fetch. Primary-page preference should make successful reads frequently
one fetch; unsuccessful lookup is bounded by two fetches. There is no stash,
overflow chain or fingerprint-only identity.

Construction is off the lookup path: validate the finite input limit and duplicate
policy, assign with an explicit finite work budget, reseed/grow only a bounded
number of times, verify exact one-time input coverage and legal choices, then
write and publish the descriptor. A construction failure must leave the prior
collection unpublished/unchanged. Deterministic hashing and saved seeds form part
of the collection interpretation contract; they are not a cryptographic defense.

The sorted candidate will be included only if a simple directory/contiguous-leaf
layout gives a useful baseline and cheap ordered streaming. A separate multimap
is deferred unless it shows a concrete cost advantage beyond representing each
key as a composite fixed key.

## Measurement scenarios for the parent harness

Populate in earlier committed calls. Measure hit/miss lookups separately at
small, ~64K and million-entry sizes, including many collections sharing one
workspace. Record bucket count, capacity, fill, primary-placement fraction,
builder attempts, whole stable blocks, actual node reads and complete call
instructions. Include uniformly distributed keys, sequential keys, and fixed
bytes wider than u64. Compare fixed-value widths and full-key hit verification.
Use a fresh physical execution for each cold-read sample and a same-call repeat
scenario to expose native fallback rather than treating it as a warm new call.

Correctness tests must use an independent key/value oracle and count, cover
zero/high-bit and all byte patterns, deliberately colliding choices, duplicate
rejection, bounded failure without partial publication, and owner/bounds errors.
Sorted order contracts must test custom ordering rather than assume encoded-byte
lexicographic order is Rust `Ord`.
