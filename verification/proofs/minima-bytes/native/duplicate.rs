use cdk_rsx_engine_minima::{Arena, Collection, Storage};
use std::rc::Rc;
mod domain;
use domain::{Domain, Observer};
fn main() {
    let mut arena = Arena::format(Domain::new(Rc::new(Observer::default()))).unwrap();
    let owner = Collection::new(&mut arena).unwrap();
    let provider = arena.allocate(owner.identity()).unwrap();
    let _moved = provider;
    drop(provider); // designated E0382: actual physical Block was moved.
}
