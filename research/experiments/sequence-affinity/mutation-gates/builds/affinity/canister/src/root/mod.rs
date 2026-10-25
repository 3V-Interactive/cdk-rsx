use crate::workload::Workload;
#[cdk_rsx::root(bindings = Workload, bind = |_, saved| Ok(Workload::bind(saved.workload)))]
pub mod memory;
