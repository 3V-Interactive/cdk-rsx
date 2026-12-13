//! Sequential, bounded local pipe. No network listener, file paths or guest supplied by jobs.
use super::{Corpus, Prover, Verifier, prove};
use lean_vm_verifier::MAX_CLAIMS;
use std::io::{self, Read, Write};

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

pub fn serve<P: Prover>(verifier: &Verifier) -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    while let Some((scheme, bytes)) = frame(&mut input)? {
        let valid = Corpus::checked::<P>(&bytes, scheme).and_then(|rows| {
            let inputs = rows.into_inputs();
            let expected = inputs.expected()?;
            Some((inputs, expected))
        });
        if let Some((inputs, expected)) = valid {
            let (claims, proof) = prove::<P>(verifier, inputs, &[], expected, io::stderr());
            let claims = claims.to_bytes();
            let proof = proof.to_bytes();
            out.write_all(&(claims.len() as u32).to_le_bytes())?;
            out.write_all(&(proof.len() as u32).to_le_bytes())?;
            out.write_all(&claims)?;
            out.write_all(&proof)?;
        } else {
            // Complete but invalid batch. The next frame is still unambiguous.
            out.write_all(&[0; 8])?;
        }
        out.flush()?;
    }
    Ok(())
}
