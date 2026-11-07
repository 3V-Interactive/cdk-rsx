#![allow(dead_code,unused_imports)]
use creusot_std::{prelude::*, ghost::resource::Resource,logic::ra::{RA,UnitRA}};

#[check(ghost)]
#[requires((*a).op(*b).and_then_logic(|ab:R|ab.op(*c)) == Some(input@))]
#[ensures(result.0.id()==input.id() && result.1.id()==input.id() && result.2.id()==input.id())]
#[ensures(result.0@==*a && result.1@==*b && result.2@==*c)]
pub fn partition<R:RA>(input:Resource<R>,a:Snapshot<R>,b:Snapshot<R>,c:Snapshot<R>)->(Resource<R>,Resource<R>,Resource<R>){
    proof_assert!({R::associative(*a,*b,*c); (*b).op(*c).and_then_logic(|bc:R|(*a).op(bc)) == Some(input@)});
    let bc=snapshot!((*b).op(*c).unwrap_logic());
    let (left,rest)=input.split(a,bc);
    let (middle,right)=rest.split(b,c);
    (left,middle,right)
}

#[logic(open)]
pub fn combine<R:RA>(left:Option<R>,right:Option<R>)->Option<R> {
    pearlite! {match (left,right) {(Some(a),Some(b))=>a.op(b),_=>None}}
}
#[logic(open)]
#[variant(chunks.len())]
pub fn fold<R:UnitRA>(chunks:Seq<R>)->Option<R> {
    pearlite! {if chunks.len()==0 {Some(R::unit())} else {match fold(chunks.tail()) {Some(tail)=>chunks[0].op(tail),None=>None}}}
}
#[logic]
#[requires(prefix.len()>0)]
#[ensures(prefix.concat(suffix)[0]==prefix[0])]
#[ensures(prefix.concat(suffix).tail()==prefix.tail().concat(suffix))]
pub fn append_head<R>(prefix:Seq<R>,suffix:Seq<R>) {}

#[logic]
#[ensures(fold(prefix.concat(suffix))==combine(fold(prefix),fold(suffix)))]
#[variant(prefix.len())]
pub fn fold_append<R:UnitRA>(prefix:Seq<R>,suffix:Seq<R>) {
    pearlite! {
        if prefix.len()>0 {
            append_head(prefix,suffix);
            fold_append(prefix.tail(),suffix);
            match (fold(prefix.tail()),fold(suffix)) {
                (Some(a),Some(b))=>R::associative(prefix[0],a,b),
                _=>(),
            }
        } else {
            proof_assert!(prefix.concat(suffix).ext_eq(suffix));
            match fold(suffix) {Some(value)=>R::commutative(R::unit(),value),None=>()}
        }
    }
}

#[check(ghost)]
#[requires(fold((*left).concat(*middle).concat(*right))==Some(input@))]
#[ensures(result.0.id()==input.id() && result.1.id()==input.id() && result.2.id()==input.id())]
#[ensures(Some(result.0@)==fold(*left) && Some(result.1@)==fold(*middle) && Some(result.2@)==fold(*right))]
pub fn partition_chunks<R:UnitRA>(input:Resource<R>,left:Snapshot<Seq<R>>,middle:Snapshot<Seq<R>>,right:Snapshot<Seq<R>>)->(Resource<R>,Resource<R>,Resource<R>) {
    proof_assert!({fold_append((*left).concat(*middle),*right); fold((*left).concat(*middle).concat(*right))==combine(fold((*left).concat(*middle)),fold(*right))});
    proof_assert!({fold_append(*left,*middle); fold((*left).concat(*middle))==combine(fold(*left),fold(*middle))});
    partition(input,snapshot!(fold(*left).unwrap_logic()),snapshot!(fold(*middle).unwrap_logic()),snapshot!(fold(*right).unwrap_logic()))
}

#[logic]
#[requires(0<=cut && cut+2<=chunks.len())]
#[ensures(chunks.subsequence(0,cut).concat(chunks.subsequence(cut,cut+2)).concat(chunks.subsequence(cut+2,chunks.len()))==chunks)]
pub fn cut_three<R>(chunks:Seq<R>,cut:Int) {
    pearlite! {
        let joined=chunks.subsequence(0,cut).concat(chunks.subsequence(cut,cut+2)).concat(chunks.subsequence(cut+2,chunks.len()));
        proof_assert!(joined.len()==chunks.len());
        proof_assert!(forall<i:Int> 0<=i && i<chunks.len() ==> joined[i]==chunks[i]);
        proof_assert!(joined.ext_eq(chunks));
    }
}

#[logic(open)]
pub fn pair<R:UnitRA>(value:R)->Seq<R> {Seq::singleton(value).concat(Seq::singleton(R::unit()))}

#[logic]
#[ensures(fold(pair(value))==Some(value))]
pub fn fold_pair<R:UnitRA>(value:R) {
    pearlite! {
        proof_assert!(pair(value).tail()==Seq::singleton(R::unit()));
        proof_assert!(pair(value).tail().tail().len()==0);
        let _=R::unit();
    }
}

#[logic]
#[ensures(result==pair(a).concat(pair(b)).concat(pair(c).concat(pair(d))))]
#[ensures(result.len()==8)]
#[ensures(forall<q:Int> 0<=q && q<4 ==> result[2*q]==if q==0{a}else if q==1{b}else if q==2{c}else{d})]
#[ensures(forall<q:Int> 0<=q && q<4 ==> result[2*q+1]==R::unit())]
#[ensures(result.subsequence(0,4)==pair(a).concat(pair(b)))]
#[ensures(result.subsequence(4,6)==pair(c) && result.subsequence(6,8)==pair(d))]
pub fn four_pairs<R:UnitRA>(a:R,b:R,c:R,d:R)->Seq<R> {
    pearlite! {
        let result=pair(a).concat(pair(b)).concat(pair(c).concat(pair(d)));
        proof_assert!(result.subsequence(0,4).ext_eq(pair(a).concat(pair(b))));
        proof_assert!(result.subsequence(4,6).ext_eq(pair(c)));
        proof_assert!(result.subsequence(6,8).ext_eq(pair(d)));
        result
    }
}
