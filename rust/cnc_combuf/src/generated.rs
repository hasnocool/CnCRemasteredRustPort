use std::ffi::{c_char, c_void};

/// C varargs, lowered by cpp2rust to a `Box<[VaArg]>` at the
/// `Mono_Printf` call sites in the mono debug printers.
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
}

impl From<i32> for VaArg {
    fn from(value: i32) -> Self { VaArg::Int(value as i64) }
}

impl From<u32> for VaArg {
    fn from(value: u32) -> Self { VaArg::UInt(value as u64) }
}

impl From<u64> for VaArg {
    fn from(value: u64) -> Self { VaArg::UInt(value) }
}

impl From<*mut c_char> for VaArg {
    fn from(value: *mut c_char) -> Self { VaArg::Str(value as *const c_char) }
}

fn mono_pad(out: &mut Vec<u8>, text: &[u8], width: usize, left: bool) {
    if left {
        out.extend_from_slice(text);
        for _ in text.len()..width { out.push(b' '); }
    } else {
        for _ in text.len()..width { out.push(b' '); }
        out.extend_from_slice(text);
    }
}

/// The variadic `Mono_Printf` (`MONOC.H`): formats the used conversions
/// and forwards the text to the crate recorder, exactly as the C++
/// side's `combufstub.cpp` definition does with vsnprintf.
pub unsafe fn Mono_Printf_4(mut fmt: *const c_char, args: Box<[VaArg]>) -> i32 {
    let mut out: Vec<u8> = Vec::new();
    let mut argi: usize = 0;
    let bytes = unsafe { std::ffi::CStr::from_ptr(fmt) }.to_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 1 < bytes.len() {
            let mut j = i + 1;
            let mut left = false;
            if bytes[j] == b'-' { left = true; j += 1; }
            let mut width: usize = 0;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                width = width * 10 + (bytes[j] - b'0') as usize;
                j += 1;
            }
            if j >= bytes.len() { break; }
            match bytes[j] {
                b'd' | b'x' => {
                    let v: i64 = match args.get(argi) {
                        Some(VaArg::Int(v)) => *v,
                        Some(VaArg::UInt(v)) => *v as i64,
                        _ => 0,
                    };
                    argi += 1;
                    let text = if bytes[j] == b'd' {
                        (v as i32).to_string()
                    } else {
                        format!("{:x}", v as u32)
                    };
                    mono_pad(&mut out, text.as_bytes(), width, left);
                    i = j + 1;
                }
                b's' => {
                    let p: *const c_char = match args.get(argi) {
                        Some(VaArg::Str(p)) => *p,
                        _ => std::ptr::null(),
                    };
                    argi += 1;
                    let text: &[u8] = if p.is_null() {
                        b""
                    } else {
                        unsafe { std::ffi::CStr::from_ptr(p) }.to_bytes()
                    };
                    mono_pad(&mut out, text, width, left);
                    i = j + 1;
                }
                b'%' => { out.push(b'%'); i = j + 1; }
                _ => { out.push(bytes[i]); i += 1; }
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out.push(0);
    let _ = unsafe { crate::cnc_combuf_mono_printf_text(out.as_ptr() as *const c_char) };
    (out.len() - 1) as i32
}

pub unsafe fn Mono_Clear_Screen_3() {
    crate::cnc_combuf_mono_clear();
}

pub unsafe fn Mono_Set_Cursor_5(mut x: i32, mut y: i32) {
    crate::cnc_combuf_mono_set_cursor(x, y);
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ConnectionClass {}

impl ConnectionClass {
    pub unsafe fn Command_Name(command: i32) -> *mut c_char {
        crate::combuf_command_name(command)
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SendQueueType {
    pub IsActive: u32,
    pub IsACK: u32,
    pub FirstTime: u32,
    pub LastTime: u32,
    pub SendCount: u32,
    pub BufLen: i32,
    pub Buffer: *mut c_char,
    pub ExtraLen: i32,
    pub ExtraBuffer: *mut c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ReceiveQueueType {
    pub IsActive: u32,
    pub IsRead: u32,
    pub IsACK: u32,
    pub BufLen: i32,
    pub Buffer: *mut c_char,
    pub ExtraLen: i32,
    pub ExtraBuffer: *mut c_char,
}
#[repr(C)]
#[derive(Clone)]
pub struct CommBufferClass {
    pub MaxSend: i32,
    pub MaxReceive: i32,
    pub MaxPacketSize: i32,
    pub MaxExtraSize: i32,
    pub DelaySum: u32,
    pub NumDelay: u32,
    pub MeanDelay: u32,
    pub MaxDelay: u32,
    pub SendQueue: *mut SendQueueType,
    pub SendCount: i32,
    pub SendTotal: u32,
    pub SendIndex: *mut i32,
    pub ReceiveQueue: *mut ReceiveQueueType,
    pub ReceiveCount: i32,
    pub ReceiveTotal: u32,
    pub ReceiveIndex: *mut i32,
    pub DebugOffset: i32,
    pub DebugSize: i32,
    pub DebugNames: *mut *mut c_char,
    pub DebugNameStart: i32,
    pub DebugNameCount: i32,
}
impl CommBufferClass {
    /// `CommBufferClass::~CommBufferClass` (COMBUF.CPP). cpp2rust drops
    /// the destructor; restored here because the harness deletes queues
    /// on both halves. Buffers were allocated as forgotten Vecs of the
    /// shipped lengths, so they are reclaimed the same way.
    pub unsafe fn destroy(this: *mut Self) {
        let mut i: i32 = 0;
        i = 0;
        while ((i) < ((*this).MaxSend)) {
            let q = (*this).SendQueue.offset((i) as isize);
            if !(*q).Buffer.is_null() {
                let _ = Vec::from_raw_parts((*q).Buffer, ((*this).MaxPacketSize) as usize, ((*this).MaxPacketSize) as usize);
                (*q).Buffer = std::ptr::null_mut();
            }
            if !(*q).ExtraBuffer.is_null() {
                let _ = Vec::from_raw_parts((*q).ExtraBuffer, ((*this).MaxExtraSize) as usize, ((*this).MaxExtraSize) as usize);
                (*q).ExtraBuffer = std::ptr::null_mut();
            }
            i += 1;
        }
        i = 0;
        while ((i) < ((*this).MaxReceive)) {
            let q = (*this).ReceiveQueue.offset((i) as isize);
            if !(*q).Buffer.is_null() {
                let _ = Vec::from_raw_parts((*q).Buffer, ((*this).MaxPacketSize) as usize, ((*this).MaxPacketSize) as usize);
                (*q).Buffer = std::ptr::null_mut();
            }
            if !(*q).ExtraBuffer.is_null() {
                let _ = Vec::from_raw_parts((*q).ExtraBuffer, ((*this).MaxExtraSize) as usize, ((*this).MaxExtraSize) as usize);
                (*q).ExtraBuffer = std::ptr::null_mut();
            }
            i += 1;
        }
        if !((*this).SendQueue).is_null() {
            let _ = Vec::from_raw_parts((*this).SendQueue, ((*this).MaxSend) as usize, ((*this).MaxSend) as usize);
            (*this).SendQueue = std::ptr::null_mut();
        }
        if !((*this).ReceiveQueue).is_null() {
            let _ = Vec::from_raw_parts((*this).ReceiveQueue, ((*this).MaxReceive) as usize, ((*this).MaxReceive) as usize);
            (*this).ReceiveQueue = std::ptr::null_mut();
        }
        if !((*this).SendIndex).is_null() {
            let _ = Vec::from_raw_parts((*this).SendIndex, ((*this).MaxSend) as usize, ((*this).MaxSend) as usize);
            (*this).SendIndex = std::ptr::null_mut();
        }
        if !((*this).ReceiveIndex).is_null() {
            let _ = Vec::from_raw_parts((*this).ReceiveIndex, ((*this).MaxReceive) as usize, ((*this).MaxReceive) as usize);
            (*this).ReceiveIndex = std::ptr::null_mut();
        }
    }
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
        (*this).SendQueue = ({ let mut __v: ::std::vec::Vec<SendQueueType> = ::std::vec::from_elem(<SendQueueType>::default(), (0..(numsend as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).ReceiveQueue = ({ let mut __v: ::std::vec::Vec<ReceiveQueueType> = ::std::vec::from_elem(<ReceiveQueueType>::default(), (0..(numreceive as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).SendIndex = ({ let mut __v: ::std::vec::Vec<i32> = ::std::vec::from_elem(0_i32, (0..(numsend as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).ReceiveIndex = ({ let mut __v: ::std::vec::Vec<i32> = ::std::vec::from_elem(0_i32, (0..(numreceive as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (*(*this).SendQueue.offset((i) as isize)).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(maxlen as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                if (((*this).MaxExtraSize) > (0)) {
                    (*(*this).SendQueue.offset((i) as isize)).ExtraBuffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).MaxExtraSize as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                } else {
                    (*(*this).SendQueue.offset((i) as isize)).ExtraBuffer = std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                (*(*this).ReceiveQueue.offset((i) as isize)).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(maxlen as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                if (((*this).MaxExtraSize) > (0)) {
                    (*(*this).ReceiveQueue.offset((i) as isize)).ExtraBuffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).MaxExtraSize as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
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
pub unsafe fn Queue_Send(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
        mut extrabuf: *mut c_void,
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
                { ((*(*this).SendQueue.offset((index) as isize)).Buffer as *mut c_void) };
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
                        as *mut c_void)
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
pub unsafe fn UnQueue_Send(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
        mut index: i32,
        mut extrabuf: *mut c_void,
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
                    .Buffer as *const c_void)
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
                    .ExtraBuffer as *const c_void)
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
pub unsafe fn Queue_Receive(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
        mut extrabuf: *mut c_void,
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
                ((*(*this).ReceiveQueue.offset((index) as isize)).Buffer as *mut c_void)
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
                        as *mut c_void)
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
pub unsafe fn UnQueue_Receive(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
        mut index: i32,
        mut extrabuf: *mut c_void,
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
                    .Buffer as *const c_void)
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
                    .ExtraBuffer as *const c_void)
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
pub unsafe fn Avg_Response_Time(this: *mut Self) -> u32 {
        return ((*this).MeanDelay);
    }
pub unsafe fn Max_Response_Time(this: *mut Self) -> u32 {
        return ((*this).MaxDelay);
    }
pub unsafe fn Reset_Response_Time(this: *mut Self) {
        (*this).DelaySum = 0_u32;
        (*this).NumDelay = 0_u32;
        (*this).MeanDelay = 0_u32;
        (*this).MaxDelay = 0_u32;
    }
pub unsafe fn Configure_Debug(
        this: *mut Self,
        mut type_offset: i32,
        mut type_size: i32,
        mut names: *mut *mut c_char,
        mut namestart: i32,
        mut namecount: i32,
    ) {
        (*this).DebugOffset = type_offset;
        (*this).DebugSize = type_size;
        (*this).DebugNames = names;
        (*this).DebugNameStart = namestart;
        (*this).DebugNameCount = namecount;
    }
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
                        (*send_col_0_get_mut())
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
                                ((*hdr).PacketID as i32).into(),
                                ((*(*this).SendQueue.offset((i) as isize)).SendCount as i32).into(),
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
                        (*receive_col_1_get_mut())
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
                                ((*hdr).PacketID as i32).into(),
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
pub unsafe fn Mono_Debug_Print2(this: *mut Self, mut refresh: i32) {
        let mut i: i32 = 0_i32;
        let mut txt: [c_char; 80] = [(0 as c_char); 80];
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
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%4d %2d %-5s  ".as_ptr(),
                            Box::new([
                                ((*hdr).PacketID as i32).into(),
                                ((*(*this).SendQueue.offset((i) as isize)).SendCount as i32).into(),
                                CrtArg::Str((unsafe { ConnectionClass::Command_Name(((*hdr).Code as i32)) }) as *const c_char),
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
                            cnc_sprintf(
                                txt.as_mut_ptr().offset(
                                    (cnc_strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c"%4d  ".as_ptr(),
                                Box::new([(val).into()]),
                            )
                        });
                        if ((((*this).DebugNameCount) > (0)) && ((val) >= (0)))
                            && ((val) < ((*this).DebugNameCount))
                        {
                            (unsafe {
                                cnc_sprintf(
                                    txt.as_mut_ptr().offset(
                                        (cnc_strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                    ),
                                    c"%-12s  %x".as_ptr(),
                                    Box::new([
                                        CrtArg::Str((*(*this).DebugNames.offset(((val) - ((*this).DebugNameStart)) as isize)) as *const c_char),
                                        ((*(*this).SendQueue.offset((i) as isize)).IsACK as i32)
                                            .into(),
                                    ]),
                                )
                            });
                        } else {
                            (unsafe {
                                cnc_sprintf(
                                    txt.as_mut_ptr().offset(
                                        (cnc_strlen((txt.as_mut_ptr()).cast_const())) as isize,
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
                            cnc_sprintf(
                                txt.as_mut_ptr().offset(
                                    (cnc_strlen((txt.as_mut_ptr()).cast_const())) as isize,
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
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%4d %2d %-5s  ".as_ptr(),
                            Box::new([
                                ((*hdr).PacketID as i32).into(),
                                ((*(*this).ReceiveQueue.offset((i) as isize)).IsRead as i32).into(),
                                CrtArg::Str((unsafe { ConnectionClass::Command_Name(((*hdr).Code as i32)) }) as *const c_char),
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
                            cnc_sprintf(
                                txt.as_mut_ptr().offset(
                                    (cnc_strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c"%4d  ".as_ptr(),
                                Box::new([(val).into()]),
                            )
                        });
                        if ((((*this).DebugNameCount) > (0)) && ((val) >= (0)))
                            && ((val) < ((*this).DebugNameCount))
                        {
                            (unsafe {
                                cnc_sprintf(
                                    txt.as_mut_ptr().offset(
                                        (cnc_strlen((txt.as_mut_ptr()).cast_const())) as isize,
                                    ),
                                    c"%-12s  %x".as_ptr(),
                                    Box::new([
                                        CrtArg::Str((*(*this).DebugNames.offset(((val) - ((*this).DebugNameStart)) as isize)) as *const c_char),
                                        ((*(*this).ReceiveQueue.offset((i) as isize)).IsACK as i32)
                                            .into(),
                                    ]),
                                )
                            });
                        } else {
                            (unsafe {
                                cnc_sprintf(
                                    txt.as_mut_ptr().offset(
                                        (cnc_strlen((txt.as_mut_ptr()).cast_const())) as isize,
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
                            cnc_sprintf(
                                txt.as_mut_ptr().offset(
                                    (cnc_strlen((txt.as_mut_ptr()).cast_const())) as isize,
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

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct send_col_0_SyncCell<T>(T);
impl<T> std::ops::Deref for send_col_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for send_col_0_SyncCell<T> {}
unsafe impl<T> Send for send_col_0_SyncCell<T> {}

unsafe fn __static_init_send_col_0() -> send_col_0_SyncCell<[i32; 3]> {
    send_col_0_SyncCell(unsafe {  [1, 14, 28]
    })
}

/// The static, initialised exactly once.
pub static send_col_0: std::sync::OnceLock<send_col_0_SyncCell<[i32; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn send_col_0_get() -> &'static [i32; 3] {
    &send_col_0.get_or_init(|| unsafe { __static_init_send_col_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn send_col_0_get_mut() -> &'static mut [i32; 3] {
    let cell = send_col_0.get_or_init(|| unsafe { __static_init_send_col_0() });
    &mut (*(cell as *const send_col_0_SyncCell<[i32; 3]> as *mut send_col_0_SyncCell<[i32; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct receive_col_1_SyncCell<T>(T);
impl<T> std::ops::Deref for receive_col_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for receive_col_1_SyncCell<T> {}
unsafe impl<T> Send for receive_col_1_SyncCell<T> {}

unsafe fn __static_init_receive_col_1() -> receive_col_1_SyncCell<[i32; 3]> {
    receive_col_1_SyncCell(unsafe {  [40, 54, 68]
    })
}

/// The static, initialised exactly once.
pub static receive_col_1: std::sync::OnceLock<receive_col_1_SyncCell<[i32; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn receive_col_1_get() -> &'static [i32; 3] {
    &receive_col_1.get_or_init(|| unsafe { __static_init_receive_col_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn receive_col_1_get_mut() -> &'static mut [i32; 3] {
    let cell = receive_col_1.get_or_init(|| unsafe { __static_init_receive_col_1() });
    &mut (*(cell as *const receive_col_1_SyncCell<[i32; 3]> as *mut receive_col_1_SyncCell<[i32; 3]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CommHdr_2 {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CommHdr_6 {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
}
pub unsafe fn __cpp2rust_init_globals() {}
