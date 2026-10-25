
use cdk_rsx_store::{Result, ResourceId, module::consuming::{Context, Exclusive}};
use cdk_rsx_collections::{map::{Map, consuming::MapConsumption}, Cell};

fn main(){let _=MapConsumption::<u64,Cell<u64>,u64,_>::new(
Map::from_id(ResourceId::default()),|_:Cell<u64>|Ok(1u64));}
