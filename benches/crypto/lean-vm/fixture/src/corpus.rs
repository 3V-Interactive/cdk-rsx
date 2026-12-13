//! Fixed public records, checked with upstream before proving any prefix.
use aggregation::AggregateClaims;
use lean_sphincs::{LeanSphincsPublicKey, LeanSphincsSignature};
use lean_vm_verifier::MAX_CLAIMS;
use lean_xmss::{LeanXmssPublicKey, LeanXmssSignature};
use std::{fs, ops::Range, path::Path};

type Sphincs = (
    LeanSphincsPublicKey,
    lean_sphincs::Message,
    LeanSphincsSignature,
);
type Xmss = (LeanXmssPublicKey, lean_xmss::Message, LeanXmssSignature);

pub enum Corpus {
    Sphincs(Vec<Sphincs>),
    Xmss(Vec<Xmss>),
}

#[derive(Default)]
pub struct Inputs {
    pub xmss: Vec<Xmss>,
    pub sphincs: Vec<Sphincs>,
}

fn parse<P: isa::Prover, const SIG: usize, T: Send>(
    bytes: &[u8],
    check: impl Fn(&[u8; 36], &[u8; 36], &[u8; SIG]) -> Option<T> + Sync,
) -> Option<Vec<T>> {
    let record = 72 + SIG;
    let n = bytes.len() / record;
    if !(1..=MAX_CLAIMS).contains(&n) || !bytes.len().is_multiple_of(record) {
        return None;
    }
    P::map_collect(n, |i| {
        let row = &bytes[i * record..(i + 1) * record];
        let (key, rest) = row.split_first_chunk().unwrap();
        let (message, signature) = rest.split_first_chunk().unwrap();
        check(key, message, signature.try_into().unwrap())
    })
    .into_iter()
    .collect()
}

impl Corpus {
    pub fn load<P: isa::Prover>(path: &Path, scheme: &str) -> Self {
        let record = match scheme {
            "sphincs" => 72 + lean_sphincs::SIG_SIZE,
            "xmss" => 72 + lean_xmss::SIG_SIZE,
            _ => panic!("expected sphincs or xmss"),
        };
        let len = fs::metadata(path).unwrap().len();
        assert!(
            len > 0 && len <= (MAX_CLAIMS * record) as u64 && len.is_multiple_of(record as u64)
        );
        let bytes = fs::read(path).unwrap();
        assert_eq!(bytes.len() as u64, len);
        Self::checked::<P>(&bytes, scheme).expect("invalid source signature")
    }

    pub fn checked<P: isa::Prover>(bytes: &[u8], scheme: &str) -> Option<Self> {
        match scheme {
            "sphincs" => parse::<P, _, _>(bytes, |key, message, signature| {
                let pk = LeanSphincsPublicKey::from_bytes(key);
                let sig = LeanSphincsSignature::from_bytes(signature);
                lean_sphincs::verify(&pk, message, &sig).then_some((pk, *message, sig))
            })
            .map(Self::Sphincs),
            "xmss" => parse::<P, _, _>(bytes, |key, message, signature| {
                let pk = LeanXmssPublicKey::from_bytes(key);
                let sig = LeanXmssSignature::from_bytes(signature);
                lean_xmss::verify(&pk, message, &sig).then_some((pk, *message, sig))
            })
            .map(Self::Xmss),
            _ => None,
        }
    }

    pub fn into_inputs(self) -> Inputs {
        match self {
            Self::Sphincs(sphincs) => Inputs {
                sphincs,
                ..Default::default()
            },
            Self::Xmss(xmss) => Inputs {
                xmss,
                ..Default::default()
            },
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Sphincs(records) => records.len(),
            Self::Xmss(records) => records.len(),
        }
    }

    pub fn inputs(&self, range: Range<usize>) -> Inputs {
        match self {
            Self::Sphincs(records) => Inputs {
                sphincs: records[range].to_vec(),
                ..Default::default()
            },
            Self::Xmss(records) => Inputs {
                xmss: records[range].to_vec(),
                ..Default::default()
            },
        }
    }
}

impl Inputs {
    pub fn expected(&self) -> Option<AggregateClaims> {
        fn pairs<K: Copy + Ord, S>(rows: &[(K, [u8; 36], S)]) -> Option<Vec<(K, [u8; 36])>> {
            let mut list: Vec<_> = rows.iter().map(|(key, msg, _)| (*key, *msg)).collect();
            list.sort_unstable();
            list.windows(2).all(|p| p[0] < p[1]).then_some(list)
        }
        Some(AggregateClaims {
            lean_xmss: pairs(&self.xmss)?,
            lean_sphincs: pairs(&self.sphincs)?,
            da_commitment: None,
        })
    }
}
