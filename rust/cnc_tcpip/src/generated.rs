use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct in_addr {
    pub s_addr: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct sockaddr {
    pub sa_family: u16,
    pub sa_data: [c_char; 14],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct sockaddr_in {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: in_addr,
    pub sin_zero: [c_char; 8],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct hostent {
    pub h_name: *mut c_char,
    pub h_aliases: *mut *mut c_char,
    pub h_addrtype: i16,
    pub h_length: i16,
    pub h_addr: *mut c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LINGER {
    pub l_onoff: u16,
    pub l_linger: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WSAData {
    pub wVersion: u16,
    pub wHighVersion: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_TCPIP_Record {
    pub WsaStartupCalls: i32,
    pub WsaStartupResult: i32,
    pub WsaVersion: u16,
    pub WsacleanupCalls: i32,
    pub CancelCalls: i32,
    pub CancelLast: *mut c_void,
    pub SocketCalls: i32,
    pub SocketFamily: i32,
    pub SocketType: i32,
    pub SocketProtocol: i32,
    pub SocketResult: u32,
    pub BindCalls: i32,
    pub BindResult: i32,
    pub BindPort: u16,
    pub BindAddr: u32,
    pub SetsockoptCalls: i32,
    pub SetsockoptResult: i32,
    pub SetsockoptLevel: i32,
    pub SetsockoptOptname: i32,
    pub SetsockoptValue: i32,
    pub GetsockoptCalls: i32,
    pub GetsockoptResult: i32,
    pub GetsockoptValue: u32,
    pub AcceptCalls: i32,
    pub AcceptResult: u32,
    pub AcceptAddr: u32,
    pub CloseSocketCalls: i32,
    pub CloseSocketLast: [u32; 8],
    pub AsyncSelectCalls: i32,
    pub AsyncSelectResult: i32,
    pub AsyncSelectSocket: u32,
    pub AsyncSelectMsg: u32,
    pub AsyncSelectEvent: i32,
    pub AsyncGetByAddrCalls: i32,
    pub AsyncGetByNameCalls: i32,
    pub AsyncResult: *mut c_void,
    pub AsyncLastLen: i32,
    pub AsyncLastType: i32,
    pub RecvfromCalls: i32,
    pub RecvfromResult: i32,
    pub RecvfromAddr: u32,
    pub RecvFill: [u8; 32],
    pub RecvFillLen: i32,
    pub SendtoCalls: i32,
    pub SendtoResult: i32,
    pub SendtoLen: i32,
    pub SendtoData: [u8; 32],
    pub SendtoPort: u16,
    pub SendtoAddr: u32,
    pub LastErrorCalls: i32,
    pub LastErrorResult: i32,
    pub InetAddrCalls: i32,
    pub InetAddrResult: u32,
    pub KeyboardChecks: i32,
    pub KeyboardResult: i32,
    pub SendMessageCalls: i32,
    pub SendMessageMsg: u32,
    pub SendMessageLParam: i32,
    pub SendMessageResult: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainWindow_1_SyncCell<T>(T);
impl<T> std::ops::Deref for MainWindow_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainWindow_1_SyncCell<T> {}
unsafe impl<T> Send for MainWindow_1_SyncCell<T> {}

unsafe fn __static_init_MainWindow_1() -> MainWindow_1_SyncCell<*mut c_void> {
    MainWindow_1_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static MainWindow_1: std::sync::OnceLock<MainWindow_1_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_1_get() -> &'static *mut c_void {
    &MainWindow_1.get_or_init(|| unsafe { __static_init_MainWindow_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_1_get_mut() -> &'static mut *mut c_void {
    let cell = MainWindow_1.get_or_init(|| unsafe { __static_init_MainWindow_1() });
    &mut (*(cell as *const MainWindow_1_SyncCell<*mut c_void> as *mut MainWindow_1_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct keyboard_instance_2_SyncCell<T>(T);
impl<T> std::ops::Deref for keyboard_instance_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for keyboard_instance_2_SyncCell<T> {}
unsafe impl<T> Send for keyboard_instance_2_SyncCell<T> {}

unsafe fn __static_init_keyboard_instance_2() -> keyboard_instance_2_SyncCell<KeyboardClass> {
    keyboard_instance_2_SyncCell(unsafe {  <KeyboardClass>::default()
    })
}

/// The static, initialised exactly once.
pub static keyboard_instance_2: std::sync::OnceLock<keyboard_instance_2_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn keyboard_instance_2_get() -> &'static KeyboardClass {
    &keyboard_instance_2.get_or_init(|| unsafe { __static_init_keyboard_instance_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn keyboard_instance_2_get_mut() -> &'static mut KeyboardClass {
    let cell = keyboard_instance_2.get_or_init(|| unsafe { __static_init_keyboard_instance_2() });
    &mut (*(cell as *const keyboard_instance_2_SyncCell<KeyboardClass> as *mut keyboard_instance_2_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_0_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_0_SyncCell<T> {}

unsafe fn __static_init_Keyboard_0() -> Keyboard_0_SyncCell<*mut KeyboardClass> {
    Keyboard_0_SyncCell(unsafe {
        (&raw mut (*keyboard_instance_2_get_mut())
            as *mut KeyboardClass)

    })
}

/// The static, initialised exactly once.
pub static Keyboard_0: std::sync::OnceLock<Keyboard_0_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_0_get() -> &'static *mut KeyboardClass {
    &Keyboard_0.get_or_init(|| unsafe { __static_init_Keyboard_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_0_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_0.get_or_init(|| unsafe { __static_init_Keyboard_0() });
    &mut (*(cell as *const Keyboard_0_SyncCell<*mut KeyboardClass> as *mut Keyboard_0_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIPAddress_3_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIPAddress_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIPAddress_3_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIPAddress_3_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIPAddress_3() -> PlanetWestwoodIPAddress_3_SyncCell<[c_char; 40]> {
    PlanetWestwoodIPAddress_3_SyncCell(unsafe {
        std::mem::transmute(*b"206.154.108.87\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0")

    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIPAddress_3: std::sync::OnceLock<PlanetWestwoodIPAddress_3_SyncCell<[c_char; 40]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_3_get() -> &'static [c_char; 40] {
    &PlanetWestwoodIPAddress_3.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIPAddress_3_get_mut() -> &'static mut [c_char; 40] {
    let cell = PlanetWestwoodIPAddress_3.get_or_init(|| unsafe { __static_init_PlanetWestwoodIPAddress_3() });
    &mut (*(cell as *const PlanetWestwoodIPAddress_3_SyncCell<[c_char; 40]> as *mut PlanetWestwoodIPAddress_3_SyncCell<[c_char; 40]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodPortNumber_4_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodPortNumber_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodPortNumber_4_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodPortNumber_4_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodPortNumber_4() -> PlanetWestwoodPortNumber_4_SyncCell<i32> {
    PlanetWestwoodPortNumber_4_SyncCell(unsafe {  1234
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodPortNumber_4: std::sync::OnceLock<PlanetWestwoodPortNumber_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPortNumber_4_get() -> &'static i32 {
    &PlanetWestwoodPortNumber_4.get_or_init(|| unsafe { __static_init_PlanetWestwoodPortNumber_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodPortNumber_4_get_mut() -> &'static mut i32 {
    let cell = PlanetWestwoodPortNumber_4.get_or_init(|| unsafe { __static_init_PlanetWestwoodPortNumber_4() });
    &mut (*(cell as *const PlanetWestwoodPortNumber_4_SyncCell<i32> as *mut PlanetWestwoodPortNumber_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlanetWestwoodIsHost_5_SyncCell<T>(T);
impl<T> std::ops::Deref for PlanetWestwoodIsHost_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlanetWestwoodIsHost_5_SyncCell<T> {}
unsafe impl<T> Send for PlanetWestwoodIsHost_5_SyncCell<T> {}

unsafe fn __static_init_PlanetWestwoodIsHost_5() -> PlanetWestwoodIsHost_5_SyncCell<bool> {
    PlanetWestwoodIsHost_5_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static PlanetWestwoodIsHost_5: std::sync::OnceLock<PlanetWestwoodIsHost_5_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_5_get() -> &'static bool {
    &PlanetWestwoodIsHost_5.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlanetWestwoodIsHost_5_get_mut() -> &'static mut bool {
    let cell = PlanetWestwoodIsHost_5.get_or_init(|| unsafe { __static_init_PlanetWestwoodIsHost_5() });
    &mut (*(cell as *const PlanetWestwoodIsHost_5_SyncCell<bool> as *mut PlanetWestwoodIsHost_5_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_6_SyncCell<T>(T);
impl<T> std::ops::Deref for record_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_6_SyncCell<T> {}
unsafe impl<T> Send for record_6_SyncCell<T> {}

unsafe fn __static_init_record_6() -> record_6_SyncCell<CNC_TCPIP_Record> {
    record_6_SyncCell(unsafe {  <CNC_TCPIP_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static record_6: std::sync::OnceLock<record_6_SyncCell<CNC_TCPIP_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_6_get() -> &'static CNC_TCPIP_Record {
    &record_6.get_or_init(|| unsafe { __static_init_record_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_6_get_mut() -> &'static mut CNC_TCPIP_Record {
    let cell = record_6.get_or_init(|| unsafe { __static_init_record_6() });
    &mut (*(cell as *const record_6_SyncCell<CNC_TCPIP_Record> as *mut record_6_SyncCell<CNC_TCPIP_Record>)).0
}
impl KeyboardClass {
    pub unsafe fn Check(this: *mut Self) -> i32 {
        (*record_6_get_mut())
            .KeyboardChecks
            .postfix_inc();
        return ((*record_6_get_mut()).KeyboardResult);
    }
}
pub unsafe fn WSAStartup_7(mut version: u16, mut data: *mut WSAData) -> i32 {
    (*record_6_get_mut())
        .WsaStartupCalls
        .postfix_inc();
    if !(data).is_null() {
        (*data).wVersion = (*record_6_get_mut()).WsaVersion;
    }
    return ((*record_6_get_mut()).WsaStartupResult);
}
pub unsafe fn WSACleanup_8() -> i32 {
    (*record_6_get_mut())
        .WsacleanupCalls
        .postfix_inc();
    return (0);
}
pub unsafe fn WSACancelAsyncRequest_9(mut request: *mut c_void) -> i32 {
    (*record_6_get_mut())
        .CancelCalls
        .postfix_inc();
    (*record_6_get_mut()).CancelLast = request;
    return (0);
}
pub unsafe fn cnc_tcpip_socket_10(mut family: i32, mut type_: i32, mut protocol: i32) -> u32 {
    (*record_6_get_mut())
        .SocketCalls
        .postfix_inc();
    (*record_6_get_mut()).SocketFamily = family;
    (*record_6_get_mut()).SocketType = type_;
    (*record_6_get_mut()).SocketProtocol = protocol;
    return ((*record_6_get_mut()).SocketResult as u32);
}
pub unsafe fn cnc_tcpip_bind_11(mut sock: u32, mut addr: *mut sockaddr, mut addrlen: i32) -> i32 {
    let mut in_: *mut sockaddr_in = (addr as *mut sockaddr_in);
    (*record_6_get_mut())
        .BindCalls
        .postfix_inc();
    if !(in_).is_null() {
        (*record_6_get_mut()).BindPort = (*in_).sin_port;
        (*record_6_get_mut()).BindAddr =
            (*in_).sin_addr.s_addr;
    }
    return ((*record_6_get_mut()).BindResult);
}
pub unsafe fn cnc_tcpip_setsockopt_12(
    mut sock: u32,
    mut level: i32,
    mut optname: i32,
    mut optval: *const c_char,
    mut optlen: i32,
) -> i32 {
    (*record_6_get_mut())
        .SetsockoptCalls
        .postfix_inc();
    (*record_6_get_mut()).SetsockoptLevel = level;
    (*record_6_get_mut()).SetsockoptOptname = optname;
    (*record_6_get_mut()).SetsockoptValue = 0;
    if (!(optval).is_null()) && ((optlen) >= (4)) {
        {
            let mut __tmp_0 = { (optval as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((&mut (*record_6_get_mut())
                        .SetsockoptValue as *mut i32) as *mut c_void),
                    4_usize,
                )
            }
            ((&mut (*record_6_get_mut()).SetsockoptValue
                as *mut i32) as *mut c_void)
        };
    }
    return ((*record_6_get_mut()).SetsockoptResult);
}
pub unsafe fn cnc_tcpip_getsockopt_13(
    mut sock: u32,
    mut level: i32,
    mut optname: i32,
    mut optval: *mut c_char,
    mut optlen: *mut i32,
) -> i32 {
    (*record_6_get_mut())
        .GetsockoptCalls
        .postfix_inc();
    if ((!(optval).is_null()) && (!(optlen).is_null())) && ((*optlen) >= (4)) {
        {
            let mut __tmp_1 = { (optval as *mut c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*record_6_get_mut())
                        .GetsockoptValue as *mut u32)
                        as *const c_void),
                    __tmp_1,
                    4_usize,
                )
            }
            __tmp_1
        };
    }
    return ((*record_6_get_mut()).GetsockoptResult);
}
pub unsafe fn cnc_tcpip_accept_14(
    mut sock: u32,
    mut addr: *mut sockaddr,
    mut addrlen: *mut i32,
) -> u32 {
    let mut in_: *mut sockaddr_in = (addr as *mut sockaddr_in);
    (*record_6_get_mut())
        .AcceptCalls
        .postfix_inc();
    if !(in_).is_null() {
        (*in_).sin_family = 2_u16;
        (*in_).sin_port = (unsafe { cnc_tcpip_htons_15(4000_u16) });
        (*in_).sin_addr.s_addr =
            (*record_6_get_mut()).AcceptAddr;
    }
    if !(addrlen).is_null() {
        (*addrlen) = (::std::mem::size_of::<sockaddr_in>() as i32);
    }
    return ((*record_6_get_mut()).AcceptResult as u32);
}
pub unsafe fn cnc_tcpip_closesocket_16(mut sock: u32) -> i32 {
    if (((*record_6_get_mut()).CloseSocketCalls) < (8)) {
        (*record_6_get_mut()).CloseSocketLast
            [((*record_6_get_mut()).CloseSocketCalls)
                as usize] = sock;
    }
    (*record_6_get_mut())
        .CloseSocketCalls
        .postfix_inc();
    return (0);
}
pub unsafe fn WSAAsyncGetHostByAddr_17(
    mut window: *mut c_void,
    mut msg: u32,
    mut addr: *const c_char,
    mut len: i32,
    mut type_: i32,
    mut buf: *mut c_char,
    mut buflen: i32,
) -> *mut c_void {
    (*record_6_get_mut())
        .AsyncGetByAddrCalls
        .postfix_inc();
    (*record_6_get_mut()).AsyncLastLen = len;
    (*record_6_get_mut()).AsyncLastType = type_;
    return ((*record_6_get_mut()).AsyncResult
        as *mut c_void);
}
pub unsafe fn WSAAsyncGetHostByName_18(
    mut window: *mut c_void,
    mut msg: u32,
    mut name: *mut c_char,
    mut buf: *mut c_char,
    mut buflen: i32,
) -> *mut c_void {
    (*record_6_get_mut())
        .AsyncGetByNameCalls
        .postfix_inc();
    return ((*record_6_get_mut()).AsyncResult
        as *mut c_void);
}
pub unsafe fn WSAAsyncSelect_19(
    mut sock: u32,
    mut window: *mut c_void,
    mut msg: u32,
    mut event: i32,
) -> i32 {
    (*record_6_get_mut())
        .AsyncSelectCalls
        .postfix_inc();
    (*record_6_get_mut()).AsyncSelectSocket = sock;
    (*record_6_get_mut()).AsyncSelectMsg = msg;
    (*record_6_get_mut()).AsyncSelectEvent = event;
    return ((*record_6_get_mut()).AsyncSelectResult);
}
pub unsafe fn cnc_tcpip_recvfrom_20(
    mut sock: u32,
    mut buf: *mut c_char,
    mut len: i32,
    mut flags: i32,
    mut from: *mut sockaddr,
    mut fromlen: *mut i32,
) -> i32 {
    let mut in_: *mut sockaddr_in = (from as *mut sockaddr_in);
    (*record_6_get_mut())
        .RecvfromCalls
        .postfix_inc();
    if !(in_).is_null() {
        (*in_).sin_family = 2_u16;
        (*in_).sin_addr.s_addr =
            (*record_6_get_mut()).RecvfromAddr;
    }
    if !(fromlen).is_null() {
        (*fromlen) = (::std::mem::size_of::<sockaddr_in>() as i32);
    }
    if (((*record_6_get_mut()).RecvfromResult) > (0))
        && (!(buf).is_null())
    {
        let mut n: i32 = (*record_6_get_mut()).RecvfromResult;
        if ((n) > (len)) {
            n = len;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*buf.offset((i) as isize)) =
                        ((if (((*record_6_get_mut())
                            .RecvFillLen)
                            > (0))
                        {
                            ((*record_6_get_mut()).RecvFill
                                [((i)
                                    % ((*record_6_get_mut())
                                        .RecvFillLen)) as usize]
                                as i32)
                        } else {
                            0
                        }) as c_char);
                }
                i.postfix_inc();
            }
        }
    }
    return ((*record_6_get_mut()).RecvfromResult);
}
pub unsafe fn cnc_tcpip_sendto_21(
    mut sock: u32,
    mut buf: *const c_char,
    mut len: i32,
    mut flags: i32,
    mut to: *mut sockaddr,
    mut tolen: i32,
) -> i32 {
    let mut in_: *mut sockaddr_in = (to as *mut sockaddr_in);
    (*record_6_get_mut())
        .SendtoCalls
        .postfix_inc();
    (*record_6_get_mut()).SendtoLen = len;
    if !(in_).is_null() {
        (*record_6_get_mut()).SendtoPort = (*in_).sin_port;
        (*record_6_get_mut()).SendtoAddr =
            (*in_).sin_addr.s_addr;
    }
    if (!(buf).is_null()) && ((len) > (0)) {
        let mut n: i32 = len;
        if ((n) > (32)) {
            n = 32;
        }
        {
            let mut __tmp_2 = { (buf as *const c_void) };
            let mut __tmp_3 = { (n as usize) };
            if __tmp_3 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_2,
                    ((*record_6_get_mut())
                        .SendtoData
                        .as_mut_ptr() as *mut c_void),
                    __tmp_3,
                )
            }
            ((*record_6_get_mut())
                .SendtoData
                .as_mut_ptr() as *mut c_void)
        };
    }
    return ((*record_6_get_mut()).SendtoResult);
}
pub unsafe fn cnc_tcpip_last_error_22() -> i32 {
    (*record_6_get_mut())
        .LastErrorCalls
        .postfix_inc();
    return ((*record_6_get_mut()).LastErrorResult);
}
pub unsafe fn cnc_tcpip_htons_15(mut value: u16) -> u16 {
    return (((((value as u32) & (255_u32)) << (8)) | ((((value as i32) >> (8)) as u32) & (255_u32)))
        as u16);
}
pub unsafe fn cnc_tcpip_htonl_23(mut value: u32) -> u32 {
    return ((((((value) & (255_u32)) << (24)) | (((value) & (65280_u32)) << (8)))
        | (((value) & (16711680_u32)) >> (8)))
        | (((value) & (4278190080_u32)) >> (24)));
}
pub unsafe fn cnc_tcpip_inet_addr_24(mut cp: *const c_char) -> u32 {
    (*record_6_get_mut())
        .InetAddrCalls
        .postfix_inc();
    return ((*record_6_get_mut()).InetAddrResult);
}
pub unsafe fn cnc_tcpip_inet_ntoa_25(mut addr: in_addr) -> *mut c_char {
    let mut p: *mut u8 = ((&mut addr.s_addr as *mut u32) as *mut u8);
    let mut out: *mut c_char =
        (*buf_26_get_mut()).as_mut_ptr();
    {
        let mut part: i32 = 0;
        'loop_: while ((part) < (4)) {
            'for_body: {
                let mut v: u32 = ((*p.offset((part) as isize)) as u32);
                let mut digits: [c_char; 4] = [(0 as c_char); 4];
                let mut nd: i32 = 0;
                if ((v) == (0_u32)) {
                    digits[(nd.postfix_inc()) as usize] = ('0' as c_char);
                }
                'loop__2: while ((v) > (0_u32)) {
                    digits[(nd.postfix_inc()) as usize] = (((('0' as c_char) as u32)
                        .wrapping_add(((v).wrapping_rem(10_u32))))
                        as c_char);
                    v = (v).wrapping_div(10_u32);
                }
                'loop__3: while ((nd) > (0)) {
                    (*out.postfix_inc()) = digits[((nd.prefix_dec_deref())) as usize];
                }
                if ((part) < (3)) {
                    (*out.postfix_inc()) = ('.' as c_char);
                }
            }
            part.postfix_inc();
        }
    }
    (*out) = (0 as c_char);
    return (*buf_26_get_mut()).as_mut_ptr();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buf_26_SyncCell<T>(T);
impl<T> std::ops::Deref for buf_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buf_26_SyncCell<T> {}
unsafe impl<T> Send for buf_26_SyncCell<T> {}

unsafe fn __static_init_buf_26() -> buf_26_SyncCell<[c_char; 32]> {
    buf_26_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static buf_26: std::sync::OnceLock<buf_26_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buf_26_get() -> &'static [c_char; 32] {
    &buf_26.get_or_init(|| unsafe { __static_init_buf_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buf_26_get_mut() -> &'static mut [c_char; 32] {
    let cell = buf_26.get_or_init(|| unsafe { __static_init_buf_26() });
    &mut (*(cell as *const buf_26_SyncCell<[c_char; 32]> as *mut buf_26_SyncCell<[c_char; 32]>)).0
}
pub unsafe fn SendMessage_27(
    mut window: *mut c_void,
    mut msg: u32,
    mut wparam: u32,
    mut lparam: i32,
) -> i32 {
    (*record_6_get_mut())
        .SendMessageCalls
        .postfix_inc();
    (*record_6_get_mut()).SendMessageMsg = msg;
    (*record_6_get_mut()).SendMessageLParam = lparam;
    return ((*record_6_get_mut()).SendMessageResult);
}
pub unsafe fn CNC_TCPIP_Record_Get_28() -> *mut CNC_TCPIP_Record {
    return (&raw mut (*record_6_get_mut())
        as *mut CNC_TCPIP_Record);
}
pub unsafe fn CNC_TCPIP_Record_Reset_29() {
    {
        let mut byte_0 = ((&raw mut (*record_6_get_mut())
            as *mut CNC_TCPIP_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_TCPIP_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_6_get_mut())
            as *mut CNC_TCPIP_Record) as *mut c_void)
    };
    (*record_6_get_mut()).WsaVersion = 257_u16;
    (*record_6_get_mut()).SocketResult = 7_u32;
    (*record_6_get_mut()).AcceptResult = 9_u32;
    (*record_6_get_mut()).AsyncResult =
        (4660 as *mut c_void);
    (*record_6_get_mut()).InetAddrResult = 16909060_u32;
}
pub unsafe fn CNC_TCPIP_WsaStartup_Set_30(mut result: i32, mut version: u16) {
    (*record_6_get_mut()).WsaStartupResult = result;
    (*record_6_get_mut()).WsaVersion = version;
}
pub unsafe fn CNC_TCPIP_Socket_Result_Set_31(mut result: u32) {
    (*record_6_get_mut()).SocketResult = result;
}
pub unsafe fn CNC_TCPIP_Bind_Result_Set_32(mut result: i32) {
    (*record_6_get_mut()).BindResult = result;
}
pub unsafe fn CNC_TCPIP_Setsockopt_Result_Set_33(mut result: i32) {
    (*record_6_get_mut()).SetsockoptResult = result;
}
pub unsafe fn CNC_TCPIP_Getsockopt_Value_Set_34(mut value: u32) {
    (*record_6_get_mut()).GetsockoptValue = value;
}
pub unsafe fn CNC_TCPIP_Accept_Result_Set_35(mut result: u32, mut addr: u32) {
    (*record_6_get_mut()).AcceptResult = result;
    (*record_6_get_mut()).AcceptAddr = addr;
}
pub unsafe fn CNC_TCPIP_AsyncSelect_Result_Set_36(mut result: i32) {
    (*record_6_get_mut()).AsyncSelectResult = result;
}
pub unsafe fn CNC_TCPIP_Async_Result_Set_37(mut result: *mut c_void) {
    (*record_6_get_mut()).AsyncResult = result;
}
pub unsafe fn CNC_TCPIP_Recvfrom_Set_38(
    mut result: i32,
    mut addr: u32,
    mut fill: *const u8,
    mut fill_len: i32,
) {
    (*record_6_get_mut()).RecvfromResult = result;
    (*record_6_get_mut()).RecvfromAddr = addr;
    (*record_6_get_mut()).RecvFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = fill_len;
        if ((n) > (32)) {
            n = 32;
        }
        {
            let mut __tmp_4 = { (fill as *const c_void) };
            let mut __tmp_5 = { (n as usize) };
            if __tmp_5 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_4,
                    ((*record_6_get_mut())
                        .RecvFill
                        .as_mut_ptr() as *mut c_void),
                    __tmp_5,
                )
            }
            ((*record_6_get_mut())
                .RecvFill
                .as_mut_ptr() as *mut c_void)
        };
        (*record_6_get_mut()).RecvFillLen = n;
    }
}
pub unsafe fn CNC_TCPIP_Sendto_Result_Set_39(mut result: i32) {
    (*record_6_get_mut()).SendtoResult = result;
}
pub unsafe fn CNC_TCPIP_LastError_Set_40(mut result: i32) {
    (*record_6_get_mut()).LastErrorResult = result;
}
pub unsafe fn CNC_TCPIP_InetAddr_Result_Set_41(mut result: u32) {
    (*record_6_get_mut()).InetAddrResult = result;
}
pub unsafe fn CNC_TCPIP_Keyboard_Result_Set_42(mut result: i32) {
    (*record_6_get_mut()).KeyboardResult = result;
}
pub unsafe fn CNC_TCPIP_SendMessage_Result_Set_43(mut result: i32) {
    (*record_6_get_mut()).SendMessageResult = result;
}
pub unsafe fn CNC_TCPIP_MainWindow_Set_44(mut window: *mut c_void) {
    (*MainWindow_1_get_mut()) = window;
}
pub unsafe fn CNC_TCPIP_MainWindow_Get_45() -> *mut c_void {
    return (*MainWindow_1_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type TcpipManagerClass_ConnectStatusEnum = u32;
pub const TcpipManagerClass_ConnectStatusEnum_CONNECTED_OK: TcpipManagerClass_ConnectStatusEnum = 0;
pub const TcpipManagerClass_ConnectStatusEnum_NOT_CONNECTING: TcpipManagerClass_ConnectStatusEnum =
    1;
pub const TcpipManagerClass_ConnectStatusEnum_CONNECTING: TcpipManagerClass_ConnectStatusEnum = 2;
pub const TcpipManagerClass_ConnectStatusEnum_UNABLE_TO_CONNECT_TO_SERVER:
    TcpipManagerClass_ConnectStatusEnum = 3;
pub const TcpipManagerClass_ConnectStatusEnum_CONTACTING_SERVER:
    TcpipManagerClass_ConnectStatusEnum = 4;
pub const TcpipManagerClass_ConnectStatusEnum_SERVER_ADDRESS_LOOKUP_FAILED:
    TcpipManagerClass_ConnectStatusEnum = 5;
pub const TcpipManagerClass_ConnectStatusEnum_RESOLVING_HOST_ADDRESS:
    TcpipManagerClass_ConnectStatusEnum = 6;
pub const TcpipManagerClass_ConnectStatusEnum_UNABLE_TO_ACCEPT_CLIENT:
    TcpipManagerClass_ConnectStatusEnum = 7;
pub const TcpipManagerClass_ConnectStatusEnum_UNABLE_TO_CONNECT:
    TcpipManagerClass_ConnectStatusEnum = 8;
pub const TcpipManagerClass_ConnectStatusEnum_CONNECTION_LOST: TcpipManagerClass_ConnectStatusEnum =
    9;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TcpipManagerClass_HostType {
    pub Addr: in_addr,
    pub DotAddr: [c_char; 16],
    pub Name: [c_char; 255],
}
impl Default for TcpipManagerClass_HostType {
    fn default() -> Self {
        unsafe {
            TcpipManagerClass_HostType {
                Addr: <in_addr>::default(),
                DotAddr: [(0 as c_char); 16],
                Name: [(0 as c_char); 255],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TcpipManagerClass_InternetBufferType {
    pub Buffer: [c_char; 1024],
    pub DataLength: i32,
    pub InUse: bool,
}
impl Default for TcpipManagerClass_InternetBufferType {
    fn default() -> Self {
        unsafe {
            TcpipManagerClass_InternetBufferType {
                Buffer: [(0 as c_char); 1024],
                DataLength: 0_i32,
                InUse: false,
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TcpipManagerClass {
    pub WinsockInitialised: i32,
    pub WinsockInfo: WSAData,
    pub ListenSocket: u32,
    pub ConnectSocket: u32,
    pub UDPSocket: u32,
    pub ClientIPAddress: in_addr,
    pub Async: *mut c_void,
    pub HostBuff: [c_char; 1024],
    pub ClientName: [c_char; 128],
    pub ReceiveBuffer: [c_char; 1024],
    pub IsServer: i32,
    pub Connected: i32,
    pub Server: TcpipManagerClass_HostType,
    pub HostAddress: [c_char; 40],
    pub ConnectStatus: TcpipManagerClass_ConnectStatusEnum,
    pub UseUDP: i32,
    pub UDPIPAddress: in_addr,
    pub SocketReceiveBuffer: i32,
    pub SocketSendBuffer: i32,
    pub ReceiveBuffers: [TcpipManagerClass_InternetBufferType; 16],
    pub TransmitBuffers: [TcpipManagerClass_InternetBufferType; 16],
    pub TXBufferHead: i32,
    pub TXBufferTail: i32,
    pub RXBufferHead: i32,
    pub RXBufferTail: i32,
}
impl TcpipManagerClass {
pub unsafe fn Get_Connected(this: *mut Self) -> i32 {
        return ((*this).Connected);
    }
pub unsafe fn Get_Connection_Status(this: *mut Self) -> TcpipManagerClass_ConnectStatusEnum {
        return ((*this).ConnectStatus);
    }
pub unsafe fn construct(this: *mut Self) {
        (*this).WinsockInitialised = 0;
        (*this).Connected = 0;
        (*this).UseUDP = 1;
        (*this).SocketReceiveBuffer = 4096;
        (*this).SocketSendBuffer = 4096;
    }
pub unsafe fn destroy(this: *mut Self) {
        (unsafe { TcpipManagerClass::Close(this) });
    }
pub unsafe fn Close(this: *mut Self) {
        if !((*this).WinsockInitialised != 0) {
            return;
        }
        if !((*this).Async).is_null() {
            (unsafe { WSACancelAsyncRequest_9((*this).Async) });
        }
        if (((*this).ConnectSocket) != (!0_u32 as u32)) {
            (unsafe {
                let _s: u32 = (*this).ConnectSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (*this).ConnectSocket = (!0_u32 as u32);
        }
        if (((*this).ListenSocket) != (!0_u32 as u32)) {
            (unsafe {
                let _s: u32 = (*this).ListenSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (*this).ListenSocket = (!0_u32 as u32);
        }
        if (((*this).UDPSocket) != (!0_u32 as u32)) {
            (unsafe {
                let _s: u32 = (*this).ListenSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (*this).UDPSocket = (!0_u32 as u32);
        }
        (unsafe { WSACleanup_8() });
        (*this).WinsockInitialised = 0;
        (*this).Connected = 0;
    }
pub unsafe fn Init(this: *mut Self) -> i32 {
        let mut version: i16 = 0_i16;
        let mut rc: i32 = 0_i32;
        if ((*this).WinsockInitialised != 0) {
            return (1);
        }
        (*this).ListenSocket = (!0_u32 as u32);
        (*this).ConnectSocket = (!0_u32 as u32);
        (*this).UDPSocket = (!0_u32 as u32);
        version = ((((1) << (8)) | (1)) as i16);
        rc =
            (unsafe { WSAStartup_7((version as u16), (&mut (*this).WinsockInfo as *mut WSAData)) });
        if ((rc) != (0)) {
            return (0);
        }
        if ((((*this).WinsockInfo.wVersion as i32) & (255)) != ((version as i32) & (255)))
            || ((((*this).WinsockInfo.wVersion as i32) >> (8)) != ((version as i32) >> (8)))
        {
            return (0);
        }
        (*this).WinsockInitialised = 1;
        return (1);
    }
pub unsafe fn Start_Server(this: *mut Self) {
        let mut i: i32 = 0_i32;
        (unsafe { TcpipManagerClass::Start_Client(this) });
        (*this).TXBufferHead = 0;
        (*this).TXBufferTail = 0;
        (*this).RXBufferHead = 0;
        (*this).RXBufferTail = 0;
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*this).TransmitBuffers[(i) as usize].InUse = false;
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*this).ReceiveBuffers[(i) as usize].InUse = false;
            }
            i.postfix_inc();
        }
        (*this).IsServer = 1;
        (*this).UseUDP = 1;
        (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONNECTING;
    }
pub unsafe fn Read(
        this: *mut Self,
        mut buffer: *mut c_void,
        mut buffer_len: i32,
    ) -> i32 {
        let mut bytes_copied: i32 = 0;
        let mut dest_buf: *mut c_char = (buffer as *mut c_char);
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*Keyboard_0_get_mut())),
            )
        });
        if (*this).ReceiveBuffers[((*this).RXBufferTail) as usize].InUse {
            {
                let mut __tmp_0 = {
                    ((*this).ReceiveBuffers[((*this).RXBufferTail) as usize]
                        .Buffer
                        .as_mut_ptr() as *const c_void)
                };
                let mut __tmp_1 = {
                    ((if (((*this).ReceiveBuffers[((*this).RXBufferTail) as usize].DataLength)
                        < (buffer_len))
                    {
                        ((*this).ReceiveBuffers[((*this).RXBufferTail) as usize].DataLength)
                    } else {
                        (buffer_len)
                    }) as usize)
                };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
                }
                buffer
            };
            (*this).ReceiveBuffers[((*this).RXBufferTail) as usize].InUse = false;
            bytes_copied = (if (((*this).ReceiveBuffers
                [((*this).RXBufferTail.postfix_inc()) as usize]
                .DataLength)
                < (buffer_len))
            {
                ((*this).ReceiveBuffers[((*this).RXBufferTail.postfix_inc()) as usize].DataLength)
            } else {
                (buffer_len)
            });
            (*this).RXBufferTail &= ((16) - (1));
        }
        return (bytes_copied);
    }
pub unsafe fn Write(this: *mut Self, mut buffer: *mut c_void, mut buffer_len: i32) {
        let mut source_buf: *mut c_char = (buffer as *mut c_char);
        if !((*this).TransmitBuffers[((*this).TXBufferHead) as usize].InUse) {
            {
                let mut __tmp_2 = {
                    ((*this).TransmitBuffers[((*this).TXBufferHead) as usize]
                        .Buffer
                        .as_mut_ptr() as *mut c_void)
                };
                let mut __tmp_3 = { (buffer).cast_const() };
                let mut __tmp_4 = {
                    ((if ((buffer_len) < (1024)) {
                        (buffer_len)
                    } else {
                        (1024)
                    }) as usize)
                };
                if __tmp_4 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                }
                __tmp_2
            };
            (*this).TransmitBuffers[((*this).TXBufferHead) as usize].InUse = true;
            (*this).TransmitBuffers[((*this).TXBufferHead.postfix_inc()) as usize].DataLength =
                (if ((buffer_len) < (1024)) {
                    (buffer_len)
                } else {
                    (1024)
                });
            (*this).TXBufferHead &= ((16) - (1));
        }
        if ((*this).UseUDP != 0) {
            (unsafe {
                SendMessage_27(
                    (*MainWindow_1_get_mut()),
                    (((1024) + (105)) as u32),
                    0_u32,
                    (2 as i32),
                )
            });
        } else {
            (unsafe {
                SendMessage_27(
                    (*MainWindow_1_get_mut()),
                    (((1024) + (104)) as u32),
                    0_u32,
                    (2 as i32),
                )
            });
        }
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*Keyboard_0_get_mut())),
            )
        });
    }
pub unsafe fn Add_Client(this: *mut Self) -> i32 {
        let mut addr: sockaddr_in = <sockaddr_in>::default();
        let mut addrsize: i32 = 0_i32;
        let mut delay: bool = true;
        addrsize = (::std::mem::size_of::<sockaddr_in>() as i32);
        (*this).ConnectSocket = (unsafe {
            cnc_tcpip_accept_14(
                (*this).ListenSocket,
                ((&mut addr as *mut sockaddr_in) as *mut sockaddr),
                (&mut addrsize as *mut i32),
            )
        });
        if (((*this).ConnectSocket) == (!0_u32 as u32)) {
            return (0);
        }
        (unsafe {
            cnc_tcpip_setsockopt_12(
                (*this).ConnectSocket,
                6,
                1,
                ((&mut delay as *mut bool) as *mut c_char).cast_const(),
                4,
            )
        });
        (unsafe {
            let _sock: u32 = (*this).ConnectSocket;
            let _optval: *const c_char =
                ((&mut (*this).SocketReceiveBuffer as *mut i32) as *mut c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, 65535, 4098, _optval, 4)
        });
        (unsafe {
            let _sock: u32 = (*this).ConnectSocket;
            let _optval: *const c_char =
                ((&mut (*this).SocketSendBuffer as *mut i32) as *mut c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, 65535, 4100, _optval, 4)
        });
        {
            let mut __tmp_5 =
                { ((&mut (*this).ClientIPAddress as *mut in_addr) as *mut c_void) };
            let mut __tmp_6 =
                { ((&mut addr.sin_addr.s_addr as *mut u32) as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, 4_usize)
            }
            __tmp_5
        };
        {
            let mut __tmp_7 =
                { ((&mut (*this).UDPIPAddress as *mut in_addr) as *mut c_void) };
            let mut __tmp_8 =
                { ((&mut addr.sin_addr.s_addr as *mut u32) as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_8, __tmp_7, 4_usize)
            }
            __tmp_7
        };
        (*this).Async = (unsafe {
            WSAAsyncGetHostByAddr_17(
                (*MainWindow_1_get_mut()),
                (((1024) + (102)) as u32),
                ((&mut addr.sin_addr as *mut in_addr) as *const c_char),
                4,
                2,
                (&mut (*this).HostBuff[(0) as usize] as *mut c_char),
                1024,
            )
        });
        if ((unsafe {
            WSAAsyncSelect_19(
                (*this).ConnectSocket,
                (*MainWindow_1_get_mut()),
                (((1024) + (104)) as u32),
                (((1) | (2)) | (32)),
            )
        }) == (-1_i32))
        {
            (unsafe { WSACancelAsyncRequest_9((*this).Async) });
            (unsafe {
                let _s: u32 = (*this).ConnectSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            return (0);
        }
        (*this).UDPSocket = (unsafe { cnc_tcpip_socket_10(2, 2, 0) });
        if (((*this).UDPSocket) == (!0_u32 as u32)) {
            return (0);
        }
        addr.sin_family = 2_u16;
        addr.sin_port = (unsafe {
            cnc_tcpip_htons_15(
                ((*PlanetWestwoodPortNumber_4_get_mut())
                    as u16),
            )
        });
        addr.sin_addr.s_addr = (unsafe { cnc_tcpip_htonl_23(0_u32) });
        if ((unsafe {
            let _addr: *mut sockaddr = ((&mut addr as *mut sockaddr_in) as *mut sockaddr);
            let _addrlen: i32 = (::std::mem::size_of::<sockaddr_in>() as i32);
            cnc_tcpip_bind_11((*this).UDPSocket, _addr, _addrlen)
        }) == (-1_i32))
        {
            (unsafe {
                let _s: u32 = (*this).UDPSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_NOT_CONNECTING;
            return (0);
        }
        (unsafe {
            let _sock: u32 = (*this).UDPSocket;
            let _optval: *const c_char =
                ((&mut (*this).SocketReceiveBuffer as *mut i32) as *mut c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, 65535, 4098, _optval, 4)
        });
        (unsafe {
            let _sock: u32 = (*this).UDPSocket;
            let _optval: *const c_char =
                ((&mut (*this).SocketSendBuffer as *mut i32) as *mut c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, 65535, 4100, _optval, 4)
        });
        if ((unsafe {
            WSAAsyncSelect_19(
                (*this).UDPSocket,
                (*MainWindow_1_get_mut()),
                (((1024) + (105)) as u32),
                ((1) | (2)),
            )
        }) == (-1_i32))
        {
            (unsafe { WSACancelAsyncRequest_9((*this).Async) });
            (unsafe {
                let _s: u32 = (*this).UDPSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (unsafe {
                let _s: u32 = (*this).ConnectSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            return (0);
        }
        return (1);
    }
pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut c_void,
        mut message: u32,
        mut _a2: u32,
        mut lParam: i32,
    ) {
        let mut hentry: *mut hostent = std::ptr::null_mut();
        let mut addr: sockaddr_in = <sockaddr_in>::default();
        let mut event: i32 = 0_i32;
        let mut rc: i32 = 0_i32;
        let mut addr_len: i32 = 0_i32;
        match message {
            __v if __v == (((1024) + (102)) as u32) => {
                if ((*this).IsServer != 0) {
                    (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONNECTING;
                    if (((((lParam) as u32) & (65535_u32)) as i32) == (0)) {
                        hentry = ((&mut (*this).HostBuff[(0) as usize] as *mut c_char)
                            as *mut c_char as *mut hostent);
                        (unsafe {
                            cnc_strcpy(
                                (&mut (*this).ClientName[(0) as usize] as *mut c_char),
                                ((*hentry).h_name).cast_const(),
                            )
                        });
                    }
                    (*this).Async = std::ptr::null_mut();
                    return;
                } else {
                    (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONTACTING_SERVER;
                    if (((((lParam) as u32) & (65535_u32)) as i32) == (0)) {
                        hentry = ((&mut (*this).HostBuff[(0) as usize] as *mut c_char)
                            as *mut c_char as *mut hostent);
                        (unsafe {
                            cnc_strcpy(
                                (*this).Server.Name.as_mut_ptr(),
                                ((*hentry).h_name).cast_const(),
                            )
                        });
                    } else {
                        (*this).Server.Name[(0) as usize] = (0 as c_char);
                    }
                    (*this).Async = std::ptr::null_mut();
                    return;
                }
            }
            __v if __v == (((1024) + (103)) as u32) => {
                if (((((lParam) as u32) & (65535_u32)) as i32) == (0)) {
                    hentry = ((&mut (*this).HostBuff[(0) as usize] as *mut c_char)
                        as *mut c_char as *mut hostent);
                    {
                        let mut __tmp_9 = {
                            ((&mut ((*this).Server.Addr.s_addr) as *mut u32) as *mut c_void)
                        };
                        let mut __tmp_10 = { ((*hentry).h_addr as *const c_void) };
                        if 4_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, 4_usize)
                        }
                        __tmp_9
                    };
                    {
                        let mut __tmp_11 = {
                            ((&mut (*this).UDPIPAddress as *mut in_addr) as *mut c_void)
                        };
                        let mut __tmp_12 = { ((*hentry).h_addr as *const c_void) };
                        if 4_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_12, __tmp_11, 4_usize)
                        }
                        __tmp_11
                    };
                    (unsafe {
                        let ___dest: *mut c_char = (*this).Server.DotAddr.as_mut_ptr();
                        let ___src: *const c_char =
                            (unsafe { cnc_tcpip_inet_ntoa_25((*this).Server.Addr) }).cast_const();
                        cnc_strcpy(___dest, ___src)
                    });
                    (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONNECTED_OK;
                    (*this).Connected = 1;
                } else {
                    (*this).Server.Name[(0) as usize] = (0 as c_char);
                    (unsafe { cnc_strcpy((*this).Server.DotAddr.as_mut_ptr(), c"????".as_ptr()) });
                    (*this).ConnectStatus =
                        TcpipManagerClass_ConnectStatusEnum_SERVER_ADDRESS_LOOKUP_FAILED;
                }
                (*this).Async = std::ptr::null_mut();
                return;
            }
            __v if __v == (((1024) + (101)) as u32) => {
                rc = (((((lParam) as u32) >> (16)) & (65535_u32)) as i32);
                if ((rc) != (0)) {
                    (*this).ConnectStatus =
                        TcpipManagerClass_ConnectStatusEnum_UNABLE_TO_ACCEPT_CLIENT;
                    return;
                }
                if ((unsafe { TcpipManagerClass::Add_Client(this) }) != 0) {
                    (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONNECTED_OK;
                    (*this).Connected = 1;
                } else {
                    (*this).ConnectStatus =
                        TcpipManagerClass_ConnectStatusEnum_UNABLE_TO_ACCEPT_CLIENT;
                };
                return;
            }
            __v if __v == (((1024) + (105)) as u32) => {
                event = ((((lParam) as u32) & (65535_u32)) as i32);
                match event {
                    __v if __v == 1 => {
                        rc = (((((lParam) as u32) >> (16)) & (65535_u32)) as i32);
                        if ((rc) != (0)) {
                            (unsafe {
                                let _cnc_tcpip_socket: u32 = (*this).UDPSocket;
                                TcpipManagerClass::Clear_Socket_Error(this, _cnc_tcpip_socket)
                            });
                            return;
                        }
                        addr_len = (::std::mem::size_of::<sockaddr_in>() as i32);
                        rc = (unsafe {
                            let _sock: u32 = (*this).UDPSocket;
                            let _buf: *mut c_char = (*this).ReceiveBuffer.as_mut_ptr();
                            cnc_tcpip_recvfrom_20(
                                _sock,
                                _buf,
                                1024,
                                0,
                                ((&mut addr as *mut sockaddr_in) as *mut sockaddr),
                                (&mut addr_len as *mut i32),
                            )
                        });
                        if ((rc) == (-1_i32)) {
                            (unsafe {
                                let _cnc_tcpip_socket: u32 = (*this).UDPSocket;
                                TcpipManagerClass::Clear_Socket_Error(this, _cnc_tcpip_socket)
                            });
                            return;
                        }
                        {
                            let mut __tmp_13 = {
                                ((&mut (*this).UDPIPAddress as *mut in_addr) as *mut c_void)
                            };
                            let mut __tmp_14 = {
                                ((&mut addr.sin_addr.s_addr as *mut u32) as *const c_void)
                            };
                            if 4_usize != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, 4_usize)
                            }
                            __tmp_13
                        };
                        (unsafe { TcpipManagerClass::Copy_To_In_Buffer(this, rc) });
                        return;
                    }
                    __v if __v == 2 => {
                        if ((*this).UseUDP != 0) {
                            rc = (((((lParam) as u32) >> (16)) & (65535_u32)) as i32);
                            if ((rc) != (0)) {
                                (unsafe {
                                    let _cnc_tcpip_socket: u32 = (*this).UDPSocket;
                                    TcpipManagerClass::Clear_Socket_Error(this, _cnc_tcpip_socket)
                                });
                                return;
                            }
                            addr.sin_family = 2_u16;
                            addr.sin_port = (unsafe {
                                cnc_tcpip_htons_15(
                                    ((*PlanetWestwoodPortNumber_4_get_mut()) as u16),
                                )
                            });
                            {
                                let mut __tmp_15 = {
                                    ((&mut addr.sin_addr.s_addr as *mut u32) as *mut c_void)
                                };
                                let mut __tmp_16 = {
                                    ((&mut (*this).UDPIPAddress as *mut in_addr)
                                        as *const c_void)
                                };
                                if 4_usize != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_16, __tmp_15, 4_usize)
                                }
                                __tmp_15
                            };
                            'loop_: while (*this).TransmitBuffers[((*this).TXBufferTail) as usize]
                                .InUse
                            {
                                rc = (unsafe {
                                    let _sock: u32 = (*this).UDPSocket;
                                    let _buf: *const c_char = ((*this).TransmitBuffers
                                        [((*this).TXBufferTail) as usize]
                                        .Buffer
                                        .as_mut_ptr())
                                    .cast_const();
                                    let _len: i32 = (*this).TransmitBuffers
                                        [((*this).TXBufferTail) as usize]
                                        .DataLength;
                                    let _to: *mut sockaddr =
                                        ((&mut addr as *mut sockaddr_in) as *mut sockaddr);
                                    let _tolen: i32 = (::std::mem::size_of::<sockaddr_in>() as i32);
                                    cnc_tcpip_sendto_21(_sock, _buf, _len, 0, _to, _tolen)
                                });
                                if ((rc) == (-1_i32)) {
                                    if ((unsafe { cnc_tcpip_last_error_22() }) != (10035)) {
                                        (unsafe {
                                            let _cnc_tcpip_socket: u32 = (*this).UDPSocket;
                                            TcpipManagerClass::Clear_Socket_Error(
                                                this,
                                                _cnc_tcpip_socket,
                                            )
                                        });
                                    }
                                    break;
                                }
                                (*this).TransmitBuffers
                                    [((*this).TXBufferTail.postfix_inc()) as usize]
                                    .InUse = false;
                                (*this).TXBufferTail &= ((16) - (1));
                            }
                            return;
                        }
                    }
                    _ => {}
                }
            }
            __v if __v == (((1024) + (104)) as u32) => {
                event = ((((lParam) as u32) & (65535_u32)) as i32);
                'switch: {
                    match { event } {
                        __v if __v == 32 => {
                            rc = (((((lParam) as u32) >> (16)) & (65535_u32)) as i32);
                            if ((rc) != (0)) && ((rc) != (10054)) {
                                (*this).ConnectStatus =
                                    TcpipManagerClass_ConnectStatusEnum_CONNECTION_LOST;
                                return;
                            }
                            if !(((*this).Async).is_null()) {
                                (unsafe { WSACancelAsyncRequest_9((*this).Async) });
                            }
                            (unsafe {
                                WSAAsyncSelect_19(
                                    (*this).ConnectSocket,
                                    (*MainWindow_1_get_mut()),
                                    (((1024) + (104)) as u32),
                                    0,
                                )
                            });
                            (unsafe {
                                let _s: u32 = (*this).ConnectSocket;
                                TcpipManagerClass::Close_Socket(this, _s)
                            });
                            (*this).ConnectSocket = (!0_u32 as u32);
                            (*this).ConnectStatus =
                                TcpipManagerClass_ConnectStatusEnum_CONNECTION_LOST;
                            break 'switch;
                        }
                        __v if __v == 16 => {
                            rc = (((((lParam) as u32) >> (16)) & (65535_u32)) as i32);
                            if ((rc) != (0)) {
                                (*this).ConnectStatus =
                                    TcpipManagerClass_ConnectStatusEnum_UNABLE_TO_CONNECT;
                                return;
                            }
                            (*this).ConnectStatus =
                                TcpipManagerClass_ConnectStatusEnum_CONNECTED_OK;
                            (*this).Connected = 1;
                            return;
                        }
                        _ => {}
                    }
                };
            }
            _ => {}
        }
    }
pub unsafe fn Copy_To_In_Buffer(this: *mut Self, mut bytes: i32) {
        if !((*this).ReceiveBuffers[((*this).RXBufferHead) as usize].InUse) {
            {
                let mut __tmp_17 = {
                    ((*this).ReceiveBuffers[((*this).RXBufferHead) as usize]
                        .Buffer
                        .as_mut_ptr() as *mut c_void)
                };
                let mut __tmp_18 =
                    { ((*this).ReceiveBuffer.as_mut_ptr() as *const c_void) };
                let mut __tmp_19 =
                    { ((if ((bytes) < (1024)) { (bytes) } else { (1024) }) as usize) };
                if __tmp_19 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_18, __tmp_17, __tmp_19)
                }
                __tmp_17
            };
            (*this).ReceiveBuffers[((*this).RXBufferHead) as usize].InUse = true;
            (*this).ReceiveBuffers[((*this).RXBufferHead.postfix_inc()) as usize].DataLength =
                (if ((bytes) < (1024)) { (bytes) } else { (1024) });
            (*this).RXBufferHead &= ((16) - (1));
        }
    }
pub unsafe fn Set_Host_Address(this: *mut Self, mut address: *mut c_char) {
        (unsafe { cnc_strcpy((*this).HostAddress.as_mut_ptr(), (address).cast_const()) });
    }
pub unsafe fn Start_Client(this: *mut Self) {
        let mut addr: sockaddr_in = <sockaddr_in>::default();
        let mut delay: bool = true;
        let mut i: i32 = 0_i32;
        addr.sin_family = 2_u16;
        addr.sin_port = 0_u16;
        addr.sin_addr.s_addr = (unsafe { cnc_tcpip_htonl_23(0_u32) });
        (*this).TXBufferHead = 0;
        (*this).TXBufferTail = 0;
        (*this).RXBufferHead = 0;
        (*this).RXBufferTail = 0;
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*this).TransmitBuffers[(i) as usize].InUse = false;
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*this).ReceiveBuffers[(i) as usize].InUse = false;
            }
            i.postfix_inc();
        }
        (*this).Connected = 0;
        (*this).IsServer = 0;
        (*this).UseUDP = 1;
        (*this).UDPSocket = (unsafe { cnc_tcpip_socket_10(2, 2, 0) });
        if (((*this).UDPSocket) == (!0_u32 as u32)) {
            (unsafe {
                let _s: u32 = (*this).ConnectSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_NOT_CONNECTING;
            return;
        }
        addr.sin_family = 2_u16;
        addr.sin_port = (unsafe {
            cnc_tcpip_htons_15(
                ((*PlanetWestwoodPortNumber_4_get_mut())
                    as u16),
            )
        });
        addr.sin_addr.s_addr = (unsafe { cnc_tcpip_htonl_23(0_u32) });
        if ((unsafe {
            let _addr: *mut sockaddr = ((&mut addr as *mut sockaddr_in) as *mut sockaddr);
            let _addrlen: i32 = (::std::mem::size_of::<sockaddr_in>() as i32);
            cnc_tcpip_bind_11((*this).UDPSocket, _addr, _addrlen)
        }) == (-1_i32))
        {
            (unsafe {
                let _s: u32 = (*this).UDPSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (unsafe {
                let _s: u32 = (*this).ConnectSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_NOT_CONNECTING;
            return;
        }
        (unsafe {
            let _sock: u32 = (*this).UDPSocket;
            let _optval: *const c_char =
                ((&mut (*this).SocketReceiveBuffer as *mut i32) as *mut c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, 65535, 4098, _optval, 4)
        });
        (unsafe {
            let _sock: u32 = (*this).UDPSocket;
            let _optval: *const c_char =
                ((&mut (*this).SocketSendBuffer as *mut i32) as *mut c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, 65535, 4100, _optval, 4)
        });
        if ((unsafe {
            WSAAsyncSelect_19(
                (*this).UDPSocket,
                (*MainWindow_1_get_mut()),
                (((1024) + (105)) as u32),
                ((1) | (2)),
            )
        }) == (-1_i32))
        {
            (unsafe { WSACancelAsyncRequest_9((*this).Async) });
            (unsafe {
                let _s: u32 = (*this).UDPSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (unsafe {
                let _s: u32 = (*this).ConnectSocket;
                TcpipManagerClass::Close_Socket(this, _s)
            });
            (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_NOT_CONNECTING;
            return;
        }
        (*this).Server.Addr.s_addr = (unsafe {
            cnc_tcpip_inet_addr_24(
                ((*PlanetWestwoodIPAddress_3_get_mut())
                    .as_mut_ptr())
                .cast_const(),
            )
        });
        {
            let mut __tmp_20 =
                { ((&mut (*this).UDPIPAddress as *mut in_addr) as *mut c_void) };
            let mut __tmp_21 =
                { ((&mut (*this).Server.Addr.s_addr as *mut u32) as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_21, __tmp_20, 4_usize)
            }
            __tmp_20
        };
        if (((*this).Server.Addr.s_addr) == (4294967295_u32)) {
            (unsafe {
                cnc_strcpy(
                    (*this).Server.Name.as_mut_ptr(),
                    ((*PlanetWestwoodIPAddress_3_get_mut())
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*this).Async = (unsafe {
                let _name: *mut c_char = (*this).Server.Name.as_mut_ptr();
                let _buf: *mut c_char = (*this).HostBuff.as_mut_ptr();
                WSAAsyncGetHostByName_18(
                    (*MainWindow_1_get_mut()),
                    (((1024) + (103)) as u32),
                    _name,
                    _buf,
                    1024,
                )
            });
            (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_RESOLVING_HOST_ADDRESS;
        } else {
            (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONNECTED_OK;
            (*this).Connected = 1;
        }
    }
pub unsafe fn Close_Socket(this: *mut Self, mut s: u32) {
        let mut ling: LINGER = <LINGER>::default();
        ling.l_onoff = 0_u16;
        ling.l_linger = 0_u16;
        (unsafe {
            let _optval: *const c_char =
                ((&mut ling as *mut LINGER) as *mut c_char).cast_const();
            let _optlen: i32 = (::std::mem::size_of::<LINGER>() as i32);
            cnc_tcpip_setsockopt_12(s, 65535, 128, _optval, _optlen)
        });
        (unsafe { cnc_tcpip_closesocket_16(s) });
    }
pub unsafe fn Set_Protocol_UDP(this: *mut Self, mut state: i32) {
        (*this).UseUDP = state;
    }
pub unsafe fn Clear_Socket_Error(this: *mut Self, mut cnc_tcpip_socket: u32) {
        let mut error_code: u32 = 0_u32;
        let mut length: i32 = 4;
        (unsafe {
            cnc_tcpip_getsockopt_13(
                cnc_tcpip_socket,
                65535,
                4103,
                ((&mut error_code as *mut u32) as *mut c_char),
                (&mut length as *mut i32),
            )
        });
        error_code = 0_u32;
        (unsafe {
            cnc_tcpip_setsockopt_12(
                cnc_tcpip_socket,
                65535,
                4103,
                ((&mut error_code as *mut u32) as *mut c_char).cast_const(),
                length,
            )
        });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Server_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Server_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Server_46_SyncCell<T> {}
unsafe impl<T> Send for Server_46_SyncCell<T> {}

unsafe fn __static_init_Server_46() -> Server_46_SyncCell<bool> {
    Server_46_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Server_46: std::sync::OnceLock<Server_46_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Server_46_get() -> &'static bool {
    &Server_46.get_or_init(|| unsafe { __static_init_Server_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Server_46_get_mut() -> &'static mut bool {
    let cell = Server_46.get_or_init(|| unsafe { __static_init_Server_46() });
    &mut (*(cell as *const Server_46_SyncCell<bool> as *mut Server_46_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Winsock_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Winsock_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Winsock_47_SyncCell<T> {}
unsafe impl<T> Send for Winsock_47_SyncCell<T> {}

unsafe fn __static_init_Winsock_47() -> Winsock_47_SyncCell<TcpipManagerClass> {
    Winsock_47_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: TcpipManagerClass = std::mem::zeroed();

                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static Winsock_47: std::sync::OnceLock<Winsock_47_SyncCell<TcpipManagerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Winsock_47_get() -> &'static TcpipManagerClass {
    &Winsock_47.get_or_init(|| unsafe { __static_init_Winsock_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Winsock_47_get_mut() -> &'static mut TcpipManagerClass {
    let cell = Winsock_47.get_or_init(|| unsafe { __static_init_Winsock_47() });
    &mut (*(cell as *const Winsock_47_SyncCell<TcpipManagerClass> as *mut Winsock_47_SyncCell<TcpipManagerClass>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *MainWindow_1_get();
    *keyboard_instance_2_get();
    *Keyboard_0_get();
    *PlanetWestwoodIPAddress_3_get();
    *PlanetWestwoodPortNumber_4_get();
    *PlanetWestwoodIsHost_5_get();
    *record_6_get();
    *Server_46_get();
    let _ = Winsock_47_get();
}
