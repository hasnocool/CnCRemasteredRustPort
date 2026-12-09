extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TimerClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CommHeaderType {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
}
pub unsafe trait ConnectionClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut maxlen: i32,
        mut magicnum: u16,
        mut retry_delta: u32,
        mut max_retries: u32,
        mut timeout: u32,
    ) {
        (&raw mut (*this).MaxPacketLen).write(0_i32);
        (&raw mut (*this).PacketBuf).write(std::ptr::null_mut());
        (&raw mut (*this).MagicNum).write(0_u16);
        (&raw mut (*this).RetryDelta).write(0_u32);
        (&raw mut (*this).MaxRetries).write(0_u32);
        (&raw mut (*this).Timeout).write(0_u32);
        (*this).MaxPacketLen = (((maxlen as usize)
            .wrapping_add((::std::mem::size_of::<CommHeaderType>() as usize)))
            as i32);
        (*this).MagicNum = magicnum;
        (*this).RetryDelta = retry_delta;
        (*this).MaxRetries = max_retries;
        (*this).Timeout = timeout;
        (*this).PacketBuf = Box::leak(
            (0..((*this).MaxPacketLen as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
    }
    unsafe fn Init(&mut self) {}
    unsafe fn Send_Packet(&mut self, buf: *mut ::libc::c_void, buflen: i32, ack_req: i32) -> i32;
    unsafe fn Receive_Packet(&mut self, buf: *mut ::libc::c_void, buflen: i32) -> i32;
    unsafe fn Get_Packet(&mut self, buf: *mut ::libc::c_void, buflen: *mut i32) -> i32;
    unsafe fn Service(&mut self) -> i32 {
        if ((unsafe { self.Service_Send_Queue() }) != 0)
            && ((unsafe { self.Service_Receive_Queue() }) != 0)
        {
            return (1);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn Time() -> u32 {
        return (unsafe {
            TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)))
        });
    }
    unsafe fn Magic_Num(this: *mut Self) -> u16 {
        return ((*this).MagicNum);
    }
    unsafe fn Retry_Delta(this: *mut Self) -> u32 {
        return ((*this).RetryDelta);
    }
    unsafe fn Set_Retry_Delta(this: *mut Self, mut delta: u32) {
        (*this).RetryDelta = delta;
    }
    unsafe fn Max_Retries(this: *mut Self) -> u32 {
        return ((*this).MaxRetries);
    }
    unsafe fn Set_Max_Retries(this: *mut Self, mut retries: u32) {
        (*this).MaxRetries = retries;
    }
    unsafe fn Time_Out(this: *mut Self) -> u32 {
        return ((*this).Timeout);
    }
    unsafe fn Set_TimeOut(this: *mut Self, mut t: u32) {
        (*this).Timeout = t;
    }
    unsafe fn Max_Packet_Len(this: *mut Self) -> u32 {
        return (((*this).MaxPacketLen) as u32);
    }
    pub unsafe fn Command_Name(mut command: i32) -> *mut libc::c_char {
        if ((command) >= (0)) && ((command) < (ConnectionClass_ConnectionEnum_PACKET_COUNT as i32))
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Commands_1))
                [(command) as usize]);
        } else {
            return std::ptr::null_mut();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn Service_Send_Queue(&mut self) -> i32;
    unsafe fn Service_Receive_Queue(&mut self) -> i32;
    unsafe fn Send(&mut self, buf: *mut libc::c_char, buflen: i32) -> i32;
}
static mut Commands_1: std::cell::LazyCell<[*mut libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"ADATA".as_ptr()).cast_mut(),
            (c"NDATA".as_ptr()).cast_mut(),
            (c"ACK".as_ptr()).cast_mut(),
        ]
    });
impl ConnectionClass {}
impl ConnectionClass {
    unsafe fn destructor(&mut self) {
        {
            let __p = self.PacketBuf;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    }
}
impl ConnectionClass {
    unsafe fn Service(&mut self) -> i32 {
        if ((unsafe { self.Service_Send_Queue() }) != 0)
            && ((unsafe { self.Service_Receive_Queue() }) != 0)
        {
            return (1);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl ConnectionClass {
    pub unsafe fn Time() -> u32 {
        return (unsafe {
            TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)))
        });
    }
}
impl ConnectionClass {
    pub unsafe fn Command_Name(mut command: i32) -> *mut libc::c_char {
        if ((command) >= (0)) && ((command) < (ConnectionClass_ConnectionEnum_PACKET_COUNT as i32))
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Commands_1))
                [(command) as usize]);
        } else {
            return std::ptr::null_mut();
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Commands_1);
}
