//! Tiny code-generation probe, not a deployable or qualified canister.
use cdk_rsx_tripwire::{Builder, Bytes, message};

// Exact Heavy16 reply type/name/bounds; seven receipt bytes make output41B.
#[message]
struct AdmissionPacket {
    accepted: bool,
    receipt: Bytes<2097152>,
    problem: u8,
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn schema_probe_response_dynamic(receipt: u64) -> [u8; 41] {
    let receipt = receipt.to_le_bytes();
    let mut output = [0; 41];
    let mut builder = Builder::<34>::new(&mut output, AdmissionPacket::SCHEMA).unwrap();
    builder.scalar(24, true).unwrap();
    builder.bytes::<2097152>(25, &receipt[..7]).unwrap();
    builder.scalar(33, 0u8).unwrap();
    assert_eq!(builder.finish().len(), 41);
    output
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn schema_probe_response_static(receipt: u64) -> [u8; 41] {
    let receipt = receipt.to_le_bytes();
    let mut output = [0; 41];
    let written = AdmissionPacketArgs {
        accepted: true,
        receipt: &receipt[..7],
        problem: 0,
    }
    .encode_into(&mut output)
    .unwrap();
    assert_eq!(written.len(), 41);
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_measured_admission_schema_and_wire_bytes_are_unchanged() {
        assert_eq!(AdmissionPacket::HEADER_LEN, 34);
        assert_eq!(
            AdmissionPacket::SCHEMA,
            [
                0x15, 0xa9, 0x1c, 0x7e, 0xaa, 0x98, 0xea, 0xce, 0x28, 0x9d, 0x51, 0x7b, 0x77, 0xa7,
                0x19, 0x74
            ]
        );
        for receipt in [0, 1, 0x00ab_cdef_1234_5678, u64::MAX] {
            let dynamic = schema_probe_response_dynamic(receipt);
            let generated = schema_probe_response_static(receipt);
            assert_eq!(generated, dynamic);
            assert_eq!(&generated[..8], &[84, 80, 87, 49, 34, 0, 0, 0]);
            assert_eq!(&generated[8..24], &AdmissionPacket::SCHEMA);
            assert_eq!(generated[24], 1);
            assert_eq!(&generated[25..29], &34u32.to_le_bytes());
            assert_eq!(&generated[29..33], &7u32.to_le_bytes());
            assert_eq!(generated[33], 0);
            assert_eq!(&generated[34..], &receipt.to_le_bytes()[..7]);
        }
    }
}
