//! Per-operation ready work; never saved or shared across engine calls.
use std::collections::VecDeque;

pub(crate) enum ReadyQueue<T> {
    Inline(Option<T>),
    Spilled(VecDeque<T>),
}
impl<T> ReadyQueue<T> {
    pub(crate) fn new() -> Self {
        Self::Inline(None)
    }
    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Self::Inline(value) => value.is_none(),
            Self::Spilled(queue) => queue.is_empty(),
        }
    }
    pub(crate) fn push_back(&mut self, value: T) {
        match self {
            Self::Inline(slot) if slot.is_none() => *slot = Some(value),
            Self::Inline(slot) => {
                // Use the ordinary deque's growth policy once more than one
                // item is pending; do not reserve a large per-frame array.
                let mut queue = VecDeque::new();
                queue.push_back(slot.take().expect("occupied inline ready item"));
                queue.push_back(value);
                *self = Self::Spilled(queue);
            }
            Self::Spilled(queue) => queue.push_back(value),
        }
    }
    pub(crate) fn pop_front(&mut self) -> Option<T> {
        match self {
            Self::Inline(slot) => slot.take(),
            Self::Spilled(queue) => queue.pop_front(),
        }
    }
}

#[cfg(test)]
#[path="ready_tests.rs"]
mod tests;
