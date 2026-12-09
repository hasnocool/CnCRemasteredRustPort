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
pub unsafe fn IPX_Open_Socket_1(mut socket: u16) -> i32 {
    return (unsafe { cnc_ipxconn_open_socket_2((socket as i32)) });
}
pub unsafe fn IPX_Close_Socket_3(mut socket: u16) -> i32 {
    (unsafe { cnc_ipxconn_close_socket_4((socket as i32)) });
    return (0);
}
pub unsafe fn IPX_Get_Local_Target_5(
    mut dest_network: *mut u8,
    mut dest_node: *mut u8,
    mut dest_socket: u16,
    mut bridge_address: *mut u8,
) -> i32 {
    return (unsafe {
        cnc_ipxconn_get_local_target_6(dest_network, dest_node, dest_socket, bridge_address)
    });
}
pub unsafe fn IPX_Start_Listening95_7() -> i32 {
    return (unsafe { cnc_ipxconn_start_listening_8() });
}
pub unsafe fn IPX_Shut_Down95_9() {
    (unsafe { cnc_ipxconn_shut_down_10() });
}
pub unsafe fn IPX_Send_Packet95_11(
    mut dest: *mut u8,
    mut buf: *mut u8,
    mut length: i32,
    mut net: *mut u8,
    mut node: *mut u8,
) -> i32 {
    return (unsafe { cnc_ipxconn_send_packet_12(dest, buf, length, net, node) });
}
pub unsafe fn IPX_Broadcast_Packet95_13(mut buf: *mut u8, mut length: i32) -> i32 {
    return (unsafe { cnc_ipxconn_broadcast_packet_14(buf, length) });
}
pub unsafe fn WWDebugString_15(mut message: *const libc::c_char) {
    (unsafe { cnc_ipxconn_debug_string_16(message) });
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
pub struct ConnectionClass {}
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
    }
    pub unsafe fn Init(this: *mut Self) {}
}
impl DestructibleUnsafe for ConnectionClass {
    unsafe fn destroy(this: *mut Self) {}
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
        return (unsafe { cnc_ipxconn_winsock_connected_17() });
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *mut ::libc::c_void, mut length: i32) {
        (unsafe { cnc_ipxconn_winsock_write_18(buffer, length) });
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
        (unsafe { strcpy_33((*this).Name.as_mut_ptr(), (name).cast_const()) });
        if !((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
            )
        }) != 0)
        {
            if (!((unsafe { IPXAddressClass::Is_Broadcast(&raw mut (*this).Address) }) != 0))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Configured_30)) == (1))
            {
                (unsafe {
                    IPXAddressClass::Get_Address(
                        &raw mut (*this).Address,
                        net.as_mut_ptr(),
                        node.as_mut_ptr(),
                    )
                });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionNum_21)) != (0)) {
                    if ((unsafe {
                        IPX_Get_Local_Target_5(
                            net.as_mut_ptr(),
                            node.as_mut_ptr(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_20)),
                            (*this).ImmediateAddress.as_mut_ptr(),
                        )
                    }) != (0))
                    {
                        {
                            let mut __tmp_8 =
                                { ((*this).ImmediateAddress.as_mut_ptr() as *mut ::libc::c_void) };
                            let mut __tmp_9 = { (node.as_mut_ptr() as *const ::libc::c_void) };
                            if 6_usize != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, 6_usize)
                            }
                            __tmp_8
                        };
                    }
                } else {
                    {
                        let mut __tmp_10 =
                            { ((*this).ImmediateAddress.as_mut_ptr() as *mut ::libc::c_void) };
                        let mut __tmp_11 = { (node.as_mut_ptr() as *const ::libc::c_void) };
                        if 6_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, 6_usize)
                        }
                        __tmp_10
                    };
                }
                (*this).Immed_Set = 1;
            } else {
                {
                    let mut __tmp_12 =
                        { ((*this).ImmediateAddress.as_mut_ptr() as *mut ::libc::c_void) };
                    let byte_0 = __tmp_12 as *mut u8;
                    for offset in 0..6_usize {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_12
                };
                (*this).Immed_Set = 0;
            }
        }
    }
}
impl DestructibleUnsafe for IPXConnClass {
    unsafe fn destroy(this: *mut Self) {}
}
static mut Socket_20: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 0_u16 });
static mut ConnectionNum_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut ListenECB_23: std::cell::LazyCell<*mut ECB> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut ListenHeader_24: std::cell::LazyCell<*mut IPXHEADER> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut ListenBuf_25: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut SendECB_26: std::cell::LazyCell<*mut ECB> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut SendHeader_27: std::cell::LazyCell<*mut IPXHEADER> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut SendBuf_28: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
static mut Handler_29: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut Configured_30: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut SocketOpen_31: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut Listening_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut PacketLen_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_20)) = socket;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionNum_21)) = conn_num;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ListenECB_23)) = listen_ecb;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SendECB_26)) = send_ecb;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ListenHeader_24)) = listen_header;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SendHeader_27)) = send_header;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ListenBuf_25)) = listen_buf;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SendBuf_28)) = send_buf;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Handler_29)) = handler_rm_ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketLen_22)) = maxpacketlen;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Configured_30)) = 1;
    }
}
impl IPXConnClass {
    pub unsafe fn Start_Listening() -> i32 {
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
            )
        }) != 0)
        {
            return ((true) as i32);
        }
        if !((unsafe {
            IPXConnClass::Open_Socket((*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_20)))
        }) != 0)
        {
            return ((false) as i32);
        }
        if ((unsafe { IPX_Start_Listening95_7() }) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Listening_32)) = 1;
            return ((true) as i32);
        } else {
            (unsafe {
                IPXConnClass::Close_Socket(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_20)),
                )
            });
            return ((false) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXConnClass {
    pub unsafe fn Stop_Listening() -> i32 {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Listening_32)) == (0)) {
            return (0);
        }
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
            )
        }) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Listening_32)) = 0;
            return ((true) as i32);
        } else {
            (unsafe { IPX_Shut_Down95_9() });
            (unsafe {
                IPXConnClass::Close_Socket(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_20)),
                )
            });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Listening_32)) = 0;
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
            )
        }) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_31)) = 1;
            return ((true) as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_31)) = 0;
        rc = (unsafe { IPX_Open_Socket_1(socket) });
        if (rc != 0) {
            if ((rc) == (255)) {
                (unsafe {
                    WWDebugString_15(c"Error -- Specified socket is already open".as_ptr())
                });
                (unsafe { IPX_Close_Socket_3(socket) });
                rc = (unsafe { IPX_Open_Socket_1(socket) });
            }
            if (rc != 0) {
                return (0);
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_31)) = 1;
        return (1);
    }
}
impl IPXConnClass {
    unsafe fn Close_Socket(mut socket: u16) {
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
            )
        }) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_31)) = 0;
            return;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_31)) == (1)) {
            (unsafe { IPX_Close_Socket_3(socket) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SocketOpen_31)) = 0;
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
            )
        }) != 0)
        {
            (unsafe {
                TcpipManagerClass::Write(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
                    (buf as *mut ::libc::c_void),
                    buflen,
                )
            });
            return ((true) as i32);
        }
        if !(immed).is_null() {
            {
                let mut __tmp_13 = { (send_address.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_14 = { (immed as *const ::libc::c_void) };
                if 6_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, 6_usize)
                }
                __tmp_13
            };
            {
                let mut __tmp_15 = { (node.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_16 = { (immed as *const ::libc::c_void) };
                if 6_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_16, __tmp_15, 6_usize)
                }
                __tmp_15
            };
            {
                let mut __tmp_17 = { (net.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_17 as *mut u8;
                for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_17
            };
        } else {
            (unsafe {
                IPXAddressClass::Get_Address(
                    &raw mut (*address),
                    net.as_mut_ptr(),
                    node.as_mut_ptr(),
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionNum_21)) != (0)) {
                rc = (unsafe {
                    IPX_Get_Local_Target_5(
                        net.as_mut_ptr(),
                        node.as_mut_ptr(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Socket_20)),
                        (&mut send_address[(0) as usize] as *mut u8),
                    )
                });
                if ((rc) != (0)) {
                    return ((false) as i32);
                }
            } else {
                {
                    let mut __tmp_18 = { (send_address.as_mut_ptr() as *mut ::libc::c_void) };
                    let mut __tmp_19 = { (node.as_mut_ptr() as *const ::libc::c_void) };
                    if 6_usize != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, 6_usize)
                    }
                    __tmp_18
                };
            }
        }
        return (unsafe {
            IPX_Send_Packet95_11(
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
            )
        }) != 0)
        {
            (unsafe {
                TcpipManagerClass::Write(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_19)),
                    (buf as *mut ::libc::c_void),
                    buflen,
                )
            });
            return ((true) as i32);
        } else {
            return (unsafe { IPX_Broadcast_Packet95_13((buf as *mut u8), buflen) });
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Socket_20);
    std::cell::LazyCell::force(&*&raw const ConnectionNum_21);
    std::cell::LazyCell::force(&*&raw const ListenECB_23);
    std::cell::LazyCell::force(&*&raw const ListenHeader_24);
    std::cell::LazyCell::force(&*&raw const ListenBuf_25);
    std::cell::LazyCell::force(&*&raw const SendECB_26);
    std::cell::LazyCell::force(&*&raw const SendHeader_27);
    std::cell::LazyCell::force(&*&raw const SendBuf_28);
    std::cell::LazyCell::force(&*&raw const Handler_29);
    std::cell::LazyCell::force(&*&raw const Configured_30);
    std::cell::LazyCell::force(&*&raw const SocketOpen_31);
    std::cell::LazyCell::force(&*&raw const Listening_32);
    std::cell::LazyCell::force(&*&raw const PacketLen_22);
}
