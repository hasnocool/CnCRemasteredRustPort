extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ConnectionClass {
    MaxPacketLen: i32,
    PacketBuf: *mut libc::c_char,
    MagicNum: u16,
    RetryDelta: u32,
    MaxRetries: u32,
    Timeout: u32,
    NumRecNoAck: u32,
    NumRecAck: u32,
    NumSendNoAck: u32,
    NumSendAck: u32,
    LastSeqID: u32,
    LastReadID: u32,
}
impl ConnectionClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numrecieve: i32,
        mut maxlen: i32,
        mut magicnum: u16,
        mut retry_delta: u32,
        mut max_retries: u32,
        mut timeout: u32,
        mut extralen: i32,
    ) {
        (&raw mut (*this).MaxPacketLen).write(0_i32);
        (&raw mut (*this).PacketBuf).write(std::ptr::null_mut());
        (&raw mut (*this).MagicNum).write(0_u16);
        (&raw mut (*this).RetryDelta).write(0_u32);
        (&raw mut (*this).MaxRetries).write(0_u32);
        (&raw mut (*this).Timeout).write(0_u32);
        (&raw mut (*this).NumRecNoAck).write(0_u32);
        (&raw mut (*this).NumRecAck).write(0_u32);
        (&raw mut (*this).NumSendNoAck).write(0_u32);
        (&raw mut (*this).NumSendAck).write(0_u32);
        (&raw mut (*this).LastSeqID).write(0_u32);
        (&raw mut (*this).LastReadID).write(0_u32);
        (*this).MaxPacketLen = ((maxlen) + (::std::mem::size_of::<CommHeaderType>() as i32));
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
}
impl ConnectionClass {}
impl DestructibleUnsafe for ConnectionClass {
    unsafe fn destroy(this: *mut Self) {
        {
            let __p = (*this).PacketBuf;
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
    pub unsafe fn Init(this: *mut Self) {
        (*this).NumRecNoAck = 0_u32;
        (*this).NumRecAck = 0_u32;
        (*this).NumSendNoAck = 0_u32;
        (*this).NumSendAck = 0_u32;
        (*this).LastSeqID = 4294967295_u32;
        (*this).LastReadID = 4294967295_u32;
    }
}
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
pub struct SerialHeaderType {
    pub MagicNumber: u16,
    pub Length: u16,
    pub MagicNumber2: u16,
}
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
pub struct SerialCRCType {
    pub SerialCRC: i32,
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct NullModemConnClass {
    PortHandle: *mut ::libc::c_void,
    SendBuf: *mut libc::c_char,
}
impl NullModemConnClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numreceive: i32,
        mut maxlen: i32,
        mut magicnum: u16,
    ) {
        (&raw mut (*this).PortHandle).write(std::ptr::null_mut());
        (&raw mut (*this).SendBuf).write(std::ptr::null_mut());
        (*this).PortHandle = std::ptr::null_mut();
        (*this).SendBuf = Box::leak(
            (0..((unsafe { NullModemConnClass::Actual_Max_Packet(this) }) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
    }
    pub unsafe fn Actual_Max_Packet(this: *mut Self) -> u32 {
        return ((((((*this).MaxPacketLen as usize)
            .wrapping_add(((::std::mem::size_of::<SerialHeaderType>()) as usize)))
        .wrapping_add((::std::mem::size_of::<i32>() as usize)))
        .wrapping_add((::std::mem::size_of::<libc::c_char>() as usize))) as u32);
    }
}
impl NullModemConnClass {}
impl DestructibleUnsafe for NullModemConnClass {
    unsafe fn destroy(this: *mut Self) {
        {
            let __p = (*this).SendBuf;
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
impl NullModemConnClass {
    pub unsafe fn Init(this: *mut Self, mut port_handle: *mut ::libc::c_void) {
        (unsafe { ConnectionClass::Init(this) });
        (*this).PortHandle = port_handle;
    }
}
impl NullModemConnClass {
    unsafe fn Send(
        this: *mut Self,
        mut buf: *mut libc::c_char,
        mut buflen: i32,
        mut _a2: *mut ::libc::c_void,
        mut _a3: i32,
    ) -> i32 {
        return 0;
    }
}
impl NullModemConnClass {
    pub unsafe fn Compute_CRC(mut buf: *mut libc::c_char, mut buflen: i32) -> i32 {
        let mut sum: u32 = 0_u32;
        let mut hibit: u32 = 0_u32;
        sum = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (buflen)) {
                'for_body: {
                    if (((sum) & (2147483648_u32)) != 0) {
                        hibit = 1_u32;
                    } else {
                        hibit = 0_u32;
                    }
                    sum <<= 1;
                    sum = (sum).wrapping_add(
                        ((hibit).wrapping_add((((*buf.offset((i) as isize)) as u8) as u32))),
                    );
                }
                i.postfix_inc();
            }
        }
        return (sum as i32);
    }
}
impl NullModemConnClass {
    pub unsafe fn Packet_Overhead_Size() -> i32 {
        return (((((::std::mem::size_of::<SerialHeaderType>() as usize)
            .wrapping_add((::std::mem::size_of::<SerialCRCType>() as usize)))
            as usize)
            .wrapping_add((::std::mem::size_of::<CommHeaderType>() as usize)))
            as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
