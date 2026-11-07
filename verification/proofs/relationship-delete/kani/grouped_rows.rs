impl Row{
 fn get<T>(rows:&[Option<Row>;N],id:u8,context:&mut Context<'_>,read:impl FnOnce(Option<&Row>,&mut Context<'_>)->Result<T>)->Result<T>{read(rows[id as usize].as_ref(),context)}
 fn edit(rows:&mut[Option<Row>;N],id:u8,_:&mut Context<'_>,edit:impl FnOnce(&mut Row)){edit(rows[id as usize].as_mut().unwrap());}
 fn remove(rows:&mut[Option<Row>;N],id:u8,_:&mut Context<'_>){assert!(rows[id as usize].take().is_some(),"LOWER_GROUP_REMOVE_PRESENT_PRIMARY");}
}
