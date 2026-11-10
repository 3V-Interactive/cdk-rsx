use crate::model;
#[cfg(target_family = "wasm")]
use crate::{authorized, finish, instructions};

#[cdk_rsx::update(request_limits = model::LIMITS, response_limits = model::LIMITS)]
fn order_fixed(request: model::FixedOrder) -> model::Report {
    let began = instructions();
    let value = if authorized() {
        model::validate_fixed(&request)
    } else {
        Err(model::UNAUTHORIZED)
    };
    finish(request.request_id, value, began)
}
#[cdk_rsx::update(request_limits = model::LIMITS, response_limits = model::LIMITS)]
fn order_variable(request: model::VariableOrder) -> model::Report {
    let began = instructions();
    let value = if authorized() {
        model::validate_variable(&request)
    } else {
        Err(model::UNAUTHORIZED)
    };
    finish(request.request_id, value, began)
}
