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

/// Declare a portable immutable record made of resource-free Key fields. The
/// same Rust row works with Nyxus, Hylix and Minima when those features are used.
/// Ordinary field attributes are preserved. Conditional fields (`cfg` and
/// `cfg_attr`) require an ordinary struct and explicit engine implementations.
#[macro_export]
macro_rules! record {
    ($(#[$attr:meta])* $vis:vis struct $name:ident {
        $($(#[$($field_attr:tt)*])* $fvis:vis $field:ident : $ty:ty),+ $(,)?
    }) => {
        $($crate::__record_field_attributes!($(#[$($field_attr)*])*);)+
        $(#[$attr])*
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        $vis struct $name { $($(#[$($field_attr)*])* $fvis $field:$ty),+ }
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
#[macro_export]
macro_rules! __record_field_attributes {
    () => {};
    (#[cfg $($condition:tt)*] $($rest:tt)*) => {
        compile_error!("record! does not support field cfg or cfg_attr; use an ordinary struct and explicit engine implementations for conditional fields");
    };
    (#[cfg_attr $($condition:tt)*] $($rest:tt)*) => {
        compile_error!("record! does not support field cfg or cfg_attr; use an ordinary struct and explicit engine implementations for conditional fields");
    };
    (#[$attribute:meta] $($rest:tt)*) => {
        $crate::__record_field_attributes!($($rest)*);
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
/// Optional `validate: |row| ...` supplies ordinary candidate validation. Its
/// inline tokens join the supplied interpretation policy; external helpers and
/// configuration still belong in that supplied policy.
#[macro_export]
macro_rules! table {
    (unsafe $vis:vis $name:ident {key:$key:ty,row:$row:ty,backend:$backend:ty,position:$position:ty,indexes:$indexes:ty,policy:$policy:expr $(,validate:$validate:expr)? $(,)?})=>{
        $vis struct $name;
        // SAFETY: the declaration explicitly certifies the TableSpec contract.
        unsafe impl $crate::TableSpec for $name {
            type Key=$key;type Row=$row;type Backend=$backend;type Position=$position;type Indexes=$indexes;
            const POLICY:[u8;32]=$crate::table!(@policy $name,$policy $(,$validate)?);
            $(fn validate(row:&$row)->$crate::Result<()>{
                let validate:fn(&$row)->$crate::Result<()>=$validate;validate(row)
            })?
        }
    };
    (@policy $name:ident,$policy:expr) => {$policy};
    (@policy $name:ident,$policy:expr,$validate:expr) => {
        $crate::__private::semantic_contract(
            concat!(module_path!(),"::",stringify!($name)),
            &[stringify!($validate)],&[$policy])
    };
    (unsafe $vis:vis $name:ident { $($fields:tt)* }) => {
        compile_error!("table! expects key, row, backend, position, indexes, policy, and optional validate in that order");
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
/// `type Tables = cdk_rsx_ashroot::list![Users, Posts, Comments];`
/// Empty tables/indexes use `cdk_rsx_ashroot::list![]`.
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
/// `cdk_rsx_ashroot::positions! { pub P0, P1, P2, P3, P4 }` starts at I0.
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
