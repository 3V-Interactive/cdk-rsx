#[logic(open)]
fn intent<K: DeepModel<DeepModelTy: OrdLogic>>(dependent:Dependent<K>)->((Int,K::DeepModelTy),Int){
 (dependent.row.deep_model(),dependent.index.deep_model())
}
#[logic(open)]
fn extra<K: DeepModel<DeepModelTy: OrdLogic>>(new_row:bool)->Int{
 2*creusot_std::std::mem::size_of_logic::<Nullify<K>>() + if new_row {creusot_std::std::mem::size_of_logic::<RowId<K>>()}else{0}
}
#[logic(open)]
fn invariant<K: DeepModel<DeepModelTy: OrdLogic>>(state:NullState<K>,visited:BTreeSet<RowId<K>>)->bool{
 pearlite! {
  state.affected@ == stdlib::contents(visited).union(stdlib::contents(state.null_rows)).len()
  && forall<edit:Nullify<K>> stdlib::contents(state.nullifies).contains(edit.deep_model()) ==> stdlib::contents(state.null_rows).contains(edit.row.deep_model())
 }
}
