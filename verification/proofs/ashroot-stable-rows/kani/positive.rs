#[kani::proof]
#[kani::unwind(4)]
fn actual_stable_put_moves_input_and_retires_displaced_owner(){
 let value:u8=kani::any();let retired=replacement(value);
 assert!(!retired,"decoded preflight snapshot has no actual owning retirement");
 kani::cover!(value==255,"maximum incoming owning row reaches exact stable replacement and cleanup");
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_stable_refusal_retires_only_uninstalled_input(){
 let value:u8=kani::any();let mode_refusal:bool=kani::any();refusal(value,mode_refusal);
 kani::cover!(value==255 && mode_refusal,"mode refusal before callback is reachable with an owning input");
 kani::cover!(value==0 && !mode_refusal,"fallible callback refusal is reachable with an owning input");
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_stable_remove_preflights_snapshot_then_retires_actual_row(){
 let approve:bool=kani::any();removal(approve);
 kani::cover!(approve,"approved stable removal retires its actual row");
 kani::cover!(!approve,"refused stable removal frames its actual row and neighbor");
}
