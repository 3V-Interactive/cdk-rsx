// Native64 little-endian u16 slot-link primitive source, no slab algorithm.
use core::mem::MaybeUninit;

#[repr(C, align(8))]
pub(super) struct ByteCell { pub(super) bytes: [MaybeUninit<u8>; 8] }

pub(super) fn read_cell(bytes: [u8; 8]) -> u16 {
    let mut cell = ByteCell { bytes: [MaybeUninit::uninit(); 8] };
    for index in 0..8 { cell.bytes[index] = MaybeUninit::new(bytes[index]); }
    let parent = &mut cell as *mut ByteCell;
    let value = unsafe { parent.cast::<u16>().read() };
    assert!(core::mem::size_of::<ByteCell>() == 8 && core::mem::align_of::<ByteCell>() == 8);
    assert!(value == ((bytes[0] as u16) | ((bytes[1] as u16) << 8)));
    for index in 0..8 { assert!(unsafe { cell.bytes[index].assume_init() } == bytes[index]); }
    value
}

pub(super) fn write_cell(value: u16, tail: [u8; 6]) -> ByteCell {
    let mut cell = ByteCell { bytes: [MaybeUninit::uninit(); 8] };
    for index in 2..8 { cell.bytes[index] = MaybeUninit::new(tail[index - 2]); }
    let parent = &mut cell as *mut ByteCell;
    unsafe { parent.cast::<u16>().write(value) };
    assert!(unsafe { cell.bytes[0].assume_init() } == value as u8);
    assert!(unsafe { cell.bytes[1].assume_init() } == (value >> 8) as u8);
    for index in 2..8 { assert!(unsafe { cell.bytes[index].assume_init() } == tail[index - 2]); }
    cell
}

