# cdk-rsx-common

Shared RRT errors and logical payload-size bounds. Errors distinguish rejected
business input from storage/runtime invariant failures; persistent mutation
failures trap through the canister boundary so IC rollback restores the message.
`PayloadSize` implementations are pure, truthful and independent of encoding or
other reducers' memory.
