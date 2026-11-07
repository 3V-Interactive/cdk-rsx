# Nested conversion ownership — batch 12

Work starts at factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Initial feasibility work targets
the actual ChildMap whole-index adoption path, distinct from batch11 ChildSlot.
No qualification is claimed yet.

The first caller supplies a real typed mid-conversion prestate with distinct
old/new parent layouts, a transferred owning data Box, one owning map-key Box
and one actual attached child cell. It executes complete actual adopt_from
under actual borrowed Context/Active. Original typed pointers independently
observe the allocations; directory numbers grant no ownership. Actual BTreeMap
key address and key payload address distinguish index transfer from a copied
logical token list. Global/std/tree semantics remain lower premises. The
conversion prefix/history, pending commit/drain and complete frame stay open.
No capped batch11 whole adopt/convert/omit caller is repeated.
