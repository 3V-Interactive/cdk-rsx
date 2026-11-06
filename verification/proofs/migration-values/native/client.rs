// The runner prepends an include of the complete production hylix_named.rs.
// Its three existing tests execute under the same fresh native artifact.
#[derive(cdk_rsx_engine_hylix::Codec,cdk_rsx_engine_hylix::HylixValue,OwnedRecord)]
struct MigrationOld {count:u64,child:Shared<Blob>,obsolete:Blob}
#[derive(cdk_rsx_engine_hylix::Codec,cdk_rsx_engine_hylix::HylixValue,OwnedRecord)]
struct MigrationNew {count:u64,child:Shared<Blob>,added:bool}
fn migration_populated(storage:&mut Counted,rows:u64)->(Map<u64,MigrationOld>,Queue<Shared<Blob>>) {
    let mut source=Map::new();let mut pending=Queue::new();
    using(storage,|| {
        ownership::scope(|o| {
            for key in 0..rows {
                let child=o.blob(&key.to_le_bytes()).shared();
                o.push_back(&mut pending,o.share(&child));
                let row=MigrationOld::from_owned_fields(o,MigrationOldFields {count:o.plain(key),child,obsolete:o.blob(b"obsolete field")});
                drop(o.insert(&mut source,o.plain(key),row));
            }
        });Ok(())
    }).unwrap();(source,pending)
}
fn migration_convert<'s>(o:&'s ownership::Owners,row:ownership::Owned<'s,MigrationOld>)->ownership::Owned<'s,MigrationNew> {
    let MigrationOldFields {count,child,obsolete}=MigrationOld::split_owned(row);
    drop(obsolete);
    MigrationNew::from_owned_fields(o,MigrationNewFields{count,child,added:o.plain(true)})
}
#[test]
fn migration_large_field_relation_and_every_nested_identity() {
    const ROWS:u64=2048;
    let mut storage=Counted::fresh();
    let (mut source,mut pending)=migration_populated(&mut storage,ROWS);
    let identities=using_read(&storage,||Ok(source.iter().map(|(_,r)|encode(&r.child)).collect::<std::vec::Vec<_>>())).unwrap();
    let mut target=Map::new();let mut visited=0;
    using(&mut storage,|| {
        ownership::scope(|o| {
            transform::values(o,o.take(&mut source),|row| {visited+=1;migration_convert(o,row)}).replace(&mut target);
        });Ok(())
    }).unwrap();
    assert_eq!(visited,ROWS);assert!(source.is_empty());
    using_read(&storage,|| {
        assert_eq!(target.len(),ROWS as usize);
        for (i,(key,row)) in target.iter().enumerate() {
            assert_eq!(*key,i as u64);assert_eq!(row.count,*key);assert!(row.added);
            assert_eq!(row.child.strong_count(),2);assert_eq!(encode(&row.child),identities[i]);
            assert_eq!(row.child.read().to_transient(),key.to_le_bytes());
        } Ok(())
    }).unwrap();
    assert!(!storage.counts.live.values().any(|n|*n==b"obsolete field".len() as u64));
    using(&mut storage,|| {ownership::scope(|o| {drop(o.take(&mut target));drop(o.take(&mut pending));});Ok(())}).unwrap();
    storage.assert_empty();
}

#[test]
fn migration_general_map_filters_and_last_collision_wins() {
    const ROWS:u64=65;
    let mut storage=Counted::fresh();let mut source=populated(&mut storage,ROWS);let mut target=Map::new();
    let mut expected=std::collections::BTreeMap::new();
    for key in 0..ROWS {if key%3!=0 {expected.insert(key%4,key);}}
    let mut visited=std::vec::Vec::new();
    using(&mut storage,|| {
        ownership::scope(|o| {
            transform::map(o,o.take(&mut source),|key,row| {
                let key=key.into_plain();visited.push(key);
                if key%3==0 {return None}
                Some((o.plain(key%4),row))
            }).replace(&mut target);
        });Ok(())
    }).unwrap();
    assert!(source.is_empty());assert_eq!(visited,(0..ROWS).collect::<std::vec::Vec<_>>());
    using_read(&storage,|| {
        assert_eq!(target.len(),expected.len());assert!(target.len()<ROWS as usize);
        for (key,row) in target.iter() {let original=expected[&*key];assert_eq!(row.0,original);assert_eq!(row.1.read().to_transient(),original.to_le_bytes());assert_eq!(row.1.strong_count(),1);}
        Ok(())
    }).unwrap();
    // Every filtered or displaced Shared/Blob allocation is already retired;
    // final target retirement must release each surviving allocation once.
    using(&mut storage,|| {ownership::scope(|o| {drop(o.take(&mut target));});Ok(())}).unwrap();
    storage.assert_empty();
}

#[test]
fn migration_general_map_injective_keys_preserve_all_rows() {
    const ROWS:u64=65;
    let mut storage=Counted::fresh();let mut source=populated(&mut storage,ROWS);let mut target=Map::new();
    using(&mut storage,|| {
        ownership::scope(|o| {transform::map(o,o.take(&mut source),|key,row|Some((o.plain(key.into_plain()+1000),row))).replace(&mut target);});Ok(())
    }).unwrap();
    using_read(&storage,|| {
        assert_eq!(target.len(),ROWS as usize);
        for (i,(key,row)) in target.iter().enumerate() {assert_eq!(*key,i as u64+1000);assert_eq!(row.0,i as u64);assert_eq!(row.1.strong_count(),1);}
        Ok(())
    }).unwrap();
    using(&mut storage,|| {ownership::scope(|o| {drop(o.take(&mut target));});Ok(())}).unwrap();storage.assert_empty();
}
