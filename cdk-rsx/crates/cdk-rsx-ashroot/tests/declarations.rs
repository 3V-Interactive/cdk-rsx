use cdk_rsx_ashroot::{Key, Text};

cdk_rsx_ashroot::record! {
    pub struct Person {
        /// Age in whole years; field documentation passes through record!.
        pub age:u32,
        #[allow(dead_code)]
        pub name:Text<32>,
        pub country:u16,
        pub score:u64,
    }
}
cdk_rsx_ashroot::table! {
    unsafe pub People {
        key:u64,row:Person,backend:cdk_rsx_ashroot::backend::Nyxus,position:cdk_rsx_ashroot::I0,
        indexes:cdk_rsx_ashroot::list![cdk_rsx_ashroot::Descending<Score>,cdk_rsx_ashroot::Unique<Name>],
        policy:Person::ASHROOT_POLICY,
    }
}
cdk_rsx_ashroot::projection! {
    pub Score for People [cdk_rsx_ashroot::I0] -> u64 {
        dependencies:[],project:|row| Ok(Some(row.score)),
    }
}
cdk_rsx_ashroot::projection! {
    pub Name for People [cdk_rsx_ashroot::I1] -> Text<32> {
        dependencies:[],project:|row| Ok(Some(row.name)),
    }
}
cdk_rsx_ashroot::database! {pub Demo {key:u64,tables:cdk_rsx_ashroot::list![People],policy:Person::ASHROOT_POLICY}}

cdk_rsx_ashroot::table! {
    unsafe pub ValidatedPeople {
        key:u64,row:Person,backend:cdk_rsx_ashroot::backend::Nyxus,position:cdk_rsx_ashroot::I0,
        indexes:cdk_rsx_ashroot::list![cdk_rsx_ashroot::Unique<ValidatedName>],
        policy:Person::ASHROOT_POLICY,
        validate:|row| {
            if row.age > 130 { Err(cdk_rsx_ashroot::Error::InvalidKey) } else { Ok(()) }
        },
    }
}
cdk_rsx_ashroot::projection! {
    pub ValidatedName for ValidatedPeople [cdk_rsx_ashroot::I0] -> Text<32> {
        dependencies:[],project:|row| Ok(Some(row.name)),
    }
}
cdk_rsx_ashroot::database! {
    pub Validated {
        key:u64,tables:[ValidatedPeople],policy:Person::ASHROOT_POLICY,
    }
}

mod root {
    use super::*;
    use cdk_rsx_ashroot::{Database, backend::Resources};
    use cdk_rsx_store::{Actor, Store};

    cdk_rsx_store::module_memory! {
        owner=crate::root,data=(),dependencies=[Person::ASHROOT_POLICY];
        pub struct Memory;
        pub struct Children { db:cdk_rsx_ashroot::Memory<Validated> }
    }

    pub fn install() -> (Actor<Memory>, Database<Validated>) {
        let actor = Store::default()
            .install(&KEY, |scope| {
                let root = scope.create(&KEY, ())?;
                root.reference().children(scope, &KEY)?.db.attach(
                    scope,
                    Database::<Validated>::create(scope, &Resources::default()).unwrap(),
                )?;
                Ok(root)
            })
            .unwrap();
        let db = actor
            .read(|scope, root| {
                let reference = root.children(scope, &KEY)?.db.reference(scope)?.unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap();
        (actor, db)
    }
}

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
    use cdk_rsx_ashroot::{Projection, TableSpec};
    let row = person();
    assert_eq!(Score::project(&row).unwrap(), Some(u64::MAX));
    assert_eq!(Name::project(&row).unwrap().unwrap().as_str(), "λ person");
    assert_ne!(Score::POLICY, Name::POLICY);
    assert_eq!(People::POLICY, Person::ASHROOT_POLICY);
    let () = const {
        <cdk_rsx_ashroot::list![People] as cdk_rsx_ashroot::__private::Tables<Demo>>::CHECK
    };
}

#[test]
fn inline_validation_preflights_real_writes_and_keeps_indexes_unchanged() {
    use cdk_rsx_ashroot::{Error, TableSpec};
    assert_ne!(ValidatedPeople::POLICY, Person::ASHROOT_POLICY);
    let (actor, db) = root::install();
    actor
        .with(|scope, _| {
            let original = person();
            db.insert::<ValidatedPeople>(scope, 1, original).unwrap();
            let mut invalid = original;
            invalid.age = 131;
            invalid.name = Text::new("replacement").unwrap();
            assert_eq!(
                db.insert::<ValidatedPeople>(scope, 2, invalid),
                Err(Error::InvalidKey)
            );
            assert_eq!(
                db.replace::<ValidatedPeople>(scope, 1, invalid),
                Err(Error::InvalidKey)
            );
            assert_eq!(
                db.with_row::<ValidatedPeople, _>(scope, 1, |row| row.copied())
                    .unwrap(),
                Some(original)
            );
            assert!(!db.contains_key::<ValidatedPeople>(scope, 2).unwrap());
            db.read::<ValidatedPeople, _>(scope, |table| {
                assert_eq!(table.len(), 1);
                assert_eq!(table.index::<ValidatedName>().first(original.name), Some(1));
                assert_eq!(table.index::<ValidatedName>().first(invalid.name), None);
                Ok(())
            })
            .unwrap();
            Ok(())
        })
        .unwrap();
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
