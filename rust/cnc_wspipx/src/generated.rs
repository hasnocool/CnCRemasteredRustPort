use std::ffi::{c_char, c_void};
pub type tProtocolEnum = u32;
pub const tProtocolEnum_PROTOCOL_NONE: tProtocolEnum = 0;
pub const tProtocolEnum_PROTOCOL_IPX: tProtocolEnum = 1;
pub const tProtocolEnum_PROTOCOL_UDP: tProtocolEnum = 2;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct sockaddr {
    pub sa_family: u16,
    pub sa_data: [c_char; 12],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SOCKADDR_IPX {
    pub sa_family: i16,
    pub sa_netnum: [u8; 4],
    pub sa_nodenum: [u8; 6],
    pub sa_socket: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone)]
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
impl Default for PacketList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PacketList = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXAddressClass {
    NetworkNumber: [u8; 4],
    NodeAddress: [u8; 6],
}
#[repr(C)]
#[derive(Copy, Clone)]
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
        s = (unsafe { cnc_wspipx_socket(6, 2, 1000) });
        if ((s) == ((-1_i32) as u32)) {
            ();
            return (false);
        }
        {
            let mut __tmp_3 = { ((&mut Addr as *mut SOCKADDR_IPX) as *mut c_void) };
            let mut byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<SOCKADDR_IPX>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
        Addr.sa_family = 6_i16;
        let mut err: i32 = (unsafe {
            cnc_wspipx_bind(
                s,
                (((&mut Addr as *mut SOCKADDR_IPX) as *mut sockaddr) as *const c_void),
                cbAddr,
            )
        });
        if ((err) == (-1_i32)) {
            ();
            (unsafe { cnc_wspipx_closesocket(s) });
            return (false);
        }
        {
            let mut __tmp_4 = { ((&mut IpxData as *mut IPX_ADDRESS_DATA) as *mut c_void) };
            let mut byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<IPX_ADDRESS_DATA>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        IpxData.adapternum = card_number;
        cbOpt = (::std::mem::size_of::<IPX_ADDRESS_DATA>() as i32);
        err = (unsafe {
            cnc_wspipx_getsockopt(
                s,
                1000,
                16391,
                (((&mut IpxData as *mut IPX_ADDRESS_DATA) as *mut c_char)
                    as *mut c_void),
                (&mut cbOpt as *mut i32),
            )
        });
        if ((err) == (-1_i32)) {
            ();
            (unsafe { cnc_wspipx_closesocket(s) });
            return (false);
        }
        {
            let mut __tmp_5 = { ((*addr).sa_netnum.as_mut_ptr() as *mut c_void) };
            let mut __tmp_6 = { (IpxData.netnum.as_mut_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_5
        };
        {
            let mut __tmp_7 = { ((*this).BroadcastNet.as_mut_ptr() as *mut c_void) };
            let mut __tmp_8 = { (IpxData.netnum.as_mut_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_8, __tmp_7, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_7
        };
        {
            let mut __tmp_9 = { ((*addr).sa_nodenum.as_mut_ptr() as *mut c_void) };
            let mut __tmp_10 = { (IpxData.nodenum.as_mut_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, ::std::mem::size_of::<[u8; 6]>())
            }
            __tmp_9
        };
        (unsafe { cnc_wspipx_closesocket(s) });
        return (true);
    }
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
            let mut __tmp_11 = { (addr.sa_netnum.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_11 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_11
        };
        {
            let mut __tmp_12 = { (addr.sa_nodenum.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_12 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 6]>() {
                *byte_0.offset(offset as isize) = -1_i32 as u8;
            }
            __tmp_12
        };
        addr.sa_socket = (unsafe { cnc_wspipx_htons((socketnum as u16)) });
        (*this).Socket = (unsafe { cnc_wspipx_socket(6, 2, 1000) });
        if (((*this).Socket) == (4294967295_u32 as u32)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to create IPX socket - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error() }).into()]),
                )
            });
            (unsafe { OutputDebugString(out.as_mut_ptr()) });
            ();
            (unsafe { cnc_wspipx_closesocket((*this).Socket) });
            return (false);
        }
        if !(unsafe {
            IPXInterfaceClass::Get_Network_Card_Address(this, 0, (&mut addr as *mut SOCKADDR_IPX))
        }) {
            (unsafe { cnc_wspipx_closesocket((*this).Socket) });
            return (false);
        }
        if ((unsafe {
            cnc_wspipx_bind(
                (*this).Socket,
                (((&mut addr as *mut SOCKADDR_IPX) as *const sockaddr) as *const c_void),
                16,
            )
        }) == (-1_i32))
        {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: IPX socket bind failed with error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error() }).into()]),
                )
            });
            (unsafe { OutputDebugString(out.as_mut_ptr()) });
            ();
            (unsafe { cnc_wspipx_closesocket((*this).Socket) });
            return (false);
        }
        let mut optval: u32 = (true as u32);
        let mut packet_type: i32 = 4;
        if ((unsafe {
            let _optval: *const c_void =
                (((&mut optval as *mut u32) as *mut c_char) as *const c_void);
            let _optlen: i32 = (::std::mem::size_of::<u32>() as i32);
            cnc_wspipx_setsockopt((*this).Socket, 0xFFFF, 32, _optval, _optlen)
        }) == (-1_i32))
        {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX socket option SO_BROADCAST - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error() }).into()]),
                )
            });
            (unsafe { OutputDebugString(out.as_mut_ptr()) });
            ();
        }
        err = (unsafe {
            let _optval: *const c_void =
                (((&mut packet_type as *mut i32) as *mut c_char) as *const c_void);
            let _optlen: i32 = (::std::mem::size_of::<i32>() as i32);
            cnc_wspipx_setsockopt((*this).Socket, 1000, 16384, _optval, _optlen)
        });
        if ((err as u32) == (4294967295_u32 as u32)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX protocol option IPX_PTYPE - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error() }).into()]),
                )
            });
            (unsafe { OutputDebugString(out.as_mut_ptr()) });
            ();
        }
        err = (unsafe {
            let _optval: *const c_void =
                (((&mut packet_type as *mut i32) as *mut c_char) as *const c_void);
            let _optlen: i32 = (::std::mem::size_of::<i32>() as i32);
            cnc_wspipx_setsockopt((*this).Socket, 1000, 16385, _optval, _optlen)
        });
        if ((err as u32) == (4294967295_u32 as u32)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX protocol option IPX_FILTERTYPE - error code %d.\n"
                        .as_ptr(),
                    Box::new([(unsafe { cnc_wspipx_last_error() }).into()]),
                )
            });
            (unsafe { OutputDebugString(out.as_mut_ptr()) });
            ();
        }
        (unsafe { IPXInterfaceClass::Set_Socket_Options(this) });
        return (true);
    }
pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut c_void,
        mut message: u32,
        mut _a2: u32,
        mut lParam: i32,
    ) -> i32 {
        let mut addr_len: i32 = 0_i32;
        let mut rc: i32 = 0_i32;
        let mut addr: SOCKADDR_IPX = <SOCKADDR_IPX>::default();
        let mut packet: *mut tWinsockBufferType = std::ptr::null_mut();
        let mut netnum: [u8; 4] = <[u8; 4]>::default();
        let mut nodenum: [u8; 6] = <[u8; 6]>::default();
        if ((message) != (((1024) + (115)) as u32)) {
            return ((1) as i32);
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
                        return ((0) as i32);
                    }
                    addr_len = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
                    rc = (unsafe {
                        let _socket: u32 = (*this).Socket;
                        let _buf: *mut c_char =
                            ((*this).ReceiveBuffer.as_mut_ptr() as *mut c_char);
                        let _len: i32 = (::std::mem::size_of::<[u8; 1024]>() as i32);
                        cnc_wspipx_recvfrom(
                            _socket,
                            _buf,
                            _len,
                            0,
                            (((&mut addr as *mut SOCKADDR_IPX) as *mut sockaddr)
                                as *mut c_void),
                            (&mut addr_len as *mut i32),
                        )
                    });
                    if ((rc) == (-1_i32)) {
                        if ((unsafe { cnc_wspipx_last_error() }) != (10035)) {
                            (unsafe {
                                let _socket: u32 = (*this).Socket;
                                IPXInterfaceClass::Clear_Socket_Error(this, _socket)
                            });
                        }
                        return ((0) as i32);
                    }
                    if (rc != 0) {
                        {
                            let mut __tmp_13 = { (netnum.as_mut_ptr() as *mut c_void) };
                            let mut __tmp_14 =
                                { (addr.sa_netnum.as_mut_ptr() as *const c_void) };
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
                            let mut __tmp_15 = { (nodenum.as_mut_ptr() as *mut c_void) };
                            let mut __tmp_16 =
                                { (addr.sa_nodenum.as_mut_ptr() as *const c_void) };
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
                            let _b: *const c_void =
                                ((*this).BroadcastNet.as_mut_ptr() as *const c_void);
                            let _n: usize = ::std::mem::size_of::<[u8; 4]>();
                            cnc_wspipx_memcmp(
                                (netnum.as_mut_ptr() as *const c_void),
                                _b,
                                _n,
                            )
                        }) != 0))
                            && (!((unsafe {
                                let _b: *const c_void =
                                    ((*this).MyNode.as_mut_ptr() as *const c_void);
                                let _n: usize = ::std::mem::size_of::<[u8; 6]>();
                                cnc_wspipx_memcmp(
                                    (nodenum.as_mut_ptr() as *const c_void),
                                    _b,
                                    _n,
                                )
                            }) != 0))
                        {
                            return ((0) as i32);
                        }
                        packet = (Box::leak(Box::new(<tWinsockBufferType>::default()))
                            as *mut tWinsockBufferType);
                        (*packet).BufferLen = rc;
                        {
                            let mut __tmp_17 =
                                { ((*packet).Buffer.as_mut_ptr() as *mut c_void) };
                            let mut __tmp_18 =
                                { ((*this).ReceiveBuffer.as_mut_ptr() as *const c_void) };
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
                    return ((0) as i32);
                }
                __v if __v == 2 => {
                    rc = ((((((lParam) as u32) >> (16)) & (65535_u32)) as u16) as i32);
                    if ((rc) != (0)) {
                        (unsafe {
                            let _socket: u32 = (*this).Socket;
                            IPXInterfaceClass::Clear_Socket_Error(this, _socket)
                        });
                        return ((0) as i32);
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
                            (unsafe { cnc_wspipx_htons(((*this).IPXSocketNumber as u16)) });
                        if (*packet).IsBroadcast {
                            {
                                let mut __tmp_20 =
                                    { (addr.sa_netnum.as_mut_ptr() as *mut c_void) };
                                let mut __tmp_21 = {
                                    ((*this).BroadcastNet.as_mut_ptr() as *const c_void)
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
                                    { (addr.sa_nodenum.as_mut_ptr() as *mut c_void) };
                                let mut __tmp_23 = {
                                    ((*this).BroadcastNode.as_mut_ptr() as *const c_void)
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
                                    { (addr.sa_netnum.as_mut_ptr() as *mut c_void) };
                                let mut __tmp_25 =
                                    { (netnum.as_mut_ptr() as *const c_void) };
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
                                    { (addr.sa_nodenum.as_mut_ptr() as *mut c_void) };
                                let mut __tmp_27 =
                                    { (nodenum.as_mut_ptr() as *const c_void) };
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
                            let _buf: *const c_char =
                                ((*packet).Buffer.as_mut_ptr() as *const c_char);
                            let _len: i32 = (*packet).BufferLen;
                            let _to: *const c_void = (((&mut addr as *mut SOCKADDR_IPX)
                                as *mut sockaddr)
                                as *const c_void);
                            let _tolen: i32 = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
                            cnc_wspipx_sendto((*this).Socket, _buf, _len, 0, _to, _tolen)
                        });
                        if ((rc) == (-1_i32)) {
                            if ((unsafe { cnc_wspipx_last_error() }) != (10035)) {
                                (unsafe {
                                    let _socket: u32 = (*this).Socket;
                                    IPXInterfaceClass::Clear_Socket_Error(this, _socket)
                                });
                                break;
                            }
                        }
                        (unsafe { PacketList::Delete(&raw mut (*this).OutBuffers, packetnum) });
                        {
                            let mut __p = packet;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    return ((0) as i32);
                }
                _ => {}
            }
        };
        return ((0) as i32);
    }
}
impl Default for IPXInterfaceClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXInterfaceClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

impl IPXAddressClass {
pub unsafe fn Set_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_28 = { ((*this).NetworkNumber.as_mut_ptr() as *mut c_void) };
            let mut __tmp_29 = { (net as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_29, __tmp_28, 4_usize)
            }
            __tmp_28
        };
        {
            let mut __tmp_30 = { ((*this).NodeAddress.as_mut_ptr() as *mut c_void) };
            let mut __tmp_31 = { (node as *const c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_31, __tmp_30, 6_usize)
            }
            __tmp_30
        };
    }
pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_32 = { (net as *mut c_void) };
            let mut __tmp_33 = { ((*this).NetworkNumber.as_mut_ptr() as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_33, __tmp_32, 4_usize)
            }
            __tmp_32
        };
        {
            let mut __tmp_34 = { (node as *mut c_void) };
            let mut __tmp_35 = { ((*this).NodeAddress.as_mut_ptr() as *const c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_35, __tmp_34, 6_usize)
            }
            __tmp_34
        };
    }
}

pub unsafe fn __cpp2rust_init_globals() {}


// ---------------------------------------------------------------------------
// The flattened base members, the stripped constructor, the shared Win32/IPX
// stub, and the harness view. Everything below is re-emitted or stub closure;
// it is not shipped arithmetic.
// ---------------------------------------------------------------------------

pub unsafe fn OutputDebugString(_string: *mut c_char) {}

impl IPXInterfaceClass {
    /// The shipped constructor: the flattened base fields, then the three
    /// address arrays at their broadcast defaults.
    pub unsafe fn construct(this: *mut Self) {
        (*this).InBuffers = <PacketList>::default();
        (*this).OutBuffers = <PacketList>::default();
        (*this).WinsockInitialised = false;
        (*this).Socket = 0xFFFF_FFFFu32;
        (*this).BroadcastNet = [0xffu8; 4];
        (*this).BroadcastNode = [0xffu8; 6];
        (*this).MyNode = [0xffu8; 6];
    }

    /// `WinsockInterfaceClass::Init` (`WSPROTO.CPP:289`): discard the queues,
    /// start Winsock, then require its major/minor to match.
    pub unsafe fn Init(this: *mut Self) -> bool {
        if (*this).WinsockInitialised {
            return true;
        }
        (*this).Socket = 0xFFFF_FFFFu32;
        while PacketList::Count(&raw const (*this).InBuffers) != 0 {
            let packet = *(PacketList::operator_index_5(&raw mut (*this).InBuffers, 0));
            if !packet.is_null() {
                std::mem::drop(Box::from_raw(packet));
            }
            PacketList::Delete(&raw mut (*this).InBuffers, 0);
        }
        while PacketList::Count(&raw const (*this).OutBuffers) != 0 {
            let packet = *(PacketList::operator_index_5(&raw mut (*this).OutBuffers, 0));
            if !packet.is_null() {
                std::mem::drop(Box::from_raw(packet));
            }
            PacketList::Delete(&raw mut (*this).OutBuffers, 0);
        }
        let mut info: [u8; 512] = [0u8; 512];
        let version: u16 = 0x0101;
        let rc = cnc_wspipx_wsa_startup(version, info.as_mut_ptr() as *mut c_void);
        if rc != 0 {
            return false;
        }
        let reported = u16::from_ne_bytes([info[0], info[1]]);
        if (reported & 0x00ff) != (version & 0x00ff) || (reported >> 8) != (version >> 8) {
            return false;
        }
        (*this).WinsockInitialised = true;
        true
    }

    /// `WinsockInterfaceClass::Close_Socket` (`WSPROTO.CPP:158`).
    pub unsafe fn Close_Socket(this: *mut Self) {
        if (*this).Socket != 0xFFFF_FFFFu32 {
            cnc_wspipx_closesocket((*this).Socket);
            (*this).Socket = 0xFFFF_FFFFu32;
        }
    }

    /// `WinsockInterfaceClass::Set_Socket_Options` (`WSPROTO.CPP:561`).
    pub unsafe fn Set_Socket_Options(this: *mut Self) -> bool {
        let mut receive: i32 = 1024 * 128;
        let mut transmit: i32 = 1024 * 128;
        cnc_wspipx_setsockopt(
            (*this).Socket,
            0xFFFF,
            0x1002,
            &mut receive as *mut i32 as *const c_void,
            4,
        );
        cnc_wspipx_setsockopt(
            (*this).Socket,
            0xFFFF,
            0x1001,
            &mut transmit as *mut i32 as *const c_void,
            4,
        );
        true
    }

    /// `WinsockInterfaceClass::Clear_Socket_Error` (`WSPROTO.CPP:531`).
    pub unsafe fn Clear_Socket_Error(_this: *mut Self, socket: u32) {
        let mut error: u32 = 0;
        let mut size: i32 = 4;
        cnc_wspipx_getsockopt(
            socket,
            0xFFFF,
            0x1007,
            &mut error as *mut u32 as *mut c_void,
            &mut size as *mut i32,
        );
        error = 0;
        cnc_wspipx_setsockopt(
            socket,
            0xFFFF,
            0x1007,
            &mut error as *mut u32 as *const c_void,
            size,
        );
    }
}

// --- the harness / unit-test view of the object ---------------------------

impl IPXInterfaceClass {
    pub unsafe fn stub_in_count(this: *mut Self) -> i32 {
        PacketList::Count(&raw const (*this).InBuffers)
    }

    pub unsafe fn stub_out_count(this: *mut Self) -> i32 {
        PacketList::Count(&raw const (*this).OutBuffers)
    }

    pub unsafe fn stub_packet_len(this: *mut Self, incoming: bool, index: i32) -> i32 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index_5(list, index));
        (*packet).BufferLen
    }

    pub unsafe fn stub_packet_byte(this: *mut Self, incoming: bool, index: i32,
                                   offset: i32) -> u8 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index_5(list, index));
        (*packet).Buffer[offset as usize]
    }

    pub unsafe fn stub_packet_address_byte(this: *mut Self, incoming: bool,
                                           index: i32, offset: i32) -> u8 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index_5(list, index));
        (*packet).Address[offset as usize]
    }

    pub unsafe fn stub_packet_broadcast(this: *mut Self, index: i32) -> bool {
        let packet = *(PacketList::operator_index_5(&raw mut (*this).OutBuffers, index));
        (*packet).IsBroadcast
    }

    /// The shipped callers elsewhere in the game (`WSPROTO.CPP`'s `WriteTo`)
    /// are what put an outgoing packet in the queue; this control does the
    /// same shape for the differential harness.
    pub unsafe fn stub_queue_outgoing(this: *mut Self, data: *const u8, len: i32,
                                      netnum: *const u8, nodenum: *const u8,
                                      is_broadcast: i32) {
        let packet = Box::leak(Box::new(<tWinsockBufferType>::default()))
            as *mut tWinsockBufferType;
        (*packet).BufferLen = len.clamp(0, 1024);
        (*packet).IsBroadcast = is_broadcast != 0;
        (*packet).Address = [0u8; 64];
        if !netnum.is_null() {
            std::ptr::copy_nonoverlapping(netnum, (*packet).Address.as_mut_ptr(), 4);
        }
        if !nodenum.is_null() {
            std::ptr::copy_nonoverlapping(nodenum, (*packet).Address.as_mut_ptr().add(4), 6);
        }
        if !data.is_null() && (*packet).BufferLen > 0 {
            std::ptr::copy_nonoverlapping(data, (*packet).Buffer.as_mut_ptr(),
                                          (*packet).BufferLen as usize);
        }
        PacketList::Add(&raw mut (*this).OutBuffers, &packet);
    }

    pub unsafe fn stub_socket(this: *mut Self) -> u32 {
        (*this).Socket
    }

    pub unsafe fn stub_initialised(this: *mut Self) -> bool {
        (*this).WinsockInitialised
    }

    pub unsafe fn stub_ipx_socket_number(this: *mut Self) -> u32 {
        (*this).IPXSocketNumber
    }

    pub unsafe fn stub_broadcast_net_byte(this: *mut Self, offset: i32) -> u8 {
        (*this).BroadcastNet[offset as usize]
    }

    pub unsafe fn stub_broadcast_node_byte(this: *mut Self, offset: i32) -> u8 {
        (*this).BroadcastNode[offset as usize]
    }

    pub unsafe fn stub_my_node_byte(this: *mut Self, offset: i32) -> u8 {
        (*this).MyNode[offset as usize]
    }
}

// --- the shared Win32/IPX stub --------------------------------------------

struct WspipxStubState {
    next_socket: u32,
    socket_count: i32,
    socket_fail: i32,
    socket_fail_at: i32,
    bind_count: i32,
    bind_error: i32,
    bind_fail_at: i32,
    bind_family: [u16; 4],
    bind_netnum: [[u8; 4]; 4],
    bind_nodenum: [[u8; 6]; 4],
    bind_socket: [u16; 4],
    close_count: i32,
    getsockopt_count: i32,
    adapter_error: i32,
    requested_adapter: i32,
    adapter_netnum: [u8; 4],
    adapter_nodenum: [u8; 6],
    broadcast_option: i32,
    ptype: i32,
    filterptype: i32,
    rcvbuf: i32,
    sndbuf: i32,
    error_clears: i32,
    error_sets: i32,
    recv_ready: bool,
    recv_len: i32,
    recv_netnum: [u8; 4],
    recv_nodenum: [u8; 6],
    recv_data: [u8; 1024],
    recv_error: i32,
    send_error: i32,
    sent_count: i32,
    sent_len: i32,
    sent_socket: u16,
    sent_netnum: [u8; 4],
    sent_nodenum: [u8; 6],
    sent_data: [u8; 1024],
    last_error: i32,
}

impl WspipxStubState {
    const fn fresh() -> Self {
        WspipxStubState {
            next_socket: 0x51,
            socket_count: 0,
            socket_fail: 0,
            socket_fail_at: 0,
            bind_count: 0,
            bind_error: 0,
            bind_fail_at: 0,
            bind_family: [0; 4],
            bind_netnum: [[0; 4]; 4],
            bind_nodenum: [[0; 6]; 4],
            bind_socket: [0; 4],
            close_count: 0,
            getsockopt_count: 0,
            adapter_error: 0,
            requested_adapter: 0,
            adapter_netnum: [0x11, 0x22, 0x33, 0x44],
            adapter_nodenum: [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff],
            broadcast_option: 0,
            ptype: 0,
            filterptype: 0,
            rcvbuf: 0,
            sndbuf: 0,
            error_clears: 0,
            error_sets: 0,
            recv_ready: false,
            recv_len: 0,
            recv_netnum: [0; 4],
            recv_nodenum: [0; 6],
            recv_data: [0; 1024],
            recv_error: 0,
            send_error: 0,
            sent_count: 0,
            sent_len: 0,
            sent_socket: 0,
            sent_netnum: [0; 4],
            sent_nodenum: [0; 6],
            sent_data: [0; 1024],
            last_error: 0,
        }
    }
}

static mut WSPIPX_STUB: WspipxStubState = WspipxStubState::fresh();

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_socket(_domain: i32, _type: i32,
                                           _protocol: i32) -> u32 {
    WSPIPX_STUB.socket_count += 1;
    if WSPIPX_STUB.socket_fail != 0
        || (WSPIPX_STUB.socket_fail_at > 0
            && WSPIPX_STUB.socket_count == WSPIPX_STUB.socket_fail_at)
    {
        return 0xFFFF_FFFFu32;
    }
    WSPIPX_STUB.next_socket
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_closesocket(_socket: u32) -> i32 {
    WSPIPX_STUB.close_count += 1;
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_bind(_socket: u32, name: *const c_void,
                                         _namelen: i32) -> i32 {
    let index = (WSPIPX_STUB.bind_count.clamp(0, 3)) as usize;
    if !name.is_null() {
        let base = name as *const u8;
        WSPIPX_STUB.bind_family[index] = *(base as *const u16);
        for offset in 0..4 {
            WSPIPX_STUB.bind_netnum[index][offset] = *base.add(2 + offset);
        }
        for offset in 0..6 {
            WSPIPX_STUB.bind_nodenum[index][offset] = *base.add(6 + offset);
        }
        WSPIPX_STUB.bind_socket[index] = *(base.add(12) as *const u16);
    }
    WSPIPX_STUB.bind_count += 1;
    if WSPIPX_STUB.bind_error != 0
        || (WSPIPX_STUB.bind_fail_at > 0
            && WSPIPX_STUB.bind_count == WSPIPX_STUB.bind_fail_at)
    {
        -1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_setsockopt(
    _socket: u32,
    _level: i32,
    optname: i32,
    optval: *const c_void,
    _optlen: i32,
) -> i32 {
    if !optval.is_null() {
        match optname {
            0x0020 => WSPIPX_STUB.broadcast_option = *(optval as *const i32),
            0x4000 => WSPIPX_STUB.ptype = *(optval as *const i32),
            0x4001 => WSPIPX_STUB.filterptype = *(optval as *const i32),
            0x1002 => WSPIPX_STUB.rcvbuf = *(optval as *const i32),
            0x1001 => WSPIPX_STUB.sndbuf = *(optval as *const i32),
            0x1007 => WSPIPX_STUB.error_sets += 1,
            _ => {}
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_getsockopt(
    _socket: u32,
    _level: i32,
    optname: i32,
    optval: *mut c_void,
    optlen: *mut i32,
) -> i32 {
    if optname == 0x1007 {
        WSPIPX_STUB.error_clears += 1;
        if !optval.is_null() {
            *(optval as *mut i32) = 0;
        }
        if !optlen.is_null() {
            *optlen = 4;
        }
        return 0;
    }
    if optname != 0x4007 {
        return -1;
    }
    WSPIPX_STUB.getsockopt_count += 1;
    if WSPIPX_STUB.adapter_error != 0 {
        WSPIPX_STUB.last_error = WSPIPX_STUB.adapter_error;
        return -1;
    }
    if !optval.is_null() {
        let data = optval as *mut u8;
        let requested_adapter = *(optval as *const i32);
        WSPIPX_STUB.requested_adapter = requested_adapter;
        for offset in 0..4 {
            *data.add(4 + offset) = WSPIPX_STUB.adapter_netnum[offset];
        }
        for offset in 0..6 {
            *data.add(8 + offset) = WSPIPX_STUB.adapter_nodenum[offset];
        }
        *data.add(14) = 0;
        *data.add(15) = 1;
        *(data.add(16) as *mut i32) = 1500;
        *(data.add(20) as *mut u32) = 0;
    }
    if !optlen.is_null() {
        *optlen = 24;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_recvfrom(
    _socket: u32,
    buf: *mut c_char,
    len: i32,
    _flags: i32,
    from: *mut c_void,
    fromlen: *mut i32,
) -> i32 {
    if WSPIPX_STUB.recv_error != 0 {
        WSPIPX_STUB.last_error = WSPIPX_STUB.recv_error;
        return -1;
    }
    if !WSPIPX_STUB.recv_ready {
        return 0;
    }
    let count = WSPIPX_STUB.recv_len.min(len).max(0);
    if !buf.is_null() && count > 0 {
        std::ptr::copy_nonoverlapping(WSPIPX_STUB.recv_data.as_ptr(), buf as *mut u8,
                                      count as usize);
    }
    if !from.is_null() {
        let base = from as *mut u8;
        *(base as *mut u16) = 6;
        for offset in 0..4 {
            *base.add(2 + offset) = WSPIPX_STUB.recv_netnum[offset];
        }
        for offset in 0..6 {
            *base.add(6 + offset) = WSPIPX_STUB.recv_nodenum[offset];
        }
        *(base.add(12) as *mut u16) = 0;
    }
    if !fromlen.is_null() {
        *fromlen = 14;
    }
    count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_sendto(
    _socket: u32,
    buf: *const c_char,
    len: i32,
    _flags: i32,
    to: *const c_void,
    _tolen: i32,
) -> i32 {
    if WSPIPX_STUB.send_error != 0 {
        WSPIPX_STUB.last_error = WSPIPX_STUB.send_error;
        return -1;
    }
    let count = len.clamp(0, 1024);
    if !buf.is_null() && count > 0 {
        std::ptr::copy_nonoverlapping(buf as *const u8, WSPIPX_STUB.sent_data.as_mut_ptr(),
                                      count as usize);
    }
    WSPIPX_STUB.sent_len = count;
    if !to.is_null() {
        let base = to as *const u8;
        for offset in 0..4 {
            WSPIPX_STUB.sent_netnum[offset] = *base.add(2 + offset);
        }
        for offset in 0..6 {
            WSPIPX_STUB.sent_nodenum[offset] = *base.add(6 + offset);
        }
        WSPIPX_STUB.sent_socket = *(base.add(12) as *const u16);
    }
    WSPIPX_STUB.sent_count += 1;
    count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_last_error() -> i32 {
    WSPIPX_STUB.last_error
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_wsa_startup(_version: u16, data: *mut c_void) -> i32 {
    if !data.is_null() {
        *(data as *mut u16) = 0x0101;
        *(data as *mut u16).add(1) = 0x0101;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_wsa_cleanup() -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_htons(value: u16) -> u16 {
    if cfg!(target_endian = "big") { value } else { value.swap_bytes() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_memcmp(a: *const c_void, b: *const c_void,
                                          n: usize) -> i32 {
    let left = a as *const u8;
    let right = b as *const u8;
    for index in 0..n {
        let difference = *left.add(index) as i32 - *right.add(index) as i32;
        if difference != 0 {
            return difference;
        }
    }
    0
}

// --- harness / unit-test controls -----------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_reset() {
    WSPIPX_STUB = WspipxStubState::fresh();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_socket_fail(fail: i32) {
    WSPIPX_STUB.socket_fail = fail;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_socket_fail_at(call: i32) {
    WSPIPX_STUB.socket_fail_at = call;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_bind_error(error: i32) {
    WSPIPX_STUB.bind_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_bind_fail_at(call: i32) {
    WSPIPX_STUB.bind_fail_at = call;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_getsockopt_error(error: i32) {
    WSPIPX_STUB.adapter_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_adapter(netnum: *const u8, nodenum: *const u8) {
    if !netnum.is_null() {
        std::ptr::copy_nonoverlapping(netnum, WSPIPX_STUB.adapter_netnum.as_mut_ptr(), 4);
    }
    if !nodenum.is_null() {
        std::ptr::copy_nonoverlapping(nodenum, WSPIPX_STUB.adapter_nodenum.as_mut_ptr(), 6);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_recv(data: *const u8, len: i32,
                                                  netnum: *const u8, nodenum: *const u8) {
    let count = len.clamp(0, 1024) as usize;
    if !data.is_null() {
        std::ptr::copy_nonoverlapping(data, WSPIPX_STUB.recv_data.as_mut_ptr(), count);
    }
    if !netnum.is_null() {
        std::ptr::copy_nonoverlapping(netnum, WSPIPX_STUB.recv_netnum.as_mut_ptr(), 4);
    }
    if !nodenum.is_null() {
        std::ptr::copy_nonoverlapping(nodenum, WSPIPX_STUB.recv_nodenum.as_mut_ptr(), 6);
    }
    WSPIPX_STUB.recv_len = count as i32;
    WSPIPX_STUB.recv_ready = true;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_clear_recv() {
    WSPIPX_STUB.recv_ready = false;
    WSPIPX_STUB.recv_len = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_recv_error(error: i32) {
    WSPIPX_STUB.recv_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_send_error(error: i32) {
    WSPIPX_STUB.send_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_socket_count() -> i32 {
    WSPIPX_STUB.socket_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_close_count() -> i32 {
    WSPIPX_STUB.close_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_count() -> i32 {
    WSPIPX_STUB.bind_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_family(index: i32) -> u16 {
    WSPIPX_STUB.bind_family[index.clamp(0, 3) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_net_byte(index: i32, offset: i32) -> u8 {
    WSPIPX_STUB.bind_netnum[index.clamp(0, 3) as usize][offset.clamp(0, 3) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_node_byte(index: i32, offset: i32) -> u8 {
    WSPIPX_STUB.bind_nodenum[index.clamp(0, 3) as usize][offset.clamp(0, 5) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_socket(index: i32) -> u16 {
    WSPIPX_STUB.bind_socket[index.clamp(0, 3) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_getsockopt_count() -> i32 {
    WSPIPX_STUB.getsockopt_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_requested_adapter() -> i32 {
    WSPIPX_STUB.requested_adapter
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_broadcast_option() -> i32 {
    WSPIPX_STUB.broadcast_option
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_ptype() -> i32 {
    WSPIPX_STUB.ptype
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_filterptype() -> i32 {
    WSPIPX_STUB.filterptype
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_rcvbuf() -> i32 {
    WSPIPX_STUB.rcvbuf
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sndbuf() -> i32 {
    WSPIPX_STUB.sndbuf
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_error_clears() -> i32 {
    WSPIPX_STUB.error_clears
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_error_sets() -> i32 {
    WSPIPX_STUB.error_sets
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_count() -> i32 {
    WSPIPX_STUB.sent_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_len() -> i32 {
    WSPIPX_STUB.sent_len
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_byte(index: i32) -> u8 {
    WSPIPX_STUB.sent_data[index.clamp(0, 1023) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_net_byte(offset: i32) -> u8 {
    WSPIPX_STUB.sent_netnum[offset.clamp(0, 3) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_node_byte(offset: i32) -> u8 {
    WSPIPX_STUB.sent_nodenum[offset.clamp(0, 5) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_socket() -> u16 {
    WSPIPX_STUB.sent_socket
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_last_error() -> i32 {
    WSPIPX_STUB.last_error
}
