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
pub struct CommBufferClass {
    MaxSend: i32,
    MaxReceive: i32,
    MaxPacketSize: i32,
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
    DebugNames: *mut *mut c_char,
    DebugMaxNames: i32,
}
impl CommBufferClass {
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
        (&raw mut (*this).SendTotal).write(0_u32);
        (&raw mut (*this).SendIndex).write(std::ptr::null_mut());
        (&raw mut (*this).ReceiveQueue).write(std::ptr::null_mut());
        (&raw mut (*this).ReceiveCount).write(0_i32);
        (&raw mut (*this).ReceiveTotal).write(0_u32);
        (&raw mut (*this).ReceiveIndex).write(std::ptr::null_mut());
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
        (*this).SendIndex = ({ let mut __v: ::std::vec::Vec<i32> = ::std::vec::from_elem(0_i32, (0..(numsend as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).ReceiveIndex = ({ let mut __v: ::std::vec::Vec<i32> = ::std::vec::from_elem(0_i32, (0..(numreceive as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (*(*this).SendQueue.offset((i) as isize)).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(maxlen as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                (*(*this).ReceiveQueue.offset((i) as isize)).Buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(maxlen as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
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
                (*(*this).ReceiveIndex.offset((i) as isize)) = 0;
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
        let mut i: i32 = 0_i32;
        let mut index: i32 = 0_i32;
        if (((*this).SendCount) == ((*this).MaxSend)) {
            return (0);
        }
        index = -1_i32;
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                if (((*(*this).SendQueue.offset((i) as isize)).IsActive) == (0_u32)) {
                    index = i;
                    break 'loop_;
                }
            }
            i.postfix_inc();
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
    ) -> i32 {
        let mut i: i32 = 0_i32;
        if (((*this).SendCount) == (0))
            || (((*(*this)
                .SendQueue
                .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
            .IsActive)
                == (0_u32))
        {
            return (0);
        }
        if !((buf).is_null()) {
            {
                let mut __tmp_3 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .Buffer as *const c_void)
                };
                let mut __tmp_4 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .BufLen as usize)
                };
                if __tmp_4 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_3, buf, __tmp_4)
                }
                buf
            };
            (*buflen) = (*(*this)
                .SendQueue
                .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
            .BufLen;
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
        .IsActive)
            == (0_u32))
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
    ) -> i32 {
        let mut i: i32 = 0_i32;
        let mut index: i32 = 0_i32;
        if (((*this).ReceiveCount) == ((*this).MaxReceive)) {
            return (0);
        }
        index = -1_i32;
        i = 0;
        'loop_: while ((i) < ((*this).MaxReceive)) {
            'for_body: {
                if (((*(*this).ReceiveQueue.offset((i) as isize)).IsActive) == (0_u32)) {
                    index = i;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        (*(*this).ReceiveQueue.offset((index) as isize)).IsActive = 1_u32;
        (*(*this).ReceiveQueue.offset((index) as isize)).IsRead = 0_u32;
        (*(*this).ReceiveQueue.offset((index) as isize)).IsACK = 0_u32;
        (*(*this).ReceiveQueue.offset((index) as isize)).BufLen = buflen;
        {
            let mut __tmp_5 = {
                ((*(*this).ReceiveQueue.offset((index) as isize)).Buffer as *mut c_void)
            };
            let mut __tmp_6 = { (buf).cast_const() };
            let mut __tmp_7 = { (buflen as usize) };
            if __tmp_7 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
            }
            __tmp_5
        };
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
    ) -> i32 {
        let mut i: i32 = 0_i32;
        if (((*this).ReceiveCount) == (0))
            || (((*(*this)
                .ReceiveQueue
                .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
            .IsActive)
                == (0_u32))
        {
            return (0);
        }
        if !((buf).is_null()) {
            {
                let mut __tmp_8 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .Buffer as *const c_void)
                };
                let mut __tmp_9 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .BufLen as usize)
                };
                if __tmp_9 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_8, buf, __tmp_9)
                }
                buf
            };
            (*buflen) = (*(*this)
                .ReceiveQueue
                .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
            .BufLen;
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
        .IsActive)
            == (0_u32))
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
}

impl CommBufferClass {
    /// `~CommBufferClass` (`COMBUF.CPP:118-137`): free every entry buffer,
    /// then the entry arrays and the index arrays.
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
        if !(*this).SendIndex.is_null() && max_send > 0 {
            std::alloc::dealloc(
                (*this).SendIndex as *mut u8,
                std::alloc::Layout::array::<i32>(max_send as usize).unwrap(),
            );
        }
        if !(*this).ReceiveIndex.is_null() && max_receive > 0 {
            std::alloc::dealloc(
                (*this).ReceiveIndex as *mut u8,
                std::alloc::Layout::array::<i32>(max_receive as usize).unwrap(),
            );
        }
        (*this).SendQueue = std::ptr::null_mut();
        (*this).ReceiveQueue = std::ptr::null_mut();
        (*this).SendIndex = std::ptr::null_mut();
        (*this).ReceiveIndex = std::ptr::null_mut();
    }
}

impl NonSequencedConnClass {
    /// `~NonSequencedConnClass` (`NOSEQCON.CPP:98-101`): `delete Queue`,
    /// then the base destructor's `delete [] PacketBuf`.
    pub unsafe fn destructor(this: *mut Self) {
        if !(*this).Queue.is_null() {
            CommBufferClass::destructor((*this).Queue);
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
pub struct NonSequencedConnClass {
    pub MaxPacketLen: i32,
    pub PacketBuf: *mut c_char,
    pub MagicNum: u16,
    pub RetryDelta: u32,
    pub MaxRetries: u32,
    pub Timeout: u32,
    pub Queue: *mut CommBufferClass,
    pub NumRecNoAck: u32,
    pub NumRecAck: u32,
    pub NumSendNoAck: u32,
    pub NumSendAck: u32,
    pub LastSeqID: u32,
    pub LastReadID: u32,
}
impl NonSequencedConnClass {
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
    
        (&raw mut (*this).Queue).write(std::ptr::null_mut());
        (&raw mut (*this).NumRecNoAck).write(0_u32);
        (&raw mut (*this).NumRecAck).write(0_u32);
        (&raw mut (*this).NumSendNoAck).write(0_u32);
        (&raw mut (*this).NumSendAck).write(0_u32);
        (&raw mut (*this).LastSeqID).write(0_u32);
        (&raw mut (*this).LastReadID).write(0_u32);
        (*this).Queue = {
            let __p: *mut CommBufferClass = Box::leak(Box::new(std::mem::zeroed()));
            CommBufferClass::construct(__p, numsend, numreceive, (*this).MaxPacketLen);
            __p
        };
    }
pub unsafe fn Init(this: *mut Self) {
        (*this).NumRecNoAck = 0_u32;
        (*this).NumRecAck = 0_u32;
        (*this).NumSendNoAck = 0_u32;
        (*this).NumSendAck = 0_u32;
        (*this).LastSeqID = 4294967295_u32;
        (*this).LastReadID = 4294967295_u32;
        (unsafe { CommBufferClass::Init(&raw mut (*(*this).Queue)) });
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
            let mut __tmp_10 = {
                ((*this)
                    .PacketBuf
                    .offset((::std::mem::size_of::<CommHeaderType>()) as isize)
                    as *mut c_void)
            };
            let mut __tmp_11 = { (buf).cast_const() };
            let mut __tmp_12 = { (buflen as usize) };
            if __tmp_12 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, __tmp_12)
            }
            __tmp_10
        };
        if ((unsafe {
            let _buf: *mut c_void = ((*this).PacketBuf as *mut c_void);
            CommBufferClass::Queue_Send(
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
        let mut ackpacket: CommHeaderType = <CommHeaderType>::default();
        let mut i: i32 = 0_i32;
        let mut save_packet: i32 = 1;
        let mut found: i32 = 0_i32;
        packet = (buf as *mut CommHeaderType);
        if (((*packet).MagicNumber as i32) != ((*this).MagicNum as i32)) {
            return ((false) as i32);
        }
        if (((*packet).Code as i32) == (ConnectionClass_ConnectionEnum_PACKET_ACK as i32)) {
            i = 0;
            'loop_: while ((i) < (unsafe { CommBufferClass::Num_Send(&raw mut (*(*this).Queue)) }))
            {
                'for_body: {
                    send_entry =
                        (unsafe { CommBufferClass::Get_Send(&raw mut (*(*this).Queue), i) });
                    if !((send_entry).is_null()) {
                        entry_data = ((*send_entry).Buffer as *mut CommHeaderType);
                        if (((*packet).PacketID) == ((*entry_data).PacketID))
                            && (((*entry_data).Code as i32)
                                == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                        {
                            (*send_entry).IsACK = 1_u32;
                            break 'loop_;
                        }
                    }
                }
                i.postfix_inc();
            }
            return ((true) as i32);
        } else if (((*packet).Code as i32)
            == (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as i32))
        {
            if (((unsafe { CommBufferClass::Max_Receive(&raw mut (*(*this).Queue)) })
                - (unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).Queue)) }))
                <= (1))
            {
                return ((false) as i32);
            }
            if !((unsafe {
                CommBufferClass::Queue_Receive(&raw mut (*(*this).Queue), buf, buflen)
            }) != 0)
            {
                return ((false) as i32);
            }
            (*this).NumRecNoAck.postfix_inc();
            return ((true) as i32);
        } else if (((*packet).Code as i32)
            == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
        {
            if (((*packet).PacketID) <= ((*this).LastSeqID))
                && (((*this).LastSeqID) != (4294967295_u32))
            {
                save_packet = 0;
            } else {
                save_packet = 1;
                i = 0;
                'loop_: while ((i)
                    < (unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).Queue)) }))
                {
                    'for_body: {
                        rec_entry =
                            (unsafe { CommBufferClass::Get_Receive(&raw mut (*(*this).Queue), i) });
                        if !(rec_entry).is_null() {
                            entry_data = ((*rec_entry).Buffer as *mut CommHeaderType);
                            if (((*entry_data).Code as i32)
                                == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                                && (((*entry_data).PacketID) == ((*packet).PacketID))
                            {
                                save_packet = 0;
                                break 'loop_;
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            if (save_packet != 0) {
                if (((unsafe { CommBufferClass::Max_Receive(&raw mut (*(*this).Queue)) })
                    - (unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).Queue)) }))
                    <= (1))
                {
                    if (((*packet).PacketID) != (((*this).LastSeqID).wrapping_add(1_u32))) {
                        return (0);
                    }
                }
                if !((unsafe {
                    CommBufferClass::Queue_Receive(&raw mut (*(*this).Queue), buf, buflen)
                }) != 0)
                {
                    return (0);
                }
                (*this).NumRecAck.postfix_inc();
                if (((*packet).PacketID) == (((*this).LastSeqID).wrapping_add(1_u32))) {
                    (*this).LastSeqID = (*packet).PacketID;
                    let mut __do_while = true;
                    'loop_: while __do_while || (found != 0) {
                        __do_while = false;
                        found = 0;
                        i = 0;
                        'loop__2: while ((i)
                            < (unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).Queue)) }))
                        {
                            'for_body: {
                                rec_entry = (unsafe {
                                    CommBufferClass::Get_Receive(&raw mut (*(*this).Queue), i)
                                });
                                if !(rec_entry).is_null() {
                                    entry_data = ((*rec_entry).Buffer as *mut CommHeaderType);
                                    if (((*entry_data).Code as i32)
                                        == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                                        && (((*entry_data).PacketID)
                                            == (((*this).LastSeqID).wrapping_add(1_u32)))
                                    {
                                        (*this).LastSeqID = (*entry_data).PacketID;
                                        found = 1;
                                        break 'loop__2;
                                    }
                                }
                            }
                            i.postfix_inc();
                        }
                    }
                }
            }
            ackpacket.MagicNumber = (*this).MagicNum;
            ackpacket.Code = (ConnectionClass_ConnectionEnum_PACKET_ACK as u8);
            ackpacket.PacketID = (*packet).PacketID;
            (unsafe {
                crate::rec_send(((&mut ackpacket as *mut CommHeaderType) as *mut c_char), (::std::mem::size_of::<CommHeaderType>() as i32))
            });
            return ((true) as i32);
        } else {
        }
        return ((false) as i32);
    }
pub unsafe fn Get_Packet(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
    ) -> i32 {
        let mut rec_entry: *mut ReceiveQueueType = std::ptr::null_mut();
        let mut packetlen: i32 = 0_i32;
        let mut entry_data: *mut CommHeaderType = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).Queue)) })) {
            'for_body: {
                rec_entry = (unsafe { CommBufferClass::Get_Receive(&raw mut (*(*this).Queue), i) });
                if (!(rec_entry).is_null()) && (((*rec_entry).IsRead) == (0_u32)) {
                    entry_data = ((*rec_entry).Buffer as *mut CommHeaderType);
                    if (((*entry_data).Code as i32)
                        == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                        && (((*entry_data).PacketID) == (((*this).LastReadID).wrapping_add(1_u32)))
                    {
                        (*this).LastReadID = (*entry_data).PacketID;
                        (*rec_entry).IsRead = 1_u32;
                        packetlen = ((((*rec_entry).BufLen as usize)
                            .wrapping_sub((::std::mem::size_of::<CommHeaderType>() as usize)))
                            as i32);
                        if ((packetlen) > (0)) {
                            {
                                let mut __tmp_13 = {
                                    ((*rec_entry)
                                        .Buffer
                                        .offset((::std::mem::size_of::<CommHeaderType>()) as isize)
                                        as *const c_void)
                                };
                                let mut __tmp_14 = { (packetlen as usize) };
                                if __tmp_14 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_13, buf, __tmp_14)
                                }
                                buf
                            };
                        }
                        (*buflen) = packetlen;
                        return ((true) as i32);
                    } else if (((*entry_data).Code as i32)
                        == (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as i32))
                    {
                        (*rec_entry).IsRead = 1_u32;
                        packetlen = ((((*rec_entry).BufLen as usize)
                            .wrapping_sub((::std::mem::size_of::<CommHeaderType>() as usize)))
                            as i32);
                        if ((packetlen) > (0)) {
                            {
                                let mut __tmp_15 = {
                                    ((*rec_entry)
                                        .Buffer
                                        .offset((::std::mem::size_of::<CommHeaderType>()) as isize)
                                        as *const c_void)
                                };
                                let mut __tmp_16 = { (packetlen as usize) };
                                if __tmp_16 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_15, buf, __tmp_16)
                                }
                                buf
                            };
                        }
                        (*buflen) = packetlen;
                        return ((true) as i32);
                    }
                }
            }
            i.postfix_inc();
        }
        return ((false) as i32);
    }
pub unsafe fn Service_Send_Queue(this: *mut Self) -> i32 {
        let mut i: i32 = 0_i32;
        let mut num_entries: i32 = 0_i32;
        let mut send_entry: *mut SendQueueType = std::ptr::null_mut();
        let mut packet_hdr: *mut CommHeaderType = std::ptr::null_mut();
        let mut curtime: u32 = 0_u32;
        let mut bad_conn: i32 = 0;
        i = 0;
        'loop_: while ((i) < (unsafe { CommBufferClass::Num_Send(&raw mut (*(*this).Queue)) })) {
            'for_body: {
                send_entry = (unsafe { CommBufferClass::Get_Send(&raw mut (*(*this).Queue), i) });
                if ((*send_entry).IsACK != 0) {
                    packet_hdr = ((*send_entry).Buffer as *mut CommHeaderType);
                    if (((*packet_hdr).Code as i32)
                        == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                    {
                        (unsafe {
                            CommBufferClass::Add_Delay(
                                &raw mut (*(*this).Queue),
                                (unsafe { crate::tick_count_time() })
                                    .wrapping_sub((*send_entry).FirstTime),
                            )
                        });
                    }
                    (unsafe {
                        CommBufferClass::UnQueue_Send(
                            &raw mut (*(*this).Queue),
                            std::ptr::null_mut(),
                            std::ptr::null_mut(),
                            i,
                        )
                    });
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        num_entries = (unsafe { CommBufferClass::Num_Send(&raw mut (*(*this).Queue)) });
        i = 0;
        'loop_: while ((i) < (num_entries)) {
            'for_body: {
                send_entry = (unsafe { CommBufferClass::Get_Send(&raw mut (*(*this).Queue), i) });
                if ((*send_entry).IsACK != 0) {
                    break 'for_body;
                }
                curtime = (unsafe { crate::tick_count_time() });
                if (((curtime).wrapping_sub((*send_entry).LastTime)) > ((*this).RetryDelta)) {
                    (unsafe {
                        let _buf: *mut c_char = (*send_entry).Buffer;
                        let _buflen: i32 = (*send_entry).BufLen;
                        crate::rec_send(_buf, _buflen)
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
                        bad_conn = 1;
                    }
                    if (((*this).Timeout) != (-1_i32 as u32))
                        && ((((*send_entry).LastTime).wrapping_sub((*send_entry).FirstTime))
                            > ((*this).Timeout))
                    {
                        bad_conn = 1;
                    }
                }
            }
            i.postfix_inc();
        }
        if (bad_conn != 0) {
            return ((false) as i32);
        } else {
            return ((true) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Service_Receive_Queue(this: *mut Self) -> i32 {
        let mut rec_entry: *mut ReceiveQueueType = std::ptr::null_mut();
        let mut packet_hdr: *mut CommHeaderType = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).Queue)) })) {
            'for_body: {
                rec_entry = (unsafe { CommBufferClass::Get_Receive(&raw mut (*(*this).Queue), i) });
                if ((*rec_entry).IsRead != 0) {
                    packet_hdr = (((*rec_entry).Buffer) as *mut CommHeaderType);
                    if (((*packet_hdr).Code as i32)
                        == (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as i32))
                    {
                        (unsafe {
                            CommBufferClass::UnQueue_Receive(
                                &raw mut (*(*this).Queue),
                                std::ptr::null_mut(),
                                std::ptr::null_mut(),
                                i,
                            )
                        });
                        i.postfix_dec();
                    } else {
                        if (((*packet_hdr).PacketID) < ((*this).LastSeqID)) {
                            (unsafe {
                                CommBufferClass::UnQueue_Receive(
                                    &raw mut (*(*this).Queue),
                                    std::ptr::null_mut(),
                                    std::ptr::null_mut(),
                                    i,
                                )
                            });
                            i.postfix_dec();
                        }
                    }
                }
            }
            i.postfix_inc();
        }
        return ((true) as i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
