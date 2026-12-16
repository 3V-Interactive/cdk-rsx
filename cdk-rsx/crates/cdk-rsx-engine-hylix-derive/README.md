# Hylix codec derives

`cdk-rsx-engine-hylix-derive`

Derives fixed positional `Codec` implementations and explicit stable ownership recipes for Hylix records. Field and enum declaration order belong to the owner’s versioned schema; this does not infer compatibility from Rust padding. Applications normally use the derives reexported by [Hylix](../cdk-rsx-engine-hylix/README.md).

Recursive fields can use fixed-size collection descriptors. For example,
`Tree { children: Map<u64, Tree> }` encodes a map descriptor in each record.
The generated codec and ownership methods check the field types without
requiring the tree's trait implementation as its own prerequisite. For generic
recursive records, write the needed parameter bounds on the declaration and
refer to the record by name or `Self` in the recursive field.
[Populated tree example](../cdk-rsx-collections/tests/hylix_named.rs)

Implementation and crate-local tests live in this package. Shared development
and qualification guidance starts at the [SDK documentation](../../../docs/README.md).

## License

This crate is available under the [ICP3V License](../../LICENSE-ICP3V.md).
