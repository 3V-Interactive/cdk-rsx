# Minima shared wrappers, batch 12

This lane targets SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.
Qualification is pending. The first cut retains actual Rc/RefCell/Cell and
automatic Drop through Shared, Arena and HylixMemory, with one supplied genuine
initialized two-page image and coherent one-slot linear mapping. Only the Nyxus
allocator parameter uses the existing explicit Global allocation-origin seam.
It investigates no-growth calls with a live mutable backend loan, exact backend
return and last-wrapper destruction. No installed-root origin, arbitrary
directory ownership, physical allocation or whole Minima theorem is claimed.
