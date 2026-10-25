
use cdk_rsx_store::{Result, ResourceId, module::consuming::{Context, Exclusive}};
use cdk_rsx_collections::{map::{Map, consuming::MapConsumption}, Cell};

fn needs_write(_: &mut impl cdk_rsx_store::StoreWrite) {}
fn invalid(cx: &mut Context<'_>){needs_write(cx);}
fn main(){std::hint::black_box(invalid);}
