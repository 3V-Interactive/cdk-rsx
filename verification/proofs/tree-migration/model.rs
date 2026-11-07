use creusot_std::prelude::*;

// Typed lower representation contract. This is not the encoded byte or Arena bridge.
pub struct Value { pub scalar: u64, pub moved: u64, pub retired: u64 }
pub type Row = (u64,Value);
pub struct EncodedNode {
    pub leaf: bool, pub count: usize,
    pub keys: Vec<u64>, pub values: Vec<Value>, pub children: Vec<u64>,
    pub child_rows: Snapshot<Seq<Int>>,
    pub child_sequences: Snapshot<Seq<Seq<Row>>>,
}
pub struct Frame { pub block: u64, pub node: EncodedNode, pub next: usize }
pub enum Event { Row(u64, Value), Child(u64), Exhausted }
pub struct Map;

#[logic(open)]
pub fn events(node: EncodedNode) -> Int {
    pearlite! { if node.leaf { node.count@ } else { 2 * node.count@ + 1 } }
}
#[logic(open)]
pub fn valid(frame: Frame) -> bool {
    pearlite! { frame.node.count@ <= 31 && frame.node.keys@.len() == frame.node.count@
    && frame.node.values@.len() == frame.node.count@
    && frame.node.children@.len() == (if frame.node.leaf { 0 } else { frame.node.count@ + 1 })
    && frame.node.child_rows.len() == frame.node.children@.len()
    && frame.node.child_sequences.len() == frame.node.children@.len()
    && (forall<i:Int> 0 <= i && i < frame.node.children@.len() ==> frame.node.child_rows[i] == frame.node.child_sequences[i].len())
    && (forall<i:Int> 0 <= i && i < frame.node.child_rows.len() ==> 0 <= frame.node.child_rows[i])
    && 0 <= frame.next@ && frame.next@ <= events(frame.node) }
}
#[logic(open)]
pub fn row_event(frame: Frame) -> bool {
    pearlite! { frame.next@ < events(frame.node) && (frame.node.leaf || frame.next@ % 2 == 1) }
}
#[requires(match value { Ok(_) => true, Err(_) => false })]
#[ensures(match value { Ok(v) => result == v, Err(_) => false })]
pub fn must<T>(value: Result<T, ()>) -> T { match value { Ok(v) => v, Err(_) => panic!() } }
impl Map {
    #[requires(index@ < node.keys@.len())]
    #[ensures(result == Ok(node.keys@[index@]))]
    pub fn key_at(node: &EncodedNode, index:usize) -> Result<u64,()> { Ok(node.keys[index]) }
    #[requires(index@ < node.values@.len())]
    #[ensures(result == Ok(node.values@[index@]))]
    pub fn value_at(node:&EncodedNode,index:usize)->Result<Value,()> {
        let value=&node.values[index];
        Ok(Value { scalar:value.scalar, moved:value.moved, retired:value.retired })
    }
    #[requires(index@ < node.children@.len())]
    #[ensures(result == Ok(Some(node.children@[index@])))]
    pub fn child_at(node:&EncodedNode,index:usize)->Result<Option<u64>,()> { Ok(Some(node.children[index])) }
}
