// Same actual source-selected clear and checked adapters; only this last
// concrete semantic assertion is false. The positive export has no such claim.
pub fn negative_clear_count() {
    let mut parents=Vec::new();parents.push(7);
    let mut rows=Vec::new();rows.push((10,0));
    let mut map=ChildMap{owner:7,entries:Entries{rows}};
    let mut scope=Scope{cx:Context{parents,pending:Vec::new()}};
    let Ok(n)=map.clear(&mut scope,1) else {panic!("valid nonempty clear must succeed")};
    assert!(n==0);
}
