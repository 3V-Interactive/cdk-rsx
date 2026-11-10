# Collections authoring derives

`cdk-rsx-collections-derive` implements `OwnedRecord`, exposed through
`cdk_rsx_collections::hylix::OwnedRecord`. It generates scoped owning-field
transfers for Collections' `Owned` and `Owners` carriers. Import it through
[Collections](../cdk-rsx-collections/README.md); `Codec` and `HylixValue` belong
to [the Hylix engine](../cdk-rsx-engine-hylix/README.md) and its derive crate.
