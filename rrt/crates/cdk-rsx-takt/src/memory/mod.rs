//! Complete Takt-owned persisted contracts and their private interior-cell recipe.
//!
//! Public workflow/transport DTOs remain in `types`; saved versions never import
//! those live declarations. There is one workflow-state module per typed engine,
//! not one module per execution, node, request or payload.
pub(crate) mod cell;
mod node_table;
pub mod v1;
pub use v1 as current;
pub use v1::PayloadContract;
