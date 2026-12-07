//! FrONTERA deterministic Rust WASM kernel; no I/O, tools, or provider authority.
#![cfg_attr(target_arch="wasm32",no_std)]
#[derive(Clone,Copy)]struct Slot{state:u32,ticks:u32,required:u32}
impl Slot{const fn empty()->Self{Self{state:0,ticks:0,required:0}}}
struct Fleet{slots:[Slot;12]}
impl Fleet{
 const fn new()->Self{Self{slots:[Slot::empty();12]}}
 fn advance(&mut self,id:usize,from:u32,to:u32)->u32{if id>=12||self.slots[id].state!=from{return 0;}self.slots[id].state=to;1}
 fn propose(&mut self,id:usize,n:u32)->u32{if id>=12||n==0||n>20||self.slots[id].state!=0{return 0;}self.slots[id]=Slot{state:1,ticks:0,required:n};1}
 fn cancel(&mut self,id:usize)->u32{if id>=12||self.slots[id].state<1||self.slots[id].state>5{return 0;}self.slots[id].state=8;1}
 fn active(&self)->u32{self.slots.iter().filter(|x|x.state==5).count()as u32}
 fn tick(&mut self){for a in &mut self.slots{if a.state==5{a.ticks+=1;if a.ticks>=a.required{a.state=6;}}}let mut active=self.active();for a in &mut self.slots{if active>=3{break;}if a.state==4{a.state=5;active+=1;}}}
 fn state(&self,id:usize)->u32{self.slots.get(id).map(|a|a.state).unwrap_or(0)}
 fn ticks(&self,id:usize)->u32{self.slots.get(id).map(|a|a.ticks).unwrap_or(0)}
}
static mut FLEET:Fleet=Fleet::new();
#[no_mangle]pub extern "C" fn frontera_reset(){unsafe{FLEET=Fleet::new();}}
#[no_mangle]pub extern "C" fn frontera_propose(id:u32,ticks:u32)->u32{unsafe{FLEET.propose(id as usize,ticks)}}
#[no_mangle]pub extern "C" fn frontera_review(id:u32)->u32{unsafe{FLEET.advance(id as usize,1,2)}}
#[no_mangle]pub extern "C" fn frontera_approve(id:u32)->u32{unsafe{FLEET.advance(id as usize,2,3)}}
#[no_mangle]pub extern "C" fn frontera_queue(id:u32)->u32{unsafe{FLEET.advance(id as usize,3,4)}}
#[no_mangle]pub extern "C" fn frontera_cancel(id:u32)->u32{unsafe{FLEET.cancel(id as usize)}}
#[no_mangle]pub extern "C" fn frontera_tick(){unsafe{FLEET.tick();}}
#[no_mangle]pub extern "C" fn frontera_state(id:u32)->u32{unsafe{FLEET.state(id as usize)}}
#[no_mangle]pub extern "C" fn frontera_ticks(id:u32)->u32{unsafe{FLEET.ticks(id as usize)}}
#[no_mangle]pub extern "C" fn frontera_active()->u32{unsafe{FLEET.active()}}
#[cfg(target_arch="wasm32")]
#[panic_handler]fn panic(_: &core::panic::PanicInfo<'_>)->!{loop{}}
#[cfg(test)]mod tests{use super::*;
#[test]fn gate_and_cap(){let mut f=Fleet::new();for i in 0..12{assert_eq!(f.propose(i,2),1);assert_eq!(f.advance(i,3,4),0);assert_eq!(f.advance(i,1,2),1);assert_eq!(f.advance(i,2,3),1);assert_eq!(f.advance(i,3,4),1);}f.tick();assert_eq!(f.active(),3);assert_eq!(f.state(3),4);f.tick();f.tick();assert_eq!(f.state(0),6);assert_eq!(f.state(3),5);}
#[test]fn invalid(){let mut f=Fleet::new();assert_eq!(f.propose(12,1),0);assert_eq!(f.propose(0,0),0);assert_eq!(f.propose(0,1),1);assert_eq!(f.cancel(0),1);assert_eq!(f.advance(0,1,2),0);}
}