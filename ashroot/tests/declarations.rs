use ashroot::{Key, Text};

ashroot::record! {
    pub struct Person {
        pub age:u32,
        pub name:Text<32>,
        pub country:u16,
        pub score:u64,
    }
}
ashroot::table! {
    unsafe pub People {
        key:u64,row:Person,backend:ashroot::backend::Nyxus,position:ashroot::I0,
        indexes:ashroot::list![ashroot::Descending<Score>,ashroot::Unique<Name>],
        policy:Person::ASHROOT_POLICY,
    }
}
ashroot::projection! {
    pub Score for People [ashroot::I0] -> u64 {
        dependencies:[],project:|row| Ok(Some(row.score)),
    }
}
ashroot::projection! {
    pub Name for People [ashroot::I1] -> Text<32> {
        dependencies:[],project:|row| Ok(Some(row.name)),
    }
}
ashroot::database! {pub Demo {key:u64,tables:ashroot::list![People],policy:Person::ASHROOT_POLICY}}

fn person() -> Person {
    Person {
        age: 42,
        name: Text::new("λ person").unwrap(),
        country: 7,
        score: u64::MAX,
    }
}

#[test]
fn typed_declarations_retain_real_schema_and_projection_contracts() {
    use ashroot::{Projection, TableSpec};
    let row = person();
    assert_eq!(Score::project(&row).unwrap(), Some(u64::MAX));
    assert_eq!(Name::project(&row).unwrap().unwrap().as_str(), "λ person");
    assert_ne!(Score::POLICY, Name::POLICY);
    assert_eq!(People::POLICY, Person::ASHROOT_POLICY);
    let () = const { <ashroot::list![People] as ashroot::__private::Tables<Demo>>::CHECK };
}

#[cfg(any(feature = "hylix", feature = "minima"))]
fn expected() -> Vec<u8> {
    let row = person();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&row.age.to_le_bytes());
    let mut name = vec![0; <Text<32> as Key>::WIDTH];
    row.name.encode(&mut name);
    bytes.extend(name);
    bytes.extend_from_slice(&row.country.to_le_bytes());
    bytes.extend_from_slice(&row.score.to_le_bytes());
    bytes
}
#[cfg(feature = "hylix")]
#[test]
fn portable_record_uses_actual_hylix_codec_and_rejects_noncanonical_field() {
    use cdk_rsx_engine_hylix::Codec;
    let mut bytes = vec![0; Person::SIZE];
    person().encode(&mut bytes);
    assert_eq!(bytes, expected());
    assert_eq!(Person::decode(&bytes).unwrap(), person());
    bytes[8 + "λ person".len()] = 1;
    assert!(Person::decode(&bytes).is_err());
}
#[cfg(feature = "minima")]
#[test]
fn portable_record_has_exact_minima_fixed_bytes() {
    use cdk_rsx_engine_minima::Fixed;
    let mut bytes = vec![0; Person::WIDTH];
    person().encode(&mut bytes);
    assert_eq!(bytes, expected());
    assert_eq!(Person::decode(&bytes).unwrap(), person());
}
