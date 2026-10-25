//! Compiled type descriptions emitted by `CandidType` derive.
//!
//! Descriptions contain metadata and typed child callbacks, never application
//! values. Building one preserves the original field order and recursive
//! `CandidType::ty` memoization; it does not cache a graph across encoders.
use super::{Field, Label, SharedLabel, Type, TypeInner};

pub struct FieldLabel {
    name: Option<&'static str>,
    id: u32,
}

impl FieldLabel {
    /// `id` is the hash already computed and collision-checked by the derive.
    pub const fn named(name: &'static str, id: u32) -> Self {
        Self {
            name: Some(name),
            id,
        }
    }

    pub const fn numbered(id: u32) -> Self {
        Self { name: None, id }
    }

    fn build(&self) -> SharedLabel {
        match self.name {
            Some(name) => SharedLabel::from_static_name(name, self.id),
            None => Label::Id(self.id).into(),
        }
    }
}

pub struct FieldDescriptor {
    pub label: FieldLabel,
    pub ty: TypeDescriptor,
}

pub enum TypeDescriptor {
    Type(fn() -> Type),
    Record(&'static [FieldDescriptor]),
    Variant(&'static [FieldDescriptor]),
    Null,
}

impl TypeDescriptor {
    #[inline(never)]
    pub fn build(&self) -> Type {
        match self {
            Self::Type(ty) => ty(),
            Self::Record(fields) => TypeInner::Record(build_fields(fields)).into(),
            Self::Variant(fields) => TypeInner::Variant(build_fields(fields)).into(),
            Self::Null => TypeInner::Null.into(),
        }
    }
}

fn build_fields(fields: &[FieldDescriptor]) -> Vec<Field> {
    fields
        .iter()
        .map(|field| {
            // Match the old struct-literal evaluation order: label, then child type.
            let id = field.label.build();
            let ty = field.ty.build();
            Field { id, ty }
        })
        .collect()
}
