//! Optional Rust declaration sugar; the ordinary traits remain the core API.

/// Declare a nullable foreign projection over a Copy row. The boolean presence
/// field and primary-key field are checked by ordinary Rust field typing. One
/// generated setter is used for both the preview and the actual reference edit.
#[macro_export]
macro_rules! nullable_projection {
    ($vis:vis $name:ident for $schema:ty [$position:ty] {
        present:$present:ident, key:$key:ident,
        dependencies:[$($dependency:expr),* $(,)?] $(,)?
    }) => {
        $vis struct $name;
        impl $crate::Projection<$schema> for $name {
            type Key=<$schema as $crate::TableSpec>::Key;
            type Position=$position;
            const POLICY:[u8;32]=$crate::__private::semantic_contract(
                concat!(module_path!(),"::",stringify!($name)),
                &[stringify!(($present,$key))],
                &[<Self::Key as $crate::Key>::POLICY,$($dependency),*]);
            fn project(row:&<$schema as $crate::TableSpec>::Row)->$crate::Result<Option<Self::Key>> {
                Ok(if row.$present {Some(row.$key)}else{None})
            }
        }
        // SAFETY: Copy preview has no Rust owning Drop. Both paths call the same
        // setter, which changes only a bool and resource-free primary-key field.
        unsafe impl $crate::NullableProjection<$schema> for $name
        where <$schema as $crate::TableSpec>::Row:Copy {
            fn preview<R>(row:&<$schema as $crate::TableSpec>::Row,read:impl FnOnce(&<$schema as $crate::TableSpec>::Row)->$crate::Result<R>)->$crate::Result<R>{
                let mut next=*row;<Self as $crate::NullableProjection<$schema>>::clear(&mut next);read(&next)
            }
            fn clear(row:&mut <$schema as $crate::TableSpec>::Row){
                row.$present=false;row.$key=<<$schema as $crate::TableSpec>::Key as $crate::PrimaryKey>::MIN;
            }
        }
    };
}

/// Declare a versioned owner memory with named opaque child attachments.
///
/// Field types are module memory markers, not `ChildSlot` wrappers. The helper
/// preserves complete SDK physical/owning certificates while normalizing child
/// projections through generic parameters for the pinned reflection compiler.
/// It adds the library implementation policy to the supplied dependencies.
///
/// ```ignore
/// ashroot::memory! {
///     owner = crate::root,
///     data = (),
///     dependencies = [ROOT_POLICY];
///     pub(crate) struct Memory;
///     pub struct Children {
///         pub(in crate::root) fleet: ashroot::Memory<Fleet>,
///     }
/// }
/// ```
///
/// The generated module `KEY` is visible only within `owner`. The memory marker
/// and child group use defaulted generic parameters; ordinary callers continue
/// to use `Memory`, `Actor<Memory>` and the named attachment fields.
#[macro_export]
macro_rules! memory {
    (
        owner = $owner:path,
        data = $data:ty,
        dependencies = [$($dependency:expr),* $(,)?];
        $(#[$memory_attr:meta])* $memory_vis:vis struct $memory:ident;
        $(#[$children_attr:meta])* $children_vis:vis struct $children:ident {
            $($field_vis:vis $field:ident : $child:ty),+ $(,)?
        }
    ) => {
        $(#[$children_attr])*
        #[allow(non_camel_case_types)]
        $children_vis struct $children<$($field: $crate::__private::ModuleMemory),+> {
            $($field_vis $field: $crate::__private::ChildSlot<$field>),+
        }
        #[allow(non_camel_case_types)]
        impl<$($field: $crate::__private::ModuleMemory),+> ::core::default::Default
            for $children<$($field),+>
        {
            fn default() -> Self {
                Self { $($field: ::core::default::Default::default()),+ }
            }
        }
        // SAFETY: the complete group consists only of the declared owning slots;
        // every slot is delegated exactly once, with no mutable group projection.
        #[allow(non_camel_case_types)]
        unsafe impl<$($field: $crate::__private::ModuleMemory),+>
            $crate::__private::ModuleChildren for $children<$($field),+>
        {
            unsafe fn bind_owner(&self, owner: $crate::__private::Identity)
                -> $crate::__private::StoreResult<()>
            {
                $(unsafe {
                    $crate::__private::ModuleChildren::bind_owner(&self.$field, owner)?;
                })+
                Ok(())
            }
        }
        // SAFETY: all fields above are certified owning child slots. SDK catalog
        // traversal still visits each field and its exact selected memory type.
        #[allow(non_camel_case_types)]
        unsafe impl<$($field: $crate::__private::ModuleMemory),+>
            $crate::__private::CatalogGroup for $children<$($field),+> {}

        $(#[$memory_attr])*
        #[$crate::__private::memory(
            owner = $owner,
            data = $data,
            children = __AshrootChildren,
            dependencies = [$crate::__private::MEMORY_POLICY, $($dependency),*]
        )]
        $memory_vis struct $memory<
            __AshrootChildren: $crate::__private::ModuleChildren = $children<$($child),+>
        >;

        pub(in $owner) const KEY: $crate::__private::MemoryKey<$memory> = <$memory>::KEY;
    };
}

/// Declare a portable immutable record made of resource-free Key fields. The
/// same Rust row works with Nyxus, Hylix and Minima when those features are used.
#[macro_export]
macro_rules! record {
    ($(#[$attr:meta])* $vis:vis struct $name:ident { $($fvis:vis $field:ident : $ty:ty),+ $(,)? }) => {
        $(#[$attr])*
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        $vis struct $name { $($fvis $field:$ty),+ }
        impl $name {
            pub const ASHROOT_POLICY:[u8;32]=$crate::__private::semantic_contract(
                concat!(module_path!(),"::",stringify!($name)),
                &[stringify!(struct $name {$($field:$ty),+})],
                &[$(<$ty as $crate::Key>::POLICY),+]);
        }
        // SAFETY: Key fields own no resources or mutable aliases; every field
        // obligation is checked below, with no hidden allocations/callbacks.
        unsafe impl $crate::__private::NyxusData for $name {
            const __NYXUS_POLICY:[u8;32]=Self::ASHROOT_POLICY;
            const __NYXUS_DATA:()={fn key<T:$crate::Key>(){} $(let _=key::<$ty>;)+};
        }
        $crate::__record_hylix!($name {$($field:$ty),+});
        $crate::__record_minima!($name {$($field:$ty),+});
    };
}

#[doc(hidden)]
#[cfg(feature = "hylix")]
#[macro_export]
macro_rules! __record_hylix {
    ($name:ident {$($field:ident:$ty:ty),+})=>{
        impl $crate::__private::Codec for $name {
            const __CODEC_POLICY:[u8;32]=Self::ASHROOT_POLICY;
            const SIZE:usize=0 $(+ <$ty as $crate::Key>::WIDTH)+;
            fn encode(&self,out:&mut[u8]){
                assert_eq!(out.len(),Self::SIZE);let mut at=0;
                $(let end=at+<$ty as $crate::Key>::WIDTH; <$ty as $crate::Key>::encode(&self.$field,&mut out[at..end]);at=end;)+
                let _=at;
            }
            fn decode(bytes:&[u8])->$crate::__private::HylixResult<Self>{
                if bytes.len()!=Self::SIZE{return Err($crate::__private::HylixError::Bounds);}
                let mut at=0;
                $(let end=at+<$ty as $crate::Key>::WIDTH;let $field=<$ty as $crate::Key>::decode(&bytes[at..end]).map_err(|_|$crate::__private::HylixError::Bounds)?;at=end;)+
                let _=at;Ok(Self{$($field),+})
            }
        }
        // SAFETY: Key fields own no stable edges; normal Drop is inert.
        unsafe impl $crate::__private::HylixValue for $name {
            fn retire(self,_:&mut dyn $crate::__private::HylixStorage)->$crate::__private::HylixResult<()>{Ok(())}
        }
        impl $name {
            /// Create an actual scoped stable owner from this resource-free row.
            pub fn into_stable<'s>(self,owners:&'s $crate::__private::Owners)->$crate::__private::Owned<'s,Self>{
                // SAFETY: every field is a resource-free Key, proven by record!.
                // No decoded owning descriptor can enter this constructor.
                unsafe{owners.__produce(||self)}
            }
        }
    };
}
#[doc(hidden)]
#[cfg(not(feature = "hylix"))]
#[macro_export]
macro_rules! __record_hylix {
    ($($tokens:tt)*) => {};
}

#[doc(hidden)]
#[cfg(feature = "minima")]
#[macro_export]
macro_rules! __record_minima {
    ($name:ident {$($field:ident:$ty:ty),+})=>{
        impl $crate::__private::Fixed for $name {
            const WIDTH:usize=0 $(+ <$ty as $crate::Key>::WIDTH)+;
            const CONTRACT:[u8;32]=Self::ASHROOT_POLICY;
            fn encode(&self,out:&mut[u8]){
                assert_eq!(out.len(),Self::WIDTH);let mut at=0;
                $(let end=at+<$ty as $crate::Key>::WIDTH;<$ty as $crate::Key>::encode(&self.$field,&mut out[at..end]);at=end;)+
                let _=at;
            }
            fn decode(bytes:&[u8])->$crate::__private::MinimaResult<Self>{
                if bytes.len()!=Self::WIDTH{return Err($crate::__private::MinimaError::Bounds);}
                let mut at=0;
                $(let end=at+<$ty as $crate::Key>::WIDTH;let $field=<$ty as $crate::Key>::decode(&bytes[at..end]).map_err(|_|$crate::__private::MinimaError::Bounds)?;at=end;)+
                let _=at;Ok(Self{$($field),+})
            }
        }
    };
}
#[doc(hidden)]
#[cfg(not(feature = "minima"))]
#[macro_export]
macro_rules! __record_minima {
    ($($tokens:tt)*) => {};
}

/// Declare a table. `unsafe` explicitly certifies the TableSpec obligations;
/// declaration sugar does not infer purity or arbitrary helper equivalence.
#[macro_export]
macro_rules! table {
    (unsafe $vis:vis $name:ident {key:$key:ty,row:$row:ty,backend:$backend:ty,position:$position:ty,indexes:$indexes:ty,policy:$policy:expr $(,)?})=>{
        $vis struct $name;
        // SAFETY: the declaration explicitly certifies the TableSpec contract.
        unsafe impl $crate::TableSpec for $name {
            type Key=$key;type Row=$row;type Backend=$backend;type Position=$position;type Indexes=$indexes;
            const POLICY:[u8;32]=$policy;
        }
    };
}

/// A typed pure projection. Explicit dependencies cover helpers/configuration
/// outside the inline body; its own exact declaration is always captured.
#[macro_export]
macro_rules! projection {
    ($vis:vis $name:ident for $schema:ty [$position:ty] -> $key:ty {dependencies:[$($dependency:expr),* $(,)?],project:$project:expr $(,)?})=>{
        $vis struct $name;
        impl $crate::Projection<$schema> for $name {
            type Key=$key;type Position=$position;
            const POLICY:[u8;32]=$crate::__private::semantic_contract(
                concat!(module_path!(),"::",stringify!($name)),&[stringify!($project)],&[$($dependency),*]);
            fn project(row:&<$schema as $crate::TableSpec>::Row)->$crate::Result<Option<$key>>{
                let project:fn(&<$schema as $crate::TableSpec>::Row)->$crate::Result<Option<$key>>=$project;project(row)
            }
        }
    };
}

/// A finite structural type list, with no table or index arity limit.
///
/// `type Tables = ashroot::list![Users, Posts, Comments];`
/// Empty tables/indexes use `ashroot::list![]`.
#[macro_export]
macro_rules! list {
    ($($element:ty),* $(,)?) => {
        $crate::List<$crate::__list_chain!($($element),*),
            {0usize $(+ {let _ = stringify!($element); 1usize})*}>
    };
}
#[doc(hidden)]
#[macro_export]
macro_rules! __list_chain {
    () => {$crate::Nil};
    ($head:ty $(,$tail:ty)*) => {$crate::Cons<$head,$crate::__list_chain!($($tail),*)>};
}

/// Name any finite sequence of recursive positions without hand-writing Next.
/// `ashroot::positions! { pub P0, P1, P2, P3, P4 }` starts at I0.
#[macro_export]
macro_rules! positions {
    ($visibility:vis $head:ident $(,$tail:ident)* $(,)?) => {
        $visibility type $head = $crate::I0;
        $crate::positions!(@tail $visibility $head; $($tail),*);
    };
    (@tail $visibility:vis $previous:ident;) => {};
    (@tail $visibility:vis $previous:ident; $head:ident $(,$tail:ident)*) => {
        $visibility type $head = $crate::Next<$previous>;
        $crate::positions!(@tail $visibility $head; $($tail),*);
    };
}

/// Declare a closed table list; ordinary DatabaseSpec remains available.
#[macro_export]
macro_rules! database {
    ($vis:vis $name:ident {key:$key:ty,tables:[$($table:ty),* $(,)?],policy:$policy:expr $(,)?})=>{
        $crate::database!{$vis $name{key:$key,tables:$crate::list![$($table),*],policy:$policy}}
    };
    ($vis:vis $name:ident {key:$key:ty,tables:$tables:ty,policy:$policy:expr $(,)?})=>{
        $vis struct $name;
        impl $crate::DatabaseSpec for $name {type Key=$key;type Tables=$tables;const POLICY:[u8;32]=$policy;}
    };
}
