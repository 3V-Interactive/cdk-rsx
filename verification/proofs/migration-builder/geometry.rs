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
#[logic]
#[requires(2<=base && 0<=exponent && exponent<=32)]
#[ensures(1<=power(base,exponent))]
#[ensures(power(base,exponent)<= power(base*2,exponent))]
#[ensures(0<exponent ==> 2<=power(base,exponent) && 2*power(base,exponent)<=power(base*2,exponent))]
#[ensures(0<exponent ==> power(base,exponent-1)<=power(base,exponent))]
#[ensures(0<exponent ==> 2*power(base,exponent-1)<=power(base,exponent))]
#[variant(exponent)]
pub fn power_geometry(base:Int,exponent:Int) {
    pearlite! {
        if exponent>0 {
            power_geometry(base,exponent-1);
            proof_assert!(power(base,exponent)==base*power(base,exponent-1));
            proof_assert!(power(base*2,exponent)==(base*2)*power(base*2,exponent-1));
        }
    }
}

#[logic]
#[requires(shape(fanout,height,count,root) && 0<height@)]
#[ensures(forall<child:u64> power(fanout@/2,height@)-1<=child@ && child@<=power(fanout@,height@)-1
    ==> 0<child@ && shape(fanout,height-1usize,child,false))]
pub fn child_shapes(fanout:usize,height:usize,count:u64,root:bool) {
    pearlite! {power_geometry(fanout@/2,height@);power_geometry(fanout@,height@);}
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
