// Exclusive scalar projection. These checked adapters supply the declared
// ordered-map and detach laws; this file does not refine RefCell/BTreeMap/Store.
struct Entries {rows:Vec<(u64,u64)>}
struct Context {parents:Vec<u64>,pending:Vec<u64>}
struct Scope {cx:Context}
struct ChildMap {owner:u64,entries:Entries}
struct Detached {id:u64}
enum Error {Borrowed}
type Result<T>=std::result::Result<T,Error>;
#[ensures(result==Ok(*identity))]
#[ensures(^scope==*scope)]
fn owner(identity:&u64,scope:&mut Scope)->Result<u64> {Ok(*identity)}
impl Entries {
    #[ensures(match result {Ok(loan)=> *loan==*self && ^loan==^self,Err(_)=>false})]
    fn try_borrow_mut(&mut self)->Result<&mut Self> {Ok(self)}
    #[ensures(match result {None=>(^self).rows@==self.rows@ && self.rows@.len()==0,
        Some(pair)=>self.rows@.len()>0 && pair==self.rows@[0]
            && (^self).rows@==self.rows@.subsequence(1,self.rows@.len())})]
    fn pop_first(&mut self)->Option<(u64,u64)> {
        if self.rows.len()==0 {None} else {Some(self.rows.remove(0))}
    }
}
impl Context {
    #[requires(id@<self.parents@.len() && parent!=0u64 && self.parents@[id@]==parent)]
    #[ensures(result==Ok(Detached{id}))]
    #[ensures((^self).parents@==self.parents@.set(id@,0u64))]
    #[ensures((^self).pending@==self.pending@.push_back(id))]
    fn detach(&mut self,parent:u64,id:u64)->Result<Detached> {
        self.parents[id as usize]=0;self.pending.push(id);Ok(Detached{id})
    }
}
#[logic(open(self))]
fn listed(rows:Seq<(u64,u64)>,n:Int,id:Int)->bool {
    pearlite! {exists<i:Int> 0<=i && i<n && rows[i].1@==id}
}
#[logic(open(self))]
fn valid(map:ChildMap,scope:Scope)->bool {
    pearlite! {map.owner!=0u64
        && (forall<i:Int> 0<=i && i<map.entries.rows@.len() ==> map.entries.rows@[i].1@<scope.cx.parents@.len()
            && scope.cx.parents@[map.entries.rows@[i].1@]==map.owner
            && !scope.cx.pending@.contains(map.entries.rows@[i].1))
        && (forall<i:Int,j:Int> 0<=i && i<j && j<map.entries.rows@.len() ==>
            map.entries.rows@[i].0<map.entries.rows@[j].0 && map.entries.rows@[i].1!=map.entries.rows@[j].1)}
}
#[logic(open(self))]
fn effect(rows:Seq<(u64,u64)>,parents:Seq<u64>,pending:Seq<u64>,
    now:ChildMap,state:Scope,n:Int)->bool {
    pearlite! {0<=n && n<=rows.len()
        && now.entries.rows@.ext_eq(rows.subsequence(n,rows.len()))
        && state.cx.parents@.len()==parents.len()
        && (forall<j:Int> 0<=j && j<parents.len() ==> state.cx.parents@[j]==if listed(rows,n,j) {0u64} else {parents[j]})
        && state.cx.pending@.len()==pending.len()+n
        && (forall<j:Int> 0<=j && j<pending.len() ==> state.cx.pending@[j]==pending[j])
        && (forall<i:Int> 0<=i && i<n ==> state.cx.pending@[pending.len()+i]==rows[i].1)}
}
// Nonempty reachable input for both the semantic negative and normal exports.
pub fn two_rows_and_exterior_witness() {
    let mut parents=Vec::new();parents.push(91);parents.push(7);parents.push(7);parents.push(73);
    let mut rows=Vec::new();rows.push((10,1));rows.push((20,2));
    let mut map=ChildMap{owner:7,entries:Entries{rows}};
    let mut scope=Scope{cx:Context{parents,pending:Vec::new()}};
    let Ok(n)=map.clear(&mut scope,1) else {panic!("valid clear must succeed")};assert!(n==1);
    assert!(scope.cx.parents[3]==73 && scope.cx.pending[0]==1);
    let Ok(Some(pair))=map.take_first(&mut scope) else {panic!("remaining valid row must be returned")};assert!(pair.0==20 && pair.1.id==2);
    assert!(scope.cx.parents[3]==73 && scope.cx.pending.len()==2);
}
// Sole private success-path std Result::map_err leaf. The borrow adapter above
// proves Ok, so the stateless error-conversion closure is never invoked.
trait BorrowCarrier {}
impl<'a> BorrowCarrier for &'a mut Entries {}
trait BorrowError {}
impl BorrowError for Error {}
extern_spec! {
    impl<T:BorrowCarrier,E:BorrowError> std::result::Result<T,E> {
        #[requires(exists<loan:T> self==Ok(loan))]
        #[ensures(forall<loan:T> self==Ok(loan) ==> result==Ok(loan))]
        fn map_err<F,O:FnOnce(E)->F>(self,op:O)->std::result::Result<T,F>;
    }
}
// Corollary of the exact prefix relation: every newly detached owner appears
// once in pending, even if unrelated pre-existing pending entries repeat.
#[logic]
#[requires(valid(before,old))]
#[requires(effect(before.entries.rows@,old.cx.parents@,old.cx.pending@,after,now,n))]
#[ensures(forall<i:Int,j:Int> 0<=i && i<n && 0<=j && j<now.cx.pending@.len()
    && now.cx.pending@[j]==before.entries.rows@[i].1 ==> j==old.cx.pending@.len()+i)]
fn newly_enrolled_once(before:ChildMap,old:Scope,after:ChildMap,now:Scope,n:Int) {
    pearlite! {
        proof_assert!(forall<i:Int,j:Int> 0<=i && i<before.entries.rows@.len()
            && 0<=j && j<before.entries.rows@.len()
            && before.entries.rows@[i].1==before.entries.rows@[j].1 ==> i==j);
        proof_assert!(forall<i:Int,j:Int> 0<=i && i<n && 0<=j && j<old.cx.pending@.len()
            ==> now.cx.pending@[j]!=before.entries.rows@[i].1);
    }
}
