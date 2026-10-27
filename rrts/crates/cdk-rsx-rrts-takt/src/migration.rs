//! Typed cold graph references shared with generated workflows.
//!
//! RRts does not yet expose a definition-evolution installer. Its Hylix owner
//! conversion and actual KEEP qualification are separate from the RRT boundary.
use crate::{Definition, Port};
use std::marker::PhantomData;

/// Function-free metadata emitted from the executable workflow document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Plain,
    Local,
    Remote,
    Await,
    Wait {
        next: Option<u32>,
    },
    Parallel {
        branches: &'static [u32],
        scopes: &'static [&'static [u32]],
        next: Option<u32>,
    },
}
pub struct Node<F: Definition, I> {
    id: u32,
    port: Port<F::Data, I>,
    shape: Shape,
    results: &'static [fn(&F::Data) -> bool],
    definition: PhantomData<fn() -> F>,
}
impl<F: Definition, I> Copy for Node<F, I> {}
impl<F: Definition, I> Clone for Node<F, I> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<F: Definition, I> Node<F, I> {
    pub const fn id(&self) -> u32 {
        self.id
    }
    pub const fn shape(&self) -> Shape {
        self.shape
    }
    pub fn port(&self) -> Port<F::Data, I> {
        self.port
    }
    /// # Safety
    /// Predicates must be the exact compiled parallel Result ports in order.
    pub const unsafe fn with_parallel_results(
        mut self,
        results: &'static [fn(&F::Data) -> bool],
    ) -> Self {
        self.results = results;
        self
    }
    /// # Safety
    /// All arguments must describe the exact compiled F, including complete
    /// parallel scopes. Prefer generated named references.
    pub const unsafe fn from_compiled(id: u32, port: Port<F::Data, I>, shape: Shape) -> Self {
        Self {
            id,
            port,
            shape,
            results: &[],
            definition: PhantomData,
        }
    }
}
/// RRts retains the compiled graph fingerprint. It has no local-work KEEP opt-in.
pub fn signature<F: Definition>(_namespace: u64) -> Option<[u8; 32]> {
    F::SIGNATURE
}
