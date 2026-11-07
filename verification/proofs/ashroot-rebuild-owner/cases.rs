use super::*;
#[kani::proof]#[kani::unwind(4)]
fn actual_rebuild_owned_carrier_join(){let value:u8=kani::any();let parent:bool=kani::any();let outside:u8=kani::any();assert!(joined_rebuild(value,parent,outside),"REBUILD_OWNER_COMPLETE_DISPLACED_RETIREMENT");kani::cover!(value==255&&!parent&&outside==0,"REBUILD_OWNER_REJECTED_FOREIGN_RETAINS_OWNED_TARGET");}
#[kani::proof]#[kani::unwind(4)]
fn negative_rebuild_keeps_displaced_owner_alive(){assert!(!joined_rebuild(255,true,73),"NEGATIVE_REBUILD_OWNER_DISPLACED_SURVIVES_HANDOFF");}
