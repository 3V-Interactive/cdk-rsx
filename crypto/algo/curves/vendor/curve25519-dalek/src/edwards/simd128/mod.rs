// Four independent public equations. The lanes never add scalars or points
// belonging to different records. BSD-3-Clause; see SIMD128-SOURCE.json.
use super::EdwardsPoint;
use crate::backend::serial::wasm_simd128::field::Fe;
use crate::{constants, scalar::Scalar};

macro_rules! simd_fns {
    ($($f:item)*) => {$(
        #[inline]
        #[cfg_attr(any(target_arch = "wasm32", target_arch = "wasm64"), target_feature(enable = "simd128"))]
        $f
    )*};
}
pub(super) mod dense;

#[derive(Clone, Copy)]
struct Extended {
    x: Fe,
    y: Fe,
    z: Fe,
    t: Fe,
}
#[derive(Clone, Copy)]
struct Projective {
    x: Fe,
    y: Fe,
    z: Fe,
}
struct Completed {
    x: Fe,
    y: Fe,
    z: Fe,
    t: Fe,
}
#[derive(Clone, Copy)]
struct Niels {
    plus: Fe,
    minus: Fe,
    z: Fe,
    t2d: Fe,
}
struct Affine {
    plus: Fe,
    minus: Fe,
    t2d: Fe,
}

impl Extended {
    simd_fns! {
    fn from_points(points: &[EdwardsPoint;4]) -> Self {
        Self {
            x: Fe::from_fields(points.each_ref().map(|p| &p.X)),
            y: Fe::from_fields(points.each_ref().map(|p| &p.Y)),
            z: Fe::from_fields(points.each_ref().map(|p| &p.Z)),
            t: Fe::from_fields(points.each_ref().map(|p| &p.T)),
        }
    }
    fn points(&self) -> [EdwardsPoint;4] {
        let x=self.x.fields();let y=self.y.fields();let z=self.z.fields();let t=self.t.fields();
        core::array::from_fn(|i| EdwardsPoint{X:x[i],Y:y[i],Z:z[i],T:t[i]})
    }
    fn projective(&self) -> Projective { Projective{x:self.x,y:self.y,z:self.z} }
    fn niels(&self) -> Niels {
        let d2=Fe::from_fields([&constants::EDWARDS_D2;4]);
        Niels{plus:self.y.add(&self.x),minus:self.y.sub(&self.x),z:self.z,t2d:self.t.mul(&d2)}
    }
    fn add(&self, p: &Niels) -> Completed {
        let pp=self.y.add(&self.x).mul(&p.plus);
        let mm=self.y.sub(&self.x).mul(&p.minus);
        let tt=self.t.mul(&p.t2d);
        let zz=self.z.mul(&p.z);let zz=zz.add(&zz);
        Completed{x:pp.sub(&mm),y:pp.add(&mm),z:zz.add(&tt),t:zz.sub(&tt)}
    }
    fn add_affine(&self, p: &Affine) -> Completed {
        let pp=self.y.add(&self.x).mul(&p.plus);
        let mm=self.y.sub(&self.x).mul(&p.minus);
        let tt=self.t.mul(&p.t2d);let zz=self.z.add(&self.z);
        Completed{x:pp.sub(&mm),y:pp.add(&mm),z:zz.add(&tt),t:zz.sub(&tt)}
    }
    }
}
impl Completed {
    simd_fns! {
    fn extended(&self) -> Extended {
        Extended{x:self.x.mul(&self.t),y:self.y.mul(&self.z),z:self.z.mul(&self.t),t:self.x.mul(&self.y)}
    }
    fn projective(&self) -> Projective {
        Projective{x:self.x.mul(&self.t),y:self.y.mul(&self.z),z:self.z.mul(&self.t)}
    }
    }
}
impl Projective {
    simd_fns! {
    fn identity() -> Self {Self{x:Fe::zero(),y:Fe::one(),z:Fe::one()}}
    fn double(&self) -> Completed {
        let xx=self.x.square();let yy=self.y.square();let zz=self.z.square();let zz=zz.add(&zz);
        let xy=self.x.add(&self.y).square();let plus=yy.add(&xx);let minus=yy.sub(&xx);
        Completed{x:xy.sub(&plus),y:plus,z:minus,t:zz.sub(&minus)}
    }
    fn extended(&self) -> Extended {
        Extended{x:self.x.mul(&self.z),y:self.y.mul(&self.z),z:self.z.square(),t:self.x.mul(&self.y)}
    }
    }
}
impl Niels {
    simd_fns! {
    fn identity() -> Self {Self{plus:Fe::one(),minus:Fe::one(),z:Fe::one(),t2d:Fe::zero()}}
    fn neg(&self) -> Self {Self{plus:self.minus,minus:self.plus,z:self.z,t2d:self.t2d.neg()}}
    fn select(table: &[Self;17], digits: [i8;4]) -> Self {
        let index=digits.map(|d| if d==0 {16} else if d>0 {(d as usize)/2} else {8+((-d) as usize)/2});
        let [a,b,c,d]=index.map(|i| &table[i]);
        Self {
            plus:Fe::select(&a.plus,&b.plus,&c.plus,&d.plus),
            minus:Fe::select(&a.minus,&b.minus,&c.minus,&d.minus),
            z:Fe::select(&a.z,&b.z,&c.z,&d.z),
            t2d:Fe::select(&a.t2d,&b.t2d,&c.t2d,&d.t2d),
        }
    }
    }
}
impl Affine {
    simd_fns! {
    fn base(digits: [i8;4]) -> Self {
        use crate::{backend::serial::curve_models::AffineNielsPoint,traits::Identity};
        let selected=digits.map(|d| {
            if d==0 {AffineNielsPoint::identity()}
            else {
                let p=constants::AFFINE_ODD_MULTIPLES_OF_BASEPOINT.0[(d.unsigned_abs() as usize)/2];
                if d<0 {-&p} else {p}
            }
        });
        Self {
            plus:Fe::from_fields(selected.each_ref().map(|p| &p.y_plus_x)),
            minus:Fe::from_fields(selected.each_ref().map(|p| &p.y_minus_x)),
            t2d:Fe::from_fields(selected.each_ref().map(|p| &p.xy2d)),
        }
    }
    }
}

simd_fns! {
pub(super) fn mul(a: &[Scalar;4], points: &[EdwardsPoint;4], b: &[Scalar;4]) -> [EdwardsPoint;4] {
    // Same width-five A and width-eight B NAF equation as serial Dalek, with
    // separate digits, points and outputs for each public record.
    let an=a.map(|s| s.non_adjacent_form(5));
    let bn=b.map(|s| s.non_adjacent_form(8));
    let p=Extended::from_points(points);
    let twice=p.projective().double().extended();
    let mut table=[Niels::identity();17];
    table[0]=p.niels();table[8]=table[0].neg();
    for i in 1..8 {
        table[i]=twice.add(&table[i-1]).extended().niels();
        table[i+8]=table[i].neg();
    }
    let mut highest=0;
    for i in (0..256).rev() {
        if (0..4).any(|lane| an[lane][i]!=0 || bn[lane][i]!=0) {highest=i;break;}
    }
    let mut result=Projective::identity();
    for bit in (0..=highest).rev() {
        let mut t=result.double();
        let ad=core::array::from_fn(|lane| an[lane][bit]);
        let bd=core::array::from_fn(|lane| bn[lane][bit]);
        if ad.iter().any(|d| *d!=0) {t=t.extended().add(&Niels::select(&table,ad));}
        if bd.iter().any(|d| *d!=0) {t=t.extended().add_affine(&Affine::base(bd));}
        result=t.projective();
    }
    result.extended().points()
}
}
