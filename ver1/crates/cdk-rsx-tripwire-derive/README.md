# cdk-rsx-tripwire-derive

Host proc macros for the [Tripwire runtime](../cdk-rsx-tripwire/). Applications
use its reexported `message` attribute or `cdk_rsx::tripwire::message`. Layout,
field bounds and schema identity are compiled; generated accessors do not use a
runtime field registry. See the [guide](../../../docs/tripwire.md).
