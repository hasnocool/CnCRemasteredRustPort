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
pub struct IPXHEADER {
    pub CheckSum: u16,
    pub Length: u16,
    pub TransportControl: u8,
    pub PacketType: u8,
    pub DestNetworkNumber: [u8; 4],
    pub DestNetworkNode: [u8; 6],
    pub DestNetworkSocket: u16,
    pub SourceNetworkNumber: [u8; 4],
    pub SourceNetworkNode: [u8; 6],
    pub SourceNetworkSocket: u16,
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
pub struct anon_0 {
    pub Buffer: [u8; 4],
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
pub struct ECB {
    pub Link_Address: *mut ::libc::c_void,
    pub Event_Service_Routine: Option<unsafe fn()>,
    pub InUse: u8,
    pub CompletionCode: u8,
    pub SocketNumber: u16,
    pub ConnectionID: u16,
    pub RestOfWorkspace: u16,
    pub DriverWorkspace: [u8; 12],
    pub ImmediateAddress: [u8; 6],
    pub PacketCount: u16,
    pub Frags: [anon_0; 1],
}
pub unsafe fn WWDebugString_1(mut message: *const libc::c_char) {}
pub unsafe fn IPX_Open_Socket_2(mut socket: u16) -> i32 {
    return (unsafe { cnc_ipxgconn_open_socket_3((socket as i32)) });
}
pub unsafe fn IPX_Close_Socket_4(mut socket: u16) -> i32 {
    (unsafe { cnc_ipxgconn_close_socket_5((socket as i32)) });
    return (0);
}
pub unsafe fn IPX_Get_Local_Target_6(
    mut dest_network: *mut u8,
    mut dest_node: *mut u8,
    mut dest_socket: u16,
    mut bridge_address: *mut u8,
) -> i32 {
    return (unsafe {
        cnc_ipxgconn_get_local_target_7(dest_network, dest_node, dest_socket, bridge_address)
    });
}
pub unsafe fn IPX_Start_Listening95_8() -> i32 {
    return (unsafe { cnc_ipxgconn_start_listening_9() });
}
pub unsafe fn IPX_Shut_Down95_10() {
    (unsafe { cnc_ipxgconn_shut_down_11() });
}
pub unsafe fn IPX_Send_Packet95_12(
    mut dest: *mut u8,
    mut buf: *mut u8,
    mut length: i32,
    mut net: *mut u8,
    mut node: *mut u8,
) -> i32 {
    return (unsafe { cnc_ipxgconn_send_packet_13(dest, buf, length, net, node) });
}
pub unsafe fn IPX_Broadcast_Packet95_14(mut buf: *mut u8, mut length: i32) -> i32 {
    return (unsafe { cnc_ipxgconn_broadcast_packet_15(buf, length) });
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
pub struct CommHeaderType {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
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
pub struct SendQueueType {
    pub IsActive: i32,
    pub IsACK: i32,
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
    pub IsActive: i32,
    pub IsRead: i32,
    pub IsACK: i32,
    pub BufLen: i32,
    pub Buffer: *mut libc::c_char,
    pub ExtraLen: i32,
    pub ExtraBuffer: *mut libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {
    NetworkNumber: [u8; 4],
    NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn Set_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_1 = { (net as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 4_usize)
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_3 = { (node as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 6_usize)
            }
            __tmp_2
        };
    }
    pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_4 = { (net as *mut ::libc::c_void) };
            let mut __tmp_5 = { ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, 4_usize)
            }
            __tmp_4
        };
        {
            let mut __tmp_6 = { (node as *mut ::libc::c_void) };
            let mut __tmp_7 = { ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, 6_usize)
            }
            __tmp_6
        };
    }
    pub unsafe fn Is_Broadcast(this: *mut Self) -> i32 {
        return (((((((((((((*this).NetworkNumber[(0) as usize] as i32) == (255))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (255)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (255)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(0) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(1) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(2) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(3) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(4) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(5) as usize] as i32) == (255))) as i32);
    }
    pub unsafe fn operator_eq(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        if ((((((*this).NetworkNumber[(0) as usize] as i32) == (0))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (0)))
            || ((((((*addr).NetworkNumber[(0) as usize] as i32) == (0))
                && (((*addr).NetworkNumber[(1) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(2) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(3) as usize] as i32) == (0)))
        {
            return ((({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0)) as i32);
        }
        return (((({
            let sa = core::slice::from_raw_parts(
                ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                6_usize,
            );
            let sb = core::slice::from_raw_parts(
                ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                6_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) == (0))
            && (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    4_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    4_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))) as i32);
    }
}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NetworkNumber).write(<[u8; 4]>::default());
        (&raw mut (*this).NodeAddress).write(<[u8; 6]>::default());
        (*this).NetworkNumber[(0) as usize] = 255_u8;
        (*this).NetworkNumber[(1) as usize] = 255_u8;
        (*this).NetworkNumber[(2) as usize] = 255_u8;
        (*this).NetworkNumber[(3) as usize] = 255_u8;
        (*this).NodeAddress[(0) as usize] = 255_u8;
        (*this).NodeAddress[(1) as usize] = 255_u8;
        (*this).NodeAddress[(2) as usize] = 255_u8;
        (*this).NodeAddress[(3) as usize] = 255_u8;
        (*this).NodeAddress[(4) as usize] = 255_u8;
        (*this).NodeAddress[(5) as usize] = 255_u8;
    }
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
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
    SendQueue: *mut SendQueueType,
    SendCount: i32,
    SendTotal: u32,
    SendIndex: *mut i32,
    ReceiveQueue: *mut ReceiveQueueType,
    ReceiveCount: i32,
    ReceiveTotal: u32,
    ReceiveIndex: *mut i32,
}
impl CommBufferClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numrecieve: i32,
        mut maxlen: i32,
        mut extralen: i32,
    ) {
        (&raw mut (*this).MaxSend).write(0_i32);
        (&raw mut (*this).MaxReceive).write(0_i32);
        (&raw mut (*this).MaxPacketSize).write(0_i32);
        (&raw mut (*this).MaxExtraSize).write(0_i32);
        (&raw mut (*this).SendQueue).write(std::ptr::null_mut());
        (&raw mut (*this).SendCount).write(0_i32);
        (&raw mut (*this).SendTotal).write(0_u32);
        (&raw mut (*this).SendIndex).write(std::ptr::null_mut());
        (&raw mut (*this).ReceiveQueue).write(std::ptr::null_mut());
        (&raw mut (*this).ReceiveCount).write(0_i32);
        (&raw mut (*this).ReceiveTotal).write(0_u32);
        (&raw mut (*this).ReceiveIndex).write(std::ptr::null_mut());
        let mut i: i32 = 0_i32;
        (*this).MaxSend = numsend;
        (*this).MaxReceive = numrecieve;
        (*this).MaxPacketSize = maxlen;
        (*this).MaxExtraSize = extralen;
        (*this).SendQueue = Box::leak(
            (0..(numsend as usize))
                .map(|_| <SendQueueType>::default())
                .collect::<Box<[SendQueueType]>>(),
        );
        (*this).ReceiveQueue = Box::leak(
            (0..(numrecieve as usize))
                .map(|_| <ReceiveQueueType>::default())
                .collect::<Box<[ReceiveQueueType]>>(),
        );
        (*this).SendIndex = Box::leak(
            (0..(numsend as usize))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        );
        (*this).ReceiveIndex = Box::leak(
            (0..(numrecieve as usize))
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
                (*(*this).SendQueue.offset((i) as isize)).ExtraBuffer =
                    if (((*this).MaxExtraSize) > (0)) {
                        Box::leak(
                            (0..((*this).MaxExtraSize as usize))
                                .map(|_| (0 as libc::c_char))
                                .collect::<Box<[libc::c_char]>>(),
                        )
                    } else {
                        std::ptr::null_mut()
                    };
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
                (*(*this).ReceiveQueue.offset((i) as isize)).ExtraBuffer =
                    if (((*this).MaxExtraSize) > (0)) {
                        Box::leak(
                            (0..((*this).MaxExtraSize as usize))
                                .map(|_| (0 as libc::c_char))
                                .collect::<Box<[libc::c_char]>>(),
                        )
                    } else {
                        std::ptr::null_mut()
                    };
            }
            i.postfix_inc();
        }
        (unsafe { CommBufferClass::Init(this) });
    }
    pub unsafe fn Init(this: *mut Self) {
        let mut i: i32 = 0_i32;
        (*this).SendTotal = 0_u32;
        (*this).ReceiveTotal = 0_u32;
        (*this).SendCount = 0;
        (*this).ReceiveCount = 0;
        i = 0;
        'loop_: while ((i) < ((*this).MaxSend)) {
            'for_body: {
                (*(*this).SendQueue.offset((i) as isize)).IsActive = 0;
                (*(*this).SendQueue.offset((i) as isize)).IsACK = 0;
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
                (*(*this).ReceiveQueue.offset((i) as isize)).IsActive = 0;
                (*(*this).ReceiveQueue.offset((i) as isize)).IsRead = 0;
                (*(*this).ReceiveQueue.offset((i) as isize)).IsACK = 0;
                (*(*this).ReceiveQueue.offset((i) as isize)).BufLen = 0;
                (*(*this).ReceiveQueue.offset((i) as isize)).ExtraLen = 0;
                (*(*this).ReceiveIndex.offset((i) as isize)) = 0;
            }
            i.postfix_inc();
        }
    }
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
                if (((*(*this).SendQueue.offset((i) as isize)).IsActive) == (0)) {
                    index = i;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if ((index) == (-1_i32)) {
            return (0);
        }
        (*(*this).SendQueue.offset((index) as isize)).IsActive = 1;
        (*(*this).SendQueue.offset((index) as isize)).IsACK = 0;
        (*(*this).SendQueue.offset((index) as isize)).FirstTime = 0_u32;
        (*(*this).SendQueue.offset((index) as isize)).LastTime = 0_u32;
        (*(*this).SendQueue.offset((index) as isize)).SendCount = 0_u32;
        (*(*this).SendQueue.offset((index) as isize)).BufLen = buflen;
        {
            let mut __tmp_8 =
                { ((*(*this).SendQueue.offset((index) as isize)).Buffer as *mut ::libc::c_void) };
            let mut __tmp_9 = { (buf).cast_const() };
            let mut __tmp_10 = { (buflen as usize) };
            if __tmp_10 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, __tmp_10)
            }
            __tmp_8
        };
        if ((!((extrabuf).is_null())) && ((extralen) > (0)))
            && ((extralen) <= ((*this).MaxExtraSize))
        {
            {
                let mut __tmp_11 = {
                    ((*(*this).SendQueue.offset((index) as isize)).ExtraBuffer
                        as *mut ::libc::c_void)
                };
                let mut __tmp_12 = { (extrabuf).cast_const() };
                let mut __tmp_13 = { (extralen as usize) };
                if __tmp_13 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_12, __tmp_11, __tmp_13)
                }
                __tmp_11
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
            .IsActive)
                == (0))
        {
            return (0);
        }
        if !((buf).is_null()) {
            {
                let mut __tmp_14 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .Buffer as *const ::libc::c_void)
                };
                let mut __tmp_15 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .BufLen as usize)
                };
                if __tmp_15 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_14, buf, __tmp_15)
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
                let mut __tmp_16 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .ExtraBuffer as *const ::libc::c_void)
                };
                let mut __tmp_17 = {
                    ((*(*this)
                        .SendQueue
                        .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
                    .ExtraLen as usize)
                };
                if __tmp_17 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_16, extrabuf, __tmp_17)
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
        .IsActive = 0;
        (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .IsACK = 0;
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
    pub unsafe fn Num_Send(this: *mut Self) -> i32 {
        return ((*this).SendCount);
    }
    pub unsafe fn Get_Send(this: *mut Self, mut index: i32) -> *mut SendQueueType {
        if (((*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
        .IsActive)
            == (0))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*(*this)
            .SendQueue
            .offset((*(*this).SendIndex.offset((index) as isize)) as isize))
            as *mut SendQueueType);
    }
    pub unsafe fn Send_Total(this: *mut Self) -> u32 {
        return ((*this).SendTotal);
    }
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
                if (((*(*this).ReceiveQueue.offset((i) as isize)).IsActive) == (0)) {
                    index = i;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if ((index) == (-1_i32)) {
            return (0);
        }
        (*(*this).ReceiveQueue.offset((index) as isize)).IsActive = 1;
        (*(*this).ReceiveQueue.offset((index) as isize)).IsRead = 0;
        (*(*this).ReceiveQueue.offset((index) as isize)).IsACK = 0;
        (*(*this).ReceiveQueue.offset((index) as isize)).BufLen = buflen;
        {
            let mut __tmp_18 = {
                ((*(*this).ReceiveQueue.offset((index) as isize)).Buffer as *mut ::libc::c_void)
            };
            let mut __tmp_19 = { (buf).cast_const() };
            let mut __tmp_20 = { (buflen as usize) };
            if __tmp_20 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, __tmp_20)
            }
            __tmp_18
        };
        if ((!((extrabuf).is_null())) && ((extralen) > (0)))
            && ((extralen) <= ((*this).MaxExtraSize))
        {
            {
                let mut __tmp_21 = {
                    ((*(*this).ReceiveQueue.offset((index) as isize)).ExtraBuffer
                        as *mut ::libc::c_void)
                };
                let mut __tmp_22 = { (extrabuf).cast_const() };
                let mut __tmp_23 = { (extralen as usize) };
                if __tmp_23 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_22, __tmp_21, __tmp_23)
                }
                __tmp_21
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
            .IsActive)
                == (0))
        {
            return (0);
        }
        if !((buf).is_null()) {
            {
                let mut __tmp_24 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .Buffer as *const ::libc::c_void)
                };
                let mut __tmp_25 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .BufLen as usize)
                };
                if __tmp_25 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_24, buf, __tmp_25)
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
                let mut __tmp_26 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .ExtraBuffer as *const ::libc::c_void)
                };
                let mut __tmp_27 = {
                    ((*(*this)
                        .ReceiveQueue
                        .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
                    .ExtraLen as usize)
                };
                if __tmp_27 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_26, extrabuf, __tmp_27)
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
        .IsActive = 0;
        (*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .IsRead = 0;
        (*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .IsACK = 0;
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
    pub unsafe fn Num_Receive(this: *mut Self) -> i32 {
        return ((*this).ReceiveCount);
    }
    pub unsafe fn Get_Receive(this: *mut Self, mut index: i32) -> *mut ReceiveQueueType {
        if (((*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
        .IsActive)
            == (0))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*(*this)
            .ReceiveQueue
            .offset((*(*this).ReceiveIndex.offset((index) as isize)) as isize))
            as *mut ReceiveQueueType);
    }
    pub unsafe fn Receive_Total(this: *mut Self) -> u32 {
        return ((*this).ReceiveTotal);
    }
}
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
pub type ConnectionClass_ConnectionEnum = u32;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_ACK: ConnectionClass_ConnectionEnum = 0;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK: ConnectionClass_ConnectionEnum = 1;
pub const ConnectionClass_ConnectionEnum_PACKET_ACK: ConnectionClass_ConnectionEnum = 2;
pub const ConnectionClass_ConnectionEnum_PACKET_COUNT: ConnectionClass_ConnectionEnum = 3;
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
    pub Queue: *mut CommBufferClass,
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
        (&raw mut (*this).Queue).write(std::ptr::null_mut());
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
        (*this).Queue = {
            let __p: *mut CommBufferClass = Box::leak(Box::new(<CommBufferClass>::zero_init()));
            CommBufferClass::construct(__p, numsend, numrecieve, (*this).MaxPacketLen, extralen);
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
}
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
        {
            let __p = (*this).Queue;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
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
pub struct TcpipManagerClass {}
impl TcpipManagerClass {
    pub unsafe fn Get_Connected(this: *mut Self) -> i32 {
        return (unsafe { cnc_ipxgconn_winsock_connected_16() });
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *mut ::libc::c_void, mut length: i32) {
        (unsafe { cnc_ipxgconn_winsock_write_17(buffer, length) });
    }
}
pub type IPXConnClass_IPXConnTag = u32;
pub const IPXConnClass_IPXConnTag_CONN_NAME_MAX: IPXConnClass_IPXConnTag = 40;
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct IPXConnClass {
    pub Address: IPXAddressClass,
    pub ImmediateAddress: [u8; 6],
    pub Immed_Set: i32,
    pub ID: i32,
    pub Name: [libc::c_char; 40],
}
impl IPXConnClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numreceive: i32,
        mut maxlen: i32,
        mut magicnum: u16,
        mut address: *mut IPXAddressClass,
        mut id: i32,
        mut name: *mut libc::c_char,
        mut extralen: i32,
    ) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Address);
        (&raw mut (*this).ImmediateAddress).write(<[u8; 6]>::default());
        (&raw mut (*this).Immed_Set).write(0_i32);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 40]);
        let mut net: [u8; 4] = <[u8; 4]>::default();
        let mut node: [u8; 6] = <[u8; 6]>::default();
        if !(address).is_null() {
            (*this).Address = (*address);
        }
        (*this).ID = id;
        (unsafe { strcpy_32((*this).Name.as_mut_ptr(), (name).cast_const()) });
        if !((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
            )
        }) != 0)
        {
            if (!((unsafe { IPXAddressClass::Is_Broadcast(&raw mut (*this).Address) }) != 0))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Configured_29)) == (1))
            {
                (unsafe {
                    IPXAddressClass::Get_Address(
                        &raw mut (*this).Address,
                        net.as_mut_ptr(),
                        node.as_mut_ptr(),
                    )
                });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionNum_20)) != (0)) {
                    if ((unsafe {
                        IPX_Get_Local_Target_6(
                            net.as_mut_ptr(),
                            node.as_mut_ptr(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_19)),
                            (*this).ImmediateAddress.as_mut_ptr(),
                        )
                    }) != (0))
                    {
                        {
                            let mut __tmp_28 =
                                { ((*this).ImmediateAddress.as_mut_ptr() as *mut ::libc::c_void) };
                            let mut __tmp_29 = { (node.as_mut_ptr() as *const ::libc::c_void) };
                            if 6_usize != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_29, __tmp_28, 6_usize)
                            }
                            __tmp_28
                        };
                    }
                } else {
                    {
                        let mut __tmp_30 =
                            { ((*this).ImmediateAddress.as_mut_ptr() as *mut ::libc::c_void) };
                        let mut __tmp_31 = { (node.as_mut_ptr() as *const ::libc::c_void) };
                        if 6_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_31, __tmp_30, 6_usize)
                        }
                        __tmp_30
                    };
                }
                (*this).Immed_Set = 1;
            } else {
                {
                    let mut __tmp_32 =
                        { ((*this).ImmediateAddress.as_mut_ptr() as *mut ::libc::c_void) };
                    let byte_0 = __tmp_32 as *mut u8;
                    for offset in 0..6_usize {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_32
                };
                (*this).Immed_Set = 0;
            }
        }
    }
}
impl DestructibleUnsafe for IPXConnClass {
    unsafe fn destroy(this: *mut Self) {}
}
static mut Socket_19: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 0_u16 });
static mut ConnectionNum_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut ListenECB_22: std::cell::LazyCell<*mut ECB> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut ListenHeader_23: std::cell::LazyCell<*mut IPXHEADER> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut ListenBuf_24: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut SendECB_25: std::cell::LazyCell<*mut ECB> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut SendHeader_26: std::cell::LazyCell<*mut IPXHEADER> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut SendBuf_27: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut Handler_28: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut Configured_29: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut SocketOpen_30: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut Listening_31: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut PacketLen_21: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
impl IPXConnClass {}
impl IPXConnClass {
    pub unsafe fn Init(this: *mut Self) {
        (unsafe { ConnectionClass::Init(this) });
    }
}
impl IPXConnClass {
    pub unsafe fn Configure(
        mut socket: u16,
        mut conn_num: i32,
        mut listen_ecb: *mut ECB,
        mut send_ecb: *mut ECB,
        mut listen_header: *mut IPXHEADER,
        mut send_header: *mut IPXHEADER,
        mut listen_buf: *mut libc::c_char,
        mut send_buf: *mut libc::c_char,
        mut handler_rm_ptr: i32,
        mut maxpacketlen: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_19)) = socket;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionNum_20)) = conn_num;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ListenECB_22)) = listen_ecb;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SendECB_25)) = send_ecb;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ListenHeader_23)) = listen_header;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SendHeader_26)) = send_header;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ListenBuf_24)) = listen_buf;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SendBuf_27)) = send_buf;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Handler_28)) = handler_rm_ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketLen_21)) = maxpacketlen;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Configured_29)) = 1;
    }
}
impl IPXConnClass {
    pub unsafe fn Start_Listening() -> i32 {
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
            )
        }) != 0)
        {
            return ((true) as i32);
        }
        if !((unsafe {
            IPXConnClass::Open_Socket((*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_19)))
        }) != 0)
        {
            return ((false) as i32);
        }
        if ((unsafe { IPX_Start_Listening95_8() }) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Listening_31)) = 1;
            return ((true) as i32);
        } else {
            (unsafe {
                IPXConnClass::Close_Socket(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_19)),
                )
            });
            return ((false) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXConnClass {
    pub unsafe fn Stop_Listening() -> i32 {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Listening_31)) == (0)) {
            return (0);
        }
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
            )
        }) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Listening_31)) = 0;
            return ((true) as i32);
        } else {
            (unsafe { IPX_Shut_Down95_10() });
            (unsafe {
                IPXConnClass::Close_Socket(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_19)),
                )
            });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Listening_31)) = 0;
        return (1);
    }
}
impl IPXConnClass {
    unsafe fn Send(
        this: *mut Self,
        mut buf: *mut libc::c_char,
        mut buflen: i32,
        mut _a2: *mut ::libc::c_void,
        mut _a3: i32,
    ) -> i32 {
        if ((*this).Immed_Set != 0) {
            return (unsafe {
                let _address: *mut IPXAddressClass = (&mut (*this).Address as *mut IPXAddressClass);
                let _immed: *mut u8 = (*this).ImmediateAddress.as_mut_ptr();
                IPXConnClass::Send_To(buf, buflen, _address, _immed)
            });
        } else {
            return (unsafe {
                IPXConnClass::Send_To(
                    buf,
                    buflen,
                    (&mut (*this).Address as *mut IPXAddressClass),
                    std::ptr::null_mut(),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXConnClass {
    unsafe fn Open_Socket(mut socket: u16) -> i32 {
        let mut rc: i32 = 0_i32;
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
            )
        }) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_30)) = 1;
            return ((true) as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_30)) = 0;
        rc = (unsafe { IPX_Open_Socket_2(socket) });
        if (rc != 0) {
            if ((rc) == (255)) {
                (unsafe { WWDebugString_1(c"Error -- Specified socket is already open".as_ptr()) });
                (unsafe { IPX_Close_Socket_4(socket) });
                rc = (unsafe { IPX_Open_Socket_2(socket) });
            }
            if (rc != 0) {
                return (0);
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_30)) = 1;
        return (1);
    }
}
impl IPXConnClass {
    unsafe fn Close_Socket(mut socket: u16) {
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
            )
        }) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_30)) = 0;
            return;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_30)) == (1)) {
            (unsafe { IPX_Close_Socket_4(socket) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_30)) = 0;
    }
}
impl IPXConnClass {
    unsafe fn Send_To(
        mut buf: *mut libc::c_char,
        mut buflen: i32,
        mut address: *mut IPXAddressClass,
        mut immed: *mut u8,
    ) -> i32 {
        let mut net: [u8; 4] = <[u8; 4]>::default();
        let mut node: [u8; 6] = <[u8; 6]>::default();
        let mut rc: i32 = 0_i32;
        let mut send_address: [u8; 6] = [0_u8; 6];
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
            )
        }) != 0)
        {
            (unsafe {
                TcpipManagerClass::Write(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
                    (buf as *mut ::libc::c_void),
                    buflen,
                )
            });
            return ((true) as i32);
        }
        if !(immed).is_null() {
            {
                let mut __tmp_33 = { (send_address.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_34 = { (immed as *const ::libc::c_void) };
                if 6_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_34, __tmp_33, 6_usize)
                }
                __tmp_33
            };
            {
                let mut __tmp_35 = { (node.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_36 = { (immed as *const ::libc::c_void) };
                if 6_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_36, __tmp_35, 6_usize)
                }
                __tmp_35
            };
            {
                let mut __tmp_37 = { (net.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_37 as *mut u8;
                for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_37
            };
        } else {
            (unsafe {
                IPXAddressClass::Get_Address(
                    &raw mut (*address),
                    net.as_mut_ptr(),
                    node.as_mut_ptr(),
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionNum_20)) != (0)) {
                rc = (unsafe {
                    IPX_Get_Local_Target_6(
                        net.as_mut_ptr(),
                        node.as_mut_ptr(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_19)),
                        (&mut send_address[(0) as usize] as *mut u8),
                    )
                });
                if ((rc) != (0)) {
                    return ((false) as i32);
                }
            } else {
                {
                    let mut __tmp_38 = { (send_address.as_mut_ptr() as *mut ::libc::c_void) };
                    let mut __tmp_39 = { (node.as_mut_ptr() as *const ::libc::c_void) };
                    if 6_usize != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_39, __tmp_38, 6_usize)
                    }
                    __tmp_38
                };
            }
        }
        return (unsafe {
            IPX_Send_Packet95_12(
                (&mut send_address[(0) as usize] as *mut u8),
                (buf as *mut u8),
                buflen,
                net.as_mut_ptr(),
                node.as_mut_ptr(),
            )
        });
    }
}
impl IPXConnClass {
    unsafe fn Broadcast(mut buf: *mut libc::c_char, mut buflen: i32) -> i32 {
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
            )
        }) != 0)
        {
            (unsafe {
                TcpipManagerClass::Write(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_18)),
                    (buf as *mut ::libc::c_void),
                    buflen,
                )
            });
            return ((true) as i32);
        } else {
            return (unsafe { IPX_Broadcast_Packet95_14((buf as *mut u8), buflen) });
        }
        panic!("ub: non-void function does not return a value")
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
pub struct GlobalHeaderType {
    pub Header: CommHeaderType,
    pub ProductID: u16,
}
pub type IPXGlobalConnClass_GlobalConnectionEnum = u32;
pub const IPXGlobalConnClass_GlobalConnectionEnum_GLOBAL_MAGICNUM:
    IPXGlobalConnClass_GlobalConnectionEnum = 4661;
pub const IPXGlobalConnClass_GlobalConnectionEnum_COMMAND_AND_CONQUER:
    IPXGlobalConnClass_GlobalConnectionEnum = 43521;
pub const IPXGlobalConnClass_GlobalConnectionEnum_COMMAND_AND_CONQUER0:
    IPXGlobalConnClass_GlobalConnectionEnum = 43520;
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct IPXGlobalConnClass {
    pub ProductID: u16,
    pub BridgeNet: [u8; 4],
    pub BridgeNode: [u8; 6],
    pub IsBridge: i32,
    LastAddress: [IPXAddressClass; 4],
    LastPacketID: [u32; 4],
    LastRXIndex: i32,
}
impl IPXGlobalConnClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numreceive: i32,
        mut maxlen: i32,
        mut product_id: u16,
    ) {
        (&raw mut (*this).ProductID).write(0_u16);
        (&raw mut (*this).BridgeNet).write(<[u8; 4]>::default());
        (&raw mut (*this).BridgeNode).write(<[u8; 6]>::default());
        (&raw mut (*this).IsBridge).write(0_i32);
        (&raw mut (*this).LastAddress).write(std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).LastPacketID).write([0_u32; 4]);
        (&raw mut (*this).LastRXIndex).write(0_i32);
        let mut i: i32 = 0_i32;
        (*this).ProductID = product_id;
        (*this).IsBridge = 0;
        i = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*this).LastPacketID[(i) as usize] = 4294967295_u32;
            }
            i.postfix_inc();
        }
        (*this).LastRXIndex = 0;
    }
}
impl DestructibleUnsafe for IPXGlobalConnClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl IPXGlobalConnClass {}
impl IPXGlobalConnClass {
    pub unsafe fn Send_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut address: *mut IPXAddressClass,
        mut ack_req: i32,
    ) -> i32 {
        object_unsafe!(dest_addr, IPXAddressClass);
        (*((*this).PacketBuf as *mut GlobalHeaderType))
            .Header
            .MagicNumber = (*this).MagicNum;
        if (ack_req != 0) && (!((address).is_null())) {
            (*((*this).PacketBuf as *mut GlobalHeaderType)).Header.Code =
                (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as u8);
        } else {
            (*((*this).PacketBuf as *mut GlobalHeaderType)).Header.Code =
                (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as u8);
        }
        (*((*this).PacketBuf as *mut GlobalHeaderType))
            .Header
            .PacketID = (unsafe { CommBufferClass::Send_Total(&raw mut (*(*this).Queue)) });
        (*((*this).PacketBuf as *mut GlobalHeaderType)).ProductID = (*this).ProductID;
        if !((address).is_null()) {
            dest_addr = (*address);
        }
        {
            let mut __tmp_0 = {
                ((*this)
                    .PacketBuf
                    .offset((::std::mem::size_of::<GlobalHeaderType>()) as isize)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_1 = { (buf).cast_const() };
            let mut __tmp_2 = { (buflen as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
        return (unsafe {
            let _buf: *mut ::libc::c_void = ((*this).PacketBuf as *mut ::libc::c_void);
            CommBufferClass::Queue_Send(
                &raw mut (*(*this).Queue),
                _buf,
                (((buflen as usize)
                    .wrapping_add((::std::mem::size_of::<GlobalHeaderType>() as usize)))
                    as i32),
                ((&mut dest_addr as *mut IPXAddressClass) as *mut ::libc::c_void),
                (::std::mem::size_of::<IPXAddressClass>() as i32),
            )
        });
    }
}
impl IPXGlobalConnClass {
    pub unsafe fn Receive_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut address: *mut IPXAddressClass,
    ) -> i32 {
        let mut packet: *mut GlobalHeaderType = std::ptr::null_mut();
        let mut send_entry: *mut SendQueueType = std::ptr::null_mut();
        let mut entry_data: *mut GlobalHeaderType = std::ptr::null_mut();
        let mut ackpacket: GlobalHeaderType = <GlobalHeaderType>::default();
        let mut i: i32 = 0_i32;
        let mut resend: i32 = 0_i32;
        packet = (buf as *mut GlobalHeaderType);
        if (((*packet).Header.MagicNumber as i32) != ((*this).MagicNum as i32)) {
            return (0);
        }
        'switch: {
            match { ((*packet).Header.Code as i32) } {
                __v if __v == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32) => {
                    resend = 0;
                    i = 0;
                    'loop_: while ((i) < (4)) {
                        'for_body: {
                            if ((i as u32)
                                >= (unsafe {
                                    CommBufferClass::Receive_Total(&raw mut (*(*this).Queue))
                                }))
                            {
                                break 'loop_;
                            }
                            if ((unsafe {
                                IPXAddressClass::operator_eq(
                                    &raw mut (*address),
                                    &mut (*this).LastAddress[(i) as usize],
                                )
                            }) != 0)
                                && (((*packet).Header.PacketID)
                                    == ((*this).LastPacketID[(i) as usize]))
                            {
                                resend = 1;
                                break 'loop_;
                            }
                        }
                        i.postfix_inc();
                    }
                    let mut send_ack: bool = true;
                    if !(resend != 0) {
                        if ((unsafe {
                            CommBufferClass::Queue_Receive(
                                &raw mut (*(*this).Queue),
                                buf,
                                buflen,
                                (address as *mut ::libc::c_void),
                                (::std::mem::size_of::<IPXAddressClass>() as i32),
                            )
                        }) != 0)
                        {
                            (*this).LastAddress[((*this).LastRXIndex) as usize] = (*address);
                            (*this).LastPacketID[((*this).LastRXIndex) as usize] =
                                (*packet).Header.PacketID;
                            (*this).LastRXIndex.postfix_inc();
                            if (((*this).LastRXIndex) >= (4)) {
                                (*this).LastRXIndex = 0;
                            }
                        } else {
                            send_ack = false;
                        }
                    }
                    if send_ack {
                        ackpacket.Header.MagicNumber = (*this).MagicNum;
                        ackpacket.Header.Code = (ConnectionClass_ConnectionEnum_PACKET_ACK as u8);
                        ackpacket.Header.PacketID = (*packet).Header.PacketID;
                        ackpacket.ProductID = (*this).ProductID;
                        (unsafe {
                            IPXGlobalConnClass::Send(
                                this,
                                ((&mut ackpacket as *mut GlobalHeaderType) as *mut libc::c_char),
                                (::std::mem::size_of::<GlobalHeaderType>() as i32),
                                (address as *mut ::libc::c_void),
                                (::std::mem::size_of::<IPXAddressClass>() as i32),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as i32) => {
                    (unsafe {
                        CommBufferClass::Queue_Receive(
                            &raw mut (*(*this).Queue),
                            buf,
                            buflen,
                            (address as *mut ::libc::c_void),
                            (::std::mem::size_of::<IPXAddressClass>() as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ConnectionClass_ConnectionEnum_PACKET_ACK as i32) => {
                    i = 0;
                    'loop_: while ((i)
                        < (unsafe { CommBufferClass::Num_Send(&raw mut (*(*this).Queue)) }))
                    {
                        'for_body: {
                            send_entry = (unsafe {
                                CommBufferClass::Get_Send(&raw mut (*(*this).Queue), i)
                            });
                            entry_data = (((*send_entry).Buffer) as *mut GlobalHeaderType);
                            if (((*packet).Header.PacketID) == ((*entry_data).Header.PacketID))
                                && (((*entry_data).Header.Code as i32)
                                    == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                            {
                                (*send_entry).IsACK = 1;
                                break 'loop_;
                            }
                        }
                        i.postfix_inc();
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (1);
    }
}
impl IPXGlobalConnClass {
    pub unsafe fn Get_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut address: *mut IPXAddressClass,
        mut product_id: *mut u16,
    ) -> i32 {
        let mut rec_entry: *mut ReceiveQueueType = std::ptr::null_mut();
        let mut packet: *mut GlobalHeaderType = std::ptr::null_mut();
        let mut packetlen: i32 = 0_i32;
        if ((unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).Queue)) }) == (0)) {
            return (0);
        }
        rec_entry = (unsafe { CommBufferClass::Get_Receive(&raw mut (*(*this).Queue), 0) });
        if (!((rec_entry).is_null())) && (((*rec_entry).IsRead) == (0)) {
            (*rec_entry).IsRead = 1;
            packet = (((*rec_entry).Buffer) as *mut GlobalHeaderType);
            packetlen = ((((*rec_entry).BufLen as usize)
                .wrapping_sub((::std::mem::size_of::<GlobalHeaderType>() as usize)))
                as i32);
            if ((packetlen) > (0)) {
                {
                    let mut __tmp_3 = {
                        ((*rec_entry)
                            .Buffer
                            .offset((::std::mem::size_of::<GlobalHeaderType>()) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_4 = { (packetlen as usize) };
                    if __tmp_4 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_3, buf, __tmp_4)
                    }
                    buf
                };
            }
            (*buflen) = packetlen;
            (*product_id) = (*packet).ProductID;
            (*address) = (*(((*rec_entry).ExtraBuffer) as *mut IPXAddressClass));
            return (1);
        }
        return (0);
    }
}
impl IPXGlobalConnClass {
    unsafe fn Send(
        this: *mut Self,
        mut buf: *mut libc::c_char,
        mut buflen: i32,
        mut extrabuf: *mut ::libc::c_void,
        mut _a3: i32,
    ) -> i32 {
        let mut addr: *mut IPXAddressClass = std::ptr::null_mut();
        let mut rc: i32 = 0_i32;
        addr = (extrabuf as *mut IPXAddressClass);
        if ((unsafe { IPXAddressClass::Is_Broadcast(&raw mut (*addr)) }) != 0) {
            return (unsafe { IPXConnClass::Broadcast(buf, buflen) });
        } else {
            if ((*this).IsBridge != 0)
                && (!({
                    let sa = core::slice::from_raw_parts(
                        (addr as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let sb = core::slice::from_raw_parts(
                        ((*this).BridgeNet.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let mut diff = 0_i32;
                    for (x, y) in sa.iter().zip(sb.iter()) {
                        if x != y {
                            diff = (*x as i32) - (*y as i32);
                            break;
                        }
                    }
                    diff
                } != 0))
            {
                rc = (unsafe {
                    IPXConnClass::Send_To(buf, buflen, addr, (*this).BridgeNode.as_mut_ptr())
                });
            } else {
                rc = (unsafe { IPXConnClass::Send_To(buf, buflen, addr, std::ptr::null_mut()) });
            }
            return (rc);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXGlobalConnClass {
    unsafe fn Service_Receive_Queue(this: *mut Self) -> i32 {
        let mut i: i32 = 0_i32;
        let mut rec_entry: *mut ReceiveQueueType = std::ptr::null_mut();
        i = 0;
        'loop_: while ((i) < (unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).Queue)) })) {
            'for_body: {
                rec_entry = (unsafe { CommBufferClass::Get_Receive(&raw mut (*(*this).Queue), i) });
                if ((*rec_entry).IsRead != 0) {
                    (unsafe {
                        CommBufferClass::UnQueue_Receive(
                            &raw mut (*(*this).Queue),
                            std::ptr::null_mut(),
                            std::ptr::null_mut(),
                            i,
                            std::ptr::null_mut(),
                            std::ptr::null_mut(),
                        )
                    });
                    i.postfix_dec();
                }
            }
            i.postfix_inc();
        }
        return (1);
    }
}
impl IPXGlobalConnClass {
    pub unsafe fn Set_Bridge(this: *mut Self, mut bridge: *mut u8) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Configured_29)) != 0) {
            {
                let mut __tmp_5 = { ((*this).BridgeNet.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_6 = { (bridge as *const ::libc::c_void) };
                if 4_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, 4_usize)
                }
                __tmp_5
            };
            {
                let mut __tmp_7 = { ((*this).BridgeNode.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_7 as *mut u8;
                for offset in 0..6_usize {
                    *byte_0.offset(offset as isize) = 255 as u8;
                }
                __tmp_7
            };
            if ((unsafe {
                let _dest_network: *mut u8 = (*this).BridgeNet.as_mut_ptr();
                let _dest_node: *mut u8 = (*this).BridgeNode.as_mut_ptr();
                let _bridge_address: *mut u8 = (*this).BridgeNode.as_mut_ptr();
                IPX_Get_Local_Target_6(
                    _dest_network,
                    _dest_node,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_19)),
                    _bridge_address,
                )
            }) == (0))
            {
                (*this).IsBridge = 1;
            } else {
                (*this).IsBridge = 0;
            }
        }
    }
}
impl WeaklyEqualityComparableWithUnsafe for IPXAddressClass {
    unsafe fn equal(this: *const Self, addr: *const Self) -> bool {
        ((IPXAddressClass::operator_eq(this.cast_mut(), addr.cast_mut())) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Socket_19);
    std::cell::LazyCell::force(&*&raw const ConnectionNum_20);
    std::cell::LazyCell::force(&*&raw const ListenECB_22);
    std::cell::LazyCell::force(&*&raw const ListenHeader_23);
    std::cell::LazyCell::force(&*&raw const ListenBuf_24);
    std::cell::LazyCell::force(&*&raw const SendECB_25);
    std::cell::LazyCell::force(&*&raw const SendHeader_26);
    std::cell::LazyCell::force(&*&raw const SendBuf_27);
    std::cell::LazyCell::force(&*&raw const Handler_28);
    std::cell::LazyCell::force(&*&raw const Configured_29);
    std::cell::LazyCell::force(&*&raw const SocketOpen_30);
    std::cell::LazyCell::force(&*&raw const Listening_31);
    std::cell::LazyCell::force(&*&raw const PacketLen_21);
}
