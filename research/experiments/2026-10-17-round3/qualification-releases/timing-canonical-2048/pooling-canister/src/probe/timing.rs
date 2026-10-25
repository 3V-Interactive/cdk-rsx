//! Matched variable-payload timing, separate from the ownership probes.
use super::ProbeView;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::codec::{BoundedBytes, to_bytes};
use cdk_rsx_store::{Error, Result, Storage};

/// Endpoint validation runs before the measured root scope.
pub(crate) fn timing_payload_size(encoded_size: u64) -> Result<usize> {
    if !matches!(encoded_size, 64 | 512 | 1024 | 1025 | 2048 | 2049) {
        return Err(Error::InvalidInput("unsupported timing value size"));
    }
    Ok(encoded_size as usize - 8)
}

pub(crate) fn timing_count(count: u64) -> Result<()> {
    if !matches!(count, 1 | 32) {
        return Err(Error::InvalidInput("expected timing count 1 or 32"));
    }
    Ok(())
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub(crate) fn timing_prepare(&self, payload_size: usize) -> Result<()> {
        if !self.memory.timing()?.is_empty()? {
            return Err(Error::AlreadyExists);
        }
        self.timing_replace(payload_size, 1, 32)
    }

    pub(crate) fn timing_replace(
        &self,
        payload_size: usize,
        revision: u8,
        count: u64,
    ) -> Result<()> {
        let data = self.memory.timing()?;
        for key in 0..count {
            let marker = key as u8 ^ revision;
            data.put(
                &key.to_be_bytes(),
                BoundedBytes::new(vec![marker; payload_size])?,
            )?;
        }
        Ok(())
    }
}

impl<A: Access> ProbeView<'_, A> {
    pub(crate) fn timing_verify(
        &self,
        encoded_size: u64,
        revision: u8,
        count: u64,
    ) -> Result<Vec<u64>> {
        let data = self.memory.timing()?;
        assert_eq!(data.len()?, 32);
        let mut checksum = 0;
        for key in 0..32u64 {
            let value = data.get(&key.to_be_bytes())?.ok_or(Error::NotFound)?;
            assert_eq!(8 + to_bytes(&value)?.len() as u64, encoded_size);
            let marker = key as u8 ^ if key < count { revision } else { 1 };
            assert!(value.as_slice().iter().all(|byte| *byte == marker));
            checksum += value
                .as_slice()
                .iter()
                .map(|byte| u64::from(*byte))
                .sum::<u64>();
        }
        Ok(vec![
            32,
            encoded_size,
            u64::from(revision),
            u64::from(data.storage()? == Storage::Stable),
            checksum,
            count,
        ])
    }
}
