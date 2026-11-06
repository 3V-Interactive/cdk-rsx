use crate::machinery::{ContextKind, MethodContext, empty_queues};

fn context(kind: ContextKind, handles: usize) -> MethodContext {
    let mut value = match kind {
        ContextKind::Update => MethodContext::new_update(),
        ContextKind::Query => MethodContext::new_query(),
    };
    value.handles = handles;
    value
}

fn matches(value: Option<&MethodContext>, kind: ContextKind, handles: usize) -> bool {
    value.is_some_and(|value| value.kind == kind && value.handles == handles && empty_queues(value))
}

type SlotState = (Option<NonZeroU32>, Option<(ContextKind, usize, bool)>, u32);
fn slot_state(value: &MethodSlot) -> SlotState {
    (value.generation, value.context.as_ref().map(|value| (value.kind, value.handles, empty_queues(value))), value.next_free)
}

fn state(value: &MethodRegistry) -> (SlotState, Option<SlotState>, Option<SlotState>, usize, u32, usize) {
    (slot_state(&value.inline), value.overflow.first().map(slot_state), value.overflow.get(1).map(slot_state),
        value.overflow.len(), value.free_head, value.live)
}

// This is a supplied, well-formed two-live-slot state. It is deliberately not
// claimed reachable from Default within the bounded constructor histories.
fn high_generation_seed(generation: NonZeroU32, handles: usize, neighbor: usize) -> MethodRegistry {
    MethodRegistry {
        inline: MethodSlot { generation: Some(generation), context: Some(context(ContextKind::Update, handles)), next_free: 0 },
        overflow: vec![MethodSlot { generation: Some(generation), context: Some(context(ContextKind::Query, neighbor)), next_free: 2 }],
        free_head: 2,
        live: 2,
    }
}
