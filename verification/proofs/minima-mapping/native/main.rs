use cdk_rsx_engine_minima::{Arena,Collection,Storage,BLOCK_BYTES};
use cdk_rsx_platform::memory::{Memory,MemoryError,MemoryResult as Result,VecMemory};
use std::{cell::{Cell,RefCell},rc::Rc};

#[derive(Default)]
struct Observation {
    reads:Cell<usize>, writes:Cell<usize>, fault_read:Cell<Option<u64>>,
    fault_write:Cell<Option<u64>>, image:RefCell<Vec<u8>>,
}
struct Domain {memory:VecMemory,observation:Rc<Observation>}
impl Domain {
    fn snapshot(&self) {
        let mut copy=vec![0;self.memory.len() as usize];
        self.memory.read(0,&mut copy).unwrap();
        *self.observation.image.borrow_mut()=copy;
    }
}
// SAFETY: the only image owner is this VecMemory. Observations are independent
// byte copies/counters and fault controls; aliases cannot write the backing.
unsafe impl Memory for Domain {
    fn len(&self)->u64 {self.memory.len()}
    fn grow_to(&mut self,len:u64)->Result<()> {
        self.memory.grow_to(len)?;self.snapshot();Ok(())
    }
    fn read(&self,at:u64,out:&mut[u8])->Result<()> {
        self.observation.reads.set(self.observation.reads.get()+1);
        if self.observation.fault_read.get()==Some(at) {
            let copied=out.len().min(2);
            self.memory.read(at,&mut out[..copied])?;
            return Err(MemoryError::Capacity);
        }
        self.memory.read(at,out)
    }
    fn write(&mut self,at:u64,input:&[u8])->Result<()> {
        self.observation.writes.set(self.observation.writes.get()+1);
        if self.observation.fault_write.get()==Some(at) {return Err(MemoryError::Capacity);}
        self.memory.write(at,input)?;self.snapshot();Ok(())
    }
}
fn main() {
    let mode=std::env::args().nth(1).unwrap_or_else(||"success".into());
    let observed=Rc::new(Observation::default());
    let mut arena=Arena::format(Domain {memory:VecMemory::new(),observation:observed.clone()}).unwrap();
    let root=arena.root();
    let owner=Collection::new(&mut arena).unwrap();
    let mut linear=arena.hylix_memory();
    linear.grow_to(BLOCK_BYTES).unwrap();
    let neighbor=arena.allocate(owner.identity()).unwrap();
    assert_eq!(neighbor.offset(),2*BLOCK_BYTES);
    arena.write(neighbor.borrow(),0,&vec![0x71;BLOCK_BYTES as usize]).unwrap();
    linear.grow_to(2*BLOCK_BYTES).unwrap();
    let before=observed.image.borrow().clone();
    let input=[11,12,13,14,15,16,17,18,19];
    if mode=="write-fatal" {
        observed.fault_write.set(Some(3*BLOCK_BYTES));
        let old_hook=std::panic::take_hook();std::panic::set_hook(Box::new(|_|{}));
        let failure=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||linear.write(BLOCK_BYTES-3,&input)));
        std::panic::set_hook(old_hook);
        let error=failure.expect_err("failed physical write must abort, not return Err");
        assert!(matches!(*error.downcast::<MemoryError>().expect("exact abort payload"),MemoryError::Capacity));
        let mut expected=before;
        expected[2*BLOCK_BYTES as usize-3..2*BLOCK_BYTES as usize].copy_from_slice(&input[..3]);
        assert_eq!(*observed.image.borrow(),expected);
        // Inspect only an independent copy, then discard the failed arena.
        println!("MINIMA_MAPPING_NATIVE_WRITE_FATAL_OK");return;
    }
    linear.write(BLOCK_BYTES-3,&input).unwrap();
    let mut expected=before;
    expected[2*BLOCK_BYTES as usize-3..2*BLOCK_BYTES as usize].copy_from_slice(&input[..3]);
    expected[3*BLOCK_BYTES as usize..3*BLOCK_BYTES as usize+6].copy_from_slice(&input[3..]);
    assert_eq!(*observed.image.borrow(),expected);
    let mut output=[0xcc;9];
    if mode=="read-error" {
        observed.fault_read.set(Some(3*BLOCK_BYTES));
        assert!(matches!(linear.read(BLOCK_BYTES-3,&mut output),Err(MemoryError::Capacity)));
        assert_eq!(output,[11,12,13,14,15,0xcc,0xcc,0xcc,0xcc]);
        assert_eq!(*observed.image.borrow(),expected);
        println!("MINIMA_MAPPING_NATIVE_READ_PREFIX_OK");return;
    }
    linear.read(BLOCK_BYTES-3,&mut output).unwrap();assert_eq!(output,input);
    let reads=observed.reads.get();let writes=observed.writes.get();
    linear.read(2*BLOCK_BYTES,&mut[]).unwrap();linear.write(2*BLOCK_BYTES,&[]).unwrap();
    assert!(matches!(linear.read(u64::MAX-1,&mut output),Err(MemoryError::Bounds)));
    assert!(matches!(linear.write(u64::MAX-1,&input),Err(MemoryError::Bounds)));
    assert!(matches!(linear.read(2*BLOCK_BYTES,&mut output),Err(MemoryError::Bounds)));
    assert_eq!(output,input);assert_eq!(observed.reads.get(),reads);assert_eq!(observed.writes.get(),writes);
    let discarded=arena.allocate(owner.identity()).unwrap();
    let second=arena.allocate(owner.identity()).unwrap();
    assert_eq!(discarded.offset(),4*BLOCK_BYTES);assert_eq!(second.offset(),5*BLOCK_BYTES);
    arena.write(second.borrow(),0,&vec![0x92;BLOCK_BYTES as usize]).unwrap();drop(discarded);
    linear.grow_to(4*BLOCK_BYTES).unwrap();
    let mut expected=observed.image.borrow().clone();
    assert_eq!(expected.len(),7*BLOCK_BYTES as usize);
    assert!(expected[4*BLOCK_BYTES as usize..5*BLOCK_BYTES as usize].iter().all(|b|*b==0));
    assert!(expected[6*BLOCK_BYTES as usize..7*BLOCK_BYTES as usize].iter().all(|b|*b==0));
    let input:Vec<u8>=(0..2*BLOCK_BYTES as usize+10).map(|i|(i%251) as u8).collect();
    linear.write(BLOCK_BYTES-3,&input).unwrap();
    expected[2*BLOCK_BYTES as usize-3..2*BLOCK_BYTES as usize].copy_from_slice(&input[..3]);
    expected[3*BLOCK_BYTES as usize..4*BLOCK_BYTES as usize].copy_from_slice(&input[3..3+BLOCK_BYTES as usize]);
    expected[4*BLOCK_BYTES as usize..5*BLOCK_BYTES as usize].copy_from_slice(&input[3+BLOCK_BYTES as usize..3+2*BLOCK_BYTES as usize]);
    expected[6*BLOCK_BYTES as usize..6*BLOCK_BYTES as usize+7].copy_from_slice(&input[3+2*BLOCK_BYTES as usize..]);
    assert_eq!(*observed.image.borrow(),expected);
    let mut output=vec![0;input.len()];linear.read(BLOCK_BYTES-3,&mut output).unwrap();assert_eq!(output,input);
    drop(linear);let memory=arena.into_memory().unwrap();let reopened=Arena::open(memory,root).unwrap();
    let linear=reopened.hylix_memory();linear.read(BLOCK_BYTES-3,&mut output).unwrap();assert_eq!(output,input);
    println!("MINIMA_MAPPING_NATIVE_SUCCESS_OK");
}
