use super::*;
fn empty() -> State { State {rows:[None;N],indexes:(Ordered {entries:[None;N]},(Ordered {entries:[None;N]},()))} }
fn db<const WRITE: bool,const SELF: bool>(state:State,parents:[bool;N],fault:Fault)->Database<WRITE,SELF> {
    Database {handles:Handles {state:RefCell::new(state),parents,fault}}
}
#[kani::proof] #[kani::unwind(4)]
fn unique_negative() {
    let mut before=empty();before.rows[0]=Some(Row {score:Some(7),parent:None,valid:true});before.indexes.0.entries[0]=Some(7);
    let db=db::<true,false>(before,[false;N],Fault::None);let mut gate=RootData {poisoned:false};let mut ctx=context(Fault::None);
    let result=db.mutate_locked(&Scope(PhantomData),1,WriteMode::Insert,false,|_|Ok(Row {score:Some(7),parent:None,valid:true}),&mut gate,&mut ctx);
    kani::cover!(result == Err(Error::Unique {index:0}), "DUPLICATE_SCORE_REJECTED");
    assert!(result.is_ok(), "NEGATIVE_DUPLICATE_UNIQUE_ACCEPTED");
}
#[kani::proof] #[kani::unwind(4)]
fn foreign_negative() {
    let db=db::<false,false>(empty(),[false;N],Fault::None);let mut gate=RootData {poisoned:false};let mut ctx=context(Fault::None);
    let result=db.mutate_locked(&Scope(PhantomData),1,WriteMode::Insert,false,|_|Ok(Row {score:Some(7),parent:Some(2),valid:true}),&mut gate,&mut ctx);
    kani::cover!(result == Err(Error::MissingParent {table:PARENT}), "MISSING_FOREIGN_REJECTED");
    assert!(result.is_ok(), "NEGATIVE_MISSING_FOREIGN_ACCEPTED");
}
#[kani::proof] #[kani::unwind(4)]
fn installed_negative() {
    let db=db::<false,false>(empty(),[false;N],Fault::None);let mut gate=RootData {poisoned:false};let mut ctx=context(Fault::None);
    let result=db.mutate_locked(&Scope(PhantomData),1,WriteMode::Insert,false,|_|Ok(Row {score:Some(7),parent:None,valid:true}),&mut gate,&mut ctx);
    kani::cover!(result.is_ok(), "NEGATIVE_SUCCESS_INSTALLED");
    assert!(db.handles.state.borrow().rows[1].is_none(), "NEGATIVE_SUCCESS_LOSES_PRIMARY");
}
#[kani::proof] #[kani::unwind(4)]
fn self_lookup_negative() {
    let db=db::<true,true>(empty(),[false;N],Fault::ParentRead);let mut gate=RootData {poisoned:false};let mut ctx=context(Fault::ParentRead);
    let result=db.mutate_locked(&Scope(PhantomData),1,WriteMode::Insert,false,|_|Ok(Row {score:Some(7),parent:Some(1),valid:true}),&mut gate,&mut ctx);
    kani::cover!(result.is_ok(), "NEGATIVE_SELF_INSERT_INSTALLED");
    assert!(ctx.parent_reads > 0, "NEGATIVE_SELF_INSERT_READS_OLD_PARENT");
}
fn fatal<const WRITE:bool>(fault:Fault) {
    let db=db::<WRITE,false>(empty(),[false;N],fault);let mut gate=RootData {poisoned:false};let mut ctx=context(fault);
    kani::cover!(coherent::<false>(&db.handles.state.borrow(),[false;N]), "FATAL_APPROVAL_INPUT_REACHABLE");
    let _result=db.mutate_locked(&Scope(PhantomData),1,WriteMode::Insert,false,|_|Ok(Row {score:Some(7),parent:None,valid:true}),&mut gate,&mut ctx);
    assert!(false, "UNEXPECTED_RETURN_AFTER_APPROVED_FAILURE");
}
#[kani::proof] #[kani::unwind(4)]
fn fatal_install_write() {fatal::<true>(Fault::Install);}
#[kani::proof] #[kani::unwind(4)]
fn fatal_install_read() {fatal::<false>(Fault::Install);}
#[kani::proof] #[kani::unwind(4)]
fn fatal_publish_write() {fatal::<true>(Fault::Publish);}
#[kani::proof] #[kani::unwind(4)]
fn fatal_publish_read() {fatal::<false>(Fault::Publish);}
#[kani::proof] #[kani::unwind(4)]
fn fatal_open_read_path() {fatal::<false>(Fault::OpenWrite);}
