# Hylix descriptor and extent histories, batch 12

This lane targets SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.
Qualification is pending. The first cut selects actual descriptor issuance,
neighbor relinking, exhausted descriptor retirement and descriptor publication.
One initialized sole8KiB image supplies its protected descriptor island and
three named existing payload intervals. A caller-held unpublished Slab is a
metadata interpretation of the same extent, not another physical allocation.
The supplied direct-I/O provider is explicit and is not the actual WorkingSet.
Whole allocator graphs, allocation origin, arbitrary physical histories and IC
rollback remain open. No universal no-effects-on-Err law is assumed.
