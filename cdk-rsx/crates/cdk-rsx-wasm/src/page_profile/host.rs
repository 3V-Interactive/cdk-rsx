//! Explicit wasm64 IC buffer ABI. Non-buffer operands are never treated as pointers.
use anyhow::{Result, bail};

#[derive(Clone, Copy)]
pub enum Length {
    Arg(usize),
    Fixed(u64),
}
#[derive(Clone, Copy)]
pub struct Effect {
    pub space: u32,
    pub write: u32,
    pub ptr: usize,
    pub len: Length,
}
fn r(ptr: usize, len: usize) -> Effect {
    Effect {
        space: 0,
        write: 0,
        ptr,
        len: Length::Arg(len),
    }
}
fn w(ptr: usize, len: usize) -> Effect {
    Effect {
        space: 0,
        write: 1,
        ptr,
        len: Length::Arg(len),
    }
}
fn out128(ptr: usize) -> Effect {
    Effect {
        space: 0,
        write: 1,
        ptr,
        len: Length::Fixed(16),
    }
}

pub fn effects(name: &str) -> Result<Vec<Effect>> {
    Ok(match name {
        "msg_arg_data_copy"
        | "msg_caller_copy"
        | "msg_caller_info_data_copy"
        | "msg_caller_info_signer_copy"
        | "msg_reject_msg_copy"
        | "canister_self_copy"
        | "subnet_self_copy"
        | "msg_method_name_copy"
        | "root_key_copy"
        | "data_certificate_copy" => vec![w(0, 2)],
        "msg_reply_data_append"
        | "msg_reject"
        | "call_data_append"
        | "certified_data_set"
        | "debug_print"
        | "trap"
        | "is_controller"
        | "env_var_name_exists"
        | "env_var_value_size" => vec![r(0, 1)],
        "call_new" => vec![r(0, 1), r(2, 3)],
        "stable64_read" => vec![
            Effect {
                space: 1,
                write: 0,
                ptr: 1,
                len: Length::Arg(2),
            },
            w(0, 2),
        ],
        "stable64_write" => vec![
            r(1, 2),
            Effect {
                space: 1,
                write: 1,
                ptr: 0,
                len: Length::Arg(2),
            },
        ],
        "msg_cycles_available128"
        | "msg_cycles_refunded128"
        | "canister_cycle_balance128"
        | "canister_liquid_cycle_balance128"
        | "cost_create_canister" => vec![out128(0)],
        "msg_cycles_accept128" | "cycles_burn128" | "cost_call" | "cost_http_request" => {
            vec![out128(2)]
        }
        "cost_http_request_v2" => vec![r(0, 1), out128(2)],
        "cost_sign_with_ecdsa" | "cost_sign_with_schnorr" | "cost_vetkd_derive_key" => {
            vec![r(0, 1), out128(3)]
        }
        "env_var_name_copy" => vec![w(1, 3)],
        "env_var_value_copy" => vec![r(0, 1), w(2, 4)],
        "msg_arg_data_size"
        | "msg_caller_size"
        | "msg_caller_info_data_size"
        | "msg_caller_info_signer_size"
        | "msg_reject_code"
        | "msg_reject_msg_size"
        | "msg_deadline"
        | "canister_self_size"
        | "canister_status"
        | "canister_version"
        | "subnet_self_size"
        | "subnet_self_node_count"
        | "msg_method_name_size"
        | "root_key_size"
        | "data_certificate_size"
        | "stable64_size"
        | "env_var_count"
        | "call_perform"
        | "data_certificate_present"
        | "in_replicated_execution"
        | "msg_reply"
        | "accept_message"
        | "call_on_cleanup"
        | "call_cycles_add128"
        | "call_with_best_effort_response"
        | "global_timer_set"
        | "stable64_grow"
        | "env_var_name_size"
        | "performance_counter"
        | "time" => vec![],
        _ => bail!("no memory semantics for ic0.{name}; refusing incomplete coverage"),
    })
}
