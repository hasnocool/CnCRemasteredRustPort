extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type tProtocolEnum = u32;
pub const tProtocolEnum_PROTOCOL_NONE: tProtocolEnum = 0;
pub const tProtocolEnum_PROTOCOL_IPX: tProtocolEnum = 1;
pub const tProtocolEnum_PROTOCOL_UDP: tProtocolEnum = 2;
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
pub struct sockaddr {
    pub sa_family: u16,
    pub sa_data: [libc::c_char; 12],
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
pub struct SOCKADDR_IPX {
    pub sa_family: i16,
    pub sa_netnum: [u8; 4],
    pub sa_nodenum: [u8; 6],
    pub sa_socket: u16,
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
pub struct IPX_ADDRESS_DATA {
    pub adapternum: i32,
    pub netnum: [u8; 4],
    pub nodenum: [u8; 6],
    pub wan: u8,
    pub status: u8,
    pub maxpkt: i32,
    pub linkspeed: u32,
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
)]
pub struct tWinsockBufferType {
    pub Address: [u8; 64],
    pub BufferLen: i32,
    pub IsBroadcast: bool,
    pub Buffer: [u8; 1024],
}
impl Default for tWinsockBufferType {
    fn default() -> Self {
        unsafe {
            tWinsockBufferType {
                Address: [0_u8; 64],
                BufferLen: 0_i32,
                IsBroadcast: false,
                Buffer: [0_u8; 1024],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PacketList {
    Items: [*mut tWinsockBufferType; 64],
    ActiveCount: i32,
}
impl PacketList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Add(this: *mut Self, object: *const *mut tWinsockBufferType) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return 0;
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return 1;
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) -> i32 {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return 0;
        }
        {
            let mut i: i32 = index;
            'loop_: while ((i) < (((*this).ActiveCount) - (1))) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount.postfix_dec();
        return 1;
    }
    pub unsafe fn operator_index_5(
        this: *mut Self,
        mut index: i32,
    ) -> *mut *mut tWinsockBufferType {
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn operator_index_6(
        this: *const Self,
        mut index: i32,
    ) -> *const *mut tWinsockBufferType {
        return &(*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for PacketList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for PacketList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PacketList = <PacketList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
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
pub struct IPXAddressClass {
    NetworkNumber: [u8; 4],
    NodeAddress: [u8; 6],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXInterfaceClass {
    InBuffers: PacketList,
    OutBuffers: PacketList,
    WinsockInitialised: bool,
    Socket: u32,
    ReceiveBuffer: [u8; 1024],
    BroadcastNet: [u8; 4],
    BroadcastNode: [u8; 6],
    MyNode: [u8; 6],
    IPXSocketNumber: u32,
}
impl IPXInterfaceClass {
    pub unsafe fn Get_Protocol(this: *mut Self) -> tProtocolEnum {
        return tProtocolEnum_PROTOCOL_IPX;
    }
    pub unsafe fn Protocol_Event_Message(this: *mut Self) -> i32 {
        return ((1024) + (115));
    }
}
impl DefaultConstructibleUnsafe for IPXInterfaceClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).InBuffers);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).OutBuffers);
        (&raw mut (*this).WinsockInitialised).write(false);
        (&raw mut (*this).Socket).write(0_u32);
        (&raw mut (*this).ReceiveBuffer).write([0_u8; 1024]);
        (&raw mut (*this).BroadcastNet).write([0_u8; 4]);
        (&raw mut (*this).BroadcastNode).write([0_u8; 6]);
        (&raw mut (*this).MyNode).write([0_u8; 6]);
        (&raw mut (*this).IPXSocketNumber).write(0_u32);
        (*this).WinsockInitialised = false;
        (*this).Socket = (4294967295_u32 as u32);
        {
            let mut __tmp_0 = { ((*this).BroadcastNet.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                *byte_0.offset(offset as isize) = 255 as u8;
            }
            __tmp_0
        };
        {
            let mut __tmp_1 = { ((*this).BroadcastNode.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 6]>() {
                *byte_0.offset(offset as isize) = 255 as u8;
            }
            __tmp_1
        };
        {
            let mut __tmp_2 = { ((*this).MyNode.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 6]>() {
                *byte_0.offset(offset as isize) = 255 as u8;
            }
            __tmp_2
        };
    }
}
impl Default for IPXInterfaceClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXInterfaceClass = <IPXInterfaceClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl IPXInterfaceClass {
    pub unsafe fn Get_Network_Card_Address(
        this: *mut Self,
        mut card_number: i32,
        mut addr: *mut SOCKADDR_IPX,
    ) -> bool {
        let mut cbOpt: i32 = 0_i32;
        let mut cbAddr: i32 = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
        let mut s: u32 = 0_u32;
        let mut Addr: SOCKADDR_IPX = <SOCKADDR_IPX>::default();
        let mut IpxData: IPX_ADDRESS_DATA = <IPX_ADDRESS_DATA>::default();
        s = (unsafe { cnc_wspipx_socket_0(6, libc::SOCK_DGRAM, 1000) });
        if ((s) == ((-1_i32) as u32)) {
            ();
            return (false);
        }
        {
            let mut __tmp_3 = { ((&mut Addr as *mut SOCKADDR_IPX) as *mut ::libc::c_void) };
            let byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<SOCKADDR_IPX>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
        Addr.sa_family = 6_i16;
        let mut err: i32 = (unsafe {
            cnc_wspipx_bind_1(
                s,
                (((&mut Addr as *mut SOCKADDR_IPX) as *mut sockaddr) as *const ::libc::c_void),
                cbAddr,
            )
        });
        if ((err) == (-1_i32)) {
            ();
            (unsafe { cnc_wspipx_closesocket_2(s) });
            return (false);
        }
        {
            let mut __tmp_4 = { ((&mut IpxData as *mut IPX_ADDRESS_DATA) as *mut ::libc::c_void) };
            let byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<IPX_ADDRESS_DATA>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        IpxData.adapternum = card_number;
        cbOpt = (::std::mem::size_of::<IPX_ADDRESS_DATA>() as i32);
        err = (unsafe {
            cnc_wspipx_getsockopt_3(
                s,
                1000,
                16391,
                (((&mut IpxData as *mut IPX_ADDRESS_DATA) as *mut libc::c_char)
                    as *mut ::libc::c_void),
                (&mut cbOpt as *mut i32),
            )
        });
        if ((err) == (-1_i32)) {
            ();
            (unsafe { cnc_wspipx_closesocket_2(s) });
            return (false);
        }
        {
            let mut __tmp_5 = { ((*addr).sa_netnum.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_6 = { (IpxData.netnum.as_mut_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_5
        };
        {
            let mut __tmp_7 = { ((*this).BroadcastNet.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_8 = { (IpxData.netnum.as_mut_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_8, __tmp_7, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_7
        };
        {
            let mut __tmp_9 = { ((*addr).sa_nodenum.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_10 = { (IpxData.nodenum.as_mut_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, ::std::mem::size_of::<[u8; 6]>())
            }
            __tmp_9
        };
        (unsafe { cnc_wspipx_closesocket_2(s) });
        return (true);
    }
}
impl IPXInterfaceClass {
    pub unsafe fn Open_Socket(this: *mut Self, mut socketnum: u32) -> bool {
        let mut addr: SOCKADDR_IPX = <SOCKADDR_IPX>::default();
        let mut delay: bool = true;
        let mut err: i32 = 0_i32;
        if !((*this).WinsockInitialised) {
            if !(unsafe { IPXInterfaceClass::Init(this) }) {
                return (false);
            };
        }
        (*this).IPXSocketNumber = socketnum;
        addr.sa_family = 6_i16;
        {
            let mut __tmp_11 = { (addr.sa_netnum.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_11 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_11
        };
        {
            let mut __tmp_12 = { (addr.sa_nodenum.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_12 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 6]>() {
                *byte_0.offset(offset as isize) = -1_i32 as u8;
            }
            __tmp_12
        };
        addr.sa_socket = (unsafe { cnc_wspipx_htons_4((socketnum as u16)) });
        (*this).Socket = (unsafe { cnc_wspipx_socket_0(6, libc::SOCK_DGRAM, 1000) });
        if (((*this).Socket) == (4294967295_u32 as u32)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_5(
                    out.as_mut_ptr(),
                    c"TS: Failed to create IPX socket - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error_6() }).into()]),
                )
            });
            (unsafe { OutputDebugString_7(out.as_mut_ptr()) });
            ();
            (unsafe { cnc_wspipx_closesocket_2((*this).Socket) });
            return (false);
        }
        if !(unsafe {
            IPXInterfaceClass::Get_Network_Card_Address(this, 0, (&mut addr as *mut SOCKADDR_IPX))
        }) {
            (unsafe { cnc_wspipx_closesocket_2((*this).Socket) });
            return (false);
        }
        if ((unsafe {
            cnc_wspipx_bind_1(
                (*this).Socket,
                (((&mut addr as *mut SOCKADDR_IPX) as *const sockaddr) as *const ::libc::c_void),
                16,
            )
        }) == (-1_i32))
        {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_5(
                    out.as_mut_ptr(),
                    c"TS: IPX socket bind failed with error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error_6() }).into()]),
                )
            });
            (unsafe { OutputDebugString_7(out.as_mut_ptr()) });
            ();
            (unsafe { cnc_wspipx_closesocket_2((*this).Socket) });
            return (false);
        }
        let mut optval: u32 = (true as u32);
        let mut packet_type: i32 = 4;
        if ((unsafe {
            let _optval: *const ::libc::c_void =
                (((&mut optval as *mut u32) as *mut libc::c_char) as *const ::libc::c_void);
            let _optlen: i32 = (::std::mem::size_of::<u32>() as i32);
            cnc_wspipx_setsockopt_8((*this).Socket, libc::SOL_SOCKET, 32, _optval, _optlen)
        }) == (-1_i32))
        {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_5(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX socket option SO_BROADCAST - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error_6() }).into()]),
                )
            });
            (unsafe { OutputDebugString_7(out.as_mut_ptr()) });
            ();
        }
        err = (unsafe {
            let _optval: *const ::libc::c_void =
                (((&mut packet_type as *mut i32) as *mut libc::c_char) as *const ::libc::c_void);
            let _optlen: i32 = (::std::mem::size_of::<i32>() as i32);
            cnc_wspipx_setsockopt_8((*this).Socket, 1000, 16384, _optval, _optlen)
        });
        if ((err as u32) == (4294967295_u32 as u32)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_5(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX protocol option IPX_PTYPE - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error_6() }).into()]),
                )
            });
            (unsafe { OutputDebugString_7(out.as_mut_ptr()) });
            ();
        }
        err = (unsafe {
            let _optval: *const ::libc::c_void =
                (((&mut packet_type as *mut i32) as *mut libc::c_char) as *const ::libc::c_void);
            let _optlen: i32 = (::std::mem::size_of::<i32>() as i32);
            cnc_wspipx_setsockopt_8((*this).Socket, 1000, 16385, _optval, _optlen)
        });
        if ((err as u32) == (4294967295_u32 as u32)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_5(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX protocol option IPX_FILTERTYPE - error code %d.\n"
                        .as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error_6() }).into()]),
                )
            });
            (unsafe { OutputDebugString_7(out.as_mut_ptr()) });
            ();
        }
        (unsafe { IPXInterfaceClass::Set_Socket_Options(this) });
        return (true);
    }
}
impl IPXInterfaceClass {
    pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut ::libc::c_void,
        mut message: u32,
        mut _a2: u32,
        mut lParam: i32,
    ) -> i64 {
        let mut addr_len: i32 = 0_i32;
        let mut rc: i32 = 0_i32;
        let mut addr: SOCKADDR_IPX = <SOCKADDR_IPX>::default();
        let mut packet: *mut tWinsockBufferType = std::ptr::null_mut();
        let mut netnum: [u8; 4] = <[u8; 4]>::default();
        let mut nodenum: [u8; 6] = <[u8; 6]>::default();
        if ((message) != (((1024) + (115)) as u32)) {
            return ((1) as i64);
        }
        'switch: {
            match { (((((lParam) as u32) & (65535_u32)) as u16) as i32) } {
                __v if __v == 1 => {
                    rc = ((((((lParam) as u32) >> (16)) & (65535_u32)) as u16) as i32);
                    if ((rc) != (0)) {
                        (unsafe {
                            let _socket: u32 = (*this).Socket;
                            IPXInterfaceClass::Clear_Socket_Error(this, _socket)
                        });
                        return ((0) as i64);
                    }
                    addr_len = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
                    rc = (unsafe {
                        let _socket: u32 = (*this).Socket;
                        let _buf: *mut libc::c_char =
                            ((*this).ReceiveBuffer.as_mut_ptr() as *mut libc::c_char);
                        let _len: i32 = (::std::mem::size_of::<[u8; 1024]>() as i32);
                        cnc_wspipx_recvfrom_9(
                            _socket,
                            _buf,
                            _len,
                            0,
                            (((&mut addr as *mut SOCKADDR_IPX) as *mut sockaddr)
                                as *mut ::libc::c_void),
                            (&mut addr_len as *mut i32),
                        )
                    });
                    if ((rc) == (-1_i32)) {
                        if ((unsafe { cnc_wspipx_last_error_6() }) != (10035)) {
                            (unsafe {
                                let _socket: u32 = (*this).Socket;
                                IPXInterfaceClass::Clear_Socket_Error(this, _socket)
                            });
                        }
                        return ((0) as i64);
                    }
                    if (rc != 0) {
                        {
                            let mut __tmp_13 = { (netnum.as_mut_ptr() as *mut ::libc::c_void) };
                            let mut __tmp_14 =
                                { (addr.sa_netnum.as_mut_ptr() as *const ::libc::c_void) };
                            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_14,
                                    __tmp_13,
                                    ::std::mem::size_of::<[u8; 4]>(),
                                )
                            }
                            __tmp_13
                        };
                        {
                            let mut __tmp_15 = { (nodenum.as_mut_ptr() as *mut ::libc::c_void) };
                            let mut __tmp_16 =
                                { (addr.sa_nodenum.as_mut_ptr() as *const ::libc::c_void) };
                            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_16,
                                    __tmp_15,
                                    ::std::mem::size_of::<[u8; 6]>(),
                                )
                            }
                            __tmp_15
                        };
                        if (!((unsafe {
                            let _b: *const ::libc::c_void =
                                ((*this).BroadcastNet.as_mut_ptr() as *const ::libc::c_void);
                            let _n: usize = ::std::mem::size_of::<[u8; 4]>();
                            cnc_wspipx_memcmp_10(
                                (netnum.as_mut_ptr() as *const ::libc::c_void),
                                _b,
                                _n,
                            )
                        }) != 0))
                            && (!((unsafe {
                                let _b: *const ::libc::c_void =
                                    ((*this).MyNode.as_mut_ptr() as *const ::libc::c_void);
                                let _n: usize = ::std::mem::size_of::<[u8; 6]>();
                                cnc_wspipx_memcmp_10(
                                    (nodenum.as_mut_ptr() as *const ::libc::c_void),
                                    _b,
                                    _n,
                                )
                            }) != 0))
                        {
                            return ((0) as i64);
                        }
                        packet = (Box::leak(Box::new(<tWinsockBufferType>::default()))
                            as *mut tWinsockBufferType);
                        (*packet).BufferLen = rc;
                        {
                            let mut __tmp_17 =
                                { ((*packet).Buffer.as_mut_ptr() as *mut ::libc::c_void) };
                            let mut __tmp_18 =
                                { ((*this).ReceiveBuffer.as_mut_ptr() as *const ::libc::c_void) };
                            let mut __tmp_19 = { (rc as usize) };
                            if __tmp_19 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_18, __tmp_17, __tmp_19)
                            }
                            __tmp_17
                        };
                        let mut paddress: *mut IPXAddressClass =
                            ((&mut (*packet).Address[(0) as usize] as *mut u8)
                                as *mut IPXAddressClass);
                        (unsafe {
                            IPXAddressClass::Set_Address(
                                &raw mut (*paddress),
                                netnum.as_mut_ptr(),
                                nodenum.as_mut_ptr(),
                            )
                        });
                        (unsafe { PacketList::Add(&raw mut (*this).InBuffers, &packet) });
                    }
                    return ((0) as i64);
                }
                __v if __v == 2 => {
                    rc = ((((((lParam) as u32) >> (16)) & (65535_u32)) as u16) as i32);
                    if ((rc) != (0)) {
                        (unsafe {
                            let _socket: u32 = (*this).Socket;
                            IPXInterfaceClass::Clear_Socket_Error(this, _socket)
                        });
                        return ((0) as i64);
                    }
                    'loop_: while ((unsafe { PacketList::Count(&raw const (*this).OutBuffers) })
                        != (0))
                    {
                        let mut packetnum: i32 = 0;
                        packet = (*(unsafe {
                            PacketList::operator_index_5(&raw mut (*this).OutBuffers, packetnum)
                        }));
                        addr.sa_family = 6_i16;
                        addr.sa_socket =
                            (unsafe { cnc_wspipx_htons_4(((*this).IPXSocketNumber as u16)) });
                        if (*packet).IsBroadcast {
                            {
                                let mut __tmp_20 =
                                    { (addr.sa_netnum.as_mut_ptr() as *mut ::libc::c_void) };
                                let mut __tmp_21 = {
                                    ((*this).BroadcastNet.as_mut_ptr() as *const ::libc::c_void)
                                };
                                if ::std::mem::size_of::<[u8; 4]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        __tmp_21,
                                        __tmp_20,
                                        ::std::mem::size_of::<[u8; 4]>(),
                                    )
                                }
                                __tmp_20
                            };
                            {
                                let mut __tmp_22 =
                                    { (addr.sa_nodenum.as_mut_ptr() as *mut ::libc::c_void) };
                                let mut __tmp_23 = {
                                    ((*this).BroadcastNode.as_mut_ptr() as *const ::libc::c_void)
                                };
                                if ::std::mem::size_of::<[u8; 6]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        __tmp_23,
                                        __tmp_22,
                                        ::std::mem::size_of::<[u8; 6]>(),
                                    )
                                }
                                __tmp_22
                            };
                        } else {
                            let mut paddress: *mut IPXAddressClass =
                                ((&mut (*packet).Address[(0) as usize] as *mut u8)
                                    as *mut IPXAddressClass);
                            (unsafe {
                                IPXAddressClass::Get_Address(
                                    &raw mut (*paddress),
                                    netnum.as_mut_ptr(),
                                    nodenum.as_mut_ptr(),
                                )
                            });
                            {
                                let mut __tmp_24 =
                                    { (addr.sa_netnum.as_mut_ptr() as *mut ::libc::c_void) };
                                let mut __tmp_25 =
                                    { (netnum.as_mut_ptr() as *const ::libc::c_void) };
                                if ::std::mem::size_of::<[u8; 4]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        __tmp_25,
                                        __tmp_24,
                                        ::std::mem::size_of::<[u8; 4]>(),
                                    )
                                }
                                __tmp_24
                            };
                            {
                                let mut __tmp_26 =
                                    { (addr.sa_nodenum.as_mut_ptr() as *mut ::libc::c_void) };
                                let mut __tmp_27 =
                                    { (nodenum.as_mut_ptr() as *const ::libc::c_void) };
                                if ::std::mem::size_of::<[u8; 6]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        __tmp_27,
                                        __tmp_26,
                                        ::std::mem::size_of::<[u8; 6]>(),
                                    )
                                }
                                __tmp_26
                            };
                        }
                        rc = (unsafe {
                            let _buf: *const libc::c_char =
                                ((*packet).Buffer.as_mut_ptr() as *const libc::c_char);
                            let _len: i32 = (*packet).BufferLen;
                            let _to: *const ::libc::c_void = (((&mut addr as *mut SOCKADDR_IPX)
                                as *mut sockaddr)
                                as *const ::libc::c_void);
                            let _tolen: i32 = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
                            cnc_wspipx_sendto_11((*this).Socket, _buf, _len, 0, _to, _tolen)
                        });
                        if ((rc) == (-1_i32)) {
                            if ((unsafe { cnc_wspipx_last_error_6() }) != (10035)) {
                                (unsafe {
                                    let _socket: u32 = (*this).Socket;
                                    IPXInterfaceClass::Clear_Socket_Error(this, _socket)
                                });
                                break;
                            }
                        }
                        (unsafe { PacketList::Delete(&raw mut (*this).OutBuffers, packetnum) });
                        {
                            let __p = packet;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    return ((0) as i64);
                }
                _ => {}
            }
        };
        return ((0) as i64);
    }
}
impl IPXAddressClass {
    pub unsafe fn Set_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_28 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_29 = { (net as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_29, __tmp_28, 4_usize)
            }
            __tmp_28
        };
        {
            let mut __tmp_30 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_31 = { (node as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_31, __tmp_30, 6_usize)
            }
            __tmp_30
        };
    }
}
impl IPXAddressClass {
    pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_32 = { (net as *mut ::libc::c_void) };
            let mut __tmp_33 = { ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_33, __tmp_32, 4_usize)
            }
            __tmp_32
        };
        {
            let mut __tmp_34 = { (node as *mut ::libc::c_void) };
            let mut __tmp_35 = { ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_35, __tmp_34, 6_usize)
            }
            __tmp_34
        };
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
