#[kani::proof]
#[kani::unwind(4)]
fn actual_public_callback_releases_shared_buffer_after_primitive_reuse(){
 let byte:u8=kani::any();let identity=ProviderIdentity::new();
 let storage=Rc::new(RefCell::new(Bytes{identity:identity.clone(),byte:std::boxed::Box::new(byte)}));
 let resources=Resources::minima(identity,storage.clone()).unwrap();let alias=resources.clone();
 let state=ReadState{rows:DecodedRows};let mut outer=TableRead{state:&state,context:Context::new(&resources)};
 let first=outer.context.with_minima(|s,w|{w.bytes_mut()[0]=s.decode();Ok(w.bytes()[0])}).unwrap();
 assert!(first==byte&&outer.context.buffer.is_some()&&resources.minima.as_ref().unwrap().buffer.try_borrow_mut().is_err(),
  "actual primitive ends storage workspace loans but retains the Context buffer guard");
 assert!(storage.try_borrow_mut().is_ok(),"actual primitive releases its provider RefMut before returning");
 let second=outer.context.with_minima(|s,w|Ok((s.decode(),w.bytes()[0]))).unwrap();
 assert!(second==(byte,byte),"actual same Context reuses its retained NodeBuffer without a second RefMut");
 let mut other=Context::new(&alias);let called=std::cell::Cell::new(false);
 let blocked=other.with_minima(|_,_|{called.set(true);Ok(())});
 assert!(blocked==Err(Error::Resource)&&!called.get()&&other.buffer.is_none(),
  "a distinct Context sharing Resources is blocked while the outer primitive retains its buffer");
 let result=outer.with_row(1,|row|{
  assert!(resources.minima.as_ref().unwrap().buffer.try_borrow_mut().is_ok()&&storage.try_borrow_mut().is_ok(),
   "actual PUBLIC row wrapper releases buffer and provider loans before application callback");
  let mut nested=Context::new(&alias);
  let nested_byte=nested.with_minima(|s,w|{w.bytes_mut()[0]=s.decode()^255;Ok(w.bytes()[0])}).unwrap();
  assert!(nested_byte==(byte^255)&&row==Some(&byte),"nested shared Resources operation preserves the independent decoded row value");
  row.copied()
 }).unwrap();
 assert!(result==Some(byte)&&outer.context.buffer.is_none()&&resources.minima.as_ref().unwrap().buffer.try_borrow_mut().is_ok(),
  "actual public callback returns its decoded value and leaves no cached workspace loan");
 kani::cover!(byte==255,"arbitrary extreme decoded byte reaches same Context reuse and another shared Resources callback");
}
