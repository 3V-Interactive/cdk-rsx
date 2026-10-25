
use cdk_rsx_store::{Result, ResourceId, module::consuming::{Context, Exclusive}};
use cdk_rsx_collections::{map::{Map, consuming::MapConsumption}, Cell};
fn main(){let _=Exclusive{source:Map::<u64,u64>::from_id(ResourceId::default())};}