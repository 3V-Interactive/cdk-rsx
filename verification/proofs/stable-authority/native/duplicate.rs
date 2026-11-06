use cdk_rsx_engine_minima::Arena;
use std::rc::Rc;
mod domain;
use domain::{Domain, Observer};
fn main() {
    let provider = Domain::new(Rc::new(Observer::default()));
    let _arena = Arena::format(provider).unwrap();
    drop(provider); // designated E0382: the physical byte owner was moved.
}
