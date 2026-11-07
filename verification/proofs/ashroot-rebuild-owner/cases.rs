use super::*;
#[kani::proof]#[kani::unwind(4)]
fn actual_recode_reindex_owned_carrier_join(){let value:u8=kani::any();let parent:bool=kani::any();assert!(joined_recode(value,parent),"REBUILD_OWNER_COMPLETE_SOURCE_RETIREMENT");kani::cover!(value==255&&!parent,"REBUILD_OWNER_REJECTED_FOREIGN_RETAINS_OWNED_TARGET");}
#[kani::proof]#[kani::unwind(4)]
fn negative_recode_keeps_retired_source_alive(){assert!(!joined_recode(255,true),"NEGATIVE_REBUILD_OWNER_SOURCE_SURVIVES_COMPLETE_RECODE");}
