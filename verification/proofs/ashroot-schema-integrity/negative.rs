use super::*;
#[kani::proof] #[kani::unwind(4)]
fn negative_nonhead_dispatch_is_empty() {
 let row=Row{score:Some(251),country:Some(2),organization:None,valid:true};let mut ctx=context();
 let state=rebuild([None,None,Some(row)],&mut ctx,Limits{rows:3,edges:6,bytes:0}).unwrap();
 let mut all=Handles{tables:[[false;N];3]};all.tables[2][2]=true;
 let mut budget=ValidationBudget{rows:0,edges:0,limits:Limits{rows:3,edges:6,bytes:0}};
 assert!(validate_table(&state,&all,&Read,&mut ctx,&mut budget)==Ok(()),"NEGATIVE_FIXTURE_COMPLETE_TARGET_VALIDATED");
 let mut edges=Edges::new();let result=Head::incoming(&state,&Read,RowId{table:2,key:2},&mut|edge|edges.push(edge));
 assert!(result==Ok(()),"NEGATIVE_FIXTURE_ACTUAL_DISPATCH_SUCCEEDED");
 assert!(edges.count==0,"NEGATIVE_NONHEAD_REVERSE_EDGE_OMITTED");
}
