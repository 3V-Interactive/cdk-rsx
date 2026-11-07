use super::*;
#[kani::proof] #[kani::unwind(4)]
fn negative_nonhead_dispatch_is_empty() {
 let row=Row{score:Some(251),country:Some(77),organization:None,valid:true};let mut ctx=context();
 let state=rebuild([None,None,Some(row)],&mut ctx,Limits{rows:3,edges:6,bytes:0}).unwrap();
 let mut edges=Edges::new();let result=Head::incoming(&state,&Read,RowId{table:2,key:77},&mut|edge|edges.push(edge));
 assert!(result==Ok(()),"NEGATIVE_FIXTURE_ACTUAL_DISPATCH_SUCCEEDED");
 assert!(edges.count==0,"NEGATIVE_NONHEAD_REVERSE_EDGE_OMITTED");
}
