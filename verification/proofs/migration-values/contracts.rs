// Independently inventoried finite embedding obligations. These establish only
// the supplied node representation; they do not assert a production allocator.
fn model_node_capacity(count:usize) {assert!(count<=3,"MODEL_NODE_CAPACITY");}
fn model_fresh_slot(valid:bool) {assert!(valid,"MODEL_FRESH_NODE_SLOT");}
fn model_unique_release(live:bool) {assert!(live,"MODEL_EXCLUSIVE_NODE_RELEASE");}
fn model_key_bound(index:usize,count:usize) {assert!(index<count,"MODEL_KEY_BOUND");}
fn model_value_bound(index:usize,count:usize) {assert!(index<count,"MODEL_VALUE_BOUND");}
fn model_child_bound(index:usize,count:usize) {assert!(index<=count,"MODEL_CHILD_BOUND");}
fn model_vector_room(valid:bool) {assert!(valid,"MODEL_VECTOR_CAPACITY_AND_EMPTY_SLOT");}
fn model_vector_index(index:usize,len:usize) {assert!(index<len,"MODEL_VECTOR_LIVE_INDEX");}
fn model_exclusive_access(available:bool) {assert!(available,"MODEL_EXCLUSIVE_SYNCHRONOUS_ACCESS");}
fn model_leaf_embedding(leaf:bool) {assert!(leaf,"MODEL_HEIGHT_ONE_CHILD_IS_LEAF");}
