# Closed ownership and all-engine refinement

This refines the initial selection after adversarial review and the explicit
requirement that Nyxus, Hylix and Minima all be usable.

## Stronger and simpler lifecycle

Ashroot's private database Memory owns the complete closed tuple of private table
attachments. Applications can neither obtain table tickets/ModuleRefs/keys nor
extract or replace their persisted Data. They can move or retire the opaque whole
database attachment. All strong foreign references stay inside that database, so
whole-database retirement removes every referencing and referenced row together.

This ownership closure makes per-table nonempty Drop/retire fences unnecessary.
It also avoids their native-host cleanup problems. The earlier fence proposal in
50-selected-design is superseded by this stronger closure. Individual table clear,
rebuild and conversion remain checked library operations. Shared table services
are transient and nonowning, and always pass through the database access gate.
Multiple database instances have separate root identities and cannot combine
participants. Strong references between independent databases are not silently
allowed. Business service modules can remain separate and hold restricted views;
the library owns each table's private memory and structural mutation authority.

## Three real storage choices

Nyxus uses retained native primary maps and indexes. Hylix uses actual stable
records/collections and scoped row ownership. Minima uses its real mutable
SlotArena for fixed-width primary records with an explicit retained primary-key
directory; existing frozen Minima maps cannot be presented as mutable maps.
Ordered indexes may use retained ordered storage with this Minima primary; this
hybrid is explicit in API, documentation and measurements. The adapter surface
supports other exact index implementations and does not claim a new admitted
R-tree or a general mutable Minima B-tree exists.

Minima workspace/provider loans remain synchronous and are reused within an
operation. Retained Root and collection descriptors own actual stable blocks.
Mixed Hylix/Minima uses one physical stable authority: Minima supplies Hylix's
virtual image. The library must preserve root admission and reconstruct transient
providers after KEEP; two independent allocators never acquire that domain.

## API consequences

Schema types may be reused in separate database instances, but each database has
one closed table tuple. Typed positions resolve table/index queries without a
runtime name registry. A single-table database is the same mechanism with an
empty relationship graph. Ordinary operations do not allocate graph plans.
Read access cannot escape its existing actor frame. Schema checks execute at
compilation; live identity/provider/bounds and input validation remain dynamic.
