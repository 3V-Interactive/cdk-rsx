use contract_pair_producer::Root;
#[cfg(not(feature="lazy-boundary"))]
const RESULTS: &[([u8;32],[u8;32])] = &[
    (Root::<0>::VALUE,Root::<0>::OBJECT),
    (Root::<1>::VALUE,Root::<1>::OBJECT),
    (Root::<2>::VALUE,Root::<2>::OBJECT),
    (Root::<3>::VALUE,Root::<3>::OBJECT),
];
fn main() {
    #[cfg(not(feature="lazy-boundary"))]
    for (value, object) in RESULTS { println!("{:02x?}:{:02x?}", value, object); }
    #[cfg(feature="lazy-boundary")]
    println!("{:02x?}",contract_pair_producer::ValueOnly::VALUE);
}
