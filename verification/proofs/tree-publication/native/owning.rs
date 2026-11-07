// Complement the unchanged SDK removal tests with capacity-three owning rows
// whose Shared encodings are equal but whose retained edges are distinct.
#[test]
fn wide_capacity_three_equal_shared_images_preserve_each_edge() {
    const ROWS:u64=97;
    type Value=(u64,Shared<Blob>,[u8;1536]);
    assert_eq!(4056/(<String as cdk_rsx_engine_hylix::Codec>::SIZE+<Value as cdk_rsx_engine_hylix::Codec>::SIZE+16),2);
    let mut storage=Counted::fresh();
    let mut map=Map::<String,Value>::new();
    let mut expected=BTreeMap::new();
    let anchor=using(&mut storage,||Ok(Shared::new(Blob::from_slice(b"one payload, many retained edges")))).unwrap();
    using(&mut storage,||{
        for key in (0..ROWS).map(|n|n*53%ROWS) {
            let text=name(key);
            assert!(map.insert(String::from_str(&text),(key,anchor.share(),[0x73;1536])).is_none());
            expected.insert(text,key);
            assert_eq!(anchor.strong_count(),expected.len() as u64+1);
        }
        Ok(())
    }).unwrap();
    map=decode(&encode(&map)).unwrap();storage.snapshot();
    for turn in 0..ROWS {
        using(&mut storage,||{
            let at=match turn%3 {0=>0,1=>expected.len()-1,_=>expected.len()/2};
            let (text,key)=expected.iter().nth(at).map(|(s,&k)|(s.clone(),k)).unwrap();
            let (saved,row)=map.remove_entry(text.as_str()).unwrap();
            expected.remove(&text);
            assert_eq!(saved.to_transient(),text);
            assert_eq!(row.0,key);assert_eq!(row.2,[0x73;1536]);
            assert_eq!(encode(&row.1),encode(&anchor));
            assert_eq!(anchor.strong_count(),expected.len() as u64+2);
            hylix::retire(saved);hylix::retire(row);
            assert_eq!(anchor.strong_count(),expected.len() as u64+1);
            assert_eq!(map.len(),expected.len());
            for ((saved,row),(text,&key)) in map.iter().zip(&expected) {
                assert_eq!(saved.to_transient(),*text);assert_eq!(row.0,key);
                assert_eq!(encode(&row.1),encode(&anchor));
            }
            Ok(())
        }).unwrap();
        if turn%11==0 {map=decode(&encode(&map)).unwrap();storage.snapshot();}
    }
    using(&mut storage,||{assert!(map.is_empty());hylix::retire(map);hylix::retire(anchor);Ok(())}).unwrap();
    storage.assert_empty();
}

#[test]
fn zero_value_owning_keys_split_rebalance_and_retire() {
    assert_eq!(<() as cdk_rsx_engine_hylix::Codec>::SIZE,0);
    let mut storage=Counted::fresh();let mut set=Map::<String,()>::new();
    let mut expected=std::collections::BTreeSet::new();
    using(&mut storage,||{
        for key in (0..193u64).map(|n|n*71%193) {let text=name(key);assert!(set.insert(String::from_str(&text),()).is_none());expected.insert(text);}
        Ok(())
    }).unwrap();
    set=decode(&encode(&set)).unwrap();storage.snapshot();
    let mut turn=0;
    while !expected.is_empty() {
        using(&mut storage,||{
            let text=if turn%2==0 {expected.first().unwrap().clone()}else{expected.last().unwrap().clone()};
            assert!(set.remove(text.as_str()).is_some());assert!(expected.remove(&text));
            assert_eq!(set.len(),expected.len());
            assert_eq!(set.iter().map(|(s,_)|s.to_transient()).collect::<std::vec::Vec<_>>(),expected.iter().cloned().collect::<std::vec::Vec<_>>());
            Ok(())
        }).unwrap();turn+=1;
    }
    using(&mut storage,||{hylix::retire(set);Ok(())}).unwrap();storage.assert_empty();
}
