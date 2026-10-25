//! Independent native qualification of the experimental Candid fork with the
//! `value` feature enabled in addition to its default features.

#[cfg(test)]
mod tests {
    use candid::types::value::{IDLField, VariantValue};
    use candid::types::{Field, Label, Type, TypeEnv, TypeInner};
    use candid::{CandidType, Deserialize, IDLArgs, IDLValue};
    use std::collections::BTreeMap;

    #[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
    enum Event {
        #[serde(rename = "x")]
        Unit,
        #[serde(rename = "y")]
        Struct { a: u64, b: String },
        #[serde(rename = "z")]
        Newtype(String),
    }

    fn one(value: IDLValue) -> IDLArgs {
        IDLArgs::new(&[value])
    }

    fn variant_field(args: &IDLArgs) -> &IDLField {
        match args.args.as_slice() {
            [IDLValue::Variant(VariantValue(field, _))] => field,
            _ => panic!("expected one variant argument"),
        }
    }

    fn assert_named(label: &Label, expected: &str) {
        match label {
            Label::Named(name) => assert_eq!(name, expected),
            _ => panic!("expected the spelling {expected:?}, got {label:?}"),
        }
    }

    fn assert_numeric(label: &Label, expected: u32) {
        assert!(matches!(label, Label::Id(id) if *id == expected));
    }

    #[test]
    fn dynamic_named_variants_preserve_all_accessors_and_expected_spelling() {
        let cases = [
            (Event::Unit, "x", IDLValue::Null),
            (
                Event::Struct {
                    a: 42,
                    b: "payload".to_owned(),
                },
                "y",
                IDLValue::Record(vec![
                    IDLField {
                        id: Label::Named("a".to_owned()),
                        val: IDLValue::Nat64(42),
                    },
                    IDLField {
                        id: Label::Named("b".to_owned()),
                        val: IDLValue::Text("payload".to_owned()),
                    },
                ]),
            ),
            (
                Event::Newtype("payload".to_owned()),
                "z",
                IDLValue::Text("payload".to_owned()),
            ),
        ];
        for (value, name, payload) in cases {
            let wire = candid::encode_one(&value).unwrap();
            assert_eq!(candid::decode_one::<Event>(&wire).unwrap(), value);
            let expected_type = Event::ty();
            let typed =
                IDLArgs::from_bytes_with_types(&wire, &TypeEnv::new(), &[expected_type.clone()])
                    .unwrap();
            let field = variant_field(&typed);
            assert_named(&field.id, name);
            assert!(field.val == payload);
            if let IDLValue::Record(fields) = &field.val {
                assert_named(&fields[0].id, "a");
                assert_named(&fields[1].id, "b");
            }
            assert_eq!(
                typed
                    .to_bytes_with_types(&TypeEnv::new(), &[expected_type])
                    .unwrap(),
                wire
            );

            let untyped = IDLArgs::from_bytes(&wire).unwrap();
            let field = variant_field(&untyped);
            assert_numeric(&field.id, candid::idl_hash(name));
            if let IDLValue::Record(fields) = &field.val {
                assert_numeric(&fields[0].id, candid::idl_hash("a"));
                assert_numeric(&fields[1].id, candid::idl_hash("b"));
            }
            // An untyped value keeps only its selected variant in the schema,
            // so compare the recovered typed value rather than full headers.
            let roundtrip = untyped.to_bytes().unwrap();
            assert_eq!(candid::decode_one::<Event>(&roundtrip).unwrap(), value);
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    struct NumericVariant(u64);

    impl CandidType for NumericVariant {
        fn _ty() -> Type {
            TypeInner::Variant(vec![Field {
                id: Label::Id(7).into(),
                ty: u64::ty(),
            }])
            .into()
        }

        fn idl_serialize<S: candid::types::Serializer>(
            &self,
            serializer: S,
        ) -> Result<(), S::Error> {
            let mut variant = serializer.serialize_variant(0)?;
            candid::types::Compound::serialize_element(&mut variant, &self.0)
        }
    }

    impl<'de> Deserialize<'de> for NumericVariant {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct Identifier;
            impl<'de> serde::de::DeserializeSeed<'de> for Identifier {
                type Value = String;
                fn deserialize<D: serde::Deserializer<'de>>(
                    self,
                    deserializer: D,
                ) -> Result<Self::Value, D::Error> {
                    deserializer.deserialize_identifier(self)
                }
            }
            impl<'de> serde::de::Visitor<'de> for Identifier {
                type Value = String;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("a textual variant identifier")
                }
                fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                    Ok(value.to_owned())
                }
            }
            struct VariantVisitor;
            impl<'de> serde::de::Visitor<'de> for VariantVisitor {
                type Value = NumericVariant;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("variant { 7 : nat64 }")
                }
                fn visit_enum<A: serde::de::EnumAccess<'de>>(
                    self,
                    data: A,
                ) -> Result<Self::Value, A::Error> {
                    let (identifier, variant) = data.variant_seed(Identifier)?;
                    if identifier != "7" {
                        return Err(serde::de::Error::custom("expected numeric variant label 7"));
                    }
                    serde::de::VariantAccess::newtype_variant::<u64>(variant).map(NumericVariant)
                }
            }
            deserializer.deserialize_enum("NumericVariant", &["7"], VariantVisitor)
        }
    }

    #[test]
    fn dynamic_numeric_variants_keep_numeric_labels_and_typed_text_dispatch() {
        let mut golden = b"DIDL\x01\x6b\x01\x07\x78\x01\x00\x00".to_vec();
        golden.extend_from_slice(&42u64.to_le_bytes());
        assert_eq!(candid::encode_one(NumericVariant(42)).unwrap(), golden);
        assert_eq!(
            candid::decode_one::<NumericVariant>(&golden).unwrap(),
            NumericVariant(42)
        );
        for args in [
            IDLArgs::from_bytes(&golden).unwrap(),
            IDLArgs::from_bytes_with_types(&golden, &TypeEnv::new(), &[NumericVariant::ty()])
                .unwrap(),
        ] {
            let field = variant_field(&args);
            assert_numeric(&field.id, 7);
            assert!(field.val == IDLValue::Nat64(42));
            assert_eq!(args.to_bytes().unwrap(), golden);
        }
    }

    fn record_type(label: Label) -> Type {
        TypeInner::Record(vec![Field {
            id: label.into(),
            ty: TypeInner::Nat64.into(),
        }])
        .into()
    }

    #[test]
    fn cloned_schema_labels_preserve_spelling_across_hash_collisions() {
        let names = ["vhGgqdd", "dtBiRiM"];
        assert_eq!(candid::idl_hash(names[0]), 3_856_696_191);
        assert_eq!(candid::idl_hash(names[0]), candid::idl_hash(names[1]));
        let values = one(IDLValue::Record(vec![IDLField {
            id: Label::Named(names[0].to_owned()),
            val: IDLValue::Nat64(42),
        }]));
        let wire = values.to_bytes().unwrap();
        let original = record_type(Label::Named(names[0].to_owned()));
        let colliding = record_type(Label::Named(names[1].to_owned()));
        for (ty, name) in [
            (original.clone(), names[0]),
            (colliding.clone(), names[1]),
            (original, names[0]),
            (colliding, names[1]),
        ] {
            let decoded =
                IDLArgs::from_bytes_with_types(&wire, &TypeEnv::new(), &[ty.clone()]).unwrap();
            let [IDLValue::Record(fields)] = decoded.args.as_slice() else {
                panic!("expected one record");
            };
            assert_named(&fields[0].id, name);
            assert!(fields[0].val == IDLValue::Nat64(42));
            assert_eq!(
                decoded.to_bytes_with_types(&TypeEnv::new(), &[ty]).unwrap(),
                wire
            );
        }

        let tuple_wire = candid::encode_one((42u64,)).unwrap();
        let named_zero = record_type(Label::Named(String::new()));
        let named =
            IDLArgs::from_bytes_with_types(&tuple_wire, &TypeEnv::new(), &[named_zero]).unwrap();
        let [IDLValue::Record(fields)] = named.args.as_slice() else {
            panic!("expected one record");
        };
        assert_named(&fields[0].id, "");
        let numeric = IDLArgs::from_bytes(&named.to_bytes().unwrap()).unwrap();
        let [IDLValue::Record(fields)] = numeric.args.as_slice() else {
            panic!("expected one record");
        };
        assert_numeric(&fields[0].id, 0);
    }

    #[test]
    fn dynamic_type_aliases_resolve_primitive_and_recursive_types() {
        let mut env = TypeEnv::new();
        env.0.insert("Number".to_owned(), TypeInner::Nat64.into());
        env.0.insert(
            "Alias".to_owned(),
            TypeInner::Var("Number".to_owned()).into(),
        );
        let alias: Type = TypeInner::Var("Alias".to_owned()).into();
        let scalar = one(IDLValue::Nat64(42));
        let alias_wire = scalar.to_bytes_with_types(&env, &[alias.clone()]).unwrap();
        assert_eq!(alias_wire, candid::encode_one(42u64).unwrap());
        assert!(IDLArgs::from_bytes_with_types(&alias_wire, &env, &[alias]).unwrap() == scalar);

        let node: Type = TypeInner::Var("Node".to_owned()).into();
        env.0.insert(
            "Node".to_owned(),
            TypeInner::Record(vec![
                Field {
                    id: Label::Named("a".to_owned()).into(),
                    ty: TypeInner::Var("Alias".to_owned()).into(),
                },
                Field {
                    id: Label::Named("b".to_owned()).into(),
                    ty: TypeInner::Opt(node.clone()).into(),
                },
            ])
            .into(),
        );
        let child = IDLValue::Record(vec![
            IDLField {
                id: Label::Named("a".to_owned()),
                val: IDLValue::Nat64(2),
            },
            IDLField {
                id: Label::Named("b".to_owned()),
                val: IDLValue::None,
            },
        ]);
        let tree = one(IDLValue::Record(vec![
            IDLField {
                id: Label::Named("a".to_owned()),
                val: IDLValue::Nat64(1),
            },
            IDLField {
                id: Label::Named("b".to_owned()),
                val: IDLValue::Opt(Box::new(child)),
            },
        ]));
        let wire = tree.to_bytes_with_types(&env, &[node.clone()]).unwrap();
        let decoded = IDLArgs::from_bytes_with_types(&wire, &env, &[node.clone()]).unwrap();
        assert!(decoded == tree);
        assert_eq!(decoded.to_bytes_with_types(&env, &[node]).unwrap(), wire);
        assert!(
            scalar
                .to_bytes_with_types(&env, &[TypeInner::Var("Missing".to_owned()).into()])
                .is_err()
        );
    }

    #[test]
    fn dynamic_nested_maps_roundtrip_and_reject_short_or_invalid_payloads() {
        let value = BTreeMap::from([
            ("empty".to_owned(), BTreeMap::<u32, String>::new()),
            (
                "populated".to_owned(),
                BTreeMap::from([(1u32, "one".to_owned()), (2, "two".to_owned())]),
            ),
        ]);
        let wire = candid::encode_args((value.clone(), 123u64)).unwrap();
        let types = [BTreeMap::<String, BTreeMap<u32, String>>::ty(), u64::ty()];
        let args = IDLArgs::from_bytes_with_types(&wire, &TypeEnv::new(), &types).unwrap();
        assert_eq!(
            args.to_bytes_with_types(&TypeEnv::new(), &types).unwrap(),
            wire
        );
        let untyped = IDLArgs::from_bytes(&wire).unwrap();
        // Preserve the original schema when the first inner vector is empty:
        // upstream's unannotated value inference only inspects its first item.
        let roundtrip = untyped
            .to_bytes_with_types(&TypeEnv::new(), &types)
            .unwrap();
        assert_eq!(roundtrip, wire);
        let decoded: (BTreeMap<String, BTreeMap<u32, String>>, u64) =
            candid::decode_args(&roundtrip).unwrap();
        assert_eq!(decoded, (value, 123));

        let named = candid::encode_one(Event::Newtype("payload".to_owned())).unwrap();
        for end in 0..named.len() {
            assert!(
                IDLArgs::from_bytes(&named[..end]).is_err(),
                "prefix length {end}"
            );
            assert!(candid::decode_one::<Event>(&named[..end]).is_err());
        }
        let mut invalid_utf8 = named.clone();
        *invalid_utf8.last_mut().unwrap() = 0xff;
        assert!(IDLArgs::from_bytes(&invalid_utf8).is_err());
        let mut trailing = named;
        trailing.push(0);
        assert!(IDLArgs::from_bytes(&trailing).is_err());

        let mut numeric = candid::encode_one(NumericVariant(42)).unwrap();
        numeric[11] = 1; // The sole declared variant has index zero.
        assert!(IDLArgs::from_bytes(&numeric).is_err());
        let mut boolean = candid::encode_one(true).unwrap();
        *boolean.last_mut().unwrap() = 2;
        assert!(IDLArgs::from_bytes(&boolean).is_err());
    }

    #[derive(Debug, PartialEq, Eq, CandidType)]
    struct PrimitivePrefix<const FAIL: bool>(Vec<u32>);

    impl<'de, const FAIL: bool> Deserialize<'de> for PrimitivePrefix<FAIL> {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct PrefixVisitor<const FAIL: bool>;
            impl<'de, const FAIL: bool> serde::de::Visitor<'de> for PrefixVisitor<FAIL> {
                type Value = PrimitivePrefix<FAIL>;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("at least one u32")
                }
                fn visit_seq<A: serde::de::SeqAccess<'de>>(
                    self,
                    mut sequence: A,
                ) -> Result<Self::Value, A::Error> {
                    let first = sequence
                        .next_element::<u32>()?
                        .ok_or_else(|| serde::de::Error::invalid_length(0, &self))?;
                    if FAIL {
                        Err(serde::de::Error::custom("rejected after one element"))
                    } else {
                        Ok(PrimitivePrefix(vec![first]))
                    }
                }
            }
            deserializer.deserialize_seq(PrefixVisitor::<FAIL>)
        }
    }

    #[test]
    fn primitive_vector_partial_visitors_leave_the_unread_tail() {
        let wire = candid::encode_one(vec![10u32, 20, 30]).unwrap();
        let mut de = candid::de::IDLDeserialize::new(&wire).unwrap();
        assert_eq!(
            de.get_value::<PrimitivePrefix<false>>().unwrap(),
            PrimitivePrefix(vec![10])
        );
        assert!(de.done().is_err());
        let mut de = candid::de::IDLDeserialize::new(&wire).unwrap();
        let error = de.get_value::<PrimitivePrefix<true>>().unwrap_err();
        assert!(format!("{error:?}").contains("rejected after one element"));
        assert!(de.done().is_err());
    }
}
