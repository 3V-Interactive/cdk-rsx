use cdk_rsx_wire::{
    DEFAULT_LIMITS, Nat, Registry, Schema, WireType,
    evolve::{Fixed, decode_payload, encode_payload, schema_for},
    typescript::validate_payload_schema,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

fn definition<'a>(registry: &'a Registry, reference: &Schema) -> &'a Schema {
    assert_eq!(reference["k"], "ref");
    &registry.types[reference["name"].as_str().unwrap()]
}

#[derive(Serialize, Deserialize, WireType, ic_wire::Wire)]
struct Shared {
    count: u8,
}

#[test]
fn each_direction_uses_its_own_representation_in_either_registration_order() {
    for evolving_first in [false, true] {
        let mut registry = Registry::default();
        let mut directions = if evolving_first {
            [
                schema_for::<Shared>(&mut registry),
                Shared::wire_type(&mut registry),
            ]
        } else {
            [
                Shared::wire_type(&mut registry),
                schema_for::<Shared>(&mut registry),
            ]
        };
        registry.deduplicate(&mut directions);
        if evolving_first {
            directions.reverse();
        }
        let [fixed, evolving] = directions;
        assert_eq!(definition(&registry, &fixed)["k"], "record");
        assert_eq!(definition(&registry, &evolving)["k"], "extension-record");
        assert_eq!(Shared::wire_type(&mut registry), fixed);
        assert_eq!(schema_for::<Shared>(&mut registry), evolving);
        assert_eq!(registry.types.len(), 2);
    }
}

#[test]
fn matching_projections_share_a_name_only_after_finalization() {
    let mut registry = Registry::default();
    let mut roots = [
        registry.define::<Nat>(Nat::wire_type),
        schema_for::<Nat>(&mut registry),
    ];
    assert_ne!(roots[0], roots[1]);
    registry.deduplicate(&mut roots);
    assert_eq!(roots[0], roots[1]);
    assert_eq!(schema_for::<Nat>(&mut registry), roots[0]);
}

#[derive(Debug, PartialEq, Serialize, Deserialize, WireType)]
struct Tree {
    #[serde(with = "serde_bytes")]
    id: [u8; 2],
    children: Vec<Tree>,
}

#[derive(Debug, PartialEq, ic_wire::Wire)]
struct Page {
    tree: Fixed<Tree>,
}

#[derive(ic_wire::Wire)]
struct Forest {
    trees: Fixed<Vec<Tree>>,
}

#[test]
fn fixed_recursive_fields_use_finite_named_references_with_exact_bounds() {
    let page = Page {
        tree: Fixed(Tree {
            id: [1, 8],
            children: vec![Tree {
                id: [2, 9],
                children: vec![],
            }],
        }),
    };
    let bytes = encode_payload(&page, DEFAULT_LIMITS).unwrap();
    assert_eq!(bytes, [2, 1, 8, 1, 2, 2, 9, 0, 0]);
    assert_eq!(
        decode_payload::<Page>(&bytes, DEFAULT_LIMITS).unwrap(),
        page
    );

    let mut registry = Registry::default();
    let mut roots = [
        Tree::wire_type(&mut registry),
        schema_for::<Page>(&mut registry),
        schema_for::<Forest>(&mut registry),
    ];
    registry.deduplicate(&mut roots);
    for root in &roots {
        validate_payload_schema(&registry.types, root).unwrap();
    }
    let page = definition(&registry, &roots[1]);
    let forest = definition(&registry, &roots[2]);
    let list = definition(&registry, &forest["fields"][0]["value"]);
    for reference in [&page["fields"][0]["value"], &list["item"]] {
        let tree = definition(&registry, reference);
        assert_eq!(tree["k"], "record");
        assert_eq!(tree["fixed"], true);
        assert_eq!(
            tree["fields"][0]["value"],
            json!({"k":"bytes","min":2,"max":2})
        );
        assert_eq!(&tree["fields"][1]["value"]["item"], reference);
    }
}

#[test]
fn projection_limits_and_alias_cycle_checks_still_apply() {
    use ic_wire::typescript::{GenerationError, SchemaLimits, SchemaRegistry, ValidatedRegistry};

    struct Deep;
    impl WireType for Deep {
        fn wire_type(_: &mut Registry) -> Schema {
            (0..130).fold(
                json!({"k":"unit"}),
                |item, _| json!({"k":"option","item":item}),
            )
        }
    }
    let limits = SchemaLimits::default();
    assert_eq!(
        ValidatedRegistry::from_type::<Fixed<Deep>>("Deep", limits).unwrap_err(),
        GenerationError::Complexity
    );

    struct Alias;
    impl WireType for Alias {
        fn wire_type(registry: &mut Registry) -> Schema {
            registry.define::<Self>(Self::wire_type)
        }
    }
    let mut registry = SchemaRegistry::new(limits).unwrap();
    registry.register::<Fixed<Alias>>("Alias").unwrap();
    assert_eq!(registry.finish().unwrap_err(), GenerationError::Schema);
}

#[derive(ic_wire::Wire)]
struct Measurements {
    scalar: Fixed<f32>,
    wide: Fixed<f64>,
    finite: ic_wire::FiniteF32,
}

#[test]
fn fixed_fields_keep_the_full_float_domain_inside_evolving_records() {
    let mut registry = Registry::default();
    let root = schema_for::<Measurements>(&mut registry);
    let fields = &definition(&registry, &root)["fields"];
    assert_eq!(
        fields[0]["value"],
        json!({"k":"float","bits":32,"allowNonFinite":true})
    );
    assert_eq!(
        fields[1]["value"],
        json!({"k":"float","bits":64,"allowNonFinite":true})
    );
    assert_eq!(fields[2]["value"], json!({"k":"float","bits":32}));
    validate_payload_schema(&registry.types, &root).unwrap();
}
