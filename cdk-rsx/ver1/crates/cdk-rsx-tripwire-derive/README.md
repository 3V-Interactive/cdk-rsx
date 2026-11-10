# cdk-rsx-tripwire-derive

Host proc macros for the [Tripwire runtime](../cdk-rsx-tripwire/). Applications
use its reexported `message` attribute or `cdk_rsx::tripwire::message`. Layout,
field bounds and payload boundaries are compiled; generated accessors do not use
a runtime field registry. Schema identity is native build/client metadata only,
never a transmitted prefix. See the [guide](../cdk-rsx-tripwire/docs/guide.md).
