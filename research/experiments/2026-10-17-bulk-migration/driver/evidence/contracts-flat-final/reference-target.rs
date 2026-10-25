
use cdk_rsx_store::{Result, ResourceId, module::consuming::{Context, Exclusive}};
use cdk_rsx_collections::{map::{Map, consuming::MapConsumption}, Cell};

fn main(){let _=MapConsumption::<u64,u64,Cell<u64>,_>::new(
Map::from_id(ResourceId::default()),|_:u64|Ok(Cell::<u64>::from_resource(ResourceId::default())));}
