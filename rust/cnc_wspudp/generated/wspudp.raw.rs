extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub struct in_addr {
    pub s_addr: u32,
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
pub struct sockaddr {
    pub sa_family: u16,
    pub sa_data: [libc::c_char; 14],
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
pub struct sockaddr_in {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: in_addr,
    pub sin_zero: [libc::c_char; 8],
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
pub struct hostent {
    pub h_name: *mut libc::c_char,
    pub h_aliases: *mut *mut libc::c_char,
    pub h_addrtype: i16,
    pub h_length: i16,
    pub h_addr_list: *mut *mut libc::c_char,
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
pub struct linger {
    pub l_onoff: u16,
    pub l_linger: u16,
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
pub struct AddressList {
    Items: [*mut u8; 64],
    ActiveCount: i32,
}
impl AddressList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Add(this: *mut Self, object: *const *mut u8) -> i32 {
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
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut *mut u8 {
        return &mut (*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for AddressList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for AddressList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AddressList = <AddressList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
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
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut *mut tWinsockBufferType {
        return &mut (*this).Items[(index) as usize];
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
pub struct KeyboardClass {}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct UDPInterfaceClass {
    BroadcastAddresses: AddressList,
    LocalAddresses: AddressList,
    InBuffers: PacketList,
    OutBuffers: PacketList,
    WinsockInitialised: bool,
    Socket: u32,
    ReceiveBuffer: [u8; 1024],
}
impl UDPInterfaceClass {
    pub unsafe fn Get_Protocol(this: *mut Self) -> tProtocolEnum {
        return tProtocolEnum_PROTOCOL_UDP;
    }
    pub unsafe fn Protocol_Event_Message(this: *mut Self) -> i32 {
        return ((1024) + (116));
    }
}
impl DefaultConstructibleUnsafe for UDPInterfaceClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).BroadcastAddresses);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).LocalAddresses);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).InBuffers);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).OutBuffers);
        (&raw mut (*this).WinsockInitialised).write(false);
        (&raw mut (*this).Socket).write((4294967295_u32 as u32));
        (&raw mut (*this).ReceiveBuffer).write([0_u8; 1024]);
    }
}
impl DestructibleUnsafe for UDPInterfaceClass {
    unsafe fn destroy(this: *mut Self) {
        'loop_: while ((unsafe { AddressList::Count(&raw const (*this).BroadcastAddresses) }) != 0)
        {
            {
                let __p = (*(unsafe {
                    AddressList::operator_index(&raw mut (*this).BroadcastAddresses, 0)
                }));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (unsafe { AddressList::Delete(&raw mut (*this).BroadcastAddresses, 0) });
        }
        'loop_: while ((unsafe { AddressList::Count(&raw const (*this).LocalAddresses) }) != 0) {
            {
                let __p =
                    (*(unsafe { AddressList::operator_index(&raw mut (*this).LocalAddresses, 0) }));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (unsafe { AddressList::Delete(&raw mut (*this).LocalAddresses, 0) });
        }
        (unsafe { UDPInterfaceClass::Close(this) });
    }
}
impl UDPInterfaceClass {
    pub unsafe fn Set_Broadcast_Address(this: *mut Self, mut address: *mut ::libc::c_void) {
        let mut ip_addr: *mut libc::c_char = (address as *mut libc::c_char);
        ();
        let mut baddr: *mut u8 =
            Box::leak((0..4_usize).map(|_| 0_u8).collect::<Box<[u8]>>()).as_mut_ptr();
        (unsafe {
            let _a: *mut u8 = (&mut (*baddr.offset((0) as isize)) as *mut u8);
            let _b: *mut u8 = (&mut (*baddr.offset((1) as isize)) as *mut u8);
            let _c: *mut u8 = (&mut (*baddr.offset((2) as isize)) as *mut u8);
            let _d: *mut u8 = (&mut (*baddr.offset((3) as isize)) as *mut u8);
            cnc_wspudp_scan_ip_3(
                (ip_addr).cast_const(),
                c"%hhu.%hhu.%hhu.%hhu".as_ptr(),
                _a,
                _b,
                _c,
                _d,
            )
        });
        (unsafe { AddressList::Add(&raw mut (*this).BroadcastAddresses, &baddr) });
    }
}
impl UDPInterfaceClass {
    pub unsafe fn Open_Socket(this: *mut Self, mut _a0: u32) -> bool {
        let mut ling: linger = <linger>::default();
        let mut addr: sockaddr_in = <sockaddr_in>::default();
        if !((*this).WinsockInitialised) {
            if !(unsafe { UDPInterfaceClass::Init(this) }) {
                return (false);
            };
        }
        (*this).Socket = (unsafe { cnc_wspudp_socket_4(2, libc::SOCK_DGRAM, 0) });
        if (((*this).Socket) == (4294967295_u32 as u32)) {
            return (false);
        }
        addr.sin_family = 2_u16;
        addr.sin_port = ((unsafe {
            cnc_wspudp_htons_5(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodPortNumber_2))
                    as u16),
            )
        }) as u16);
        addr.sin_addr.s_addr = (unsafe { cnc_wspudp_htonl_6(0_u32) });
        if ((unsafe {
            let _name: *const ::libc::c_void =
                (((&mut addr as *mut sockaddr_in) as *mut sockaddr) as *const ::libc::c_void);
            let _namelen: i32 = (::std::mem::size_of::<sockaddr_in>() as i32);
            cnc_wspudp_bind_7((*this).Socket, _name, _namelen)
        }) == (-1_i32))
        {
            (unsafe { UDPInterfaceClass::Close_Socket(this) });
            return (false);
        }
        let mut hostname: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        (unsafe { cnc_wspudp_gethostname_8(hostname.as_mut_ptr(), 128) });
        (unsafe { WWDebugString_9(hostname.as_mut_ptr()) });
        let mut host_info: *mut hostent =
            (unsafe { cnc_wspudp_gethostbyname_10((hostname.as_mut_ptr()).cast_const()) });
        'loop_: while ((unsafe { AddressList::Count(&raw const (*this).LocalAddresses) }) != 0) {
            {
                let __p =
                    (*(unsafe { AddressList::operator_index(&raw mut (*this).LocalAddresses, 0) }));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (unsafe { AddressList::Delete(&raw mut (*this).LocalAddresses, 0) });
        }
        let mut addresses: *mut *mut u32 = (((*host_info).h_addr_list) as *mut *mut u32);
        'loop_: while true {
            if !(!(*addresses).is_null()) {
                break;
            }
            let mut address: u32 = (*(*addresses.postfix_inc()));
            let mut temp: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_11(
                    temp.as_mut_ptr(),
                    c"RA95: Found local address: %d.%d.%d.%d\n".as_ptr(),
                    Box::new([
                        ((address) & (255_u32)).into(),
                        (((address) & (65280_u32)) >> (8)).into(),
                        (((address) & (16711680_u32)) >> (16)).into(),
                        (((address) & (4278190080_u32)) >> (24)).into(),
                    ]),
                )
            });
            (unsafe { OutputDebugString_12(temp.as_mut_ptr()) });
            let mut a: *mut u8 =
                Box::leak((0..4_usize).map(|_| 0_u8).collect::<Box<[u8]>>()).as_mut_ptr();
            (*(a as *mut u32)) = address;
            (unsafe { AddressList::Add(&raw mut (*this).LocalAddresses, &a) });
        }
        ling.l_onoff = 0_u16;
        ling.l_linger = 0_u16;
        (unsafe {
            let _optval: *const ::libc::c_void =
                (((&mut ling as *mut linger) as *mut libc::c_char) as *const ::libc::c_void);
            let _optlen: i32 = (::std::mem::size_of::<linger>() as i32);
            cnc_wspudp_setsockopt_13((*this).Socket, libc::SOL_SOCKET, 128, _optval, _optlen)
        });
        (unsafe { UDPInterfaceClass::Set_Socket_Options(this) });
        return (true);
    }
}
impl UDPInterfaceClass {
    pub unsafe fn Broadcast(this: *mut Self, mut buffer: *mut ::libc::c_void, mut buffer_len: i32) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { AddressList::Count(&raw const (*this).BroadcastAddresses) }))
            {
                'for_body: {
                    let mut packet: *mut tWinsockBufferType =
                        (Box::leak(Box::new(<tWinsockBufferType>::default()))
                            as *mut tWinsockBufferType);
                    {
                        let mut __tmp_0 =
                            { ((*packet).Buffer.as_mut_ptr() as *mut ::libc::c_void) };
                        let mut __tmp_1 = { (buffer).cast_const() };
                        let mut __tmp_2 = { (buffer_len as usize) };
                        if __tmp_2 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                        }
                        __tmp_0
                    };
                    (*packet).BufferLen = buffer_len;
                    (*packet).IsBroadcast = true;
                    {
                        let mut __tmp_3 =
                            { ((*packet).Address.as_mut_ptr() as *mut ::libc::c_void) };
                        let byte_0 = __tmp_3 as *mut u8;
                        for offset in 0..::std::mem::size_of::<[u8; 64]>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_3
                    };
                    {
                        let mut __tmp_4 = {
                            ((*packet).Address.as_mut_ptr().offset((4) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_5 = {
                            ((*(unsafe {
                                AddressList::operator_index(&raw mut (*this).BroadcastAddresses, i)
                            })) as *const ::libc::c_void)
                        };
                        if 4_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, 4_usize)
                        }
                        __tmp_4
                    };
                    (unsafe { PacketList::Add(&raw mut (*this).OutBuffers, &packet) });
                    (unsafe {
                        SendMessage_14(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
                            ((unsafe { UDPInterfaceClass::Protocol_Event_Message(this) }) as u32),
                            0_u32,
                            (2 as i32),
                        )
                    });
                    (unsafe {
                        KeyboardClass::Check(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_0,
                            ))),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl UDPInterfaceClass {
    pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut ::libc::c_void,
        mut message: u32,
        mut _a2: u32,
        mut lParam: i32,
    ) -> i32 {
        let mut addr: sockaddr_in = <sockaddr_in>::default();
        let mut rc: i32 = 0_i32;
        let mut addr_len: i32 = 0_i32;
        let mut packet: *mut tWinsockBufferType = std::ptr::null_mut();
        if ((message) != (((1024) + (116)) as u32)) {
            return (1);
        }
        'switch: {
            match { (((((lParam) as u32) & (65535_u32)) as u16) as i32) } {
                __v if __v == 1 => {
                    rc = ((((((lParam) as u32) >> (16)) & (65535_u32)) as u16) as i32);
                    if ((rc) != (0)) {
                        (unsafe {
                            let _cnc_wspudp_socket: u32 = (*this).Socket;
                            UDPInterfaceClass::Clear_Socket_Error(this, _cnc_wspudp_socket)
                        });
                        return (0);
                    }
                    addr_len = (::std::mem::size_of::<sockaddr_in>() as i32);
                    rc = (unsafe {
                        let _socket: u32 = (*this).Socket;
                        let _buf: *mut libc::c_char =
                            ((*this).ReceiveBuffer.as_mut_ptr() as *mut libc::c_char);
                        let _len: i32 = (::std::mem::size_of::<[u8; 1024]>() as i32);
                        cnc_wspudp_recvfrom_15(
                            _socket,
                            _buf,
                            _len,
                            0,
                            (((&mut addr as *mut sockaddr_in) as *mut sockaddr)
                                as *mut ::libc::c_void),
                            (&mut addr_len as *mut i32),
                        )
                    });
                    if ((rc) == (-1_i32)) {
                        (unsafe {
                            let _cnc_wspudp_socket: u32 = (*this).Socket;
                            UDPInterfaceClass::Clear_Socket_Error(this, _cnc_wspudp_socket)
                        });
                        return (0);
                    }
                    if (rc != 0) {
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i)
                                < (unsafe {
                                    AddressList::Count(&raw const (*this).LocalAddresses)
                                }))
                            {
                                'for_body: {
                                    if !((unsafe {
                                        cnc_wspudp_memcmp_16(
                                            ((*(unsafe {
                                                AddressList::operator_index(
                                                    &raw mut (*this).LocalAddresses,
                                                    i,
                                                )
                                            }))
                                                as *const ::libc::c_void),
                                            ((&mut addr.sin_addr.s_addr as *mut u32)
                                                as *const ::libc::c_void),
                                            4_usize,
                                        )
                                    }) != 0)
                                    {
                                        return (0);
                                    }
                                }
                                i.postfix_inc();
                            }
                        }
                        packet = (Box::leak(Box::new(<tWinsockBufferType>::default()))
                            as *mut tWinsockBufferType);
                        (*packet).BufferLen = rc;
                        {
                            let mut __tmp_6 =
                                { ((*packet).Buffer.as_mut_ptr() as *mut ::libc::c_void) };
                            let mut __tmp_7 =
                                { ((*this).ReceiveBuffer.as_mut_ptr() as *const ::libc::c_void) };
                            let mut __tmp_8 = { (rc as usize) };
                            if __tmp_8 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, __tmp_8)
                            }
                            __tmp_6
                        };
                        {
                            let mut __tmp_9 =
                                { ((*packet).Address.as_mut_ptr() as *mut ::libc::c_void) };
                            let byte_0 = __tmp_9 as *mut u8;
                            for offset in 0..::std::mem::size_of::<[u8; 64]>() {
                                *byte_0.offset(offset as isize) = 0 as u8;
                            }
                            __tmp_9
                        };
                        {
                            let mut __tmp_10 = {
                                ((*packet).Address.as_mut_ptr().offset((4) as isize)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_11 = {
                                ((&mut addr.sin_addr.s_addr as *mut u32) as *const ::libc::c_void)
                            };
                            if 4_usize != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, 4_usize)
                            }
                            __tmp_10
                        };
                        (unsafe { PacketList::Add(&raw mut (*this).InBuffers, &packet) });
                    }
                    return (0);
                }
                __v if __v == 2 => {
                    rc = ((((((lParam) as u32) >> (16)) & (65535_u32)) as u16) as i32);
                    if ((rc) != (0)) {
                        (unsafe {
                            let _cnc_wspudp_socket: u32 = (*this).Socket;
                            UDPInterfaceClass::Clear_Socket_Error(this, _cnc_wspudp_socket)
                        });
                        return (0);
                    }
                    if ((unsafe { PacketList::Count(&raw const (*this).OutBuffers) }) == (0)) {
                        return (0);
                    }
                    let mut packetnum: i32 = 0;
                    packet = (*(unsafe {
                        PacketList::operator_index(&raw mut (*this).OutBuffers, packetnum)
                    }));
                    addr.sin_family = 2_u16;
                    addr.sin_port = ((unsafe {
                        cnc_wspudp_htons_5(
                            ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlanetWestwoodPortNumber_2,
                            )) as u16),
                        )
                    }) as u16);
                    {
                        let mut __tmp_12 =
                            { ((&mut addr.sin_addr.s_addr as *mut u32) as *mut ::libc::c_void) };
                        let mut __tmp_13 = {
                            ((*packet).Address.as_mut_ptr().offset((4) as isize)
                                as *const ::libc::c_void)
                        };
                        if 4_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, 4_usize)
                        }
                        __tmp_12
                    };
                    rc = (unsafe {
                        let _buf: *const libc::c_char =
                            ((*packet).Buffer.as_mut_ptr() as *const libc::c_char);
                        let _len: i32 = (*packet).BufferLen;
                        let _to: *const ::libc::c_void = (((&mut addr as *mut sockaddr_in)
                            as *mut sockaddr)
                            as *const ::libc::c_void);
                        let _tolen: i32 = (::std::mem::size_of::<sockaddr_in>() as i32);
                        cnc_wspudp_sendto_17((*this).Socket, _buf, _len, 0, _to, _tolen)
                    });
                    if ((rc) == (-1_i32)) {
                        if ((unsafe { cnc_wspudp_last_error_18() }) != (10035)) {
                            (unsafe {
                                let _cnc_wspudp_socket: u32 = (*this).Socket;
                                UDPInterfaceClass::Clear_Socket_Error(this, _cnc_wspudp_socket)
                            });
                            return (0);
                        }
                    }
                    (unsafe { PacketList::Delete(&raw mut (*this).OutBuffers, packetnum) });
                    {
                        let __p = packet;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    return (0);
                }
                _ => {}
            }
        };
        return (0);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
