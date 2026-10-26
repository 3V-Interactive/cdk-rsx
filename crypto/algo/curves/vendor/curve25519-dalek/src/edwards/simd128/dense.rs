//! Dense public addition queues for independent strict equations. A record ID
//! appears at most once in each phase; A completes before B and both phases
//! complete before any record begins the next doubling.
use super::*;
use crate::{backend::serial::wasm_simd128::lanes, edwards::Simd128Equation, traits::Identity};
use alloc::{boxed::Box, vec::Vec};

type RawFe = [u32; 10];
#[derive(Clone, Copy)]
struct RawPoint([RawFe; 4]);
#[derive(Clone, Copy)]
struct RawNiels([RawFe; 4]);
const ZERO: RawFe = [0; 10];
const ONE: RawFe = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const IDENTITY: RawPoint = RawPoint([ZERO, ONE, ONE, ONE]);
const IDENTITY_NIELS: RawNiels = RawNiels([ONE, ONE, ONE, ZERO]);

struct Workspace {
    state: Vec<RawPoint>,
    table: Vec<RawNiels>,
    an: Vec<[i8; 256]>,
    bn: Vec<[i8; 256]>,
    jobs: Vec<usize>,
}

// Keep only small Vec descriptors in this factory's stack frame. Each backing
// Vec is initialized directly on the heap; there is no giant boxed array copy.
#[inline(never)]
fn allocate(count: usize) -> Box<Workspace> {
    Box::new(Workspace {
        state: alloc::vec![IDENTITY;count],
        table: alloc::vec![IDENTITY_NIELS;16*count],
        an: Vec::with_capacity(count),
        bn: Vec::with_capacity(count),
        jobs: Vec::with_capacity(count),
    })
}

simd_fns! {
fn gather_fe(values: [&RawFe;4]) -> Fe {Fe::from_limbs(values)}
fn raw_fields(values: [&Fe;4]) -> [RawPoint;4] {
    let limbs=values.map(|f| f.0.map(|value| lanes::unpack(value)));
    core::array::from_fn(|lane| RawPoint(core::array::from_fn(|coord| core::array::from_fn(|limb| limbs[coord][limb][lane]))))
}
fn gather_point(state: &[RawPoint], ids: &[usize]) -> Completed {
    let rows=core::array::from_fn::<_,4,_>(|lane| ids.get(lane).map_or(&IDENTITY,|id|&state[*id]));
    Completed {
        x:gather_fe(rows.map(|p|&p.0[0])),y:gather_fe(rows.map(|p|&p.0[1])),
        z:gather_fe(rows.map(|p|&p.0[2])),t:gather_fe(rows.map(|p|&p.0[3])),
    }
}
fn scatter_point(state: &mut [RawPoint], ids: &[usize], value: &Completed) {
    let values=raw_fields([&value.x,&value.y,&value.z,&value.t]);
    for (lane,id) in ids.iter().enumerate() {state[*id]=values[lane];}
}
fn gather_niels(table: &[RawNiels], ids: &[usize], digits: [i8;4]) -> Niels {
    let rows=core::array::from_fn::<_,4,_>(|lane| ids.get(lane).map_or(&IDENTITY_NIELS,|id|{
        let d=digits[lane];
        let index=if d>0 {(d as usize)/2} else {8+(d.unsigned_abs() as usize)/2};
        &table[16*id+index]
    }));
    Niels {
        plus:gather_fe(rows.map(|p|&p.0[0])),minus:gather_fe(rows.map(|p|&p.0[1])),
        z:gather_fe(rows.map(|p|&p.0[2])),t2d:gather_fe(rows.map(|p|&p.0[3])),
    }
}
fn prepare_tables(equations: &[Simd128Equation], table: &mut [RawNiels]) {
    for (group_index, group) in equations.chunks(4).enumerate() {
        let points=core::array::from_fn(|lane|group.get(lane).map_or(EdwardsPoint::identity(),|e|e.point));
        let point=Extended::from_points(&points);
        let twice=point.projective().double().extended();
        let mut previous=point.niels();
        for odd in 0..8 {
            if odd>0 {previous=twice.add(&previous).extended().niels();}
            let negative=previous.neg();
            let pos=raw_fields([&previous.plus,&previous.minus,&previous.z,&previous.t2d]);
            let neg=raw_fields([&negative.plus,&negative.minus,&negative.z,&negative.t2d]);
            for lane in 0..group.len() {
                let start=(4*group_index+lane)*16;
                table[start+odd]=RawNiels(pos[lane].0);
                table[start+odd+8]=RawNiels(neg[lane].0);
            }
        }
    }
}

pub(crate) fn mul(equations: &[Simd128Equation]) -> Option<Vec<EdwardsPoint>> {
    let count=equations.len();
    if count>500 {return None;}
    if count==0 {return Some(Vec::new());}
    let mut workspace=allocate(count);
    let mut highest=0;
    for equation in equations {
        let an=equation.a.non_adjacent_form(5);let bn=equation.b.non_adjacent_form(8);
        for bit in (highest+1..256).rev() {if an[bit]!=0 || bn[bit]!=0 {highest=bit;break;}}
        workspace.an.push(an);workspace.bn.push(bn);
    }
    prepare_tables(equations,&mut workspace.table);
    for bit in (0..=highest).rev() {
        // Doubling barrier: all records finish before A jobs are admitted.
        for start in (0..count).step_by(4) {
            let ids:[usize;4]=core::array::from_fn(|lane|start+lane);
            let ids=&ids[..core::cmp::min(4,count-start)];
            let point=gather_point(&workspace.state,ids).projective().double();
            scatter_point(&mut workspace.state,ids,&point);
        }
        for base in [false,true] {
            workspace.jobs.clear();
            for id in 0..count {
                let digit=if base {workspace.bn[id][bit]} else {workspace.an[id][bit]};
                if digit!=0 {workspace.jobs.push(id);}
            }
            for first in (0..workspace.jobs.len()).step_by(4) {
                let end=core::cmp::min(first+4,workspace.jobs.len());
                let ids=&workspace.jobs[first..end];
                let digits=core::array::from_fn(|lane|ids.get(lane).map_or(0,|id|if base {workspace.bn[*id][bit]} else {workspace.an[*id][bit]}));
                let point=gather_point(&workspace.state,ids).extended();
                let completed=if base {point.add_affine(&Affine::base(digits))}
                    else {point.add(&gather_niels(&workspace.table,ids,digits))};
                // All active IDs in this group are distinct and were gathered
                // before any write; an identity tail never overwrites a record.
                scatter_point(&mut workspace.state,ids,&completed);
            }
        }
    }
    let mut output=Vec::with_capacity(count);
    for start in (0..count).step_by(4) {
        let ids:[usize;4]=core::array::from_fn(|lane|start+lane);
        let actual=core::cmp::min(4,count-start);
        let points=gather_point(&workspace.state,&ids[..actual]).extended().points();
        output.extend_from_slice(&points[..actual]);
    }
    Some(output)
}
}
