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
pub struct ConnectionClass {}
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
pub struct SendQueueType {
    pub IsActive: u32,
    pub IsACK: u32,
    pub FirstTime: u32,
    pub LastTime: u32,
    pub SendCount: u32,
    pub BufLen: i32,
    pub Buffer: *mut libc::c_char,
    pub ExtraLen: i32,
    pub ExtraBuffer: *mut libc::c_char,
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
pub struct ReceiveQueueType {
    pub IsActive: u32,
    pub IsRead: u32,
    pub IsACK: u32,
    pub BufLen: i32,
    pub Buffer: *mut libc::c_char,
    pub ExtraLen: i32,
    pub ExtraBuffer: *mut libc::c_char,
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
pub struct CommBufferClass {
    MaxSend: i32,
    MaxReceive: i32,
    MaxPacketSize: i32,
    MaxExtraSize: i32,
    DelaySum: u32,
    NumDelay: u32,
    MeanDelay: u32,
    MaxDelay: u32,
    SendQueue: *mut SendQueueType,
    SendCount: i32,
    SendTotal: u32,
    SendIndex: *mut i32,
    ReceiveQueue: *mut ReceiveQueueType,
    ReceiveCount: i32,
    ReceiveTotal: u32,
    ReceiveIndex: *mut i32,
    DebugOffset: i32,
    DebugSize: i32,
    DebugNames: *mut *mut libc::c_char,
    DebugNameStart: i32,
    DebugNameCount: i32,
}
impl CommBufferClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numreceive: i32,
        mut maxlen: i32,
        mut extralen: i32,
    ) {
        (&raw mut (*this).MaxSend).write(0_i32);
        (&raw mut (*this).MaxReceive).write(0_i32);
        (&raw mut (*this).MaxPacketSize).write(0_i32);
        (&raw mut (*this).MaxExtraSize).write(0_i32);
        (&raw mut (*this).DelaySum).write(0_u32);
        (&raw mut (*this).NumDelay).write(0_u32);
        (&raw mut (*this).MeanDelay).write(0_u32);
        (&raw mut (*this).MaxDelay).write(0_u32);
        (&raw mut (*this).SendQueue).write(std::ptr::null_mut());
        (&raw mut (*this).SendCount).write(0_i32);
        (&raw mut (*this).SendTotal).write(0_u32);
        (&raw mut (*this).SendIndex).write(std::ptr::null_mut());
        (&raw mut (*this).ReceiveQueue).write(std::ptr::null_mut());
        (&raw mut (*this).ReceiveCount).write(0_i32);
        (&raw mut (*this).ReceiveTotal).write(0_u32);
        (&raw mut (*this).ReceiveIndex).write(std::ptr::null_mut());
        (&raw mut (*this).DebugOffset).write(0_i32);
        (&raw mut (*this).DebugSize).write(0_i32);
        (&raw mut (*this).DebugNames).write(std::ptr::null_mut());
        (&raw mut (*this).DebugNameStart).write(0_i32);
        (&raw mut (*this).DebugNameCount).write(0_i32);
        let mut i: i32 = 0_i32;
        (*this).MaxSend = numsend;
        (*this).MaxReceive = numreceive;
        (*this).MaxPacketSize = maxlen;
        (*this).MaxExtraSize = extralen;
        (*this).SendQueue = Box::leak(
            (0..(numsend as usize))
                .map(|_| <SendQueueType>::default())
                .collect::<Box<[SendQueueType]>>(),
        );
        (*this).ReceiveQueue = Box::leak(
            (0..(numreceive as usize))
                .map(|_| <ReceiveQueueType>::default())
                .collect::<Box<[ReceiveQueueType]>>(),
        );
        (*this).SendIndex = Box::leak(
            (0..(numsend as usize))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        );
        (*this).ReceiveIndex = Box::leak(
            (0..(numreceive as usize))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        );
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (*(*this).SendQueue.offset((i) as isize)).Buffer = Box::leak(
                    (0..(maxlen as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                );
                if (((*this).MaxExtraSize) > (0)) {
                    (*(*this).SendQueue.offset((i) as isize)).ExtraBuffer = Box::leak(
                        (0..((*this).MaxExtraSize as usize))
                            .map(|_| (0 as libc::c_char))
                            .collect::<Box<[libc::c_char]>>(),
                    );
                } else {
                    (*(*this).SendQueue.offset((i) as isize)).ExtraBuffer = std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                (*(*this).ReceiveQueue.offset((i) as isize)).Buffer = Box::leak(
                    (0..(maxlen as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                );
                if (((*this).MaxExtraSize) > (0)) {
                    (*(*this).ReceiveQueue.offset((i) as isize)).ExtraBuffer = Box::leak(
                        (0..((*this).MaxExtraSize as usize))
                            .map(|_| (0 as libc::c_char))
                            .collect::<Box<[libc::c_char]>>(),
                    );
                } else {
                    (*(*this).ReceiveQueue.offset((i) as isize)).ExtraBuffer = std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
        (unsafe { CommBufferClass::Init(this) });
    }
    pub unsafe fn Num_Send(this: *mut Self) -> i32 {
        return ((*this).SendCount);
    }
    pub unsafe fn Max_Send(this: *mut Self) -> i32 {
        return ((*this).MaxSend);
    }
    pub unsafe fn Send_Total(this: *mut Self) -> u32 {
        return ((*this).SendTotal);
    }
    pub unsafe fn Num_Receive(this: *mut Self) -> i32 {
        return ((*this).ReceiveCount);
    }
    pub unsafe fn Max_Receive(this: *mut Self) -> i32 {
        return ((*this).MaxReceive);
    }
    pub unsafe fn Receive_Total(this: *mut Self) -> u32 {
        return ((*this).ReceiveTotal);
    }
}
impl CommBufferClass {}
impl DestructibleUnsafe for CommBufferClass {
    unsafe fn destroy(this: *mut Self) {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                {
                    let __p = (*(*this).SendQueue.offset((i) as isize)).Buffer;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
                if !((*(*this).SendQueue.offset((i) as isize)).ExtraBuffer).is_null() {
                    {
                        let __p = (*(*this).SendQueue.offset((i) as isize)).ExtraBuffer;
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
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                {
                    let __p = (*(*this).ReceiveQueue.offset((i) as isize)).Buffer;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
                if !((*(*this).ReceiveQueue.offset((i) as isize)).ExtraBuffer).is_null() {
                    {
                        let __p = (*(*this).ReceiveQueue.offset((i) as isize)).ExtraBuffer;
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
            i.postfix_inc();
        }
        {
            let __p = (*this).SendQueue;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<SendQueueType>(),
                )))
            }
        };
        {
            let __p = (*this).ReceiveQueue;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<ReceiveQueueType>(),
                )))
            }
        };
        {
            let __p = (*this).SendIndex;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
        {
            let __p = (*this).ReceiveIndex;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
impl CommBufferClass {
    pub unsafe fn Init(this: *mut Self) {
        let mut i: i32 = 0_i32;
        (*this).SendTotal = 0_u32;
        (*this).ReceiveTotal = 0_u32;
        (*this).DelaySum = 0_u32;
        (*this).NumDelay = 0_u32;
        (*this).MeanDelay = 0_u32;
        (*this).MaxDelay = 0_u32;
        (*this).SendCount = 0;
        (*this).ReceiveCount = 0;
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (*(*this).SendQueue.offset((i) as isize)).IsActive = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).IsACK = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).FirstTime = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).LastTime = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).SendCount = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).BufLen = 0;
                (*(*this).SendQueue.offset((i) as isize)).ExtraLen = 0;
                (*(*this).SendIndex.offset((i) as isize)) = 0;
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                (*(*this).ReceiveQueue.offset((i) as isize)).IsActive = 0_u32;
                (*(*this).ReceiveQueue.offset((i) as isize)).IsRead = 0_u32;
                (*(*this).ReceiveQueue.offset((i) as isize)).IsACK = 0_u32;
                (*(*this).ReceiveQueue.offset((i) as isize)).BufLen = 0;
                (*(*this).ReceiveQueue.offset((i) as isize)).ExtraLen = 0;
                (*(*this).ReceiveIndex.offset((i) as isize)) = 0;
            }
            i.postfix_inc();
        }
        (*this).DebugOffset = 0;
        (*this).DebugSize = 0;
        (*this).DebugNames = std::ptr::null_mut();
        (*this).DebugNameCount = 0;
    }
}
impl CommBufferClass {
    pub unsafe fn Init_Send_Queue(this: *mut Self) {
        let mut i: i32 = 0_i32;
        (*this).SendCount = 0;
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (*(*this).SendQueue.offset((i) as isize)).IsActive = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).IsACK = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).FirstTime = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).LastTime = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).SendCount = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).BufLen = 0;
                (*(*this).SendQueue.offset((i) as isize)).ExtraLen = 0;
                (*(*this).SendIndex.offset((i) as isize)) = 0;
            }
            i.postfix_inc();
        }
    }
}
impl CommBufferClass {
    pub unsafe fn Queue_Send(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut extrabuf: *mut ::libc::c_void,
        mut extralen: i32,
    ) -> i32 {
        let mut i: i32 = 0_i32;
        let mut index: i32 = 0_i32;
        if (((*this).SendCount) == ((*this).MaxSend)) || ((buflen) > ((*this).MaxPacketSize)) {
            return (0);
        }
        index = -1_i32;
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                if (((*(*this).SendQueue.offset((i) as isize)).IsActive as i32) == (0)) {
                    index = i;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if ((index) == (-1_i32)) {
            return (0);
        }
        (*(*this).SendQueue.offset((index) as isize)).IsActive = 1_u32;
        (*(*this).SendQueue.offset((index) as isize)).IsACK = 0_u32;
        (*(*this).SendQueue.offset((index) as isize)).FirstTime = 0_u32;
        (*(*this).SendQueue.offset((index) as isize)).LastTime = 0_u32;
        (*(*this).SendQueue.offset((index) as isize)).SendCount = 0_u32;
        (*(*this).SendQueue.offset((index) as isize)).BufLen = buflen;
        {
            let mut __tmp_0 =
                { ((*(*this).SendQueue.offset((index) as isize)).Buffer as *mut ::libc::c_void) };
            let mut __tmp_1 = { (buf).cast_const() };
            let mut __tmp_2 = { (buflen as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
        if ((!((extrabuf).is_null())) && ((extralen) > (0)))
            && ((extralen) <= ((*this).MaxExtraSize))
        {
            {
                let mut __tmp_3 = {
                    ((*(*this).SendQueue.offset((index) as isize)).ExtraBuffer
                        as *mut ::libc::c_void)
                };
                let mut __tmp_4 = { (extrabuf).cast_const() };
                let mut __tmp_5 = { (extralen as usize) };
                if __tmp_5 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                }
                __tmp_3
            };
            (*(*this).SendQueue.offset((index) as isize)).ExtraLen = extralen;
        } else {
            (*(*this).SendQueue.offset((index) as isize)).ExtraLen = 0;
        }
        (*(*this).SendIndex.offset(((*this).SendCount) as isize)) = index;
        (*this).SendCount.postfix_inc();
        (*this).SendTotal.postfix_inc();
        return (1);
    }
}
impl CommBufferClass {
    pub unsafe fn UnQueue_Send(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut index: i32,
        mut extrabuf: *mut ::libc::c_void,
        mut extralen: *mut i32,
    ) -> i32 {
        let mut i: i32 = 0_i32;
        if (((*this).SendCount) == (0))
            || (((*(*this)
                .SendQueue
                .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
            .IsActive as i32)
                == (0))
        {
            return (0);
        }
        if !((buf).is_null()) {
            {
                let mut __tmp_6 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .Buffer as *const ::libc::c_void)
                };
                let mut __tmp_7 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .BufLen as usize)
                };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_6, buf, __tmp_7)
                }
                buf
            };
            (*buflen) = (*(*this)
                .SendQueue
                .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
            .BufLen;
        }
        if (!((extrabuf).is_null())) && (!((extralen).is_null())) {
            {
                let mut __tmp_8 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .ExtraBuffer as *const ::libc::c_void)
                };
                let mut __tmp_9 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .ExtraLen as usize)
                };
                if __tmp_9 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_8, extrabuf, __tmp_9)
                }
                extrabuf
            };
            (*extralen) = (*(*this)
                .SendQueue
                .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
            .ExtraLen;
        }
        (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .IsActive = 0_u32;
        (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .IsACK = 0_u32;
        (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .FirstTime = 0_u32;
        (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .LastTime = 0_u32;
        (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .SendCount = 0_u32;
        (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .BufLen = 0;
        (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .ExtraLen = 0;
        i = index;
        'loop_: while ((i) < (((*this).SendCount) - (1))) {
            'for_body: {
                (*(*this).SendIndex.offset((i) as isize)) =
                    (*(*this).SendIndex.offset(((i) + (1)) as isize));
            }
            i.postfix_inc();
        }
        (*(*this)
            .SendIndex
            .offset((((*this).SendCount) - (1)) as isize)) = 0;
        (*this).SendCount.postfix_dec();
        return (1);
    }
}
impl CommBufferClass {
    pub unsafe fn Get_Send(this: *mut Self, mut index: i32) -> *mut SendQueueType {
        if (((*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .IsActive as i32)
            == (0))
        {
            return std::ptr::null_mut();
        } else {
            return (&mut (*(*this)
                .SendQueue
                .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                as *mut SendQueueType);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl CommBufferClass {
    pub unsafe fn Queue_Receive(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut extrabuf: *mut ::libc::c_void,
        mut extralen: i32,
    ) -> i32 {
        let mut i: i32 = 0_i32;
        let mut index: i32 = 0_i32;
        if (((*this).ReceiveCount) == ((*this).MaxReceive)) || ((buflen) > ((*this).MaxPacketSize))
        {
            return (0);
        }
        index = -1_i32;
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                if (((*(*this).ReceiveQueue.offset((i) as isize)).IsActive as i32) == (0)) {
                    index = i;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if ((index) == (-1_i32)) {
            return (0);
        }
        (*(*this).ReceiveQueue.offset((index) as isize)).IsActive = 1_u32;
        (*(*this).ReceiveQueue.offset((index) as isize)).IsRead = 0_u32;
        (*(*this).ReceiveQueue.offset((index) as isize)).IsACK = 0_u32;
        (*(*this).ReceiveQueue.offset((index) as isize)).BufLen = buflen;
        {
            let mut __tmp_10 = {
                ((*(*this).ReceiveQueue.offset((index) as isize)).Buffer as *mut ::libc::c_void)
            };
            let mut __tmp_11 = { (buf).cast_const() };
            let mut __tmp_12 = { (buflen as usize) };
            if __tmp_12 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, __tmp_12)
            }
            __tmp_10
        };
        if ((!((extrabuf).is_null())) && ((extralen) > (0)))
            && ((extralen) <= ((*this).MaxExtraSize))
        {
            {
                let mut __tmp_13 = {
                    ((*(*this).ReceiveQueue.offset((index) as isize)).ExtraBuffer
                        as *mut ::libc::c_void)
                };
                let mut __tmp_14 = { (extrabuf).cast_const() };
                let mut __tmp_15 = { (extralen as usize) };
                if __tmp_15 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, __tmp_15)
                }
                __tmp_13
            };
            (*(*this).ReceiveQueue.offset((index) as isize)).ExtraLen = extralen;
        } else {
            (*(*this).ReceiveQueue.offset((index) as isize)).ExtraLen = 0;
        }
        (*(*this).ReceiveIndex.offset(((*this).ReceiveCount) as isize)) = index;
        (*this).ReceiveCount.postfix_inc();
        (*this).ReceiveTotal.postfix_inc();
        return (1);
    }
}
impl CommBufferClass {
    pub unsafe fn UnQueue_Receive(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut index: i32,
        mut extrabuf: *mut ::libc::c_void,
        mut extralen: *mut i32,
    ) -> i32 {
        let mut i: i32 = 0_i32;
        if (((*this).ReceiveCount) == (0))
            || (((*(*this)
                .ReceiveQueue
                .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
            .IsActive as i32)
                == (0))
        {
            return (0);
        }
        if !((buf).is_null()) {
            {
                let mut __tmp_16 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .Buffer as *const ::libc::c_void)
                };
                let mut __tmp_17 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .BufLen as usize)
                };
                if __tmp_17 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_16, buf, __tmp_17)
                }
                buf
            };
            (*buflen) = (*(*this)
                .ReceiveQueue
                .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
            .BufLen;
        }
        if (!((extrabuf).is_null())) && (!((extralen).is_null())) {
            {
                let mut __tmp_18 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .ExtraBuffer as *const ::libc::c_void)
                };
                let mut __tmp_19 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .ExtraLen as usize)
                };
                if __tmp_19 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_18, extrabuf, __tmp_19)
                }
                extrabuf
            };
            (*extralen) = (*(*this)
                .ReceiveQueue
                .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
            .ExtraLen;
        }
        (*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .IsActive = 0_u32;
        (*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .IsRead = 0_u32;
        (*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .IsACK = 0_u32;
        (*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .BufLen = 0;
        (*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .ExtraLen = 0;
        i = index;
        'loop_: while ((i) < (((*this).ReceiveCount) - (1))) {
            'for_body: {
                (*(*this).ReceiveIndex.offset((i) as isize)) =
                    (*(*this).ReceiveIndex.offset(((i) + (1)) as isize));
            }
            i.postfix_inc();
        }
        (*(*this)
            .ReceiveIndex
            .offset((((*this).ReceiveCount) - (1)) as isize)) = 0;
        (*this).ReceiveCount.postfix_dec();
        return (1);
    }
}
impl CommBufferClass {
    pub unsafe fn Get_Receive(this: *mut Self, mut index: i32) -> *mut ReceiveQueueType {
        if (((*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .IsActive as i32)
            == (0))
        {
            return std::ptr::null_mut();
        } else {
            return (&mut (*(*this)
                .ReceiveQueue
                .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                as *mut ReceiveQueueType);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl CommBufferClass {
    pub unsafe fn Add_Delay(this: *mut Self, mut delay: u32) {
        let mut roundoff: i32 = 0;
        if (((*this).NumDelay) == (256_u32)) {
            (*this).DelaySum = ((*this).DelaySum).wrapping_sub((*this).MeanDelay);
            (*this).DelaySum = ((*this).DelaySum).wrapping_add(delay);
            if ((((*this).DelaySum) & (255_u32)) > (127_u32)) {
                roundoff = 1;
            }
            (*this).MeanDelay = (((*this).DelaySum) >> (8)).wrapping_add((roundoff as u32));
        } else {
            (*this).NumDelay.postfix_inc();
            (*this).DelaySum = ((*this).DelaySum).wrapping_add(delay);
            (*this).MeanDelay = ((*this).DelaySum).wrapping_div((*this).NumDelay);
        }
        if ((delay) > ((*this).MaxDelay)) {
            (*this).MaxDelay = delay;
        }
    }
}
impl CommBufferClass {
    pub unsafe fn Avg_Response_Time(this: *mut Self) -> u32 {
        return ((*this).MeanDelay);
    }
}
impl CommBufferClass {
    pub unsafe fn Max_Response_Time(this: *mut Self) -> u32 {
        return ((*this).MaxDelay);
    }
}
impl CommBufferClass {
    pub unsafe fn Reset_Response_Time(this: *mut Self) {
        (*this).DelaySum = 0_u32;
        (*this).NumDelay = 0_u32;
        (*this).MeanDelay = 0_u32;
        (*this).MaxDelay = 0_u32;
    }
}
impl CommBufferClass {
    pub unsafe fn Configure_Debug(
        this: *mut Self,
        mut type_offset: i32,
        mut type_size: i32,
        mut names: *mut *mut libc::c_char,
        mut namestart: i32,
        mut namecount: i32,
    ) {
        (*this).DebugOffset = type_offset;
        (*this).DebugSize = type_size;
        (*this).DebugNames = names;
        (*this).DebugNameStart = namestart;
        (*this).DebugNameCount = namecount;
    }
}
impl CommBufferClass {
    pub unsafe fn Mono_Debug_Print(this: *mut Self, mut refresh: i32) {
        let mut i: i32 = 0_i32;
        let mut row: i32 = 0_i32;
        let mut col: i32 = 0_i32;
        let mut num: i32 = 0_i32;
        let mut hdr: *mut CommHdr_2 = std::ptr::null_mut();
        if (((*this).MaxSend) <= (16)) {
            (unsafe { CommBufferClass::Mono_Debug_Print2(this, refresh) });
            return;
        }
        if (refresh != 0) {
            (unsafe { Mono_Clear_Screen_3() });
            (unsafe {
                Mono_Printf_4 ( c"\xda\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xbf\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                                                             \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                                                             \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                                                             \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xb4\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3              Send Queue              \xb3             Receive Queue            \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3 ID  Ct ACK   ID  Ct ACK    ID  Ct ACK\xb3 ID  Rd ACK    ID  Rd ACK   ID  Rd ACK\xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xc0\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xd9" .as_ptr() , Box::new ( [ ] ) )
            });
        }
        if (((*this).MaxSend) <= (48)) {
            num = (*this).MaxSend;
        } else {
            num = 48;
        }
        col = 0;
        row = 0;
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (unsafe {
                    Mono_Set_Cursor_5(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut send_col_0))
                            [(col) as usize],
                        ((row) + (8)),
                    )
                });
                if ((*(*this).SendQueue.offset((i) as isize)).IsActive != 0) {
                    hdr = ((*(*this).SendQueue.offset((i) as isize)).Buffer as *mut CommHdr_2);
                    (*hdr).MagicNumber = (*hdr).MagicNumber;
                    (*hdr).Code = (*hdr).Code;
                    (unsafe {
                        Mono_Printf_4(
                            c"%4d %2d  %d".as_ptr(),
                            Box::new([
                                ((*hdr).PacketID).into(),
                                ((*(*this).SendQueue.offset((i) as isize)).SendCount).into(),
                                ((*(*this).SendQueue.offset((i) as isize)).IsACK as i32).into(),
                            ]),
                        )
                    });
                } else {
                    (unsafe { Mono_Printf_4(c"____ __  _ ".as_ptr(), Box::new([])) });
                }
                row.postfix_inc();
                if ((row) > (15)) {
                    row = 0;
                    col.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        if (((*this).MaxReceive) <= (48)) {
            num = (*this).MaxSend;
        } else {
            num = 48;
        }
        col = 0;
        row = 0;
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                (unsafe {
                    Mono_Set_Cursor_5(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut receive_col_1))
                            [(col) as usize],
                        ((row) + (8)),
                    )
                });
                if ((*(*this).ReceiveQueue.offset((i) as isize)).IsActive != 0) {
                    hdr = ((*(*this).ReceiveQueue.offset((i) as isize)).Buffer as *mut CommHdr_2);
                    (unsafe {
                        Mono_Printf_4(
                            c"%4d  %d  %d".as_ptr(),
                            Box::new([
                                ((*hdr).PacketID).into(),
                                ((*(*this).ReceiveQueue.offset((i) as isize)).IsRead as i32).into(),
                                ((*(*this).ReceiveQueue.offset((i) as isize)).IsACK as i32).into(),
                            ]),
                        )
                    });
                } else {
                    (unsafe { Mono_Printf_4(c"____  _  _ ".as_ptr(), Box::new([])) });
                }
                row.postfix_inc();
                if ((row) > (15)) {
                    row = 0;
                    col.postfix_inc();
                }
            }
            i.postfix_inc();
        }
    }
}
static mut send_col_0: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [1, 14, 28] });
static mut receive_col_1: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [40, 54, 68] });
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
pub struct CommHdr_2 {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
}
impl CommBufferClass {
    pub unsafe fn Mono_Debug_Print2(this: *mut Self, mut refresh: i32) {
        let mut i: i32 = 0_i32;
        let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
        let mut val: i32 = 0_i32;
        let mut hdr: *mut CommHdr_6 = std::ptr::null_mut();
        if (refresh != 0) {
            (unsafe { Mono_Clear_Screen_3() });
            (unsafe {
                Mono_Printf_4 ( c"\xda\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xbf\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                                                             \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                                                             \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                                                             \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xb4\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3              Send Queue              \xb3             Receive Queue            \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3 ID  Ct Type   Data  Name         ACK \xb3 ID  Rd Type   Data  Name         ACK \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xb3                                      \xb3                                      \xb3\n" .as_ptr() , Box::new ( [ ] ) )
            });
            (unsafe {
                Mono_Printf_4 ( c"\xc0\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xd9" .as_ptr() , Box::new ( [ ] ) )
            });
        }
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (unsafe { Mono_Set_Cursor_5(1, ((8) + (i))) });
                if ((*(*this).SendQueue.offset((i) as isize)).IsActive != 0) {
                    hdr = ((*(*this).SendQueue.offset((i) as isize)).Buffer as *mut CommHdr_6);
                    (*hdr).MagicNumber = (*hdr).MagicNumber;
                    (*hdr).Code = (*hdr).Code;
                    (unsafe {
                        sprintf_7(
                            txt.as_mut_ptr(),
                            c"%4d %2d %-5s  ".as_ptr(),
                            Box::new([
                                ((*hdr).PacketID).into(),
                                ((*(*this).SendQueue.offset((i) as isize)).SendCount).into(),
                                (unsafe { ConnectionClass::Command_Name(((*hdr).Code as i32)) })
                                    .into(),
                            ]),
                        )
                    });
                    if ((*this).DebugSize != 0)
                        && ((((*this).DebugOffset) + ((*this).DebugSize))
                            <= ((*(*this).SendQueue.offset((i) as isize)).BufLen))
                    {
                        if (((*this).DebugSize) == (1)) {
                            val = ((*((*(*this).SendQueue.offset((i) as isize))
                                .Buffer
                                .offset(((*this).DebugOffset) as isize)))
                                as i32);
                        } else if (((*this).DebugSize) == (2)) {
                            val = ((*(((*(*this).SendQueue.offset((i) as isize))
                                .Buffer
                                .offset(((*this).DebugOffset) as isize))
                                as *mut i16)) as i32);
                        } else if (((*this).DebugSize) == (4)) {
                            val = (*(((*(*this).SendQueue.offset((i) as isize))
                                .Buffer
                                .offset(((*this).DebugOffset) as isize))
                                as *mut i32));
                        }
                        (unsafe {
                            sprintf_7(
                                txt.as_mut_ptr().offset(
                                    (libc::strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c"%4d  ".as_ptr(),
                                Box::new([(val).into()]),
                            )
                        });
                        if ((((*this).DebugNameCount) > (0)) && ((val) >= (0)))
                            && ((val) < ((*this).DebugNameCount))
                        {
                            (unsafe {
                                sprintf_7(
                                    txt.as_mut_ptr().offset(
                                        (libc::strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                    ),
                                    c"%-12s  %x".as_ptr(),
                                    Box::new([
                                        (*(*this)
                                            .DebugNames
                                            .offset(((val) - ((*this).DebugNameStart)) as isize))
                                        .into(),
                                        ((*(*this).SendQueue.offset((i) as isize)).IsACK as i32)
                                            .into(),
                                    ]),
                                )
                            });
                        } else {
                            (unsafe {
                                sprintf_7(
                                    txt.as_mut_ptr().offset(
                                        (libc::strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                    ),
                                    c"              %x".as_ptr(),
                                    Box::new([((*(*this).SendQueue.offset((i) as isize)).IsACK
                                        as i32)
                                        .into()]),
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            sprintf_7(
                                txt.as_mut_ptr().offset(
                                    (libc::strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c"                    %x".as_ptr(),
                                Box::new([((*(*this).SendQueue.offset((i) as isize)).IsACK
                                    as i32)
                                    .into()]),
                            )
                        });
                    }
                    (unsafe {
                        Mono_Printf_4(c"%s".as_ptr(), Box::new([(txt.as_mut_ptr()).into()]))
                    });
                } else {
                    (unsafe {
                        Mono_Printf_4(
                            c"____ __                            _".as_ptr(),
                            Box::new([]),
                        )
                    });
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                (unsafe { Mono_Set_Cursor_5(40, ((8) + (i))) });
                if ((*(*this).ReceiveQueue.offset((i) as isize)).IsActive != 0) {
                    hdr = ((*(*this).ReceiveQueue.offset((i) as isize)).Buffer as *mut CommHdr_6);
                    (*hdr).MagicNumber = (*hdr).MagicNumber;
                    (*hdr).Code = (*hdr).Code;
                    (unsafe {
                        sprintf_7(
                            txt.as_mut_ptr(),
                            c"%4d %2d %-5s  ".as_ptr(),
                            Box::new([
                                ((*hdr).PacketID).into(),
                                ((*(*this).ReceiveQueue.offset((i) as isize)).IsRead as i32).into(),
                                (unsafe { ConnectionClass::Command_Name(((*hdr).Code as i32)) })
                                    .into(),
                            ]),
                        )
                    });
                    if ((*this).DebugSize != 0)
                        && ((((*this).DebugOffset) + ((*this).DebugSize))
                            <= ((*(*this).ReceiveQueue.offset((i) as isize)).BufLen))
                    {
                        if (((*this).DebugSize) == (1)) {
                            val = ((*((*(*this).ReceiveQueue.offset((i) as isize))
                                .Buffer
                                .offset(((*this).DebugOffset) as isize)))
                                as i32);
                        } else if (((*this).DebugSize) == (2)) {
                            val = ((*(((*(*this).ReceiveQueue.offset((i) as isize))
                                .Buffer
                                .offset(((*this).DebugOffset) as isize))
                                as *mut i16)) as i32);
                        } else if (((*this).DebugSize) == (4)) {
                            val = (*(((*(*this).ReceiveQueue.offset((i) as isize))
                                .Buffer
                                .offset(((*this).DebugOffset) as isize))
                                as *mut i32));
                        }
                        (unsafe {
                            sprintf_7(
                                txt.as_mut_ptr().offset(
                                    (libc::strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c"%4d  ".as_ptr(),
                                Box::new([(val).into()]),
                            )
                        });
                        if ((((*this).DebugNameCount) > (0)) && ((val) >= (0)))
                            && ((val) < ((*this).DebugNameCount))
                        {
                            (unsafe {
                                sprintf_7(
                                    txt.as_mut_ptr().offset(
                                        (libc::strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                    ),
                                    c"%-12s  %x".as_ptr(),
                                    Box::new([
                                        (*(*this)
                                            .DebugNames
                                            .offset(((val) - ((*this).DebugNameStart)) as isize))
                                        .into(),
                                        ((*(*this).ReceiveQueue.offset((i) as isize)).IsACK as i32)
                                            .into(),
                                    ]),
                                )
                            });
                        } else {
                            (unsafe {
                                sprintf_7(
                                    txt.as_mut_ptr().offset(
                                        (libc::strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                    ),
                                    c"              %x".as_ptr(),
                                    Box::new([((*(*this).ReceiveQueue.offset((i) as isize)).IsACK
                                        as i32)
                                        .into()]),
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            sprintf_7(
                                txt.as_mut_ptr().offset(
                                    (libc::strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c"                    %x".as_ptr(),
                                Box::new([((*(*this).ReceiveQueue.offset((i) as isize)).IsACK
                                    as i32)
                                    .into()]),
                            )
                        });
                    }
                    (unsafe {
                        Mono_Printf_4(c"%s".as_ptr(), Box::new([(txt.as_mut_ptr()).into()]))
                    });
                } else {
                    (unsafe {
                        Mono_Printf_4(
                            c"____ __                            _".as_ptr(),
                            Box::new([]),
                        )
                    });
                }
            }
            i.postfix_inc();
        }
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
pub struct CommHdr_6 {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
}
pub unsafe fn __cpp2rust_init_globals() {}
