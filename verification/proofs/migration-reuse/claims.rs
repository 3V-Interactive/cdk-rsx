// Assertions live in this authored include so Kani source identity is stable.
pub fn mapper_reuses_finished_source(ok:bool) { assert!(ok, "REUSE_PREFIX_MAPPER_USES_THE_RETIRED_SOURCE_SLOT"); }
pub fn cursor_is_exact_runtime_prefix(ok:bool) { assert!(ok, "REUSE_PREFIX_EXACT_BUILDER_AND_SOURCE_CURSOR_POSITION"); }
pub fn root_keeps_unread_child(ok:bool) { assert!(ok, "REUSE_PREFIX_ROOT_RETAINS_THE_UNREAD_RIGHT_CHILD"); }
pub fn separator_is_exact(ok:bool) { assert!(ok, "REUSE_PREFIX_PARENT_SEPARATOR_VALUE_AND_OWNER_ID"); }
pub fn child_sequence_is_exact(ok:bool) { assert!(ok, "REUSE_PREFIX_FIRST_CHILD_SEQUENCE_AND_CONVERTED_FIELDS"); }
pub fn source_partition_is_exact(ok:bool) { assert!(ok, "REUSE_PREFIX_ONLY_FINISHED_SOURCE_LEAF_RETIRES"); }
pub fn conversion_partition_is_exact(ok:bool) { assert!(ok, "REUSE_PREFIX_EXACT_CONVERSION_AND_REMOVED_FIELD_PARTITION"); }
pub fn exterior_frame_preserved(ok:bool) { assert!(ok, "REUSE_PREFIX_PENDING_AND_EXTERIOR_RESOURCES_SURVIVE"); }
pub fn drain_separator(ok:bool) { assert!(ok, "REUSE_DRAIN_EXACT_SEPARATOR_AND_BOTH_OWNER_IDS"); }
pub fn drain_read_partition(ok:bool) { assert!(ok, "REUSE_DRAIN_READS_ONLY_SEPARATOR_WITH_RIGHT_LEAF_STILL_PENDING"); }
