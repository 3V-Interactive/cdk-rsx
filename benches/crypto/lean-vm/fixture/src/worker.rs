//! Sequential, bounded local pipe. No network listener, file paths or guest supplied by jobs.
use super::corpus::{Issue, Rejection, SourceError};
use super::{Corpus, Prover, Verifier, prove};
use lean_vm_verifier::MAX_CLAIMS;
use std::io::{self, Read, Write};
use std::time::Instant;

fn frame(input: &mut impl Read) -> io::Result<Option<(&'static str, Vec<u8>)>> {
    let mut tag = [0];
    if input.read(&mut tag)? == 0 {
        return Ok(None);
    }
    let (scheme, stride) = match tag[0] {
        1 => ("sphincs", 72 + lean_sphincs::SIG_SIZE),
        2 => ("xmss", 72 + lean_xmss::SIG_SIZE),
        _ => return Err(io::Error::other("unknown signature scheme")),
    };
    let mut count = [0; 2];
    input.read_exact(&mut count)?;
    let n = usize::from(u16::from_le_bytes(count));
    if !(1..=MAX_CLAIMS).contains(&n) {
        return Err(io::Error::other("batch size out of bounds"));
    }
    let mut bytes = vec![0; n * stride];
    input.read_exact(&mut bytes)?;
    Ok(Some((scheme, bytes)))
}

fn reject(out: &mut impl Write, rejection: Rejection, indexed: bool) -> io::Result<()> {
    if !indexed {
        return out.write_all(&[0; 8]);
    }
    const { assert!(MAX_CLAIMS <= u16::MAX as usize) };
    out.write_all(&0u32.to_le_bytes())?;
    out.write_all(&(1 + 4 * rejection.issues.len() as u32).to_le_bytes())?;
    out.write_all(&[u8::from(rejection.truncated)])?;
    for issue in rejection.issues {
        let (first, row) = match issue {
            Issue::InvalidSignature(row) => (row, row),
            Issue::Duplicate { first, row } => (first, row),
        };
        out.write_all(&(first as u16).to_le_bytes())?;
        out.write_all(&(row as u16).to_le_bytes())?;
    }
    Ok(())
}

pub fn serve<P: Prover>(verifier: &Verifier, indexed: bool) -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    while let Some((scheme, bytes)) = frame(&mut input)? {
        let start = Instant::now();
        match Corpus::checked::<P>(&bytes, scheme) {
            Ok(rows) => {
                let inputs = rows.into_inputs();
                let expected = inputs.expected().expect("checked claims must be unique");
                eprintln!("source_us={}", start.elapsed().as_micros());
                let (claims, proof) = prove::<P>(verifier, inputs, &[], expected, io::stderr());
                let claims = claims.to_bytes();
                let proof = proof.to_bytes();
                out.write_all(&(claims.len() as u32).to_le_bytes())?;
                out.write_all(&(proof.len() as u32).to_le_bytes())?;
                out.write_all(&claims)?;
                out.write_all(&proof)?;
            }
            Err(SourceError::Rejected(error)) => reject(&mut out, error, indexed)?,
            Err(SourceError::Shape) => return Err(io::Error::other("invalid source frame")),
        }
        out.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use stable_lean_vm_core::StableProver;

    #[test]
    fn exact_boundaries_and_clean_eof() {
        let mut bytes = Vec::new();
        for (tag, count, stride) in [(1, 1, 5718), (2, 500, 1966)] {
            bytes.push(tag);
            bytes.extend_from_slice(&(count as u16).to_le_bytes());
            bytes.resize(bytes.len() + count * stride, tag);
        }
        let mut input = &bytes[..];
        assert_eq!(frame(&mut input).unwrap(), Some(("sphincs", vec![1; 5718])));
        assert_eq!(
            frame(&mut input).unwrap(),
            Some(("xmss", vec![2; 500 * 1966]))
        );
        assert!(frame(&mut input).unwrap().is_none());
    }

    #[test]
    fn reject_unknown_oversized_empty_or_truncated_frames() {
        for mut bytes in [
            &[0][..],
            &[1],
            &[2, 1],
            &[1, 0, 0],
            &[2, 245, 1],
            &[1, 1, 0, 7],
        ] {
            assert!(frame(&mut bytes).is_err());
        }
    }

    #[test]
    fn report_in_input_order_before_sorting() {
        use super::Issue::{Duplicate, InvalidSignature};
        use crate::corpus::MAX_ISSUES;
        let records = include_bytes!("../../../cases/src/lean_sphincs/distinct.bin");
        const STRIDE: usize = 5718;
        StableProver::set_num_threads(2);
        StableProver::init();
        let checked = |bytes: &[u8]| Corpus::checked::<StableProver>(bytes, "sphincs");
        assert!(matches!(
            checked(&records[..STRIDE - 1]),
            Err(SourceError::Shape)
        ));
        let good = &records[..5 * STRIDE];
        let mut bad = good.to_vec();
        bad.copy_within(STRIDE..2 * STRIDE, 3 * STRIDE);
        bad.copy_within(STRIDE..2 * STRIDE, 4 * STRIDE);
        for i in [0, 2, 4] {
            bad[(i + 1) * STRIDE - 1] ^= 1;
        }
        let Err(SourceError::Rejected(report)) = checked(&bad) else {
            panic!()
        };
        assert_eq!(
            report.issues,
            [
                InvalidSignature(0),
                InvalidSignature(2),
                Duplicate { first: 1, row: 3 },
                InvalidSignature(4),
                Duplicate { first: 1, row: 4 }
            ]
        );
        assert!(!report.truncated);
        let mut out = Vec::new();
        reject(&mut out, report, true).unwrap();
        assert_eq!(
            out,
            [
                0, 0, 0, 0, 21, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 1, 0, 3, 0, 4, 0, 4, 0, 1, 0,
                4, 0,
            ]
        );
        for extra in [0, 1] {
            let repeated = records[..STRIDE].repeat(1 + MAX_ISSUES + extra);
            let Err(SourceError::Rejected(report)) = checked(&repeated) else {
                panic!()
            };
            assert_eq!(report.issues.len(), MAX_ISSUES);
            assert_eq!(report.truncated, extra != 0);
            let mut out = Vec::new();
            reject(&mut out, report, false).unwrap();
            assert_eq!(out, [0; 8]);
        }
        assert!(checked(good).unwrap().into_inputs().expected().is_some());
    }
}
