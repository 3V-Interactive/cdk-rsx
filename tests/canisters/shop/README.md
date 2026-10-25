# Nested shop

One root owns Settings and a Branches module. Branches owns a bounded map of
opaque Inventory children; each Inventory owns its native retained item map.
Parent versions pin exact child versions and cannot inspect child data. Service
views compose reads and writes within the caller's single scope.

The example exposes branch open/close, item put/get, tax and checkout endpoints.
Checkout validates stock and arithmetic before mutation. It shows nested lifetime
ownership: closing a branch retires its inventory at frame completion, and opening
the same business key creates a new module identity. It keeps no obsolete schema
or compatibility installer. The promoted arena fixture covers explicit typed
source-to-target conversion separately.

The canonical typed-root catalog covers all four module carriers and allocator
policies. KEEP requires drained SDK tasks/callbacks and the explicit transient
APP inventory. Native tests cover nested reopen, checked checkout, bounded
admission and retirement; actual Wasm and IC lifecycle gates are separate.
