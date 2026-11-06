use super::*;
struct Token {id:u8,value:u8}
impl Drop for Token {fn drop(&mut self){must(with_storage(|s|s.retire_edge(self.id)));}}
#[kani::proof]
#[kani::unwind(7)]
fn finite_sequence_order_length_and_exact_moves() {
    reset();let fields:[u8;6]=kani::any();let changed:u8=kani::any();
    let mut v=tiny::Vec::new();
    assert!(v.len()==0 && v.pop().is_none() && v.last_mut().is_none(),"MIGRATION_VECTOR_EMPTY_LAWS");
    for i in 0..6 {v.push(Token{id:i as u8,value:fields[i]});}
    assert!(v.len()==6 && v[0].value==fields[0] && v[5].value==fields[5],"MIGRATION_VECTOR_PUSH_LENGTH_ORDER");
    let popped=v.pop().unwrap();
    assert!(popped.id==5 && popped.value==fields[5] && v.len()==5,"MIGRATION_VECTOR_POP_MOVES_LAST");
    v.last_mut().unwrap().value=changed;v.push(popped);
    let mut position=0;
    for token in v.iter() {
        assert!(token.id==position as u8 && token.value==if position==4 {changed} else {fields[position]},"MIGRATION_VECTOR_BORROWED_ORDER");position+=1;
    }
    assert!(position==6 && retired()==[0;10],"MIGRATION_VECTOR_BORROW_NO_RETIREMENT");
    kani::cover!(fields[5]==255 && changed==7,"finite vector fills all six slots and preserves a maximum scalar");
    let collected:tiny::Vec<_>=v.into_iter().collect();
    assert!(collected.len()==6 && retired()==[0;10],"MIGRATION_VECTOR_COLLECT_MOVES_WITHOUT_RETIREMENT");
    for i in 0..6 {assert!(collected[i].id==i as u8 && collected[i].value==if i==4 {changed} else {fields[i]},"MIGRATION_VECTOR_CONSUMING_ORDER");}
    let mut iter=collected.into_iter();drop(iter.next().unwrap());
    assert!(retired()==[1,0,0,0,0,0,0,0,0,0],"MIGRATION_VECTOR_CONSUMED_TOKEN_RETIRES_ONCE");
    drop(iter);
    assert!(retired()==[1,1,1,1,1,1,0,0,0,0],"MIGRATION_VECTOR_REMAINING_TOKENS_RETIRE_ONCE");
    kani::cover!(retired()[5]==1,"partially consumed iterator drops every remaining token exactly once");
}
#[kani::proof]
#[kani::unwind(7)]
fn finite_sequence_refuses_seventh_slot() {
    let mut v=tiny::Vec::new();for i in 0u8..6 {v.push(i);}
    assert!(v.len()==6,"MIGRATION_VECTOR_NEGATIVE_REACHES_CAPACITY");
    v.push(6);
}
