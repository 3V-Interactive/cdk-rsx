#![allow(dead_code)]
mod lanes;
mod field;
use field::PublicField4 as F;
use lanes::Word;
use std::io::{self, BufRead, Write};
fn emit(out: &mut impl Write, f: F) {
    for bytes in f.to_canonical_bytes() {
        for byte in bytes { write!(out, "{byte:02x}").unwrap(); }
        write!(out, " ").unwrap();
    }
}
fn main() {
    let a = Word::from([u32::MAX,0x80000000,0x7fffffff,0x12345678]);
    let b = Word::from([1,2,3,4]);
    assert_eq!((a*b).narrow().array(),[u32::MAX,0,0x7ffffffd,0x48d159e0]);
    assert_eq!(a.gt(Word::splat(0x7fffffff)).bits(),3);
    assert_eq!((a.widen()>>32).narrow().array(),[0;4]);
    let mut out=io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line=line.unwrap();
        let mut words=line.split_whitespace();
        let mode=words.next().unwrap();
        let mask=words.next().unwrap().parse::<u8>().unwrap();
        let mut a=[[0u32;10];4];let mut b=a;
        for array in [&mut a,&mut b] {
            for lane in array.iter_mut() {
                for value in lane { *value=words.next().unwrap().parse().unwrap(); }
            }
        }
        assert!(words.next().is_none());
        let a=F(core::array::from_fn(|i|Word::from(core::array::from_fn(|j|a[j][i]))));
        let b=F(core::array::from_fn(|i|Word::from(core::array::from_fn(|j|b[j][i]))));
        emit(&mut out,a);
        write!(out,"{} ",a.zero_mask()).unwrap();
        emit(&mut out,a.normalize_weak());
        if mode=="M" {
            emit(&mut out,a.mul(&b));emit(&mut out,a.square());
            emit(&mut out,a.add(&b));emit(&mut out,a.negate(8));
            emit(&mut out,F::select(&a,&b,mask));
            write!(out,"{}",a.add(&a.negate(8)).zero_mask()).unwrap();
        }
        writeln!(out).unwrap();
    }
}
