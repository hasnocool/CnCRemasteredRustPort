use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CommHeaderType {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
}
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
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ReceiveQueueType {
    pub IsActive: u32,
    pub IsRead: u32,
    pub IsACK: u32,
    pub BufLen: i32,
    pub Buffer: *mut c_char,
}
pub type ConnectionClass_ConnectionEnum = u32;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_ACK: ConnectionClass_ConnectionEnum = 0;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK: ConnectionClass_ConnectionEnum = 1;
pub const ConnectionClass_ConnectionEnum_PACKET_ACK: ConnectionClass_ConnectionEnum = 2;
pub const ConnectionClass_ConnectionEnum_PACKET_COUNT: ConnectionClass_ConnectionEnum = 3;
#[repr(C)]
#[derive(Clone)]
pub struct ConnectionClass {
    MaxPacketLen: i32,
    PacketBuf: *mut c_char,
    MagicNum: u16,
    RetryDelta: u32,
    MaxRetries: u32,
    Timeout: u32,
}
impl ConnectionClass {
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
        (*this).MaxPacketLen = ((maxlen) + (::std::mem::size_of::<CommHeaderType>() as i32));
        (*this).MagicNum = magicnum;
        (*this).RetryDelta = retry_delta;
        (*this).MaxRetries = max_retries;
        (*this).Timeout = timeout;
        (*this).PacketBuf = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).MaxPacketLen as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        {
            let mut __tmp_0 = { ((*this).PacketBuf as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((*this).MaxPacketLen as usize) {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
pub unsafe fn Magic_Num(this: *mut Self) -> u16 {
        return ((*this).MagicNum);
    }
pub unsafe fn Time() -> u32 {
        return (unsafe { crate::seqconn_time() });
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct CommQueueClass {
    pub MaxSend: i32,
    pub MaxReceive: i32,
    pub MaxPacketSize: i32,
    pub DelaySum: u32,
    pub NumDelay: u32,
    pub MeanDelay: u32,
    pub MaxDelay: u32,
    pub SendQueue: *mut SendQueueType,
    pub SendCount: i32,
    pub SendNext: i32,
    pub SendEmpty: i32,
    pub SendTotal: u32,
    pub ReceiveQueue: *mut ReceiveQueueType,
    pub ReceiveCount: i32,
    pub ReceiveNext: i32,
    pub ReceiveEmpty: i32,
    pub ReceiveTotal: u32,
    pub DebugOffset: i32,
    pub DebugSize: i32,
    pub DebugNames: *mut *mut c_char,
    pub DebugMaxNames: i32,
}
impl CommQueueClass {
pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numreceive: i32,
        mut maxlen: i32,
    ) {
        (&raw mut (*this).MaxSend).write(0_i32);
        (&raw mut (*this).MaxReceive).write(0_i32);
        (&raw mut (*this).MaxPacketSize).write(0_i32);
        (&raw mut (*this).DelaySum).write(0_u32);
        (&raw mut (*this).NumDelay).write(0_u32);
        (&raw mut (*this).MeanDelay).write(0_u32);
        (&raw mut (*this).MaxDelay).write(0_u32);
        (&raw mut (*this).SendQueue).write(std::ptr::null_mut());
        (&raw mut (*this).SendCount).write(0_i32);
        (&raw mut (*this).SendNext).write(0_i32);
        (&raw mut (*this).SendEmpty).write(0_i32);
        (&raw mut (*this).SendTotal).write(0_u32);
        (&raw mut (*this).ReceiveQueue).write(std::ptr::null_mut());
        (&raw mut (*this).ReceiveCount).write(0_i32);
        (&raw mut (*this).ReceiveNext).write(0_i32);
        (&raw mut (*this).ReceiveEmpty).write(0_i32);
        (&raw mut (*this).ReceiveTotal).write(0_u32);
        (&raw mut (*this).DebugOffset).write(0_i32);
        (&raw mut (*this).DebugSize).write(0_i32);
        (&raw mut (*this).DebugNames).write(std::ptr::null_mut());
        (&raw mut (*this).DebugMaxNames).write(0_i32);
        let mut i: i32 = 0_i32;
        (*this).MaxSend = numsend;
        (*this).MaxReceive = numreceive;
        (*this).MaxPacketSize = maxlen;
        (*this).SendQueue = ({ let mut __v: ::std::vec::Vec<SendQueueType> = ::std::vec::from_elem(<SendQueueType>::default(), (0..(numsend as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).ReceiveQueue = ({ let mut __v: ::std::vec::Vec<ReceiveQueueType> = ::std::vec::from_elem(<ReceiveQueueType>::default(), (0..(numreceive as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (*(*this).SendQueue.offset((i) as isize)).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(maxlen as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                {
                    let mut __tmp_1 = {
                        ((*(*this).SendQueue.offset((i) as isize)).Buffer as *mut c_void)
                    };
                    let mut byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..(maxlen as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_1
                };
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                (*(*this).ReceiveQueue.offset((i) as isize)).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(maxlen as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                {
                    let mut __tmp_2 = {
                        ((*(*this).ReceiveQueue.offset((i) as isize)).Buffer as *mut c_void)
                    };
                    let mut byte_0 = __tmp_2 as *mut u8;
                    for offset in 0..(maxlen as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_2
                };
            }
            i.postfix_inc();
        }
        (unsafe { CommQueueClass::Init(this) });
    }
pub unsafe fn Num_Send(this: *mut Self) -> i32 {
        return ((*this).SendCount);
    }
pub unsafe fn Max_Send(this: *mut Self) -> i32 {
        return ((*this).MaxSend);
    }
pub unsafe fn Num_Receive(this: *mut Self) -> i32 {
        return ((*this).ReceiveCount);
    }
pub unsafe fn Max_Receive(this: *mut Self) -> i32 {
        return ((*this).MaxReceive);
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
        (*this).SendNext = 0;
        (*this).SendEmpty = 0;
        (*this).ReceiveCount = 0;
        (*this).ReceiveNext = 0;
        (*this).ReceiveEmpty = 0;
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (*(*this).SendQueue.offset((i) as isize)).IsActive = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).IsACK = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).FirstTime = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).LastTime = 0_u32;
                (*(*this).SendQueue.offset((i) as isize)).SendCount = 0_u32;
                (*(*this).ReceiveQueue.offset((i) as isize)).BufLen = 0;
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
            }
            i.postfix_inc();
        }
        (*this).DebugOffset = 0;
        (*this).DebugSize = 0;
        (*this).DebugNames = std::ptr::null_mut();
        (*this).DebugMaxNames = 0;
    }
pub unsafe fn Queue_Send(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
    ) -> i32 {
        if (((*this).SendCount) == ((*this).MaxSend))
            || (((*(*this).SendQueue.offset(((*this).SendEmpty) as isize)).IsActive) != (0_u32))
        {
            return (0);
        }
        (*(*this).SendQueue.offset(((*this).SendEmpty) as isize)).IsActive = 1_u32;
        (*(*this).SendQueue.offset(((*this).SendEmpty) as isize)).IsACK = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendEmpty) as isize)).FirstTime = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendEmpty) as isize)).LastTime = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendEmpty) as isize)).SendCount = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendEmpty) as isize)).BufLen = buflen;
        {
            let mut __tmp_3 = {
                ((*(*this).SendQueue.offset(((*this).SendEmpty) as isize)).Buffer
                    as *mut c_void)
            };
            let mut __tmp_4 = { (buf).cast_const() };
            let mut __tmp_5 = { (buflen as usize) };
            if __tmp_5 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
            }
            __tmp_3
        };
        (*this).SendCount.postfix_inc();
        (*this).SendEmpty.postfix_inc();
        if (((*this).SendEmpty) == ((*this).MaxSend)) {
            (*this).SendEmpty = 0;
        }
        (*this).SendTotal.postfix_inc();
        return (1);
    }
pub unsafe fn UnQueue_Send(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
    ) -> i32 {
        if (((*this).SendCount) == (0))
            || (((*(*this).SendQueue.offset(((*this).SendNext) as isize)).IsActive) == (0_u32))
        {
            return (0);
        }
        if !((buf).is_null()) {
            {
                let mut __tmp_6 = {
                    ((*(*this).SendQueue.offset(((*this).SendNext) as isize)).Buffer
                        as *const c_void)
                };
                let mut __tmp_7 =
                    { ((*(*this).SendQueue.offset(((*this).SendNext) as isize)).BufLen as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_6, buf, __tmp_7)
                }
                buf
            };
            (*buflen) = (*(*this).SendQueue.offset(((*this).SendNext) as isize)).BufLen;
        }
        (*(*this).SendQueue.offset(((*this).SendNext) as isize)).IsActive = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendNext) as isize)).IsACK = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendNext) as isize)).FirstTime = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendNext) as isize)).LastTime = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendNext) as isize)).SendCount = 0_u32;
        (*(*this).SendQueue.offset(((*this).SendNext) as isize)).BufLen = 0;
        (*this).SendCount.postfix_dec();
        (*this).SendNext.postfix_inc();
        if (((*this).SendNext) == ((*this).MaxSend)) {
            (*this).SendNext = 0;
        }
        return (1);
    }
pub unsafe fn Next_Send(this: *mut Self) -> *mut SendQueueType {
        if (((*this).SendCount) == (0)) {
            return std::ptr::null_mut();
        } else {
            return (&mut (*(*this).SendQueue.offset(((*this).SendNext) as isize))
                as *mut SendQueueType);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Queue_Receive(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
    ) -> i32 {
        if (((*this).ReceiveCount) == ((*this).MaxReceive))
            || (((*(*this).ReceiveQueue.offset(((*this).ReceiveEmpty) as isize)).IsActive)
                != (0_u32))
        {
            return (0);
        }
        (*(*this).ReceiveQueue.offset(((*this).ReceiveEmpty) as isize)).IsActive = 1_u32;
        (*(*this).ReceiveQueue.offset(((*this).ReceiveEmpty) as isize)).IsRead = 0_u32;
        (*(*this).ReceiveQueue.offset(((*this).ReceiveEmpty) as isize)).IsACK = 0_u32;
        (*(*this).ReceiveQueue.offset(((*this).ReceiveEmpty) as isize)).BufLen = buflen;
        {
            let mut __tmp_8 = {
                ((*(*this).ReceiveQueue.offset(((*this).ReceiveEmpty) as isize)).Buffer
                    as *mut c_void)
            };
            let mut __tmp_9 = { (buf).cast_const() };
            let mut __tmp_10 = { (buflen as usize) };
            if __tmp_10 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, __tmp_10)
            }
            __tmp_8
        };
        (*this).ReceiveCount.postfix_inc();
        (*this).ReceiveEmpty.postfix_inc();
        if (((*this).ReceiveEmpty) == ((*this).MaxReceive)) {
            (*this).ReceiveEmpty = 0;
        }
        (*this).ReceiveTotal.postfix_inc();
        return (1);
    }
pub unsafe fn UnQueue_Receive(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
    ) -> i32 {
        if (((*this).ReceiveCount) == (0))
            || (((*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize)).IsActive)
                == (0_u32))
        {
            return (0);
        }
        if !((buf).is_null()) {
            {
                let mut __tmp_11 = {
                    ((*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize)).Buffer
                        as *const c_void)
                };
                let mut __tmp_12 = {
                    ((*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize)).BufLen as usize)
                };
                if __tmp_12 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_11, buf, __tmp_12)
                }
                buf
            };
            (*buflen) = (*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize)).BufLen;
        }
        (*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize)).IsActive = 0_u32;
        (*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize)).IsRead = 0_u32;
        (*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize)).IsACK = 0_u32;
        (*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize)).BufLen = 0;
        (*this).ReceiveCount.postfix_dec();
        (*this).ReceiveNext.postfix_inc();
        if (((*this).ReceiveNext) == ((*this).MaxReceive)) {
            (*this).ReceiveNext = 0;
        }
        return (1);
    }
pub unsafe fn Next_Receive(this: *mut Self) -> *mut ReceiveQueueType {
        if (((*this).ReceiveCount) == (0)) {
            return std::ptr::null_mut();
        } else {
            return (&mut (*(*this).ReceiveQueue.offset(((*this).ReceiveNext) as isize))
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
}

impl CommQueueClass {
    /// `~CommQueueClass` (`COMQUEUE.CPP:121-139`): free every entry buffer,
    /// then the entry arrays.
    pub unsafe fn destructor(this: *mut Self) {
        let max_send = (*this).MaxSend;
        let max_receive = (*this).MaxReceive;
        let packet_size = (*this).MaxPacketSize as usize;
        for i in 0..max_send {
            let __p = (*(*this).SendQueue.offset(i as isize)).Buffer;
            if !__p.is_null() && packet_size != 0 {
                std::alloc::dealloc(
                    __p as *mut u8,
                    std::alloc::Layout::from_size_align_unchecked(packet_size, 1),
                );
            }
        }
        for i in 0..max_receive {
            let __p = (*(*this).ReceiveQueue.offset(i as isize)).Buffer;
            if !__p.is_null() && packet_size != 0 {
                std::alloc::dealloc(
                    __p as *mut u8,
                    std::alloc::Layout::from_size_align_unchecked(packet_size, 1),
                );
            }
        }
        if !(*this).SendQueue.is_null() && max_send > 0 {
            std::alloc::dealloc(
                (*this).SendQueue as *mut u8,
                std::alloc::Layout::array::<SendQueueType>(max_send as usize).unwrap(),
            );
        }
        if !(*this).ReceiveQueue.is_null() && max_receive > 0 {
            std::alloc::dealloc(
                (*this).ReceiveQueue as *mut u8,
                std::alloc::Layout::array::<ReceiveQueueType>(max_receive as usize).unwrap(),
            );
        }
        (*this).SendQueue = std::ptr::null_mut();
        (*this).ReceiveQueue = std::ptr::null_mut();
    }
}

impl SequencedConnClass {
    /// `~SequencedConnClass` (`SEQCONN.CPP:105-108`): `delete Queue`, then
    /// the base destructor's `delete [] PacketBuf`.
    pub unsafe fn destructor(this: *mut Self) {
        if !(*this).Queue.is_null() {
            CommQueueClass::destructor((*this).Queue);
            ::std::mem::drop(Box::from_raw((*this).Queue));
            (*this).Queue = std::ptr::null_mut();
        }
        if !(*this).PacketBuf.is_null() && (*this).MaxPacketLen > 0 {
            std::alloc::dealloc(
                (*this).PacketBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(
                    (*this).MaxPacketLen as usize, 1),
            );
            (*this).PacketBuf = std::ptr::null_mut();
        }
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct SequencedConnClass {
    pub MaxPacketLen: i32,
    pub PacketBuf: *mut c_char,
    pub MagicNum: u16,
    pub RetryDelta: u32,
    pub MaxRetries: u32,
    pub Timeout: u32,
    pub Queue: *mut CommQueueClass,
    pub NumRecNoAck: u32,
    pub NumRecAck: u32,
    pub NumSendNoAck: u32,
    pub NumSendAck: u32,
}
impl SequencedConnClass {
pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numreceive: i32,
        mut maxlen: i32,
        mut magicnum: u16,
        mut retry_delta: u32,
        mut max_retries: u32,
        mut timeout: u32,
    ) {
        ConnectionClass::construct(this.cast::<ConnectionClass>(), maxlen, magicnum, retry_delta, max_retries, timeout);
        (&raw mut (*this).Queue).write(std::ptr::null_mut());
        (&raw mut (*this).NumRecNoAck).write(0_u32);
        (&raw mut (*this).NumRecAck).write(0_u32);
        (&raw mut (*this).NumSendNoAck).write(0_u32);
        (&raw mut (*this).NumSendAck).write(0_u32);
        (*this).NumRecNoAck = 0_u32;
        (*this).NumRecAck = 0_u32;
        (*this).NumSendNoAck = 0_u32;
        (*this).NumSendAck = 0_u32;
        (*this).Queue = {
            let __p: *mut CommQueueClass = Box::leak(Box::new(std::mem::zeroed()));
            CommQueueClass::construct(__p, numsend, numreceive, (*this).MaxPacketLen);
            __p
        };
    }
pub unsafe fn Init(this: *mut Self) {
        (unsafe { CommQueueClass::Init(&raw mut (*(*this).Queue)) });
    }
pub unsafe fn Send_Packet(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
        mut ack_req: i32,
    ) -> i32 {
        (*((*this).PacketBuf as *mut CommHeaderType)).MagicNumber = (*this).MagicNum;
        if (ack_req != 0) {
            (*((*this).PacketBuf as *mut CommHeaderType)).Code =
                (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as u8);
            (*((*this).PacketBuf as *mut CommHeaderType)).PacketID = (*this).NumSendAck;
        } else {
            (*((*this).PacketBuf as *mut CommHeaderType)).Code =
                (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as u8);
            (*((*this).PacketBuf as *mut CommHeaderType)).PacketID = (*this).NumSendNoAck;
        }
        {
            let mut __tmp_13 = {
                ((*this)
                    .PacketBuf
                    .offset((::std::mem::size_of::<CommHeaderType>()) as isize)
                    as *mut c_void)
            };
            let mut __tmp_14 = { (buf).cast_const() };
            let mut __tmp_15 = { (buflen as usize) };
            if __tmp_15 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, __tmp_15)
            }
            __tmp_13
        };
        if ((unsafe {
            let _buf: *mut c_void = ((*this).PacketBuf as *mut c_void);
            CommQueueClass::Queue_Send(
                &raw mut (*(*this).Queue),
                _buf,
                (((buflen as usize)
                    .wrapping_add((::std::mem::size_of::<CommHeaderType>() as usize)))
                    as i32),
            )
        }) != 0)
        {
            if (ack_req != 0) {
                (*this).NumSendAck.postfix_inc();
            } else {
                (*this).NumSendNoAck.postfix_inc();
            }
            return ((true) as i32);
        } else {
            return ((false) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Receive_Packet(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
    ) -> i32 {
        let mut packet: *mut CommHeaderType = std::ptr::null_mut();
        let mut send_entry: *mut SendQueueType = std::ptr::null_mut();
        let mut rec_entry: *mut ReceiveQueueType = std::ptr::null_mut();
        let mut entry_data: *mut CommHeaderType = std::ptr::null_mut();
        let mut save_packet: i32 = 1;
        packet = (buf as *mut CommHeaderType);
        if (((*packet).MagicNumber as i32) != ((*this).MagicNum as i32)) {
            return ((false) as i32);
        }
        'switch: {
            match { ((*packet).Code as i32) } {
                __v if __v == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32)
                    || __v == (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as i32) =>
                {
                    if (((*packet).Code as i32)
                        == (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as i32))
                    {
                        save_packet = 1;
                    } else {
                        if (((*packet).PacketID) == ((*this).NumRecAck)) {
                            save_packet = 1;
                        } else {
                            save_packet = 0;
                            rec_entry = (unsafe {
                                CommQueueClass::Next_Receive(&raw mut (*(*this).Queue))
                            });
                            if !(rec_entry).is_null() {
                                entry_data = ((*rec_entry).Buffer as *mut CommHeaderType);
                                if (((*entry_data).PacketID) == ((*packet).PacketID))
                                    && (((*entry_data).Code as i32)
                                        == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                                {
                                    (*rec_entry).IsACK = 0_u32;
                                }
                            }
                        }
                    }
                    if (save_packet != 0) {
                        if !((unsafe {
                            CommQueueClass::Queue_Receive(&raw mut (*(*this).Queue), buf, buflen)
                        }) != 0)
                        {
                            return ((false) as i32);
                        }
                        if (((*packet).Code as i32)
                            == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                        {
                            (*this).NumRecAck.postfix_inc();
                        } else {
                            (*this).NumRecNoAck.postfix_inc();
                        }
                    }
                    break 'switch;
                }
                __v if __v == (ConnectionClass_ConnectionEnum_PACKET_ACK as i32) => {
                    send_entry = (unsafe { CommQueueClass::Next_Send(&raw mut (*(*this).Queue)) });
                    if !((send_entry).is_null()) {
                        entry_data = ((*send_entry).Buffer as *mut CommHeaderType);
                        if (((*packet).PacketID) == ((*entry_data).PacketID))
                            && (((*entry_data).Code as i32)
                                == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                        {
                            (*send_entry).IsACK = 1_u32;
                        }
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return ((true) as i32);
    }
pub unsafe fn Get_Packet(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
    ) -> i32 {
        let mut rec_entry: *mut ReceiveQueueType = std::ptr::null_mut();
        let mut packetlen: i32 = 0_i32;
        rec_entry = (unsafe { CommQueueClass::Next_Receive(&raw mut (*(*this).Queue)) });
        if (!((rec_entry).is_null())) && (((*rec_entry).IsRead) == (0_u32)) {
            (*rec_entry).IsRead = 1_u32;
            packetlen = ((((*rec_entry).BufLen as usize)
                .wrapping_sub((::std::mem::size_of::<CommHeaderType>() as usize)))
                as i32);
            if ((packetlen) > (0)) {
                {
                    let mut __tmp_16 = {
                        ((*rec_entry)
                            .Buffer
                            .offset((::std::mem::size_of::<CommHeaderType>()) as isize)
                            as *const c_void)
                    };
                    let mut __tmp_17 = { (packetlen as usize) };
                    if __tmp_17 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_16, buf, __tmp_17)
                    }
                    buf
                };
            }
            (*buflen) = packetlen;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Service_Send_Queue(this: *mut Self) -> i32 {
        let mut send_entry: *mut SendQueueType = std::ptr::null_mut();
        let mut packet_hdr: *mut CommHeaderType = std::ptr::null_mut();
        let mut curtime: u32 = 0_u32;
        send_entry = (unsafe { CommQueueClass::Next_Send(&raw mut (*(*this).Queue)) });
        if (send_entry).is_null() {
            return ((true) as i32);
        }
        if ((*send_entry).IsACK != 0) {
            packet_hdr = ((*send_entry).Buffer as *mut CommHeaderType);
            if (((*packet_hdr).Code as i32)
                == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
            {
                (unsafe {
                    CommQueueClass::Add_Delay(
                        &raw mut (*(*this).Queue),
                        (unsafe { crate::seqconn_time() }).wrapping_sub((*send_entry).FirstTime),
                    )
                });
            }
            (unsafe {
                CommQueueClass::UnQueue_Send(
                    &raw mut (*(*this).Queue),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            });
        } else {
            curtime = (unsafe { crate::seqconn_time() });
            if (((curtime).wrapping_sub((*send_entry).LastTime)) > ((*this).RetryDelta)) {
                (unsafe {
                    let _buf: *mut c_char = (*send_entry).Buffer;
                    let _buflen: i32 = (*send_entry).BufLen;
                    crate::seqconn_send(_buf, _buflen)
                });
                (*send_entry).LastTime = curtime;
                if (((*send_entry).SendCount) == (0_u32)) {
                    (*send_entry).FirstTime = curtime;
                    packet_hdr = ((*send_entry).Buffer as *mut CommHeaderType);
                    if (((*packet_hdr).Code as i32)
                        == (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as i32))
                    {
                        (*send_entry).IsACK = 1_u32;
                    }
                }
                (*send_entry).SendCount.postfix_inc();
                if (((*this).MaxRetries) != (-1_i32 as u32))
                    && (((*send_entry).SendCount) > ((*this).MaxRetries))
                {
                    return ((false) as i32);
                }
                if (((*this).Timeout) != (-1_i32 as u32))
                    && ((((*send_entry).LastTime).wrapping_sub((*send_entry).FirstTime))
                        > ((*this).Timeout))
                {
                    return ((false) as i32);
                }
            }
        }
        return ((true) as i32);
    }
pub unsafe fn Service_Receive_Queue(this: *mut Self) -> i32 {
        let mut ackpacket: CommHeaderType = <CommHeaderType>::default();
        let mut rec_entry: *mut ReceiveQueueType = std::ptr::null_mut();
        let mut packet_hdr: *mut CommHeaderType = std::ptr::null_mut();
        rec_entry = (unsafe { CommQueueClass::Next_Receive(&raw mut (*(*this).Queue)) });
        if (rec_entry).is_null() {
            return ((true) as i32);
        }
        packet_hdr = (((*rec_entry).Buffer) as *mut CommHeaderType);
        if (((*packet_hdr).Code as i32)
            == (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as i32))
        {
            (*rec_entry).IsACK = 1_u32;
        }
        if (((*rec_entry).IsACK) == (0_u32)) {
            ackpacket.MagicNumber = (*this).MagicNum;
            ackpacket.Code = (ConnectionClass_ConnectionEnum_PACKET_ACK as u8);
            ackpacket.PacketID = (*packet_hdr).PacketID;
            (unsafe {
                crate::seqconn_send(((&mut ackpacket as *mut CommHeaderType) as *mut c_char),
                    (::std::mem::size_of::<CommHeaderType>() as i32),
                )
            });
            (*rec_entry).IsACK = 1_u32;
        }
        if (((!((rec_entry).is_null())) && ((*rec_entry).IsRead != 0)) && ((*rec_entry).IsACK != 0))
            && ((unsafe { CommQueueClass::Num_Receive(&raw mut (*(*this).Queue)) }) > (1))
        {
            (unsafe {
                CommQueueClass::UnQueue_Receive(
                    &raw mut (*(*this).Queue),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            });
        }
        return ((true) as i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
