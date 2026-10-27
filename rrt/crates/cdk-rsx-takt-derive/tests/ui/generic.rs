#![deny(warnings)]

trait Value {
    type Owned;
}
impl Value for u8 {
    type Owned = u16;
}

#[derive(cdk_rsx_takt_derive::Progress)]
enum Carrier<'a, T: Value, const N: usize>
where
    T::Owned: Clone,
{
    Borrowed(&'a [T; N]),
    // A direct generic alias would fail because this payload does not use all
    // of the carrier's generic parameters. A trait projection remains exact.
    Owned(T::Owned),
}

fn borrowed<'a, T: Value, const N: usize>(
    value: <Carrier<'a, T, N> as __takt_Carrier::Borrowed>::Payload,
) -> Carrier<'a, T, N>
where
    T::Owned: Clone,
{
    Carrier::Borrowed(value)
}
fn owned<'a, T: Value, const N: usize>(
    value: <Carrier<'a, T, N> as __takt_Carrier::Owned>::Payload,
) -> Carrier<'a, T, N>
where
    T::Owned: Clone,
{
    Carrier::Owned(value)
}

fn main() {
    let data = [1u8, 2, 3];
    let carrier = borrowed::<u8, 3>(&data);
    let Carrier::Borrowed(value) = carrier else {
        unreachable!()
    };
    assert_eq!(value, &data);

    let carrier = owned::<u8, 3>(7u16);
    let Carrier::Owned(value) = carrier else {
        unreachable!()
    };
    assert_eq!(value, 7u16);
}
