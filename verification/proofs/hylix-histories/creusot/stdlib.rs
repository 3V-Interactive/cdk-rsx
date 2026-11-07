// Three private sole-Slab standard-library TCB leaves. These describe ordinary
// exclusive u64 HashMap value operations, never Arena/WorkingSet outcomes.
#[trusted]
#[ensures(forall<k:Int> !result@.contains(k))]
fn map_new()->HashMap<u64,Slab> {HashMap::new()}
#[trusted]
#[ensures(match result {Some(v)=>map@.get(key@)==Some(*v),None=>map@.get(key@)==None})]
fn map_get<'a>(map:&'a HashMap<u64,Slab>,key:&u64)->Option<&'a Slab> {map.get(key)}
#[trusted]
#[ensures((^map)@==map@.insert(key@,value))]
#[ensures(result==map@.get(key@))]
fn map_insert(map:&mut HashMap<u64,Slab>,key:u64,value:Slab)->Option<Slab> {map.insert(key,value)}
