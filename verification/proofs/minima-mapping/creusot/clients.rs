use super::*;

#[requires(probe@ < 5*BLOCK_BYTES@)]
pub fn noncontiguous_owner_rejoin(probe: usize) {
    let mut physical=creusot_std::vec![0xa5u8;5*BLOCK_BYTES as usize];
    let input=[11u8,12u8,13u8,14u8,15u8,16u8];
    let mut out=creusot_std::vec![0u8;6];
    {
        let authority=Authority { linear: creusot_std::vec![
            Page {physical:2,generation:17},Page {physical:1,generation:29}] };
        let mut memory=HylixMemory {authority,memory:Image {bytes:&mut physical}};
        let write=memory.write(BLOCK_BYTES-3,&input);
        assert!(matches!(write,Ok(())));
        let read=memory.read(BLOCK_BYTES-3,&mut out);
        assert!(matches!(read,Ok(())));
    }
    assert!(physical[0] == 0xa5u8);
    assert!(physical[2*BLOCK_BYTES as usize-1] == 0xa5u8);
    assert!(physical[3*BLOCK_BYTES as usize-3] == 11u8);
    assert!(physical[3*BLOCK_BYTES as usize-1] == 13u8);
    assert!(physical[BLOCK_BYTES as usize] == 14u8);
    assert!(physical[BLOCK_BYTES as usize+2] == 16u8);
    assert!(out[1] == 12u8);
    if !(3*BLOCK_BYTES as usize-3 <= probe && probe < 3*BLOCK_BYTES as usize)
        && !(BLOCK_BYTES as usize <= probe && probe < BLOCK_BYTES as usize+3) {
        assert!(physical[probe] == 0xa5u8);
    }
}
