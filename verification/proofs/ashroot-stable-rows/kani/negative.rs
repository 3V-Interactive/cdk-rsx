#[kani::proof]
#[kani::unwind(4)]
fn negative_decoded_stable_snapshot_retires_actual_owner(){
 let retired=replacement(255);
 kani::cover!(!retired,"complete replacement cleanup follows an inert decoded snapshot");
 assert!(retired,"NEGATIVE_CONTROL_STABLE_SNAPSHOT_RETIRES_OWNER");
}
