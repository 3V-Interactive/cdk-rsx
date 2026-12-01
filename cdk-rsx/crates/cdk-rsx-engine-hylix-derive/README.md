# Hylix codec derives

`cdk-rsx-engine-hylix-derive`

Derives fixed positional `Codec` implementations and explicit stable ownership recipes for Hylix records. Field and enum declaration order belong to the owner’s versioned schema; this does not infer compatibility from Rust padding. Applications normally use the derives reexported by [Hylix](../cdk-rsx-engine-hylix/README.md).

Implementation and crate-local tests live in this package. Shared development
and qualification guidance starts at the [SDK documentation](../../../docs/README.md).

## License

This crate is available under the [ICP3V License](../../LICENSE-ICP3V.md).
