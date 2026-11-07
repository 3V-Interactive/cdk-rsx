// Discharge these concrete logical identity premises from ordinary u8 views
// and the explicit source-field models; no Rust comparator body is assumed proved.
#[ensures(stdlib::model_injective::<u8>())]
#[ensures(stdlib::model_injective::<RowId<u8>>())]
#[ensures(stdlib::model_injective::<Nullify<u8>>())]
pub fn concrete_u8_model_injection(){}

// Constructive actual-container consumer, separate from arbitrary graph closure.
#[requires(3*creusot_std::std::mem::size_of_logic::<RowId<u8>>() + 4*creusot_std::std::mem::size_of_logic::<Nullify<u8>>() <= usize::MAX@)]
#[ensures(result.2 == Ok(()))]
#[ensures(invariant(result.0,result.1))]
#[ensures(result.0.affected == 2usize)]
#[ensures(stdlib::contents(result.0.null_rows).len() == 1)]
#[ensures(stdlib::contents(result.0.nullifies).len() == 2)]
#[ensures(result.0.bytes@ == 3*creusot_std::std::mem::size_of_logic::<RowId<u8>>() + 4*creusot_std::std::mem::size_of_logic::<Nullify<u8>>())]
pub fn construct_two_fields(key:u8)->(NullState<u8>,BTreeSet<RowId<u8>>,Result<()>) {
 concrete_u8_model_injection();
 let mut visited=BTreeSet::new();visited.insert(RowId{table:0,key});
 let mut state=NullState{null_rows:BTreeSet::new(),nullifies:BTreeSet::new(),affected:1,bytes:2*core::mem::size_of::<RowId<u8>>()};
 let limits=Limits{rows:2,edges:usize::MAX,bytes:usize::MAX};
 let row=RowId{table:1,key};
 if let Err(error)=null_step_checked(Dependent{row,index:0,rule:DeleteRule::SetNull},&mut state,&visited,limits){return(state,visited,Err(error))}
 let result=null_step_checked(Dependent{row,index:1,rule:DeleteRule::SetNull},&mut state,&visited,limits);
 (state,visited,result)
}
