use super::{
    module, owning,
    storage::{Resources, Stored},
    tables::{self, Spec, State},
};
use crate::model::{Row, VersionedRow};
use cdk_rsx_ashroot::{Error, Result};
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope};

#[derive(cdk_rsx_engine_nyxus::NyxusData)]
pub struct Meta {
    #[cfg(feature = "minima")]
    pub root: Option<cdk_rsx_engine_minima::Root>,
}
impl Meta {
    pub fn new(_resources: &Resources) -> Result<Self> {
        Ok(Self {
            #[cfg(feature = "minima")]
            root: Some(_resources.root()?),
        })
    }
}
#[cfg(feature = "hylix")]
impl cdk_rsx_engine_hylix::Codec for Meta {
    const SIZE: usize = 0;
    const __CODEC_POLICY: [u8; 32] = [0; 32];
    fn encode(&self, out: &mut [u8]) {
        assert!(out.is_empty())
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        if !bytes.is_empty() {
            return Err(cdk_rsx_engine_hylix::Error::Bounds);
        }
        Ok(Self {})
    }
}
#[cfg(feature = "hylix")]
unsafe impl cdk_rsx_engine_hylix::HylixValue for Meta {
    fn retire(self, _: &mut dyn cdk_rsx_engine_hylix::Storage) -> cdk_rsx_engine_hylix::Result<()> {
        Ok(())
    }
}

pub trait Location<S: Spec, R: Stored> {
    fn read<T>(
        &self,
        access: &impl Access,
        run: impl FnOnce(&State<R, S::Indexes>) -> Result<T>,
    ) -> Result<T>;
    fn write<T>(
        &self,
        scope: &Scope<'_>,
        run: impl FnOnce(&mut State<R, S::Indexes>) -> Result<T>,
    ) -> Result<T>;
}

// SDK module_children! is deliberately closed. Select the whole declaration
// at compile time so Minima has no inapplicable owning-row module at all.
macro_rules! declare_world{
    ($($field:ident:$spec:ty=>$row:ty=>$state:ty=>$indexes:ty),*;
     owned:$owned_spec:ty=>$owned_row:ty=>$owned_state:ty=>$owned_indexes:ty $(,)?)=>{
        #[cfg(not(feature="minima"))]
        declare_world_fields!{$($field:$spec=>$row=>$state=>$indexes,)*owned:$owned_spec=>$owned_row=>$owned_state=>$owned_indexes}
        #[cfg(feature="minima")]
        declare_world_fields!{$($field:$spec=>$row=>$state=>$indexes,)*}
    };
}
macro_rules! declare_world_fields{
    ($($(#[$field_attr:meta])*$field:ident:$spec:ty=>$row:ty=>$state:ty=>$indexes:ty),*$(,)?)=>{
        #[cfg(feature="flat")]
        #[cfg_attr(not(feature="hylix"),derive(cdk_rsx_engine_nyxus::NyxusData))]
        #[cfg_attr(feature="hylix",derive(cdk_rsx_engine_hylix::Codec,cdk_rsx_engine_hylix::HylixValue))]
        pub struct Data{pub meta:Meta,$($(#[$field_attr])*pub $field:$state,)*}
        #[cfg(not(feature="flat"))]
        cdk_rsx_store::module_children!{pub struct Children{$($(#[$field_attr])*pub $field:cdk_rsx_store::ChildSlot<module::Table<$spec,$row,$indexes>>,)*}}

        #[cfg(all(feature="flat",not(feature="hylix")))]
        #[cdk_rsx_store::memory(owner=crate::domain::implementation,data=Data,children=(),dependencies=[POLICY])]
        pub struct Memory;
        #[cfg(all(feature="flat",feature="hylix"))]
        #[cdk_rsx_store::memory(owner=crate::domain::implementation,data=Data,children=(),hylix,dependencies=[POLICY])]
        pub struct Memory;
        #[cfg(not(feature="flat"))]
        #[cdk_rsx_store::memory(owner=crate::domain::implementation,data=Meta,children=Children,dependencies=[POLICY])]
        pub struct Memory;

        pub struct Handles{pub root:ModuleRef<Memory>,$($(#[$field_attr])*#[cfg(not(feature="flat"))]pub $field:ModuleRef<module::Table<$spec,$row,$indexes>>,)*}
        impl Handles{
            pub fn bind(access:&impl Access,root:ModuleRef<Memory>)->Result<Self>{
                #[cfg(not(feature="flat"))]let children=root.children(access,&KEY)?;
                #[cfg(feature="flat")]let _=access;
                Ok(Self{root,$($(#[$field_attr])*#[cfg(not(feature="flat"))]$field:children.$field.reference(access)?.ok_or(Error::Corrupt)?,)*})
            }
        }
        $($(#[$field_attr])*impl Location<$spec,$row> for Handles{
            fn read<T>(&self,access:&impl Access,run:impl FnOnce(&State<$row,$indexes>)->Result<T>)->Result<T>{
                #[cfg(not(feature="flat"))]{module::read(self.$field,access,run)}
                #[cfg(all(feature="flat",not(feature="hylix")))]{let data=self.root.read(access,&KEY)?;run(&data.$field)}
                #[cfg(all(feature="flat",feature="hylix"))]{let data=cdk_rsx_store::hylix::read(self.root,access,&KEY)?;run(&data.$field)}
            }
            fn write<T>(&self,scope:&Scope<'_>,run:impl FnOnce(&mut State<$row,$indexes>)->Result<T>)->Result<T>{
                #[cfg(not(feature="flat"))]{module::write(self.$field,scope,run)}
                #[cfg(all(feature="flat",not(feature="hylix")))]{let mut data=self.root.write(scope,&KEY)?;run(&mut data.$field)}
                #[cfg(all(feature="flat",feature="hylix"))]{let mut data=cdk_rsx_store::hylix::write(self.root,scope,&KEY)?;run(&mut data.$field)}
            }
        })*
        pub fn create<'s>(scope:&Scope<'s>,resources:&Resources)->Result<Detached<'s,Memory>>{
            #[cfg(feature="flat")]
            {
                let data=Data{meta:Meta::new(resources)?,$($(#[$field_attr])*$field:State::new(resources)?,)*};
                #[cfg(not(feature="hylix"))]{Ok(scope.create(&KEY,data)?)}
                #[cfg(feature="hylix")]{Ok(cdk_rsx_store::hylix::create(scope,&KEY,data)?)}
            }
            #[cfg(not(feature="flat"))]
            {
                let detached=scope.create(&KEY,Meta::new(resources)?)?;
                let children=detached.reference().children(scope,&KEY)?;
                $($(#[$field_attr])*children.$field.attach(scope,module::create::<$spec,$row,$indexes>(scope,resources)?)?;)*
                Ok(detached)
            }
        }
        #[cfg(feature="minima")]
        pub fn minima_root(access:&impl Access,reference:ModuleRef<Memory>)->Result<Option<cdk_rsx_engine_minima::Root>>{
            #[cfg(feature="flat")]{Ok(reference.read(access,&KEY)?.meta.root.clone())}
            #[cfg(not(feature="flat"))]{Ok(reference.read(access,&KEY)?.root.clone())}
        }
    };
}
pub mod v1;
pub mod v2;
#[cfg(not(feature = "v2"))]
pub use v1 as current;
#[cfg(feature = "v2")]
pub use v2 as current;
