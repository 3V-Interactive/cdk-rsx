use cdk_rsx_ashroot::{Key,Text};
fn field<K:Key>(state:&mut u64,value:K){let mut bytes=vec![0;K::WIDTH];value.encode(&mut bytes);for b in bytes{*state=state.wrapping_mul(0x100000001b3).wrapping_add(u64::from(b));}}
fn base<const N:usize>(parent:Option<u64>)->u64{let mut s=0xcbf29ce484222325;let seed=17u64;
 field(&mut s,seed);field(&mut s,999u64);field(&mut s,17u32);field(&mut s,Text::<N>::new("r0000011").unwrap());
 field(&mut s,true);field(&mut s,parent.is_some());field(&mut s,parent.unwrap_or(0));s}
fn main(){for parent in [None,Some(9u64)]{for family in 0..6{let mut s=match family{0=>base::<8>(parent),1=>base::<24>(parent),2=>base::<32>(parent),3=>base::<48>(parent),4=>base::<64>(parent),_=>base::<128>(parent)};
 match family{0=>{field(&mut s,1717u128);field(&mut s,3u8);},1=>{field(&mut s,(17i64,-17i64));field(&mut s,(17u32,221u64));},
 2=>{field(&mut s,((17u64,289u64),(17u32,false)));field(&mut s,17u64.rotate_left(9));},3=>{field(&mut s,(170119u128,-17i64));field(&mut s,Text::<48>::new("memo/0000000000000011").unwrap());},
 4=>{field(&mut s,(false,false,false));field(&mut s,(17u8,(17u16,(17u32,323u64))));},_=>{field(&mut s,1114129u128);field(&mut s,((17i64,0i64),(117i64,100i64)));}}
 println!("{{\"family\":{family},\"parent\":{},\"digest\":\"{s}\"}}",parent.map_or("null".into(),|n|n.to_string()));}}}
