//! Target-independent fixture rows and complete public verification snapshots.
use cdk_rsx_collections::hylix::OwnedRecord;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    cdk_rsx_engine_nyxus::NyxusData,
    cdk_rsx_engine_hylix::Codec,
    cdk_rsx_engine_hylix::HylixValue,
    OwnedRecord,
    cdk_rsx::serde::Serialize,
    cdk_rsx::serde::Deserialize,
    cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Row {
    pub a: u64,
    pub b: u64,
    pub score: u64,
    pub name: u64,
}

impl cdk_rsx_engine_minima::Fixed for Row {
    const WIDTH: usize = 32;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "ashroot-probe/row/fixed-four-u64-le-v1",
        &[include_str!("api.rs")],
    );
    fn encode(&self, out: &mut [u8]) {
        assert_eq!(out.len(), Self::WIDTH);
        for (target, value) in out
            .chunks_exact_mut(8)
            .zip([self.a, self.b, self.score, self.name])
        {
            target.copy_from_slice(&value.to_le_bytes());
        }
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_minima::Result<Self> {
        if bytes.len() != Self::WIDTH {
            return Err(cdk_rsx_engine_minima::Error::Bounds);
        }
        Ok(Self {
            a: u64::from_le_bytes(bytes[0..8].try_into().unwrap()),
            b: u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
            score: u64::from_le_bytes(bytes[16..24].try_into().unwrap()),
            name: u64::from_le_bytes(bytes[24..32].try_into().unwrap()),
        })
    }
}

#[derive(
    Debug, PartialEq, Eq, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Snapshot {
    pub people: Vec<(u64, Row)>,
    pub cars: Vec<(u64, Row)>,
    pub passes: Vec<(u64, Row)>,
    pub locks: Vec<(u64, Row)>,
    pub scores: Vec<(u64, u64)>,
    pub names: Vec<(u64, u64)>,
    pub countries: Vec<((u64, u64), u64)>,
    pub ages: Vec<(u64, u64)>,
    pub car_owners: Vec<(u64, u64)>,
    pub pass_owners: Vec<(u64, u64)>,
    pub pass_cars: Vec<(u64, u64)>,
    pub lock_passes: Vec<(u64, u64)>,
}

#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Outcome {
    pub code: u8,
    pub changed: u64,
    pub body_instructions: u64,
}

#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Effects {
    pub code: u8,
    pub deleted: u64,
    pub nullified: u64,
    pub body_instructions: u64,
}
#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct BatchOutcome {
    pub code: u8,
    pub inserted: u64,
    pub replaced: u64,
    pub failed_key: Option<u64>,
    pub body_instructions: u64,
}
pub fn batch_outcome(
    start: u64,
    result: core::result::Result<ashroot::BatchCounts, ashroot::BatchError<u64>>,
) -> BatchOutcome {
    let (code, counts, key) = match result {
        Ok(counts) => (0, counts, None),
        Err(error) => (code(error.error), error.completed, error.key),
    };
    BatchOutcome {
        code,
        inserted: counts.inserted as u64,
        replaced: counts.replaced as u64,
        failed_key: key,
        body_instructions: counter().saturating_sub(start),
    }
}

pub fn code(error: ashroot::Error) -> u8 {
    match error {
        ashroot::Error::DuplicatePrimary => 1,
        ashroot::Error::MissingRow => 2,
        ashroot::Error::Unique { .. } => 3,
        ashroot::Error::MissingParent { .. } => 4,
        ashroot::Error::Restricted { .. } => 5,
        ashroot::Error::Limit => 6,
        ashroot::Error::InvalidKey => 7,
        ashroot::Error::Resource => 8,
        ashroot::Error::Corrupt => 9,
        ashroot::Error::Store(_) => 10,
    }
}

pub fn counter() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}

pub fn outcome(start: u64, result: ashroot::Result<usize>) -> Outcome {
    let (code, changed) = match result {
        Ok(count) => (0, count as u64),
        Err(error) => (code(error), 0),
    };
    Outcome {
        code,
        changed,
        body_instructions: counter().saturating_sub(start),
    }
}
