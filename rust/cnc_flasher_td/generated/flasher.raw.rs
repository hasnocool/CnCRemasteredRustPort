extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type anon_0 = u32;
pub const anon_0_HOUSE_COUNT: anon_0 = 10;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FlasherClass {
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
}
impl DefaultConstructibleUnsafe for FlasherClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FlashCount).write(0_u32);
        (&raw mut (*this).IsBlushing).write(0_u32);
        (&raw mut (*this).FlashCountPerPlayer).write([0_u32; 10]);
        (*this).FlashCount = 0_u32;
        (*this).IsBlushing = (false as u32);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_0_HOUSE_COUNT as i32)) {
                'for_body: {
                    (*this).FlashCountPerPlayer[(i) as usize] = 0_u32;
                }
                i.prefix_inc();
            }
        }
    }
}
impl Default for FlasherClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlasherClass = <FlasherClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl FlasherClass {
    pub unsafe fn Process(this: *mut Self) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_0_HOUSE_COUNT as i32)) {
                'for_body: {
                    if ((*this).FlashCountPerPlayer[(i) as usize] != 0) {
                        (*this).FlashCountPerPlayer[(i) as usize].postfix_dec();
                    }
                }
                i.postfix_inc();
            }
        }
        if ((*this).FlashCount != 0) {
            (*this).FlashCount.postfix_dec();
            (*this).IsBlushing = (false as u32);
            if ((((*this).FlashCount as i32) & (1)) != 0) {
                (*this).IsBlushing = (true as u32);
            }
            return (true);
        }
        return (false);
    }
}
impl FlasherClass {
    pub unsafe fn Get_Flashing_Flags(this: *const Self) -> u32 {
        let mut flags: u32 = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_0_HOUSE_COUNT as i32)) {
                'for_body: {
                    if (((*this).FlashCountPerPlayer[(i) as usize]) > (0_u32)) {
                        flags |= (((1) << (i)) as u32);
                    }
                }
                i.prefix_inc();
            }
        }
        return flags;
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
