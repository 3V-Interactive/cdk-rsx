
use cdk_rsx_store::{Result, ResourceId, module::consuming::{Context, Exclusive}};
use cdk_rsx_collections::{map::{Map, consuming::MapConsumption}, Cell};

fn convert(cx: &mut Context<'_>, source: Map<u64,u64>) -> Result<Map<u64,u128>> {
    let read = cx.read();
    cx.consume(MapConsumption::new(source, move |value| {
        Ok(u128::from(value) + u128::from(source.len(read)?))
    }))
}
fn main(){std::hint::black_box(convert);}
