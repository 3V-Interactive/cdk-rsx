from pathlib import Path
base=Path(__file__).resolve().parents[1]/'src/backend/serial/wasm_simd128'
header='''// Four independent field elements per SIMD128 vector; no point/scalar policy.
// Local adaptation of the vendored Dalek serial32 radix25.5 formulas, BSD-3-Clause.
// See SIMD128-SOURCE.json and the crate LICENSE.
'''
attrs='''#[inline]
#[cfg_attr(any(target_arch = "wasm32", target_arch = "wasm64"), target_feature(enable = "simd128"))]
'''
s=header+'''#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
pub(crate) type V = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
pub(crate) type V = [u32; 4];
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
type H = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
type H = [u64; 2];
#[derive(Clone, Copy)]
pub(crate) struct Wide(pub H, pub H);
'''
ops={
 'add':('u32x4_add(a, b)','core::array::from_fn(|i| a[i] + b[i])'),
 'sub':('u32x4_sub(a, b)','core::array::from_fn(|i| a[i] - b[i])'),
 'scale':('u32x4_mul(a, u32x4_splat(b))','core::array::from_fn(|i| a[i] * b)'),
}
for name,(wasm,native) in ops.items():
 param='a: V, b: u32' if name=='scale' else 'a: V, b: V'
 s+=attrs+f'''pub(crate) fn {name}({param}) -> V {{
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] {{ {wasm} }}
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] {{ {native} }}
}}
'''
s+=attrs+'''pub(crate) fn pack(a: [u32;4]) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] { u32x4(a[0], a[1], a[2], a[3]) }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] { a }
}
'''+attrs+'''pub(crate) fn unpack(a: V) -> [u32;4] {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] {
        [u32x4_extract_lane::<0>(a), u32x4_extract_lane::<1>(a), u32x4_extract_lane::<2>(a), u32x4_extract_lane::<3>(a)]
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] { a }
}
'''+attrs+'''pub(crate) fn choose(a: V, b: V, c: V, d: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] {
        let lo = i32x4_shuffle::<0,5,0,5>(a,b);
        let hi = i32x4_shuffle::<2,7,2,7>(c,d);
        i32x4_shuffle::<0,1,4,5>(lo,hi)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] { [a[0],b[1],c[2],d[3]] }
}
'''+attrs+'''pub(crate) fn widen(a: V) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] { Wide(u64x2_extend_low_u32x4(a), u64x2_extend_high_u32x4(a)) }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] { Wide([a[0] as u64,a[1] as u64], [a[2] as u64,a[3] as u64]) }
}
'''+attrs+'''pub(crate) fn narrow(a: Wide) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] { i32x4_shuffle::<0,2,4,6>(a.0,a.1) }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] {
        [u32::try_from(a.0[0]).unwrap(),u32::try_from(a.0[1]).unwrap(),u32::try_from(a.1[0]).unwrap(),u32::try_from(a.1[1]).unwrap()]
    }
}
'''+attrs+'''pub(crate) fn product(a: V, b: V) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] {
        // Exact unsigned 32x32 ->64 products. Never replace with low32 mul.
        Wide(u64x2_extmul_low_u32x4(a,b),u64x2_extmul_high_u32x4(a,b))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] {
        Wide([a[0] as u64*b[0] as u64,a[1] as u64*b[1] as u64], [a[2] as u64*b[2] as u64,a[3] as u64*b[3] as u64])
    }
}
'''
for name,param,wasm,native in [
 ('wadd','a: Wide, b: Wide','Wide(u64x2_add(a.0,b.0),u64x2_add(a.1,b.1))','Wide(core::array::from_fn(|i| a.0[i]+b.0[i]),core::array::from_fn(|i| a.1[i]+b.1[i]))'),
 ('wshr','a: Wide, bits: u32','Wide(u64x2_shr(a.0,bits),u64x2_shr(a.1,bits))','Wide(core::array::from_fn(|i| a.0[i]>>bits),core::array::from_fn(|i| a.1[i]>>bits))'),
 ('wshl','a: Wide, bits: u32','Wide(u64x2_shl(a.0,bits),u64x2_shl(a.1,bits))','Wide(core::array::from_fn(|i| a.0[i]<<bits),core::array::from_fn(|i| a.1[i]<<bits))'),
 ('wmask','a: Wide, bits: u32','{let m=u64x2_splat((1u64<<bits)-1); Wide(v128_and(a.0,m),v128_and(a.1,m))}','Wide(core::array::from_fn(|i| a.0[i]&((1u64<<bits)-1)),core::array::from_fn(|i| a.1[i]&((1u64<<bits)-1)))')]:
 s+=attrs+f'''pub(crate) fn {name}({param}) -> Wide {{
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] {{ {wasm} }}
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] {{ {native} }}
}}
'''
(base/'lanes.rs').write_text(s)
s=header+'''use super::lanes::*;
use crate::field::FieldElement;
#[derive(Clone, Copy)]
pub(crate) struct Fe(pub [V;10]);
'''+attrs+'''fn carry(z: &mut [Wide;10], i: usize) {
    let bits=if i%2==0 {26} else {25};
    z[i+1]=wadd(z[i+1],wshr(z[i],bits));
    z[i]=wmask(z[i],bits);
}
'''+attrs+'''pub(crate) fn reduce(mut z: [Wide;10]) -> Fe {
    // The exact serial32 carry schedule and bounds, applied independently to
    // all four u64 lanes. Input products fit u64; the final narrow is exact.
    carry(&mut z,0);carry(&mut z,4);
    carry(&mut z,1);carry(&mut z,5);
    carry(&mut z,2);carry(&mut z,6);
    carry(&mut z,3);carry(&mut z,7);
    carry(&mut z,4);carry(&mut z,8);
    let c=wshr(z[9],25);
    let c19=wadd(wadd(wshl(c,4),wshl(c,1)),c);
    z[0]=wadd(z[0],c19);
    z[9]=wmask(z[9],25);
    carry(&mut z,0);
    Fe(core::array::from_fn(|i| narrow(z[i])))
}
impl Fe {
'''
methods={
'pub fn zero() -> Self':'Self([pack([0;4]);10])',
'pub fn one() -> Self':'let mut x=Self::zero();x.0[0]=pack([1;4]);x',
'pub fn from_fields(x: [&FieldElement;4]) -> Self':'''#[cfg(all(curve25519_dalek_bits = "32", not(curve25519_dalek_backend = "fiat")))]
    { return Self::from_limbs(x.map(|f| &f.0)); }
    #[cfg(not(all(curve25519_dalek_bits = "32", not(curve25519_dalek_backend = "fiat"))))]
    {let bytes=x.map(FieldElement::as_bytes);
    let mut shift=0;
    Self(core::array::from_fn(|i| {
        let bits=if i%2==0 {26} else {25};
        let value=pack(core::array::from_fn(|lane| {
            let mut v=0u32;
            for b in 0..bits {v|=(((bytes[lane][(shift+b)/8]>>((shift+b)%8))&1) as u32)<<b;}
            v
        }));
        shift+=bits;value
    }))}''',
'pub fn fields(&self) -> [FieldElement;4]':'''let limbs=self.0.map(|value| unpack(value));
    #[cfg(all(curve25519_dalek_bits = "32", not(curve25519_dalek_backend = "fiat")))]
    { return core::array::from_fn(|lane| FieldElement::from_limbs(core::array::from_fn(|i| limbs[i][lane]))); }
    #[cfg(not(all(curve25519_dalek_bits = "32", not(curve25519_dalek_backend = "fiat"))))]
    {
    core::array::from_fn(|lane| {
        let mut h=core::array::from_fn::<u64,10,_>(|i| limbs[i][lane] as u64);
        // Serialization only; arithmetic uses the vector carry schedule.
        for _ in 0..3 {
            for i in 0..9 {let bits=if i%2==0 {26} else {25};h[i+1]+=h[i]>>bits;h[i]&=(1u64<<bits)-1;}
            h[0]+=19*(h[9]>>25);h[9]&=(1<<25)-1;
        }
        let mut bytes=[0u8;32];let mut shift=0;
        for i in 0..10 {let bits=if i%2==0 {26} else {25};
            for b in 0..bits {bytes[(shift+b)/8]|=(((h[i]>>b)&1) as u8)<<((shift+b)%8);}
            shift+=bits;
        }
        FieldElement::from_bytes(&bytes)
    })}''',
'pub fn add(&self, b: &Self) -> Self':'Self(core::array::from_fn(|i| add(self.0[i],b.0[i])))',
'pub fn sub(&self, b: &Self) -> Self':'''let limbs=core::array::from_fn(|i| {
        let p=if i==0 {(1u32<<26)-19} else if i%2==0 {(1<<26)-1} else {(1<<25)-1};
        widen(sub(add(self.0[i],pack([p<<4;4])),b.0[i]))
    });reduce(limbs)''',
'pub fn neg(&self) -> Self':'Self::zero().sub(self)',
'pub fn select(a: &Self,b: &Self,c: &Self,d: &Self) -> Self':'Self(core::array::from_fn(|i| choose(a.0[i],b.0[i],c.0[i],d.0[i])))',
'pub fn from_limbs(limbs: [&[u32;10];4]) -> Self':'Self(core::array::from_fn(|i| pack(core::array::from_fn(|lane| limbs[lane][i]))))',
}
for sig,body in methods.items():s+=attrs+sig+' {\n'+body+'\n}\n'
def sum_tree(terms):
 if len(terms)==1:return terms[0]
 h=len(terms)//2
 return 'wadd('+sum_tree(terms[:h])+','+sum_tree(terms[h:])+')'
for square in [False,True]:
 sig='pub fn square(&self) -> Self' if square else 'pub fn mul(&self,b: &Self) -> Self'
 s+=attrs+sig+' {\nlet x=&self.0;\nlet y=x;\n' if square else attrs+sig+' {\nlet x=&self.0;\nlet y=&b.0;\n'
 for i in range(1,10,2):s+=f'let x{i}_2=add(x[{i}],x[{i}]);\n'
 for i in range(1,10):s+=f'let y{i}_19=scale(y[{i}],19);\n'
 for k in range(10):
  terms=[]
  for i in range(10):
   j=(k-i)%10
   if square and i>j:continue
   a=f'x{i}_2' if i%2==1 and j%2==1 else f'x[{i}]'
   b=f'y{j}_19' if i+j>=10 else f'y[{j}]'
   t=f'product({a},{b})'
   if square and i!=j:t=f'wadd({t},{t})'
   terms.append(t)
  s+=f'let z{k}='+sum_tree(terms)+';\n'
 s+='reduce(['+','.join('z'+str(k) for k in range(10))+'])\n}\n'
s+='}\n'
start=s.index('pub fn square')
for j in range(1,5):
 s=s[:start]+s[start:].replace(f'let y{j}_19=scale(y[{j}],19);\n','')
(base/'field.rs').write_text(s)
import subprocess
subprocess.run(['rustfmt','--edition','2021',str(base/'field.rs'),str(base/'lanes.rs')],check=True)
