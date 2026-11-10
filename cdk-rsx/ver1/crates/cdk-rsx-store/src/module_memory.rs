//! Declaration sugar for a versioned owner with named child modules.

/// Declare an owner memory and its named opaque child attachments together.
///
/// Child field types are module memory markers; the helper supplies `ChildSlot`
/// wrappers and their complete owning/catalog proofs. Generic child markers
/// are normalized through concrete field parameters for the pinned reflection
/// compiler. The generated module `KEY` is visible only within `owner`.
///
/// ```ignore
/// cdk_rsx_store::module_memory! {
///     owner = crate::root,
///     data = (),
///     dependencies = [ROOT_POLICY];
///     pub(crate) struct Memory;
///     pub struct Children {
///         pub(in crate::root) inventory: crate::inventory::memory::v1::Memory,
///     }
/// }
/// ```
///
/// The ordinary memory attribute captures the invocation's source file. Optional
/// `sources = [include_str!("rules.rs"), ...],` before `dependencies` adds other
/// interpretation sources; dependencies supply helper/configuration contracts.
/// This helper also captures its own generated proof implementation. The memory
/// marker has a defaulted child-group parameter; ordinary callers use `Memory`
/// and `Actor<Memory>` without spelling that implementation detail.
#[macro_export]
macro_rules! module_memory {
    (
        owner = $owner:path,
        data = $data:ty,
        $(sources = [$($source:expr),* $(,)?],)?
        dependencies = [$($dependency:expr),* $(,)?];
        $(#[$memory_attr:meta])* $memory_vis:vis struct $memory:ident;
        $(#[$children_attr:meta])* $children_vis:vis struct $children:ident {
            $($field_vis:vis $field:ident : $child:ty),+ $(,)?
        }
    ) => {
        $(#[$children_attr])*
        #[allow(non_camel_case_types)]
        $children_vis struct $children<$($field: $crate::ModuleMemory),+> {
            $($field_vis $field: $crate::ChildSlot<$field>),+
        }
        #[allow(non_camel_case_types)]
        impl<$($field: $crate::ModuleMemory),+> ::core::default::Default
            for $children<$($field),+>
        {
            fn default() -> Self {
                Self { $($field: ::core::default::Default::default()),+ }
            }
        }
        // SAFETY: the complete group contains only the declared owning slots;
        // each is delegated exactly once, without a mutable group projection.
        #[allow(non_camel_case_types)]
        unsafe impl<$($field: $crate::ModuleMemory),+>
            $crate::ModuleChildren for $children<$($field),+>
        {
            unsafe fn bind_owner(&self, owner: $crate::Identity)
                -> $crate::Result<()>
            {
                $(unsafe {
                    $crate::ModuleChildren::bind_owner(&self.$field, owner)?;
                })+
                Ok(())
            }
        }
        // SAFETY: every field is a certified owning slot. Catalog traversal
        // still visits each field and its exact selected module memory type.
        #[allow(non_camel_case_types)]
        unsafe impl<$($field: $crate::ModuleMemory),+>
            $crate::__private::CatalogGroup for $children<$($field),+> {}

        $(#[$memory_attr])*
        #[$crate::memory(
            owner = $owner,
            data = $data,
            children = __ModuleChildren,
            $(sources = [$($source),*],)?
            dependencies = [$crate::__private::MODULE_MEMORY_POLICY, $($dependency),*]
        )]
        $memory_vis struct $memory<
            __ModuleChildren: $crate::ModuleChildren = $children<$($child),+>
        >;

        pub(in $owner) const KEY: $crate::MemoryKey<$memory> = <$memory>::KEY;
    };
}

#[doc(hidden)]
pub const MODULE_MEMORY_POLICY: [u8; 32] =
    cdk_rsx_source_policy::source_policy!("module_memory.rs");
