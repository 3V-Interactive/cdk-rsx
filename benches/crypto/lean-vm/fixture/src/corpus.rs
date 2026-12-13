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

fn read<const SIG: usize, T>(
    path: &Path,
    parse: impl Fn(&[u8; 36], &[u8; 36], &[u8; SIG]) -> T,
) -> Vec<T> {
    let record = 72 + SIG;
    let len = fs::metadata(path).unwrap().len();
    assert!(len > 0 && len <= (MAX_CLAIMS * record) as u64 && len.is_multiple_of(record as u64));
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.len() as u64, len);
    bytes
        .chunks_exact(record)
        .map(|row| {
            let (key, rest) = row.split_first_chunk().unwrap();
            let (message, signature) = rest.split_first_chunk().unwrap();
            parse(key, message, signature.try_into().unwrap())
        })
        .collect()
}

impl Corpus {
    pub fn load(path: &Path, scheme: &str) -> Self {
        match scheme {
            "sphincs" => Self::Sphincs(read(path, |key, message, signature| {
                let pk = LeanSphincsPublicKey::from_bytes(key);
                let sig = LeanSphincsSignature::from_bytes(signature);
                assert!(
                    lean_sphincs::verify(&pk, message, &sig),
                    "invalid source signature"
                );
                (pk, *message, sig)
            })),
            "xmss" => Self::Xmss(read(path, |key, message, signature| {
                let pk = LeanXmssPublicKey::from_bytes(key);
                let sig = LeanXmssSignature::from_bytes(signature);
                assert!(
                    lean_xmss::verify(&pk, message, &sig),
                    "invalid source signature"
                );
                (pk, *message, sig)
            })),
            _ => panic!("expected sphincs or xmss"),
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
    pub fn expected(&self) -> AggregateClaims {
        fn pairs<K: Copy + Ord, S>(rows: &[(K, [u8; 36], S)]) -> Vec<(K, [u8; 36])> {
            let mut list: Vec<_> = rows.iter().map(|(key, msg, _)| (*key, *msg)).collect();
            list.sort_unstable();
            assert!(
                list.windows(2).all(|p| p[0] < p[1]),
                "duplicate source claim"
            );
            list
        }
        AggregateClaims {
            lean_xmss: pairs(&self.xmss),
            lean_sphincs: pairs(&self.sphincs),
            da_commitment: None,
        }
    }
}
