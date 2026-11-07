// Separate lower-provider theorem; this is not another whole-Arena execution.
// The compiled Image::write is unchanged from the histories owning image.
#[kani::proof]
#[kani::unwind(66)]
fn supplied_owning_image_write_frames_every_exterior_byte() {
    let q=(kani::any::<u16>()&8191) as usize;
    let before:u8=kani::any();let input:[u8;64]=kani::any();
    let at=if kani::any::<bool>() {LEFT}else if kani::any::<bool>() {RELEASED}else{GUARD};
    let mut image=Image {bytes:Box::new([0;8192]),writes:Vec::with_capacity(8)};
    image.bytes[q]=before;
    let origin=image.bytes.as_ptr();
    image.write(at,&input).unwrap();
    let inside=q>=at as usize && q<at as usize+64;
    assert!(image.bytes.as_ptr()==origin && image.bytes[q]==if inside {input[q-at as usize]}else{before},
        "ACTUAL_OWNED_IMAGE_WRITE_HAS_EXACT_SELECTED_BYTE_EFFECT_AND_EXTERIOR_FRAME");
    assert!(image.writes==[(at,64)],"ACTUAL_IMAGE_WRITE_REPORTS_ITS_COMPLETE_EXACT_RANGE");
    kani::cover!(inside && before!=input[q-at as usize],"OBSERVED_DESCRIPTOR_BYTE_CHANGES");
    kani::cover!(q>=6144 && q<6656 && before!=0,"ARBITRARY_LIVE_PAYLOAD_BYTE_IS_EXTERIOR");
}
