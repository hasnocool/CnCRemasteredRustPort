use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CommHeaderType {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SerialHeaderType {
    pub MagicNumber: u16,
    pub Length: u16,
    pub MagicNumber2: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SerialCRCType {
    pub SerialCRC: i32,
}

#[repr(C)]
#[derive(Clone)]
pub struct NullModemConnClass {
    pub MaxPacketLen: i32,
    pub PacketBuf: *mut c_char,
    pub MagicNum: u16,
    pub RetryDelta: u32,
    pub MaxRetries: u32,
    pub Timeout: u32,
    pub NumRecNoAck: u32,
    pub NumRecAck: u32,
    pub NumSendNoAck: u32,
    pub NumSendAck: u32,
    pub LastSeqID: u32,
    pub LastReadID: u32,
    pub PortHandle: *mut c_void,
    pub SendBuf: *mut c_char,
}

impl NullModemConnClass {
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
                let __len = ((*this).MaxPacketLen as usize) as usize;
        (*this).PacketBuf = if __len == 0 {
            std::ptr::null_mut()
        } else {
            std::alloc::alloc(
                std::alloc::Layout::from_size_align_unchecked(__len, 1),
            ) as *mut c_char
        };

        (&raw mut (*this).PortHandle).write(std::ptr::null_mut());
        (&raw mut (*this).SendBuf).write(std::ptr::null_mut());
        (*this).PortHandle = std::ptr::null_mut();
                let __len = ((unsafe { NullModemConnClass::Actual_Max_Packet(this) }) as usize) as usize;
        (*this).SendBuf = if __len == 0 {
            std::ptr::null_mut()
        } else {
            std::alloc::alloc(
                std::alloc::Layout::from_size_align_unchecked(__len, 1),
            ) as *mut c_char
        };
        }

    /// `~NullModemConnClass` (`NULLCONN.CPP:91-95`): `delete [] SendBuf`, then
    /// the base destructor's `delete [] PacketBuf` (`CONNECT.CPP:151-159`).
    pub unsafe fn destructor(this: *mut Self) {
        if !(*this).SendBuf.is_null() {
            let __len = NullModemConnClass::Actual_Max_Packet(this) as usize;
            std::alloc::dealloc(
                (*this).SendBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(__len, 1),
            );
            (*this).SendBuf = std::ptr::null_mut();
        }
        if !(*this).PacketBuf.is_null() {
            let __len = (*this).MaxPacketLen as usize;
            std::alloc::dealloc(
                (*this).PacketBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(__len, 1),
            );
            (*this).PacketBuf = std::ptr::null_mut();
        }
    }

pub unsafe fn Actual_Max_Packet(this: *mut Self) -> u32 {
        return ((((((*this).MaxPacketLen as usize)
            .wrapping_add(((::std::mem::size_of::<SerialHeaderType>()) as usize)))
        .wrapping_add((::std::mem::size_of::<i32>() as usize)))
        .wrapping_add((::std::mem::size_of::<c_char>() as usize))) as u32);
    }

    pub unsafe fn Init(
        this: *mut Self,
        mut port_handle: *mut c_void,
    ) {

        {

        (*this).NumRecNoAck = 0_u32;
        (*this).NumRecAck = 0_u32;
        (*this).NumSendNoAck = 0_u32;
        (*this).NumSendAck = 0_u32;
        (*this).LastSeqID = 4294967295_u32;
        (*this).LastReadID = 4294967295_u32;

    }
        (*this).PortHandle = port_handle;
        }

pub unsafe fn Send(
        this: *mut Self,
        mut buf: *mut c_char,
        mut buflen: i32,
        mut _a2: *mut c_void,
        mut _a3: i32,
    ) -> i32 {
        return 0;
    }

pub unsafe fn Compute_CRC(mut buf: *mut c_char, mut buflen: i32) -> i32 {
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

pub unsafe fn Packet_Overhead_Size() -> i32 {
        return (((((::std::mem::size_of::<SerialHeaderType>() as usize)
            .wrapping_add((::std::mem::size_of::<SerialCRCType>() as usize)))
            as usize)
            .wrapping_add((::std::mem::size_of::<CommHeaderType>() as usize)))
            as i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
