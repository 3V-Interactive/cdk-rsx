# WorkingSet coherence, batch 12

This lane investigates the actual Hylix resident-map, FIFO, dirty-position and
pinned-buffer relationship at SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualification is pending.

The first source-preserving cut selects the complete production State
`mark_dirty/remove_dirty`, Segment, Buffer and Pool declarations and bodies.
The callers use the real standard-library HashMap, Vec, VecDeque, Rc and Cell.
Two distinct resident keys carry initialized eight-byte Scoped buffers;
arbitrary byte words, valid dirty spans and both insertion/removal orders are
symbolic. This is a finite transition theorem, not arbitrary-history induction
or a theorem about Pool allocation, complete WorkingSet load, backing-memory
coherence or finish. The load caller's map-removal prefix is reproduced exactly
for dirty removal; FIFO removal belongs to the excluded eviction prefix.

The eventual lower relation still needs actual Pool slot ownership and alias
permissions, FIFO membership through load, successful Memory write publication,
partial read failure and finish. A failed read can follow successful publication
of an evicted dirty victim, so returned errors do not universally frame backing
bytes. Existing batch-11 cache/memmove and batch-10 selected flush results remain
separate ingredients with their original identities.
