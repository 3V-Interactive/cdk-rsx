#[kani::proof]
#[kani::unwind(4)]
fn negative_primitive_get_releases_the_cached_buffer_guard(){
 let identity=ProviderIdentity::new();let storage=Rc::new(RefCell::new(Bytes{identity:identity.clone(),byte:std::boxed::Box::new(7)}));
 let resources=Resources::minima(identity,storage.clone()).unwrap();let mut context=Context::new(&resources);
 context.with_minima(|s,w|{w.bytes_mut()[0]=s.decode();Ok(())}).unwrap();
 assert!(storage.try_borrow_mut().is_ok()&&context.buffer.is_some(),"actual primitive provider loan ends while its cached buffer remains");
 let primitive_released_buffer=resources.minima.as_ref().unwrap().buffer.try_borrow_mut().is_ok();
 drop(context);
 assert!(resources.minima.as_ref().unwrap().buffer.try_borrow_mut().is_ok(),"natural Context cleanup releases the cached guard");
 kani::cover!(true,"actual retained primitive guard reaches the designated false release claim");
 assert!(primitive_released_buffer,"NEGATIVE_CONTROL_PRIMITIVE_RELEASES_CACHED_BUFFER");
}
