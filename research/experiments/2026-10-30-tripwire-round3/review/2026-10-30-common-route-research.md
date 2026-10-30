# Common-route encoding research — no implementation

The current packed producer copies route bytes for every Request, Reply,
Expired and Notify row. Event rows have no route. In Fourcans, dispatch routes
include `work.dispatch` (13 bytes) and `work.observe` (12 bytes), alongside
coordination routes. Source does not establish that every measured batch uses
one route, and the saved cost trace does not retain outgoing argument contents.
There is no measured whole-workload byte-saving claim here.

A possible later representation could carry the full route string once when
all route-bearing rows in an actual batch have byte-identical routes. This
needs no registry, numeric route identity or domain narrowing. Mixed routes,
all Event batches, empty routes and arbitrary valid route bytes must retain
their complete ordinary behavior. Selection must not regroup or delay frames
to manufacture a common route; priority, sequence, producer authentication,
subscriptions, exact waiting visits and saved request identities remain fixed.

For a batch with `n` equal route occurrences of length `L`, gross removed data
is `(n - 1) * L` bytes before new header/mode costs. Each net saved transmitted
byte is 1,000 captured request cycles and 50 captured append instructions in the
Normal control, plus any guest copy/placement effect. These are tariff-derived
quantities, not measured savings. Exact equality checks, header construction,
decoding branches, retained common-route ownership and append count can offset
the gain and require complete matched measurement.

This changes the frozen positional peer contract. It cannot reinterpret queued
or unresolved bytes from the current envelope, and `required_reader` cannot
make the schemas compatible. A future experiment must use a deliberate new
contract/fresh installation, preserve original contracts for unresolved work
where applicable, and add no compatibility decoder or runtime schema registry.
The receiver should continue direct typed decoding on this authenticated own-
canister wire, with the same admission and retained-lifetime boundaries.

No source change, parser, schema proposal or workload alteration is implemented
for this research. A useful next evidence step would be bounded producer-side
counts of route occurrences/lengths and actual per-batch equality, collected
without changing normal batching, before estimating a complete-run saving.
