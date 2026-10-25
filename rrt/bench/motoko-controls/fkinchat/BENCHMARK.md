# Chat benchmark specification

Status: implementation, correctness checks and the four-population target
matrix are complete. Lower-rate refinements were stopped at the user's request
before completion; no further runs are scheduled. See
[RESULTS.md](RESULTS.md) for measured rates and the qualification outcomes;
no universal sustainable maximum has been established yet.
The saved Takt result of 6,122 endpoint deliveries/second
is a different, read-heavy workflow workload on one subnet, not a prediction for
this chat benchmark.

## Objective

Measure the maximum sustainable rate of **unique chat messages committed per
second** on eight application subnets with eight canisters in each subnet.
The optimistic admission target is 3,000 chat ingress calls/second/subnet,
24,000 across the deployment. Every measured ingress call starts a real Takt
workflow. The workflow uses Reactor for remote effects and Rechain for reducer
dispatch. Local reducer dispatch is a synchronous workflow operation.

Measure populations of 100,000, 500,000, 1,000,000 and 2,000,000 registered users.
Population size and offered send rate are independent variables. A registered
user is not assumed to send a message every second.

## Fixed requirements

| Dimension | Baseline |
| --- | --- |
| Topology | 8 application subnets × 8 identical chat canisters |
| Channels | 2,000 total |
| Membership | Each registered user belongs to 1–5 distinct channels |
| Traffic | 95% channel messages; 5% direct messages |
| Popularity | Deterministic skew with popular and less popular channels |
| Channel retention | Most recent 3,000 messages per channel |
| User retention | Most recent 300 DM history entries per user |
| IDs | Actual DCID encoding for users and channels |
| Message storage | Reducer-owned mutable maps; no chat blocks or archives |
| Workflow tracing | Disabled for throughput runs |
| Reads | Read-only selectors queried by clients; measured separately |

The DM retention interpretation for this benchmark includes sent and received
DM entries in a user's shared 300-entry window. A message is counted once at its
recipient even when a copy is retained at the sender.

AshRoot remains an optional alternative for a future indexed storage comparison.
The initial benchmark uses maps so the first measurement has one storage design.

## Ownership and routing

All 64 canisters install the same Wasm and perform the same roles: user
authentication and workflow admission, DM storage, channel ownership,
membership checks, Reactor delivery and client selectors. At two million users,
each owns 31,250 users and 31–32 channels. Channel popularity makes their
destination traffic and membership state uneven despite this even entity count.
There are no dedicated gateway, user-only or channel-only canisters in this
baseline.

The deployment manifest lists the 64 canisters in subnet-major order:
`shard = subnetIndex * 8 + canisterIndex`. Entity ordinals map to
`shard = ordinal % 64` and `localOrdinal = floor(ordinal / 64)`.
Users use DCID object number `2 * localOrdinal`; channels use
`2 * localOrdinal + 1`. DCID encodes the actual owning canister principal and
this object number. Decoding an ID directly identifies its owner and entity kind;
there is no directory call on a measured send.

The baseline sends ingress to the sender's home canister. That canister
authenticates the ingress principal against the prepopulated user, admits the
Takt workflow, and resolves the target through DCID:

1. For a channel send, dispatch to the channel owner's reducer. That owner
   checks membership, allocates the channel sequence, stores the message, and
   removes the oldest entry when the retention window is full.
2. For a DM, the workflow first dispatches delivery to the recipient owner,
   then retains a sender history entry after authoritative delivery success.
   The recipient commit is the unique message completion for throughput
   accounting; full workflow completion additionally requires the sender copy.
3. If the destination is local, the workflow dispatches synchronously. Otherwise
   it saves a typed Reactor request and waits for the durable result.

```mermaid
flowchart LR
    Sender[Sender client] -->|one ingress update| Home[Sender home: Takt workflow]
    Home -->|remote delivery through Reactor| Destination[Destination owner: Rechain reducer and Map]
    Destination -.->|delivery result| Home
    Reader[Recipient or channel member] -->|history query with cursor| Destination
```

The two canister boxes represent the same actor type with different owned data;
they may be on the same subnet or different subnets. Measured delivery latency
runs from workflow admission at the sender home to the destination commit.

Only configured peer canisters may forward authenticated sends. A transport
storage acknowledgement is distinct from a successful destination reducer
commit. Retries preserve the operation identity and encoded request.

The benchmark supplies a unique sender/nonce pair for each send. Client retries
with the same pair are deduplicated while their message remains in its retained
history window; conflicting retained payloads are rejected. History eviction
also removes those client receipts. Reactor's exact transport retry identity is
independent of that bounded client-retry window.

Channel membership, ordering and history stay together. There is no replicated
write to every channel member. Clients query channel owners for history and can
detect mentions, unread messages and new activity. Persistent notification
delivery, if added later, is a separate workload dimension.

Distributing ingress through user homes intentionally exercises XNet and balances
admission across subnets even when a small set of channels is popular. A future
comparison can send ingress directly to channel owners; that removes forwarding
but concentrates ingress on the popular owners. Neither layout's throughput is
assumed in advance.

## Population phase

Population is setup, excluded from measured send time and send counters. Use
owner-authenticated, bounded batches:

- `admin_configure`: authorize the deployment's Reactor peers.
- `admin_populate_users`: create DCID users and their authenticated principals.
- `admin_populate_channels`: create DCID channels at their owners.
- `admin_populate_memberships`: create membership rows at channel owners.

These functions bypass Takt workflows and use synchronous Rechain dispatch for
reducer-owned writes. Batch size is configurable and must stay within ordinary
message and instruction limits. Generate and submit population in ranges; avoid
retaining millions of heavyweight client objects in the test process.

Population validation must establish the exact user and channel totals, no
duplicate membership edges, 1–5 memberships per user, valid DCID owners, and
the recorded membership/popularity distribution. Setup time is reported
separately because it matters for reproducibility and test iteration.

User principals are deterministic self-authenticating principals generated by
the workload. PocketIC supplies each principal as the ingress sender; the
benchmark does not perform live signature generation. A mainnet client driver
would need real signing identities.

## Traffic generator

Use a fixed, reported seed (the harness defaults to 42). Generate memberships and sends deterministically so
all layouts and tuning candidates receive the same logical workload. Sample
channel memberships without replacement from a Zipf distribution with exponent
1.05. Each user has a uniformly selected degree from 1 through 5. Distribute
successive blocks of 64 popularity ranks across all 64 owners so rank assignment
does not accidentally put all popular channels on one subnet. A sender must choose
one of their own channels. DM recipients must be registered and distinct from
the sender.

Use the exact 95:5 mix over complete groups of 20 messages, retaining the mix
position across rounds. Vary the DM slot deterministically across those groups
to avoid correlating the 20-message mix with the 64 sender shards. Spread sender
admissions across all 64 user homes. Choose channel sends uniformly from the
sender's memberships; report the resulting traffic skew rather than assuming it
equals the membership sampling weights.
Report actual sends and membership counts by channel, canister and subnet;
aggregate counts alone can hide a hot owner. Message payload size is explicit,
with a normal short-text baseline and larger payload sensitivity runs.

## Measurement protocol

1. Compile and record the actual library, compiler, plugin, Wasm and PocketIC
   inputs. Install exactly eight subnets and assert eight canisters per subnet.
2. Populate and validate the selected population, excluding setup from timing.
3. Run a small correctness scenario before load: local and cross-subnet channel
   sends, DMs, membership rejection, authorization, and retention boundaries.
4. Warm up the workload. Track which history windows are full; exercise eviction
   in correctness tests and sustained hot-channel traffic. Do not describe a
   run that only fills empty stores as steady retention throughput.
5. Offer a fixed ingress rate per subnet for a sustained measurement window.
   Submit without waiting for each workflow to finish; advance simulated time
   and tick explicitly. Poll ingress/workflow results without hidden ticks.
6. Record time-series counters and latency. Stop arrivals, drain separately, and
   reconcile every accepted operation with one destination commit or an explicit
   failure. Report unfinished work instead of silently discarding it.
7. Increase load to bracket saturation, then refine between the highest stable
   and lowest unstable rates. Repeat the chosen rate to assess variability.
8. Repeat for each requested registered population while holding the traffic
   model, topology, settings and measurement procedure constant.

A stable rate needs completion throughput that keeps up with admission,
bounded backlog and latency over the measured window, and no unexplained loss,
duplicates or traps. Workflow admission rejection is recorded and prevents an
overloaded offered rate from being called successful. Finite-run throughput
including drain is useful but is reported separately from sustained throughput.

Required metrics:

- Offered, admitted and unique destination-committed chat messages/second.
- Channel and DM counts separately, and counts per subnet/canister.
- Submission-to-completion latency where observable; admission-to-completion
  latency separately so ingress queuing is not hidden.
- Pending workflows, Reactor queues, physical calls, effective batch sizes,
  failures/rejections, and drain duration.
- Actual encoded transport bytes and XNet/subnet profile counters where exposed.
- Instructions, cycles, allocation/heap-write indicators where the pinned
  simulator exposes them, sampled separately from population costs.
- Simulated rounds, assumed round duration, and host wall-clock time.

## IC and XNet constraints

Checked against current IC source at
`c7655d355ef5755ab6a2e9ffd377fb7ca7a2c94a` and the old benchmark's replica source
at `6a6810ea34587ce5fd4966953c31c9aa240df055` on 2026-10-12. Registry overrides
and the selected mainnet subnets' actual load must be checked before deployment.

| Constraint | Consequence for this experiment |
| --- | --- |
| Default 1,000 ingress messages per subnet/block | At an assumed 2–3 blocks/sec, 2,000–3,000 external updates/sec/subnet; shared by its users and canisters |
| Default 4 MiB block payload | Incoming XNet shares this budget with other block sections; it is not a separate allowance per peer |
| XNet builder gets 95% of remaining block space | An otherwise XNet-only block has about 3.8 MiB of estimated XNet payload budget |
| 2 MiB cross-subnet physical request/response payload | Reactor batches remain under their 1,900,000-byte configured bound |
| 500-message queue capacity between a canister pair | Queue/backpressure constraint, not 500 calls/sec |
| Directed subnet stream: 10,000 messages and 10 MiB target | Outstanding stream pressure is shared by all canisters communicating across that subnet pair |
| Four replicated execution threads/subnet; one per canister | Eight canisters can expose parallel work; they do not create eight execution threads |

Application-subnet XNet traffic does not consume the 1,000 **ingress** count
slots. It still consumes block bytes and replicated execution. There is no
single universal XNet calls/second ceiling: request size, batching, reverse
results/acknowledgements, latency, competing traffic and execution all matter.
At 2–3 blocks/sec the XNet-only block-budget calculation is 7.6–11.4 MiB/sec
per receiving subnet, before competing payloads and encoding overhead. This is
a budget calculation, not an observed network throughput result.

Reactor permits one active physical batch per destination. Its normal batch cap
is 64 logical frames; the existing 6k experiment uses 1,024. A pair's logical
throughput depends on effective frames per batch divided by storage-ACK
round-trip time. Sweep batch size and callback/instruction budgets only after
correctness and baseline measurements; larger nominal batches need not be full.

Sources:

- [IC resource limits](https://docs.internetcomputer.org/references/resource-limits/)
- [Replica ingress and block defaults](https://github.com/dfinity/ic/blob/c7655d355ef5755ab6a2e9ffd377fb7ca7a2c94a/rs/limits/src/lib.rs#L64)
- [XNet share of the block budget](https://github.com/dfinity/ic/blob/c7655d355ef5755ab6a2e9ffd377fb7ca7a2c94a/rs/consensus/src/consensus/payload.rs#L162)
- [Application-subnet XNet count selection](https://github.com/dfinity/ic/blob/c7655d355ef5755ab6a2e9ffd377fb7ca7a2c94a/rs/xnet/payload_builder/src/lib.rs#L1086)
- [Stream limits](https://github.com/dfinity/ic/blob/c7655d355ef5755ab6a2e9ffd377fb7ca7a2c94a/rs/config/src/message_routing.rs#L3)
- [Message routing and certification](https://docs.internetcomputer.org/concepts/protocol/message-routing/)

## PocketIC interpretation

Use ordinary application-subnet execution limits and deterministic time slicing.
Do not enable unlimited instructions or replica-limit overrides. The historical
profiling binary is PocketIC 10.0.0 plus `/read/reactor_profile`, from the replica
revision recorded above. Keep its limits distinct from current mainnet limits.

The pinned application scheduler has a 7B headline round instruction setting;
the current source default has 4B. Both begin ordinary scheduling with roughly
2B instructions per execution thread after reserving final-execution headroom
([pinned calculation](https://github.com/dfinity/ic/blob/6a6810ea34587ce5fd4966953c31c9aa240df055/rs/execution_environment/src/scheduler.rs#L1307),
[current calculation](https://github.com/dfinity/ic/blob/c7655d355ef5755ab6a2e9ffd377fb7ca7a2c94a/rs/execution_environment/src/scheduler.rs#L1244)).
Both also have a 200,000,000-byte heap-delta stopping threshold and a 75 MiB
per-canister debit recovery allowance per round. The iteration threshold can
overshoot because execution and parallel workers finish before the next check;
it is not measured physical disk bandwidth
([scheduler logic](https://github.com/dfinity/ic/blob/c7655d355ef5755ab6a2e9ffd377fb7ca7a2c94a/rs/execution_environment/src/scheduler.rs#L1658)).

Page instruction charging has changed: the pinned revision charges 1,000
instructions for newly dirty stable-memory pages; current source charges 5,000
per heap or stable-memory page on first access and again on first write
([pinned setting](https://github.com/dfinity/ic/blob/6a6810ea34587ce5fd4966953c31c9aa240df055/rs/config/src/subnet_config.rs#L143),
[current setting](https://github.com/dfinity/ic/blob/c7655d355ef5755ab6a2e9ffd377fb7ca7a2c94a/rs/config/src/subnet_config.rs#L273)).
The pinned binary makes comparison with the existing 6k experiment reproducible;
a current-replica run is a separate validation before projecting these rates
onto a live deployment.

The `submit_call` plus explicit `tick` path uses the replica's ingress and XNet
payload builders. However, PocketIC supplies certified streams directly from
the other simulated state machines and mocks networking and consensus timing.
It does not establish that a busy live subnet sustains the selected round rate.
Report messages/round alongside simulated messages/second, with sensitivity to
roughly 333, 500, 600 and 1,000 ms/round as appropriate.

The current runs set `TMPDIR=/dev/shm/fkinchat-tmp`. Inspection of PocketIC's
open state files confirmed that its temporary state is RAM-backed. Host elapsed
time includes driving eight simulated subnets, HTTP submissions and result
inspection; it does not measure the throughput of IC server hardware. The four
population trials run concurrently, so their host durations are also subject
to shared-host contention. Physical disk occupancy or a faster production disk
array must not be used to rescale replica instruction or block payload limits.

Never replay a mutating tick after an ambiguous transport failure. Submit once
and poll its accepted operation result through read-only requests. The existing
Takt strict-tick helper provides this behavior.

[PocketIC's documented scope](https://github.com/dfinity/pocketic#why-pocketic)
and the [benchmark replica's execution-round path](https://github.com/dfinity/ic/blob/6a6810ea34587ce5fd4966953c31c9aa240df055/rs/state_machine_tests/src/lib.rs#L1539)
define what these results can demonstrate. Live XNet latency and sustained
network throughput remain a later mainnet validation step.
