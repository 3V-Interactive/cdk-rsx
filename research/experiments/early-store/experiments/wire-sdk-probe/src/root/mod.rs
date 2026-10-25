#[cdk_rsx::root(init_decode = crate::decode_init, init_max_arg_bytes = 1024, init = |tx, args: crate::Init| memory::current::new(tx, args.marker))]
pub mod memory;
