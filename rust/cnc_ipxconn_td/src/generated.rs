use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone, Default)]
pub struct anon_0 {
    pub Buffer: [u8; 4],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ECB {
    pub Link_Address: *mut c_void,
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
    return (unsafe { crate::cnc_ipxconn_open_socket((socket as i32)) });
}
pub unsafe fn IPX_Close_Socket_3(mut socket: u16) -> i32 {
    (unsafe { crate::cnc_ipxconn_close_socket((socket as i32)) });
    return (0);
}
pub unsafe fn IPX_Get_Local_Target_5(
    mut dest_network: *mut u8,
    mut dest_node: *mut u8,
    mut dest_socket: u16,
    mut bridge_address: *mut u8,
) -> i32 {
    return (unsafe {
        crate::cnc_ipxconn_get_local_target(dest_network, dest_node, dest_socket, bridge_address)
    });
}
pub unsafe fn IPX_Start_Listening95_7() -> i32 {
    return (unsafe { crate::cnc_ipxconn_start_listening() });
}
pub unsafe fn IPX_Shut_Down95_9() {
    (unsafe { crate::cnc_ipxconn_shut_down() });
}
pub unsafe fn IPX_Send_Packet95_11(
    mut dest: *mut u8,
    mut buf: *mut u8,
    mut length: i32,
    mut net: *mut u8,
    mut node: *mut u8,
) -> i32 {
    return (unsafe { crate::cnc_ipxconn_send_packet(dest, buf, length, net, node) });
}
pub unsafe fn IPX_Broadcast_Packet95_13(mut buf: *mut u8, mut length: i32) -> i32 {
    return (unsafe { crate::cnc_ipxconn_broadcast_packet(buf, length) });
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXAddressClass {
    NetworkNumber: [u8; 4],
    NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    /// `IPXADDR.CPP:83-100`: the shipped default constructor builds the
    /// broadcast address. cpp2rust lowers an inline default constructor away,
    /// and this one is not empty -- the derived constructor's
    /// `!Address.Is_Broadcast()` branch reads it. The body is restored here.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).NetworkNumber = [0xff_u8; 4];
        (*this).NodeAddress = [0xff_u8; 6];
    }
    pub unsafe fn Set_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut c_void) };
            let mut __tmp_1 = { (net as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 4_usize)
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut c_void) };
            let mut __tmp_3 = { (node as *const c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 6_usize)
            }
            __tmp_2
        };
    }
    pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_4 = { (net as *mut c_void) };
            let mut __tmp_5 = { ((*this).NetworkNumber.as_mut_ptr() as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, 4_usize)
            }
            __tmp_4
        };
        {
            let mut __tmp_6 = { (node as *mut c_void) };
            let mut __tmp_7 = { ((*this).NodeAddress.as_mut_ptr() as *const c_void) };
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
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct NonSequencedConnClass {}
impl NonSequencedConnClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numrecieve: i32,
        mut maxlen: i32,
        mut magicnum: u16,
        mut retry_delta: u32,
        mut max_retries: u32,
        mut timeout: u32,
    ) {
    }
    pub unsafe fn Init(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TcpipManagerClass {}
impl TcpipManagerClass {
    pub unsafe fn Get_Connected(this: *mut Self) -> i32 {
        return (unsafe { crate::cnc_ipxconn_winsock_connected() });
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *mut c_void, mut length: i32) {
        (unsafe { crate::cnc_ipxconn_winsock_write(buffer, length) });
    }
}
pub type IPXConnClass_IPXConnTag = i32;
pub const IPXConnClass_IPXConnTag_CONN_NAME_MAX: IPXConnClass_IPXConnTag = 40;
pub const IPXConnClass_IPXConnTag_CONNECTION_NONE: IPXConnClass_IPXConnTag = -1;
#[repr(C)]
#[derive(Clone)]
pub struct IPXConnClass {
    pub Address: IPXAddressClass,
    pub ImmediateAddress: [u8; 6],
    pub Immed_Set: i32,
    pub ID: i32,
    pub Name: [c_char; 40],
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
        mut name: *mut c_char,
    ) {
        
        IPXAddressClass::construct_0(&raw mut (*this).Address);
        (&raw mut (*this).ImmediateAddress).write(<[u8; 6]>::default());
        (&raw mut (*this).Immed_Set).write(0_i32);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).Name).write([(0 as c_char); 40]);
        let mut net: [u8; 4] = <[u8; 4]>::default();
        let mut node: [u8; 6] = <[u8; 6]>::default();
        if !(address).is_null() {
            (*this).Address = (*address);
        }
        (*this).ID = id;
        (unsafe { cnc_strcpy((*this).Name.as_mut_ptr(), (name).cast_const()) });
        if !((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut WINSOCK,
            )
        }) != 0)
        {
            if (!((unsafe { IPXAddressClass::Is_Broadcast(&raw mut (*this).Address) }) != 0))
                && ((*Configured_28_get_mut()) == (1))
            {
                (unsafe {
                    IPXAddressClass::Get_Address(
                        &raw mut (*this).Address,
                        net.as_mut_ptr(),
                        node.as_mut_ptr(),
                    )
                });
                if ((*ConnectionNum_19_get_mut()) != (0)) {
                    if ((unsafe {
                        IPX_Get_Local_Target_5(
                            net.as_mut_ptr(),
                            node.as_mut_ptr(),
                            (*Socket_18_get_mut()),
                            (*this).ImmediateAddress.as_mut_ptr(),
                        )
                    }) != (0))
                    {
                        {
                            let mut __tmp_8 =
                                { ((*this).ImmediateAddress.as_mut_ptr() as *mut c_void) };
                            let mut __tmp_9 = { (node.as_mut_ptr() as *const c_void) };
                            if 6_usize != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, 6_usize)
                            }
                            __tmp_8
                        };
                    }
                } else {
                    {
                        let mut __tmp_10 =
                            { ((*this).ImmediateAddress.as_mut_ptr() as *mut c_void) };
                        let mut __tmp_11 = { (node.as_mut_ptr() as *const c_void) };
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
                        { ((*this).ImmediateAddress.as_mut_ptr() as *mut c_void) };
                    let mut byte_0 = __tmp_12 as *mut u8;
                    for offset in 0..6_usize {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_12
                };
                (*this).Immed_Set = 0;
            }
        }
    }
pub unsafe fn Init(this: *mut Self) {
        (unsafe { NonSequencedConnClass::Init(this as *mut NonSequencedConnClass) });
    }
pub unsafe fn Configure(
        mut socket: u16,
        mut conn_num: i32,
        mut listen_ecb: *mut ECB,
        mut send_ecb: *mut ECB,
        mut listen_header: *mut IPXHEADER,
        mut send_header: *mut IPXHEADER,
        mut listen_buf: *mut c_char,
        mut send_buf: *mut c_char,
        mut handler_rm_ptr: i32,
        mut maxpacketlen: i32,
    ) {
        (*Socket_18_get_mut()) = socket;
        (*ConnectionNum_19_get_mut()) = conn_num;
        (*ListenECB_21_get_mut()) = listen_ecb;
        (*SendECB_24_get_mut()) = send_ecb;
        (*ListenHeader_22_get_mut()) = listen_header;
        (*SendHeader_25_get_mut()) = send_header;
        (*ListenBuf_23_get_mut()) = listen_buf;
        (*SendBuf_26_get_mut()) = send_buf;
        (*Handler_27_get_mut()) = handler_rm_ptr;
        (*PacketLen_20_get_mut()) = maxpacketlen;
        (*Configured_28_get_mut()) = 1;
    }
pub unsafe fn Start_Listening() -> bool {
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut WINSOCK,
            )
        }) != 0)
        {
            return (true);
        }
        if !((unsafe {
            IPXConnClass::Open_Socket((*Socket_18_get_mut()))
        }) != 0)
        {
            return (false);
        }
        if ((unsafe { IPX_Start_Listening95_7() }) != 0) {
            (*Listening_30_get_mut()) = 1;
            return true;
        } else {
            return false;
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Stop_Listening() -> bool {
        if ((*Listening_30_get_mut()) == (0)) {
            return (false);
        }
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut WINSOCK,
            )
        }) != 0)
        {
            (*Listening_30_get_mut()) = 0;
            return (true);
        } else {
            (unsafe { IPX_Shut_Down95_9() });
            (unsafe {
                IPXConnClass::Close_Socket(
                    (*Socket_18_get_mut()),
                )
            });
        }
        (*Listening_30_get_mut()) = 0;
        return (true);
    }
pub unsafe fn Send(this: *mut Self, mut buf: *mut c_char, mut buflen: i32) -> i32 {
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
unsafe fn Open_Socket(mut socket: u16) -> i32 {
        let mut rc: i32 = 0_i32;
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut WINSOCK,
            )
        }) != 0)
        {
            (*SocketOpen_29_get_mut()) = 1;
            return ((true) as i32);
        }
        (*SocketOpen_29_get_mut()) = 0;
        rc = (unsafe { IPX_Open_Socket_1(socket) });
        if (rc != 0) {
            if ((rc) == (255)) {
                (unsafe { IPX_Close_Socket_3(socket) });
                rc = (unsafe { IPX_Open_Socket_1(socket) });
                if (rc != 0) {
                    return ((false) as i32);
                }
            }
        }
        (*SocketOpen_29_get_mut()) = 1;
        return ((true) as i32);
    }
unsafe fn Close_Socket(mut socket: u16) {
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut WINSOCK,
            )
        }) != 0)
        {
            (*SocketOpen_29_get_mut()) = 0;
            return;
        }
        if ((*SocketOpen_29_get_mut()) == (1)) {
            (unsafe { IPX_Close_Socket_3(socket) });
        }
        (*SocketOpen_29_get_mut()) = 0;
    }
unsafe fn Send_To(
        mut buf: *mut c_char,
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
                &raw mut WINSOCK,
            )
        }) != 0)
        {
            (unsafe {
                TcpipManagerClass::Write(
                    &raw mut WINSOCK,
                    (buf as *mut c_void),
                    buflen,
                )
            });
            return ((true) as i32);
        }
        if !(immed).is_null() {
            {
                let mut __tmp_13 = { (send_address.as_mut_ptr() as *mut c_void) };
                let mut __tmp_14 = { (immed as *const c_void) };
                if 6_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, 6_usize)
                }
                __tmp_13
            };
            (unsafe {
                IPXAddressClass::Get_Address(
                    &raw mut (*address),
                    net.as_mut_ptr(),
                    node.as_mut_ptr(),
                )
            });
        } else {
            (unsafe {
                IPXAddressClass::Get_Address(
                    &raw mut (*address),
                    net.as_mut_ptr(),
                    node.as_mut_ptr(),
                )
            });
            if ((*ConnectionNum_19_get_mut()) != (0)) {
                rc = (unsafe {
                    IPX_Get_Local_Target_5(
                        net.as_mut_ptr(),
                        node.as_mut_ptr(),
                        (*Socket_18_get_mut()),
                        (&mut send_address[(0) as usize] as *mut u8),
                    )
                });
                if ((rc) != (0)) {
                    return ((false) as i32);
                }
            } else {
                {
                    let mut __tmp_15 = { (send_address.as_mut_ptr() as *mut c_void) };
                    let mut __tmp_16 = { (node.as_mut_ptr() as *const c_void) };
                    if 6_usize != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_16, __tmp_15, 6_usize)
                    }
                    __tmp_15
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
pub unsafe fn Broadcast(mut buf: *mut c_char, mut buflen: i32) -> i32 {
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut WINSOCK,
            )
        }) != 0)
        {
            (unsafe {
                TcpipManagerClass::Write(
                    &raw mut WINSOCK,
                    (buf as *mut c_void),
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Socket_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Socket_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Socket_18_SyncCell<T> {}
unsafe impl<T> Send for Socket_18_SyncCell<T> {}

unsafe fn __static_init_Socket_18() -> Socket_18_SyncCell<u16> {
    Socket_18_SyncCell(unsafe {  0_u16 
    })
}

/// The static, initialised exactly once.
pub static Socket_18: std::sync::OnceLock<Socket_18_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Socket_18_get() -> &'static u16 {
    &Socket_18.get_or_init(|| unsafe { __static_init_Socket_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Socket_18_get_mut() -> &'static mut u16 {
    let cell = Socket_18.get_or_init(|| unsafe { __static_init_Socket_18() });
    &mut (*(cell as *const Socket_18_SyncCell<u16> as *mut Socket_18_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ConnectionNum_19_SyncCell<T>(T);
impl<T> std::ops::Deref for ConnectionNum_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ConnectionNum_19_SyncCell<T> {}
unsafe impl<T> Send for ConnectionNum_19_SyncCell<T> {}

unsafe fn __static_init_ConnectionNum_19() -> ConnectionNum_19_SyncCell<i32> {
    ConnectionNum_19_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ConnectionNum_19: std::sync::OnceLock<ConnectionNum_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ConnectionNum_19_get() -> &'static i32 {
    &ConnectionNum_19.get_or_init(|| unsafe { __static_init_ConnectionNum_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ConnectionNum_19_get_mut() -> &'static mut i32 {
    let cell = ConnectionNum_19.get_or_init(|| unsafe { __static_init_ConnectionNum_19() });
    &mut (*(cell as *const ConnectionNum_19_SyncCell<i32> as *mut ConnectionNum_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListenECB_21_SyncCell<T>(T);
impl<T> std::ops::Deref for ListenECB_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListenECB_21_SyncCell<T> {}
unsafe impl<T> Send for ListenECB_21_SyncCell<T> {}

unsafe fn __static_init_ListenECB_21() -> ListenECB_21_SyncCell<*mut ECB> {
    ListenECB_21_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ListenECB_21: std::sync::OnceLock<ListenECB_21_SyncCell<*mut ECB>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListenECB_21_get() -> &'static *mut ECB {
    &ListenECB_21.get_or_init(|| unsafe { __static_init_ListenECB_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListenECB_21_get_mut() -> &'static mut *mut ECB {
    let cell = ListenECB_21.get_or_init(|| unsafe { __static_init_ListenECB_21() });
    &mut (*(cell as *const ListenECB_21_SyncCell<*mut ECB> as *mut ListenECB_21_SyncCell<*mut ECB>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListenHeader_22_SyncCell<T>(T);
impl<T> std::ops::Deref for ListenHeader_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListenHeader_22_SyncCell<T> {}
unsafe impl<T> Send for ListenHeader_22_SyncCell<T> {}

unsafe fn __static_init_ListenHeader_22() -> ListenHeader_22_SyncCell<*mut IPXHEADER> {
    ListenHeader_22_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ListenHeader_22: std::sync::OnceLock<ListenHeader_22_SyncCell<*mut IPXHEADER>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListenHeader_22_get() -> &'static *mut IPXHEADER {
    &ListenHeader_22.get_or_init(|| unsafe { __static_init_ListenHeader_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListenHeader_22_get_mut() -> &'static mut *mut IPXHEADER {
    let cell = ListenHeader_22.get_or_init(|| unsafe { __static_init_ListenHeader_22() });
    &mut (*(cell as *const ListenHeader_22_SyncCell<*mut IPXHEADER> as *mut ListenHeader_22_SyncCell<*mut IPXHEADER>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ListenBuf_23_SyncCell<T>(T);
impl<T> std::ops::Deref for ListenBuf_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ListenBuf_23_SyncCell<T> {}
unsafe impl<T> Send for ListenBuf_23_SyncCell<T> {}

unsafe fn __static_init_ListenBuf_23() -> ListenBuf_23_SyncCell<*mut c_char> {
    ListenBuf_23_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ListenBuf_23: std::sync::OnceLock<ListenBuf_23_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ListenBuf_23_get() -> &'static *mut c_char {
    &ListenBuf_23.get_or_init(|| unsafe { __static_init_ListenBuf_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ListenBuf_23_get_mut() -> &'static mut *mut c_char {
    let cell = ListenBuf_23.get_or_init(|| unsafe { __static_init_ListenBuf_23() });
    &mut (*(cell as *const ListenBuf_23_SyncCell<*mut c_char> as *mut ListenBuf_23_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SendECB_24_SyncCell<T>(T);
impl<T> std::ops::Deref for SendECB_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SendECB_24_SyncCell<T> {}
unsafe impl<T> Send for SendECB_24_SyncCell<T> {}

unsafe fn __static_init_SendECB_24() -> SendECB_24_SyncCell<*mut ECB> {
    SendECB_24_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static SendECB_24: std::sync::OnceLock<SendECB_24_SyncCell<*mut ECB>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SendECB_24_get() -> &'static *mut ECB {
    &SendECB_24.get_or_init(|| unsafe { __static_init_SendECB_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SendECB_24_get_mut() -> &'static mut *mut ECB {
    let cell = SendECB_24.get_or_init(|| unsafe { __static_init_SendECB_24() });
    &mut (*(cell as *const SendECB_24_SyncCell<*mut ECB> as *mut SendECB_24_SyncCell<*mut ECB>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SendHeader_25_SyncCell<T>(T);
impl<T> std::ops::Deref for SendHeader_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SendHeader_25_SyncCell<T> {}
unsafe impl<T> Send for SendHeader_25_SyncCell<T> {}

unsafe fn __static_init_SendHeader_25() -> SendHeader_25_SyncCell<*mut IPXHEADER> {
    SendHeader_25_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static SendHeader_25: std::sync::OnceLock<SendHeader_25_SyncCell<*mut IPXHEADER>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SendHeader_25_get() -> &'static *mut IPXHEADER {
    &SendHeader_25.get_or_init(|| unsafe { __static_init_SendHeader_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SendHeader_25_get_mut() -> &'static mut *mut IPXHEADER {
    let cell = SendHeader_25.get_or_init(|| unsafe { __static_init_SendHeader_25() });
    &mut (*(cell as *const SendHeader_25_SyncCell<*mut IPXHEADER> as *mut SendHeader_25_SyncCell<*mut IPXHEADER>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SendBuf_26_SyncCell<T>(T);
impl<T> std::ops::Deref for SendBuf_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SendBuf_26_SyncCell<T> {}
unsafe impl<T> Send for SendBuf_26_SyncCell<T> {}

unsafe fn __static_init_SendBuf_26() -> SendBuf_26_SyncCell<*mut c_char> {
    SendBuf_26_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static SendBuf_26: std::sync::OnceLock<SendBuf_26_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SendBuf_26_get() -> &'static *mut c_char {
    &SendBuf_26.get_or_init(|| unsafe { __static_init_SendBuf_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SendBuf_26_get_mut() -> &'static mut *mut c_char {
    let cell = SendBuf_26.get_or_init(|| unsafe { __static_init_SendBuf_26() });
    &mut (*(cell as *const SendBuf_26_SyncCell<*mut c_char> as *mut SendBuf_26_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Handler_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Handler_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Handler_27_SyncCell<T> {}
unsafe impl<T> Send for Handler_27_SyncCell<T> {}

unsafe fn __static_init_Handler_27() -> Handler_27_SyncCell<i32> {
    Handler_27_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Handler_27: std::sync::OnceLock<Handler_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Handler_27_get() -> &'static i32 {
    &Handler_27.get_or_init(|| unsafe { __static_init_Handler_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Handler_27_get_mut() -> &'static mut i32 {
    let cell = Handler_27.get_or_init(|| unsafe { __static_init_Handler_27() });
    &mut (*(cell as *const Handler_27_SyncCell<i32> as *mut Handler_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Configured_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Configured_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Configured_28_SyncCell<T> {}
unsafe impl<T> Send for Configured_28_SyncCell<T> {}

unsafe fn __static_init_Configured_28() -> Configured_28_SyncCell<i32> {
    Configured_28_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Configured_28: std::sync::OnceLock<Configured_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Configured_28_get() -> &'static i32 {
    &Configured_28.get_or_init(|| unsafe { __static_init_Configured_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Configured_28_get_mut() -> &'static mut i32 {
    let cell = Configured_28.get_or_init(|| unsafe { __static_init_Configured_28() });
    &mut (*(cell as *const Configured_28_SyncCell<i32> as *mut Configured_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SocketOpen_29_SyncCell<T>(T);
impl<T> std::ops::Deref for SocketOpen_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SocketOpen_29_SyncCell<T> {}
unsafe impl<T> Send for SocketOpen_29_SyncCell<T> {}

unsafe fn __static_init_SocketOpen_29() -> SocketOpen_29_SyncCell<i32> {
    SocketOpen_29_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SocketOpen_29: std::sync::OnceLock<SocketOpen_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SocketOpen_29_get() -> &'static i32 {
    &SocketOpen_29.get_or_init(|| unsafe { __static_init_SocketOpen_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SocketOpen_29_get_mut() -> &'static mut i32 {
    let cell = SocketOpen_29.get_or_init(|| unsafe { __static_init_SocketOpen_29() });
    &mut (*(cell as *const SocketOpen_29_SyncCell<i32> as *mut SocketOpen_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Listening_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Listening_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Listening_30_SyncCell<T> {}
unsafe impl<T> Send for Listening_30_SyncCell<T> {}

unsafe fn __static_init_Listening_30() -> Listening_30_SyncCell<i32> {
    Listening_30_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Listening_30: std::sync::OnceLock<Listening_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Listening_30_get() -> &'static i32 {
    &Listening_30.get_or_init(|| unsafe { __static_init_Listening_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Listening_30_get_mut() -> &'static mut i32 {
    let cell = Listening_30.get_or_init(|| unsafe { __static_init_Listening_30() });
    &mut (*(cell as *const Listening_30_SyncCell<i32> as *mut Listening_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PacketLen_20_SyncCell<T>(T);
impl<T> std::ops::Deref for PacketLen_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PacketLen_20_SyncCell<T> {}
unsafe impl<T> Send for PacketLen_20_SyncCell<T> {}

unsafe fn __static_init_PacketLen_20() -> PacketLen_20_SyncCell<i32> {
    PacketLen_20_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static PacketLen_20: std::sync::OnceLock<PacketLen_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PacketLen_20_get() -> &'static i32 {
    &PacketLen_20.get_or_init(|| unsafe { __static_init_PacketLen_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PacketLen_20_get_mut() -> &'static mut i32 {
    let cell = PacketLen_20.get_or_init(|| unsafe { __static_init_PacketLen_20() });
    &mut (*(cell as *const PacketLen_20_SyncCell<i32> as *mut PacketLen_20_SyncCell<i32>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *Socket_18_get();
    *ConnectionNum_19_get();
    *ListenECB_21_get();
    *ListenHeader_22_get();
    *ListenBuf_23_get();
    *SendECB_24_get();
    *SendHeader_25_get();
    *SendBuf_26_get();
    *Handler_27_get();
    *Configured_28_get();
    *SocketOpen_29_get();
    *Listening_30_get();
    *PacketLen_20_get();
}

/// `TCPIP.H:177`'s global connection manager. The module only calls its two
/// members and the class carries no state, so the translation forms it here;
/// the C++ extraction's `ipxconnstub.cpp` supplies the same empty object.
#[allow(non_upper_case_globals)]
pub static mut WINSOCK: TcpipManagerClass = TcpipManagerClass {};
