//! Cross-check the checkout codec against the independently published codec.
use cdk_rsx_compression_lz4::block;

fn input(length: usize, pattern: usize) -> Vec<u8> {
    let mut state = 0x6d253c174f89a2b1u64;
    (0..length)
        .map(|index| match pattern {
            0 => 0,
            1 => b"reactor/observe:actor:route:payload\0"[index % 36],
            2 => b"ababaa"[index % 6],
            _ => {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 31) as u8
            }
        })
        .collect()
}

#[test]
fn upstream_and_local_blocks_decode_each_others_output() {
    let mut lengths = (0..=40).collect::<Vec<_>>();
    lengths.extend([
        255, 256, 4095, 4096, 65_534, 65_535, 65_536, 131_073, 2_000_000,
    ]);
    for length in lengths {
        for pattern in 0..4 {
            let original = input(length, pattern);
            let mut local = vec![0; block::get_maximum_output_size(length)];
            let local_len = block::compress_into(&original, &mut local).unwrap();
            let mut reference = vec![0; upstream_lz4::block::get_maximum_output_size(length)];
            let reference_len =
                upstream_lz4::block::compress_into(&original, &mut reference).unwrap();
            let mut restored = vec![0; length];
            assert_eq!(
                upstream_lz4::block::decompress_into(&local[..local_len], &mut restored).unwrap(),
                length
            );
            assert_eq!(restored, original);
            restored.fill(0xa5);
            assert_eq!(
                block::decompress_into(&reference[..reference_len], &mut restored).unwrap(),
                length
            );
            assert_eq!(restored, original);
        }
    }
}

#[test]
fn invalid_offsets_and_short_destinations_reject() {
    for encoded in [&[0, 0, 0][..], &[0, 255, 255][..], &[255, 255][..]] {
        assert!(block::decompress_into(encoded, &mut [0; 64]).is_err());
        assert!(upstream_lz4::block::decompress_into(encoded, &mut [0; 64]).is_err());
    }
    let original = input(4096, 1);
    let mut encoded = vec![0; block::get_maximum_output_size(original.len())];
    let length = block::compress_into(&original, &mut encoded).unwrap();
    assert!(block::decompress_into(&encoded[..length], &mut [0; 8]).is_err());
}
