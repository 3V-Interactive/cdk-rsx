// The decision/TLS items are emitted by the actual SDK root::expand. Catalog
// digestion is an explicit fixed-value fixture; no cryptographic theorem.
#[kani::proof]
#[kani::unwind(40)]
fn actual_generated_admission_replaces_the_gate() {
    let mode: i32=kani::any();
    let saved: [u8;32]=kani::any();
    assert!(__cdk_rsx_admit_digest(0,[0;32]));
    let accepted=__cdk_rsx_admit_digest(mode,saved);
    let expected=mode==0 || mode==1 && (saved==[0x11;32] || saved==[0x22;32]);
    kani::cover!(mode==0 && accepted,"install admission is reachable");
    kani::cover!(mode==1 && saved==[0x11;32] && accepted,"current admission is reachable");
    kani::cover!(mode==1 && saved==[0x22;32] && accepted,"predecessor admission is reachable");
    kani::cover!(mode==1 && !accepted,"digest rejection is reachable");
    kani::cover!(mode!=0 && mode!=1 && !accepted,"mode rejection is reachable");
    assert!(accepted==expected,"GENERATED_ADMISSION_EXACT_DECISION");
    assert!(__CDK_RSX_ADMITTED.get()==expected,"GENERATED_ADMISSION_GATE_EQUALS_DECISION");
}

#[kani::proof]
#[kani::unwind(40)]
fn negative_generated_admission_accepts_unknown_digest() {
    let accepted=__cdk_rsx_admit_digest(1,[0x33;32]);
    assert!(!accepted);
    assert!(__CDK_RSX_ADMITTED.get()==accepted);
    assert!(accepted,"NEGATIVE_GENERATED_UNKNOWN_DIGEST_ACCEPTED");
}
