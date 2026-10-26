//! Opt-in SIMD128 labels for the established complete ML-KEM cohort fixture.
//! Preparation, immutable encoded inputs and all retained-output checks are
//! delegated unchanged; the algorithm feature selects only its arithmetic leaf.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params};
#[path = "mlkem_simd/kat.rs"]
mod kat;

fn build(p: &Params, base: &str) -> Result<Box<dyn Operation>, String> {
    if !cdk_rsx_crypto_mlkem::SIMD128_FEATURE_ENABLED {
        return Err("ML-KEM SIMD128 candidate requires cdk-rsx-crypto-mlkem/simd128".into());
    }
    let case = super::mlkem::cases()
        .into_iter()
        .find(|c| c.id == base)
        .ok_or_else(|| format!("missing complete ML-KEM fixture {base}"))?;
    // Independent official full-output commitments are checked on the actual
    // selected target backend before admitting the ordinary fixture. They are
    // outside Operation::run and never warm a retained key context for it.
    if base.starts_with("mlkem512.") {
        kat::check512()?;
    } else {
        kat::check768()?;
    }
    (case.prepare)(p)
}

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "mlkem512.simd128-keygen",
            description: "ML-KEM512 SIMD128 arithmetic; full keygen from explicit public fixture seeds",
            prepare: |p| build(p, "mlkem512.keygen"),
        },
        Case {
            id: "mlkem768.simd128-keygen",
            description: "ML-KEM768 SIMD128 arithmetic; full keygen from explicit public fixture seeds",
            prepare: |p| build(p, "mlkem768.keygen"),
        },
        Case {
            id: "mlkem512.simd128-encapsulate-fresh-key",
            description: "ML-KEM512 SIMD128 arithmetic; checked independent key import for every record",
            prepare: |p| build(p, "mlkem512.encapsulate-fresh-key"),
        },
        Case {
            id: "mlkem768.simd128-encapsulate-fresh-key",
            description: "ML-KEM768 SIMD128 arithmetic; checked independent key import for every record",
            prepare: |p| build(p, "mlkem768.encapsulate-fresh-key"),
        },
        Case {
            id: "mlkem512.simd128-decapsulate-fresh-key",
            description: "ML-KEM512 SIMD128 arithmetic; checked independent key import and full standard rejection path for every record",
            prepare: |p| build(p, "mlkem512.decapsulate-fresh-key"),
        },
        Case {
            id: "mlkem768.simd128-decapsulate-fresh-key",
            description: "ML-KEM768 SIMD128 arithmetic; checked independent key import and full standard rejection path for every record",
            prepare: |p| build(p, "mlkem768.decapsulate-fresh-key"),
        },
        Case {
            id: "mlkem512.simd128-encapsulate-expanded-same-call-key",
            description: "ML-KEM512 SIMD128 arithmetic; one checked import/full expansion inside each complete repeated-key call",
            prepare: |p| build(p, "mlkem512.encapsulate-expanded-same-call-key"),
        },
        Case {
            id: "mlkem768.simd128-encapsulate-expanded-same-call-key",
            description: "ML-KEM768 SIMD128 arithmetic; one checked import/full expansion inside each complete repeated-key call",
            prepare: |p| build(p, "mlkem768.encapsulate-expanded-same-call-key"),
        },
        Case {
            id: "mlkem512.simd128-decapsulate-expanded-same-call-key",
            description: "ML-KEM512 SIMD128 arithmetic; one checked import/full expansion inside each call; full rejection path",
            prepare: |p| build(p, "mlkem512.decapsulate-expanded-same-call-key"),
        },
        Case {
            id: "mlkem768.simd128-decapsulate-expanded-same-call-key",
            description: "ML-KEM768 SIMD128 arithmetic; one checked import/full expansion inside each call; full rejection path",
            prepare: |p| build(p, "mlkem768.decapsulate-expanded-same-call-key"),
        },
    ]
}
