# Takt progress metadata

`cdk-rsx-takt-derive`

Generates compile-time payload metadata for version-owned Takt progress enums. The enum’s layout, discriminants and payload types are unchanged. Applications use `cdk_rsx_takt::Progress` through [Takt](../cdk-rsx-takt/README.md); the [authoring guide](../cdk-rsx-takt/docs/authoring.md) explains JSON and compiler responsibilities.

Implementation and crate-local tests live in this package. Shared development
and qualification guidance starts at the [SDK documentation](../../../docs/README.md).

## License

This crate is available under the [ICP3V License](../../LICENSE-ICP3V.md).
