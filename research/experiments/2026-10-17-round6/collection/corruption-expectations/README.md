# Exact malformed-leaf test expectations

The final workspace run reached an existing assertion that assumed fixed-key
search and cursor decoding report the same corruption string. Both still reject
the malformed leaf, but they detect it at different points: with count 1 and
used length 48, packed search rejects the inconsistent whole fixed extent before
entry access; the cursor reports a truncated first entry.

This isolated test-only patch gives the two paths explicit exact expectations.
All six corruptions, both placements and both decoders remain tested. No success
condition is weakened, no test is skipped, and production source is unchanged.
The production patch and benchmark evidence therefore remain unchanged.

The author performed source inspection and pinned formatting only. Measurement
owns application after its active source guards close, the focused `tree_access`
rerun and any unfinished workspace checks.
