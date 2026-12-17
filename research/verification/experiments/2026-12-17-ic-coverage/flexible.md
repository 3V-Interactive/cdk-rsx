# An empty successful HTTP sample cannot settle an order

[FlexibleDesk](../../../../verification/proofs/app-kit/FlexibleDesk.tla)
asks three nodes about an external order. Two nodes can return different
answers and still satisfy a minimum of two. Another selection delivers
the same answer twice. The caller sees the two bodies without signer
identities. It cannot infer consensus or a uniform sample. When the
minimum is zero, even a first report of failure can produce an empty
success. In the example, settlement requires separate authenticated
evidence bound to the order. The model takes that evidence as an input.

## Admission and results

I compared the [flexible outcall contract](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/#ic-flexible_http_request)
at [the reviewed revision](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L778-L832)
with the local replica based on `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.
Paths below refer to its instrumented `rs/` tree. See the [upgrade review](upgrade.md)
for harness and SDK source identities.

- `types/types/src/canister_http.rs` lines 279–294 and 769–880 default
  to the full subnet with a minimum of `floor(2N/3) + 1`. Explicit counts
  require a nonempty committee no larger than the subnet and
  `0 <= minimum <= maximum <= total`. PUT, DELETE and PATCH require
  all three counts equal. That can mean several nodes issuing the write.
  Use an idempotent endpoint and preserve its operation key.
- `execution_environment/src/ic00_permissions.rs` lines 111–121 and
  `execution_environment/src/execution_environment.rs` lines 1392–1475
  and 2336–2440 gate this canister call on HTTP enablement, valid
  arguments, available capacity and upfront payment. Paid calls require
  pay-as-you-go pricing. With that feature off, the inspected replica
  permits a fallback on free subnets. The caller cannot select a pricing
  version. The post-base budget is capped and divided by committee size.
- `types/management_canister_types/src/http.rs` lines 415–464 and the
  [SDK sender](../../../../cdk-rsx/crates/cdk-rsx-management/src/lib.rs#L1104-L1121)
  distinguish a preflight reject from the two reply arms. A timeout,
  insufficient delivery budget, oversized aggregate or excess node
  rejects each produce an error reply. Optional diagnostics can be
  incomplete. The model exposes the internal reason for auditing.
- `https_outcalls/consensus/src/payload_builder.rs` lines 213–276,
  810–920 and 972–985 distinguish normal construction from validation.
  The builder waits for a group of shares and prefers a timeout strictly
  after 60 seconds. A validated empty success with a zero minimum can
  carry no shares. The builder tests at
  `https_outcalls/consensus/src/payload_builder/tests.rs` lines 2256–2270
  and 2853–2873 exercise both paths. Even a funded late result can pass
  validation while the request is open.

## Sizing, spending and scope

[ICFlexibleHttp](../../../../verification/proofs/app-kit/ICFlexibleHttp.tla)
shares request checks, transform bounds and the accounting ledger with
[ICHttpOutcall](../../../../verification/proofs/app-kit/ICHttpOutcall.tla).

- `https_outcalls/client/src/client.rs` lines 217–264 and 360–381 apply
  node limits. A raw body can exceed its affordable size while still
  below the requested maximum. That node can reject. Aggregate failure
  needs evidence that even the smallest required successful entries
  exceed 2 MiB after allowing unseen nodes to contribute small answers.
  `https_outcalls/consensus/src/payload_builder/utils.rs` lines 758–912
  and `types/types/src/batch/canister_http.rs` lines 201–212 include
  framing in the entry estimate. A temporarily full block cannot
  establish this failure.
- `https_outcalls/pricing/src/fees.rs` lines 388–500 charge for delivered
  bodies with a separate 181-byte pricing overhead and a surcharge above
  the minimum. Other signers can contribute unspent allowance without
  delivering a body. Exhaustion must exclude affordable success and
  a funded proof of too many rejects. Unseen nodes keep their full
  allowance in this test.
- `https_outcalls/consensus/src/payload_builder.rs` lines 1425–1512
  account for the collective proof first. A timeout carries no initial
  spend. `messaging/src/canister_http_spent.rs` lines 314–406 and 434–492
  handle later reports and missing allowances. The separate refund
  clock reaches its limit at 60 seconds since delivery in
  `replicated_state/src/metadata_state/subnet_call_context_manager.rs`
  lines 38 and 376–393. A pooled refund still needs routing.

TLC 1.7.4 explored 92 states, reached nine witnesses and detected fourteen
faults. The fixture uses 26 proposals for a single call, symbolic tariffs,
one optional later spender report and a final release. The caller supplies
authenticated shares, measured lengths, remaining payload room and pricing
inputs. The model checks a proposed subset and order. It abstracts the
builder's sorting and block packing, cryptography, Candid, callback delivery,
refund routing and actual provider effects. No installed comparison was
run for flexible outcalls.
