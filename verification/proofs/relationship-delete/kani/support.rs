// A complete finite observation seam: two live rows share a primary byte but
// belong to distinct tables. Reverse entries are explicit and immutable.
struct Snapshot {key:u8,links:[Option<Dependent<u8>>;3],reads:std::cell::Cell<u8>,fail:bool}
impl Graph<u8> for Snapshot {
 fn exists(&self,row:RowId<u8>)->Result<bool>{self.reads.set(self.reads.get()+1);if self.fail{return Err(Error::Resource)}Ok(row.key==self.key&&row.table<2)}
 fn incoming(&self,row:RowId<u8>,mut visit:impl FnMut(Dependent<u8>)->Result<()>)->Result<()>{if row.table==0&&row.key==self.key{for edge in self.links.iter().flatten(){visit(*edge)?;}}Ok(())}
}
fn id(table:usize,key:u8)->RowId<u8>{RowId{table,key}}
fn initial(key:u8,two:bool)->StepState {
 let root=id(0,key);let survivor=id(1,key);
 let mut state=StepState{rows:vec![root],visited:BTreeSet::new(),null_rows:BTreeSet::new(),nullifies:BTreeSet::new(),affected:2,bytes:2*core::mem::size_of::<RowId<u8>>()+2*core::mem::size_of::<Nullify<u8>>()+core::mem::size_of::<RowId<u8>>(),edges:if two{2}else{1},refusal:None};
 state.visited.insert(root);state.null_rows.insert(survivor);state.nullifies.insert(Nullify{row:survivor,index:0});
 if two{state.nullifies.insert(Nullify{row:survivor,index:1});state.bytes+=2*core::mem::size_of::<Nullify<u8>>();}
 state
}
fn ample()->Limits{Limits{rows:4,edges:8,bytes:1024}}
