use super::*;
fn transition<const WRITE: bool, const SELF: bool>() {
    let (before,parents) = initial::<SELF>();
    let id: u8 = kani::any(); kani::assume((id as usize) < N);
    let input: Row = kani::any();
    let make_error: bool = kani::any();
    let mode: WriteMode = kani::any();
    let db = Database::<WRITE,SELF> { handles: Handles { state:RefCell::new(before),parents,fault:Fault::None } };
    let mut gate = RootData { poisoned:false };
    let mut ctx = context(Fault::None);
    let result = db.mutate_locked(&Scope(PhantomData),id,mode,false,|_|if make_error {Err(Error::Limit)} else {Ok(input)},&mut gate,&mut ctx);
    let after = *db.handles.state.borrow();
    assert!(!gate.poisoned, "SCALAR_NORMAL_RETURN_HEALTHY");
    if let Ok(outcome) = result {
        assert!(coherent::<SELF>(&after,parents), "SCALAR_PRIMARY_INDEX_UNIQUE_FOREIGN_CORRESPONDENCE");
        assert!(after.rows[id as usize] == Some(input), "SCALAR_EXACT_PRIMARY_INSTALL");
        assert!(outcome == if before.rows[id as usize].is_some() {PutOutcome::Replaced} else {PutOutcome::Inserted}, "SCALAR_EXACT_OUTCOME");
        for other in 0..N {
            if other != id as usize { assert!(after.rows[other] == before.rows[other], "SCALAR_NEIGHBOR_PRIMARY_FRAME"); }
        }
    } else {
        assert!(after == before, "SCALAR_PREFLIGHT_REJECTION_UNCHANGED");
    }
    kani::cover!(result == Ok(PutOutcome::Inserted), "INSERT_REACHABLE");
    kani::cover!(result == Ok(PutOutcome::Replaced), "REPLACE_REACHABLE");
    kani::cover!(result == Err(Error::DuplicatePrimary), "DUPLICATE_PRIMARY_REACHABLE");
    kani::cover!(result == Err(Error::MissingRow), "MISSING_PRIMARY_REACHABLE");
    kani::cover!(result == Err(Error::Unique {index:0}), "UNIQUE_REJECTION_REACHABLE");
    kani::cover!(result == Err(Error::MissingParent {table:TargetPosition::<SELF>::INDEX}), "FOREIGN_REJECTION_REACHABLE");
    kani::cover!(result == Err(Error::InvalidKey), "ROW_VALIDATION_REACHABLE");
    kani::cover!(result == Err(Error::Limit), "FACTORY_REJECTION_REACHABLE");
}
#[kani::proof] #[kani::unwind(4)]
fn prepare_in_write() { transition::<true,false>(); }
#[kani::proof] #[kani::unwind(4)]
fn prepare_before_write() { transition::<false,false>(); }
#[kani::proof] #[kani::unwind(4)]
fn self_foreign_preflight() { transition::<true,true>(); }
#[kani::proof] #[kani::unwind(4)]
fn self_foreign_read_backend() { transition::<false,true>(); }

fn rejection<const WRITE:bool,const SELF:bool>() {
    let (before,parents)=initial::<SELF>();let id:u8=kani::any();kani::assume((id as usize)<N);
    let input:Row=kani::any();
    let fault=if kani::any::<bool>() {Fault::ParentRead} else if WRITE && !SELF {Fault::OpenWrite} else {Fault::OpenRead};
    let db=Database::<WRITE,SELF> {handles:Handles {state:RefCell::new(before),parents,fault}};
    let mut gate=RootData {poisoned:false};let mut ctx=context(fault);
    let result=db.mutate_locked(&Scope(PhantomData),id,WriteMode::Upsert,false,|_|Ok(input),&mut gate,&mut ctx);
    let after=*db.handles.state.borrow();
    assert!(!gate.poisoned, "LOWER_REFUSAL_NORMAL_RETURN_HEALTHY");
    if result.is_err() {assert!(after == before, "LOWER_REFUSAL_PRESERVES_LOGICAL_STATE");}
    else {assert!(coherent::<SELF>(&after,parents), "LOWER_REFUSAL_SUCCESS_STILL_COHERENT");}
    kani::cover!(result == Err(Error::Resource), "LOWER_REFUSAL_REACHABLE");
}
#[kani::proof] #[kani::unwind(4)]
fn lower_refusal_write() {rejection::<true,false>();}
#[kani::proof] #[kani::unwind(4)]
fn lower_refusal_read() {rejection::<false,false>();}
#[kani::proof] #[kani::unwind(4)]
fn lower_refusal_self() {rejection::<true,true>();}

#[kani::proof] #[kani::unwind(4)]
fn self_insert_skips_missing_old_parent() {
    let empty = State { rows:[None;N],indexes:(Ordered {entries:[None;N]},(Ordered {entries:[None;N]},())) };
    let db = Database::<true,true> { handles:Handles {state:RefCell::new(empty),parents:[false;N],fault:Fault::ParentRead} };
    let mut gate=RootData {poisoned:false};let mut ctx=context(Fault::ParentRead);
    let input=Row {score:Some(77),parent:Some(1),valid:true};
    let result=db.mutate_locked(&Scope(PhantomData),1,WriteMode::Insert,false,|_|Ok(input),&mut gate,&mut ctx);
    assert!(result == Ok(PutOutcome::Inserted), "SELF_INSERT_ACCEPTED_BEFORE_PARENT_EXISTS");
    assert!(ctx.parent_reads == 0, "SELF_INSERT_LOOKUP_BYPASSED");
    assert!(coherent::<true>(&db.handles.state.borrow(),[false;N]), "SELF_INSERT_COHERENT");
    kani::cover!(result.is_ok(), "SELF_INSERT_REACHABLE");
}
