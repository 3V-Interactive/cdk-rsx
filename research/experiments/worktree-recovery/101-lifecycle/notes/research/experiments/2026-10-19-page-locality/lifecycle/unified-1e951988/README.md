# Adaptive refill checkpoint

`1e951988` passed behavioral and provenance checks but is not selected: the full
screen exposes an ordinary heap performance regression. No actual lifecycle or
new Heavy16 run qualifies this allocator. Further work moved to the grouped
follow-up; this packet preserves the independent allocator result.

The unchanged typed application screen has 96 intervals/856 measured updates per
arm, four controls at sizes 100 and 100,000, one trial. Population occurs in prior
committed calls. Each restored trace gets one untimed no-op, with no intervening
warmups in its 32 calls. Primary totals include every measured call.

| Backend, both sizes | Control wrapper instructions | Candidate | Change |
|---|---:|---:|---:|
| Retained | 309,917,475 | 311,016,004 | +0.3545% |
| Stable | 303,308,329 | 305,795,456 | +0.8200% |
| Ordinary heap | 271,615,422 | 301,078,454 | +10.8473% |
| Upstream stable | 426,177,970 | 426,177,970 | unchanged |

At 100k, heap distributed transfer/checkout/preview increase 17.059%/11.070%/
13.582%. Retained increases 0.177%/0.121%/0.258%, and stable 0.538%/0.466%/0.987%.
The cheap retained/stable screen is reproduced exactly in the full samples.
All outcomes, affected state, observer counts and main/stable capacities match.

Population has a separate observed cycle metric, not an instruction counter.
Stable 100k population increases from 20,597,113,868 to 21,608,047,690 cycles
(+4.91%); heap from 7,053,172,440 to 7,121,404,882, retained from 7,503,601,730 to
7,504,864,570. No conversion to instructions is asserted.

A no-build three-call native replay was already underway when the grouped-test
cadence was requested; it completed without additional experiments. Retained
preview and stable transfer/preview now have exactly the control's accessed and
dirty page sets: the previous extra region33 is gone. Their remaining instruction
increases are 20,302/25,260/23,018 respectively, all outside the page-charge
counter. These durable traces do not attribute the separate heap regression.

[Raw samples](candidate.json.gz), [comparison](comparison.json),
[native traces](native.json.gz), [native arithmetic](native-comparison.json),
[HTTP responses](native-http.json.gz), [provenance](provenance.json.gz), and
[qualification](qualification.json) preserve the evidence. The
[unchanged control](../sdk-screen/baseline.json.gz) is archived once. Retained and
stable artifacts were reused from this candidate's cheap screen with identical
source hashes; only its missing heap artifact was built for the full matrix.
All 428 source inputs, artifact hashes and execution identities passed; owned
servers were terminated. The author supplied [18 default and 19 profile native
tests](native-tests.json). Existing earlier allocator lifecycle receipts do not
qualify this replacement engine.
