use super::*;
#[erasure(super::bounds_source)]
#[requires(4usize<=fanout && fanout<=32usize && fanout@%2==0 && height<=31usize)]
#[requires(power(fanout@,height@+1)<=u128::MAX@)]
#[ensures(result.0@==power(fanout@/2,height@+1)-1 && result.1@==power(fanout@,height@+1)-1)]
#[ensures(0u128<result.0 && result.0<=result.1)]
BOUNDS_ITEM

#[logic(open)]
pub fn shape(fanout:usize,height:usize,count:u64,root:bool)->bool {
    pearlite! {4<=fanout@ && fanout@<=32 && fanout@%2==0 && height@<=31
        && power(fanout@,height@+1)<=u128::MAX@
        && count@<=power(fanout@,height@+1)-1
        && (if root { if height==0usize {true} else {power(fanout@,height@)<=count@} }
            else {power(fanout@/2,height@+1)-1<=count@})
        && (height==0usize || power(fanout@,height@)<=18446744073709551616) }
}

#[check(ghost)]
#[requires(shape(fanout,height,count,root) && 0<height@)]
#[ensures(forall<child:u64> #[trigger(shape(fanout,height-1usize,child,false))] power(fanout@/2,height@)-1<=child@ && child@<=power(fanout@,height@)-1
    ==> 0<child@ && shape(fanout,height-1usize,child,false))]
pub fn child_shapes(fanout:usize,height:usize,count:u64,root:bool) {
    proof_assert!({power_geometry(fanout@/2,height@);power_geometry(fanout@,height@);
        true
    });
}

#[logic(open)]
pub fn selected_children(n:Int,maximum:Int,minimum:Int)->Int {
    pearlite! { let q=(n+maximum+1)/(maximum+1);if minimum>=q{minimum}else{q} }
}
#[check(ghost)]
#[ensures((count as u128)@==count@ && (children as u128)@==children@)]
pub fn widen_counts(count:u64,children:usize) {}
#[check(ghost)]
#[requires(4<=f && f<=32 && 0<=n && n<=u64::MAX@)]
#[requires(0<=minimum && minimum<=maximum && maximum<=u64::MAX@)]
#[requires(2*(minimum+1)<=maximum+1 && n+1<=f*(maximum+1))]
#[requires(2<=least && least<=f && least*(minimum+1)<=n+1)]
#[ensures((n+maximum+1)/(maximum+1)<=f)]
#[ensures(2<=selected_children(n,maximum,least) && selected_children(n,maximum,least)<=f)]
#[ensures(selected_children(n,maximum,least)*(minimum+1)<=n+1)]
#[ensures(n+1<=selected_children(n,maximum,least)*(maximum+1))]
pub fn child_count(f:Int,n:Int,minimum:Int,maximum:Int,least:Int) {
    proof_assert!({
        let d=maximum+1;let q=(n+d)/d;
        proof_assert!(0<d && 1<=q && (q-1)*d<n+1 && n+1<=q*d);
        proof_assert!(q<=f);
        if q>least {
            proof_assert!(2<=q && q*(minimum+1)<=2*(q-1)*(minimum+1));
            proof_assert!(2*(q-1)*(minimum+1)<n+1);
        }
    
        true
    });
}
#[check(ghost)]
#[requires(0<=minimum && minimum<=maximum && 2<=c)]
#[requires(n<=u64::MAX@)]
#[requires(c*(minimum+1)<=n+1 && n+1<=c*(maximum+1))]
#[ensures((n-(c-1))/c<u64::MAX@)]
#[ensures(forall<i:Int> 0<=i && i<c ==> minimum <=
    (n-(c-1))/c+(if i<(n-(c-1))%c{1}else{0}) &&
    (n-(c-1))/c+(if i<(n-(c-1))%c{1}else{0}) <= maximum)]
pub fn quotient_values(n:Int,c:Int,minimum:Int,maximum:Int) {
    proof_assert!({
        let p=n-(c-1);let base=p/c;let extra=p%c;
        proof_assert!(c*minimum<=p && p<=c*maximum);
        proof_assert!(minimum<=base && base<=maximum && 0<=extra && extra<c);
        proof_assert!(base==maximum ==> extra==0);
        proof_assert!(0<=p && base<=p && p<u64::MAX@);
    
        true
    });
}

#[erasure(super::child_sizes_source)]
#[requires(shape(fanout,height,count,root) && height>0usize)]
#[ensures(2<=result@.len() && result@.len()<=fanout@)]
#[ensures(result@.len()-1<=count@)]
#[ensures(forall<i:Int> 0<=i && i<result@.len() ==> 0<result@[i]@ && shape(fanout,height-1usize,result@[i],false))]
#[ensures(forall<i:Int> 0<=i && i<result@.len() ==> result@[i]@ ==
    (count@-(result@.len()-1))/result@.len()+
    (if i<(count@-(result@.len()-1))%result@.len() {1} else {0}))]
SIZES_ITEM

#[requires(shape(fanout,height,count,root) && height>0usize)]
#[ensures(sum(result@)+result@.len()-1==count@)]
pub fn joined_distribution(fanout:usize,height:usize,count:u64,root:bool)->Vec<u64> {
    let result=checked_sizes(fanout,height,count,root);
    proof_assert!({distribution_sum(result@,count@); sum(result@)+result@.len()-1==count@});
    result
}

#[logic]
#[requires(0<=extra && extra<=values.len())]
#[requires(forall<i:Int> 0<=i && i<values.len() ==> values[i]@==base+(if i<extra{1}else{0}))]
#[ensures(sum(values)==base*values.len()+extra)]
#[variant(values.len())]
pub fn uniform_sum(values:Seq<u64>,base:Int,extra:Int) {
    pearlite! { if values.len()>0 {uniform_sum(values.tail(),base,if extra>0{extra-1}else{0});} }
}
#[logic]
#[requires(0<values.len() && values.len()-1<=count)]
#[requires(forall<i:Int> 0<=i && i<values.len() ==> values[i]@==
    (count-(values.len()-1))/values.len()+(if i<(count-(values.len()-1))%values.len(){1}else{0}))]
#[ensures(sum(values)+values.len()-1==count)]
pub fn distribution_sum(values:Seq<u64>,count:Int) {
    pearlite! {uniform_sum(values,(count-(values.len()-1))/values.len(),(count-(values.len()-1))%values.len());}
}
