fn entries_are(actual:&Ordered,expected:[Option<u8>;N])->bool{actual.entries[0]==expected[0]&&actual.entries[1]==expected[1]&&actual.entries[2]==expected[2]}
// These helpers observe immutable state under short natural shared RefCell
// borrows. They construct no gate, mutation authority, plan or approved delta.
fn observe_prepared(changes:&[PreparedChange],gate:&RootData,handles:&Handles){
 assert!(!gate.poisoned&&gate.healthy()==Ok(()),"actual grouped preparation completes before the existing native gate begins commit");
 assert!(changes.len()==1&&changes[0].key==1&&changes[0].indices.len()==2&&changes[0].indices[0]==0&&changes[0].indices[1]==1,"actual sorted intents form exactly one complete two-index survivor change");
 let delta=changes[0].delta;
 assert!(delta.0.old==Some(0)&&delta.0.new.is_none()&&delta.1.0.old==Some(0)&&delta.1.0.new.is_none()&&delta.1.1.0.old==Some(3)&&delta.1.1.0.new==Some(0),"actual preview prepares both nullable clears and the simultaneous unique delta");
 let state=handles.state.borrow();
 assert!(state.rows[0].is_some()&&state.rows[1].unwrap().a_set&&state.rows[1].unwrap().b_set&&entries_are(&state.indexes.1.1.0,[Some(0),Some(3),Some(1)]),"actual preflight leaves all primary rows and old unique entries unchanged");
}
fn observe_erased(gate:&RootData,handles:&Handles){
 let state=handles.state.borrow();
 assert!(gate.poisoned&&state.rows[0].is_none()&&state.rows[1].unwrap().a_set&&state.rows[1].unwrap().b_set,"actual deletion phase removes the deleted primary before surviving rows are cleared");
 assert!(entries_are(&state.indexes.1.1.0,[None,Some(3),Some(1)])&&state.indexes.0.entries[1]==Some(0)&&state.indexes.1.0.entries[1]==Some(0),"actual erase frees the deleted unique key while null-row old entries remain until remove-old");
}
fn observe_old_removed(gate:&RootData,handles:&Handles){
 let state=handles.state.borrow();
 assert!(gate.poisoned&&state.rows[1].unwrap().a_set&&state.rows[1].unwrap().b_set,"actual grouped remove-old runs while the survivor still has its old complete row");
 assert!(entries_are(&state.indexes.0,[None,None,None])&&entries_are(&state.indexes.1.0,[None,None,None])&&entries_are(&state.indexes.1.1.0,[None,None,Some(1)]),"actual remove-old removes all survivor old references and unique entry before any new entry is installed");
}
