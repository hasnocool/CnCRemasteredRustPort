use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct sockaddr {
    pub sa_family: u16,
    pub sa_data: [c_char; 14],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SOCKADDR_IPX {
    pub sa_family: u16,
    pub sa_netnum: [u8; 4],
    pub sa_nodenum: [u8; 6],
    pub sa_socket: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct _IPX_ADDRESS_DATA {
    pub adapternum: i32,
    pub netnum: [u8; 4],
    pub nodenum: [u8; 6],
    pub wan: u8,
    pub status: u8,
    pub maxpkt: i32,
    pub linkspeed: u32,
}
pub type tProtocolEnum = u32;
pub const tProtocolEnum_PROTOCOL_NONE: tProtocolEnum = 0;
pub const tProtocolEnum_PROTOCOL_IPX: tProtocolEnum = 1;
pub const tProtocolEnum_PROTOCOL_UDP: tProtocolEnum = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXAddressClass {
    pub NetworkNumber: [u8; 4],
    pub NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn Set_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut c_void) };
            let mut __tmp_1 = { (net as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut c_void) };
            let mut __tmp_3 = { (node as *const c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, ::std::mem::size_of::<[u8; 6]>())
            }
            __tmp_2
        };
    }
    pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_4 = { (net as *mut c_void) };
            let mut __tmp_5 = { ((*this).NetworkNumber.as_mut_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_4
        };
        {
            let mut __tmp_6 = { (node as *mut c_void) };
            let mut __tmp_7 = { ((*this).NodeAddress.as_mut_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, ::std::mem::size_of::<[u8; 6]>())
            }
            __tmp_6
        };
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
pub struct DynamicVectorClass_tWinsockBufferType_ptr_ {
    pub Items: [*mut tWinsockBufferType; 16],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_tWinsockBufferType_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_tWinsockBufferType_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WinsockInterfaceClass {
    pub WinsockInitialised: bool,
    pub Socket: u32,
    pub ReceiveBuffer: [u8; 1024],
    pub InBuffers: DynamicVectorClass_tWinsockBufferType_ptr_,
    pub OutBuffers: DynamicVectorClass_tWinsockBufferType_ptr_,
}
impl Default for WinsockInterfaceClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WinsockInterfaceClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WspipxStubRecord {
    pub SocketCalls: i32,
    pub SocketLastAF: i32,
    pub SocketLastType: i32,
    pub SocketLastProtocol: i32,
    pub SocketResult: u32,
    pub BindCalls: i32,
    pub BindResult: i32,
    pub BindLastNetnum: [u8; 4],
    pub BindLastNodenum: [u8; 6],
    pub BindLastSocket: [u8; 2],
    pub GetSockOptCalls: i32,
    pub GetSockOptResult: i32,
    pub ScriptNetnum: [u8; 4],
    pub ScriptNodenum: [u8; 6],
    pub SetSockOptCalls: i32,
    pub SetSockOptResult: i32,
    pub SetSockOptLastLevel: i32,
    pub SetSockOptLastOptName: i32,
    pub CloseSocketCalls: i32,
    pub GetLastErrorVal: i32,
    pub WSAGetLastErrorVal: i32,
    pub RecvFromCalls: i32,
    pub RecvFromResult: i32,
    pub RecvFill: [u8; 64],
    pub RecvFillLen: i32,
    pub RecvAddrNet: [u8; 4],
    pub RecvAddrNode: [u8; 6],
    pub SendToCalls: i32,
    pub SendToResult: i32,
    pub SendToLastLen: i32,
    pub InitCalls: i32,
    pub InitResult: i32,
    pub ClearErrorCalls: i32,
    pub SetOptionsCalls: i32,
    pub DebugStringCalls: i32,
    pub LastDebug: [c_char; 128],
    pub HtonsCalls: i32,
}
impl Default for WspipxStubRecord {
    fn default() -> Self {
        unsafe {
            WspipxStubRecord {
                SocketCalls: 0_i32,
                SocketLastAF: 0_i32,
                SocketLastType: 0_i32,
                SocketLastProtocol: 0_i32,
                SocketResult: 0_u32,
                BindCalls: 0_i32,
                BindResult: 0_i32,
                BindLastNetnum: [0_u8; 4],
                BindLastNodenum: [0_u8; 6],
                BindLastSocket: [0_u8; 2],
                GetSockOptCalls: 0_i32,
                GetSockOptResult: 0_i32,
                ScriptNetnum: [0_u8; 4],
                ScriptNodenum: [0_u8; 6],
                SetSockOptCalls: 0_i32,
                SetSockOptResult: 0_i32,
                SetSockOptLastLevel: 0_i32,
                SetSockOptLastOptName: 0_i32,
                CloseSocketCalls: 0_i32,
                GetLastErrorVal: 0_i32,
                WSAGetLastErrorVal: 0_i32,
                RecvFromCalls: 0_i32,
                RecvFromResult: 0_i32,
                RecvFill: [0_u8; 64],
                RecvFillLen: 0_i32,
                RecvAddrNet: [0_u8; 4],
                RecvAddrNode: [0_u8; 6],
                SendToCalls: 0_i32,
                SendToResult: 0_i32,
                SendToLastLen: 0_i32,
                InitCalls: 0_i32,
                InitResult: 0_i32,
                ClearErrorCalls: 0_i32,
                SetOptionsCalls: 0_i32,
                DebugStringCalls: 0_i32,
                LastDebug: [(0 as c_char); 128],
                HtonsCalls: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_0_SyncCell<T>(T);
impl<T> std::ops::Deref for record_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_0_SyncCell<T> {}
unsafe impl<T> Send for record_0_SyncCell<T> {}

unsafe fn __static_init_record_0() -> record_0_SyncCell<WspipxStubRecord> {
    record_0_SyncCell(unsafe {  <WspipxStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_0: std::sync::OnceLock<record_0_SyncCell<WspipxStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_0_get() -> &'static WspipxStubRecord {
    &record_0.get_or_init(|| unsafe { __static_init_record_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_0_get_mut() -> &'static mut WspipxStubRecord {
    let cell = record_0.get_or_init(|| unsafe { __static_init_record_0() });
    &mut (*(cell as *const record_0_SyncCell<WspipxStubRecord> as *mut record_0_SyncCell<WspipxStubRecord>)).0
}
impl WinsockInterfaceClass {
pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).WinsockInitialised).write(false);
        (&raw mut (*this).Socket).write(4294967295_u32);
        (&raw mut (*this).ReceiveBuffer).write([0_u8; 1024]);
    }
pub unsafe fn Init(this: *mut Self) -> bool {
        (*record_0_get_mut())
            .InitCalls
            .postfix_inc();
        (*this).WinsockInitialised =
            (((*record_0_get_mut()).InitResult) != (0));
        return (*this).WinsockInitialised;
    }
pub unsafe fn Clear_Socket_Error(this: *mut Self, mut cnc_wspipx_socket: u32) {
        (*record_0_get_mut())
            .ClearErrorCalls
            .postfix_inc();
    }
pub unsafe fn Set_Socket_Options(this: *mut Self) -> bool {
        (*record_0_get_mut())
            .SetOptionsCalls
            .postfix_inc();
        return true;
    }
}

pub unsafe fn cnc_wspipx_socket(mut af: i32, mut type_: i32, mut protocol: i32) -> u32 {
    (*record_0_get_mut())
        .SocketCalls
        .postfix_inc();
    (*record_0_get_mut()).SocketLastAF = af;
    (*record_0_get_mut()).SocketLastType = type_;
    (*record_0_get_mut()).SocketLastProtocol = protocol;
    return ((*record_0_get_mut()).SocketResult as u32);
}
pub unsafe fn cnc_wspipx_bind(mut s: u32, mut addr: *const sockaddr, mut namelen: i32) -> i32 {
    (*record_0_get_mut())
        .BindCalls
        .postfix_inc();
    if !(addr).is_null() {
        let mut ipx: *const SOCKADDR_IPX = (addr as *const SOCKADDR_IPX);
        {
            let mut __tmp_11 = { ((*ipx).sa_netnum.as_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_11,
                    ((*record_0_get_mut())
                        .BindLastNetnum
                        .as_mut_ptr() as *mut c_void),
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            ((*record_0_get_mut())
                .BindLastNetnum
                .as_mut_ptr() as *mut c_void)
        };
        {
            let mut __tmp_12 = { ((*ipx).sa_nodenum.as_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_12,
                    ((*record_0_get_mut())
                        .BindLastNodenum
                        .as_mut_ptr() as *mut c_void),
                    ::std::mem::size_of::<[u8; 6]>(),
                )
            }
            ((*record_0_get_mut())
                .BindLastNodenum
                .as_mut_ptr() as *mut c_void)
        };
        {
            let mut __tmp_13 = { ((&(*ipx).sa_socket as *const u16) as *const c_void) };
            if ::std::mem::size_of::<[u8; 2]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_13,
                    ((*record_0_get_mut())
                        .BindLastSocket
                        .as_mut_ptr() as *mut c_void),
                    ::std::mem::size_of::<[u8; 2]>(),
                )
            }
            ((*record_0_get_mut())
                .BindLastSocket
                .as_mut_ptr() as *mut c_void)
        };
    }
    return (*record_0_get_mut()).BindResult;
}
pub unsafe fn cnc_wspipx_getsockopt(
    mut s: u32,
    mut level: i32,
    mut optname: i32,
    mut optval: *mut c_char,
    mut optlen: *mut i32,
) -> i32 {
    (*record_0_get_mut())
        .GetSockOptCalls
        .postfix_inc();
    if (((*record_0_get_mut()).GetSockOptResult) == (0))
        && (!(optval).is_null())
    {
        let mut data: *mut _IPX_ADDRESS_DATA = (optval as *mut _IPX_ADDRESS_DATA);
        {
            let mut __tmp_14 = { ((*data).netnum.as_mut_ptr() as *mut c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*record_0_get_mut())
                        .ScriptNetnum
                        .as_mut_ptr() as *const c_void),
                    __tmp_14,
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            __tmp_14
        };
        {
            let mut __tmp_15 = { ((*data).nodenum.as_mut_ptr() as *mut c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*record_0_get_mut())
                        .ScriptNodenum
                        .as_mut_ptr() as *const c_void),
                    __tmp_15,
                    ::std::mem::size_of::<[u8; 6]>(),
                )
            }
            __tmp_15
        };
        if !(optlen).is_null() {
            (*optlen) = (::std::mem::size_of::<_IPX_ADDRESS_DATA>() as i32);
        }
    }
    return (*record_0_get_mut()).GetSockOptResult;
}
pub unsafe fn cnc_wspipx_setsockopt(
    mut s: u32,
    mut level: i32,
    mut optname: i32,
    mut optval: *const c_char,
    mut optlen: i32,
) -> i32 {
    (*record_0_get_mut())
        .SetSockOptCalls
        .postfix_inc();
    (*record_0_get_mut()).SetSockOptLastLevel = level;
    (*record_0_get_mut()).SetSockOptLastOptName = optname;
    return (*record_0_get_mut()).SetSockOptResult;
}
pub unsafe fn cnc_wspipx_closesocket(mut s: u32) -> i32 {
    (*record_0_get_mut())
        .CloseSocketCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn cnc_wspipx_htons(mut hostshort: u16) -> u16 {
    (*record_0_get_mut())
        .HtonsCalls
        .postfix_inc();
    return (((((hostshort as i32) & (255)) << (8)) | (((hostshort as i32) >> (8)) & (255)))
        as u16);
}
pub unsafe fn GetLastError() -> i32 {
    return (*record_0_get_mut()).GetLastErrorVal;
}
pub unsafe fn WSAGetLastError() -> i32 {
    return (*record_0_get_mut()).WSAGetLastErrorVal;
}
pub unsafe fn cnc_wspipx_recvfrom(
    mut s: u32,
    mut buf: *mut c_char,
    mut len: i32,
    mut flags: i32,
    mut from: *mut sockaddr,
    mut fromlen: *mut i32,
) -> i32 {
    (*record_0_get_mut())
        .RecvFromCalls
        .postfix_inc();
    if (((*record_0_get_mut()).RecvFromResult) > (0)) {
        let mut n: i32 = (*record_0_get_mut()).RecvFromResult;
        if ((n) > ((*record_0_get_mut()).RecvFillLen)) {
            n = (*record_0_get_mut()).RecvFillLen;
        }
        if ((n) > (len)) {
            n = len;
        }
        if (!(buf).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_16 = { (buf as *mut c_void) };
                let mut __tmp_17 = { (n as usize) };
                if __tmp_17 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*record_0_get_mut())
                            .RecvFill
                            .as_mut_ptr() as *const c_void),
                        __tmp_16,
                        __tmp_17,
                    )
                }
                __tmp_16
            };
        }
        if !(from).is_null() {
            let mut ipx: *mut SOCKADDR_IPX = (from as *mut SOCKADDR_IPX);
            (*ipx).sa_family = 6_u16;
            {
                let mut __tmp_18 = { ((*ipx).sa_netnum.as_mut_ptr() as *mut c_void) };
                if ::std::mem::size_of::<[u8; 4]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*record_0_get_mut())
                            .RecvAddrNet
                            .as_mut_ptr() as *const c_void),
                        __tmp_18,
                        ::std::mem::size_of::<[u8; 4]>(),
                    )
                }
                __tmp_18
            };
            {
                let mut __tmp_19 = { ((*ipx).sa_nodenum.as_mut_ptr() as *mut c_void) };
                if ::std::mem::size_of::<[u8; 6]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*record_0_get_mut())
                            .RecvAddrNode
                            .as_mut_ptr() as *const c_void),
                        __tmp_19,
                        ::std::mem::size_of::<[u8; 6]>(),
                    )
                }
                __tmp_19
            };
        }
        if !(fromlen).is_null() {
            (*fromlen) = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
        }
    }
    return (*record_0_get_mut()).RecvFromResult;
}
pub unsafe fn cnc_wspipx_sendto(
    mut s: u32,
    mut buf: *const c_char,
    mut len: i32,
    mut flags: i32,
    mut to: *const sockaddr,
    mut tolen: i32,
) -> i32 {
    (*record_0_get_mut())
        .SendToCalls
        .postfix_inc();
    (*record_0_get_mut()).SendToLastLen = len;
    return (*record_0_get_mut()).SendToResult;
}
pub unsafe fn OutputDebugString(mut text: *const c_char) {
    (*record_0_get_mut())
        .DebugStringCalls
        .postfix_inc();
    if !(text).is_null() {
        (unsafe {
            cnc_sprintf(
                (*record_0_get_mut())
                    .LastDebug
                    .as_mut_ptr() as *mut c_char,
                c"%s".as_ptr(),
                Box::new([CrtArg::Str(text)]),
            )
        });
    }
}
pub unsafe fn CNC_WSPIPX_Record_Get() -> *mut WspipxStubRecord {
    return (&raw mut (*record_0_get_mut())
        as *mut WspipxStubRecord);
}
pub unsafe fn CNC_WSPIPX_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_0_get_mut())
            as *mut WspipxStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<WspipxStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_0_get_mut())
            as *mut WspipxStubRecord) as *mut c_void)
    };
}
pub unsafe fn CNC_WSPIPX_Socket_Set(mut result: u32) {
    (*record_0_get_mut()).SocketResult = result;
}
pub unsafe fn CNC_WSPIPX_Bind_Set(mut result: i32) {
    (*record_0_get_mut()).BindResult = result;
}
pub unsafe fn CNC_WSPIPX_GetSockOpt_Set(
    mut result: i32,
    mut netnum: *const u8,
    mut nodenum: *const u8,
) {
    (*record_0_get_mut()).GetSockOptResult = result;
    if !(netnum).is_null() {
        {
            let mut __tmp_20 = { (netnum as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_20,
                    ((*record_0_get_mut())
                        .ScriptNetnum
                        .as_mut_ptr() as *mut c_void),
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            ((*record_0_get_mut())
                .ScriptNetnum
                .as_mut_ptr() as *mut c_void)
        };
    }
    if !(nodenum).is_null() {
        {
            let mut __tmp_21 = { (nodenum as *const c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_21,
                    ((*record_0_get_mut())
                        .ScriptNodenum
                        .as_mut_ptr() as *mut c_void),
                    ::std::mem::size_of::<[u8; 6]>(),
                )
            }
            ((*record_0_get_mut())
                .ScriptNodenum
                .as_mut_ptr() as *mut c_void)
        };
    }
}
pub unsafe fn CNC_WSPIPX_SetSockOpt_Set(mut result: i32) {
    (*record_0_get_mut()).SetSockOptResult = result;
}
pub unsafe fn CNC_WSPIPX_GetLastError_Set(mut value: i32) {
    (*record_0_get_mut()).GetLastErrorVal = value;
}
pub unsafe fn CNC_WSPIPX_WSAGetLastError_Set(mut value: i32) {
    (*record_0_get_mut()).WSAGetLastErrorVal = value;
}
pub unsafe fn CNC_WSPIPX_RecvFrom_Set(
    mut result: i32,
    mut fill: *const u8,
    mut fill_len: i32,
    mut netnum: *const u8,
    mut nodenum: *const u8,
) {
    (*record_0_get_mut()).RecvFromResult = result;
    (*record_0_get_mut()).RecvFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = if ((fill_len) > (64)) { 64 } else { fill_len };
        {
            let mut __tmp_22 = { (fill as *const c_void) };
            let mut __tmp_23 = { (n as usize) };
            if __tmp_23 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_22,
                    ((*record_0_get_mut())
                        .RecvFill
                        .as_mut_ptr() as *mut c_void),
                    __tmp_23,
                )
            }
            ((*record_0_get_mut())
                .RecvFill
                .as_mut_ptr() as *mut c_void)
        };
        (*record_0_get_mut()).RecvFillLen = n;
    }
    if !(netnum).is_null() {
        {
            let mut __tmp_24 = { (netnum as *const c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_24,
                    ((*record_0_get_mut())
                        .RecvAddrNet
                        .as_mut_ptr() as *mut c_void),
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            ((*record_0_get_mut())
                .RecvAddrNet
                .as_mut_ptr() as *mut c_void)
        };
    }
    if !(nodenum).is_null() {
        {
            let mut __tmp_25 = { (nodenum as *const c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_25,
                    ((*record_0_get_mut())
                        .RecvAddrNode
                        .as_mut_ptr() as *mut c_void),
                    ::std::mem::size_of::<[u8; 6]>(),
                )
            }
            ((*record_0_get_mut())
                .RecvAddrNode
                .as_mut_ptr() as *mut c_void)
        };
    }
}
pub unsafe fn CNC_WSPIPX_SendTo_Set(mut result: i32) {
    (*record_0_get_mut()).SendToResult = result;
}
pub unsafe fn CNC_WSPIPX_Init_Set(mut result: i32) {
    (*record_0_get_mut()).InitResult = result;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
impl DynamicVectorClass_tWinsockBufferType_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Add(this: *mut Self, mut item: *mut tWinsockBufferType) {
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) {
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return;
        }
        {
            let mut i: i32 = index;
            'loop_: while (((i) + (1)) < ((*this).Count_)) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        (*this).Count_.postfix_dec();
    }
    pub unsafe fn operator_index_5(
        this: *mut Self,
        mut index: i32,
    ) -> *mut *mut tWinsockBufferType {
        return &mut (*this).Items[(index) as usize];
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXInterfaceClass {
    pub WinsockInitialised: bool,
    pub Socket: u32,
    pub ReceiveBuffer: [u8; 1024],
    pub InBuffers: DynamicVectorClass_tWinsockBufferType_ptr_,
    pub OutBuffers: DynamicVectorClass_tWinsockBufferType_ptr_,
    pub BroadcastNet: [u8; 4],
    pub BroadcastNode: [u8; 6],
    pub MyNode: [u8; 6],
    pub IPXSocketNumber: u32,
}
impl IPXInterfaceClass {
pub unsafe fn construct(this: *mut Self) {
        WinsockInterfaceClass::construct(this as *mut WinsockInterfaceClass as *mut WinsockInterfaceClass);
        (&raw mut (*this).BroadcastNet).write([255_u8; 4]);
        (&raw mut (*this).BroadcastNode).write([255_u8; 6]);
        (&raw mut (*this).MyNode).write([255_u8; 6]);
        (&raw mut (*this).IPXSocketNumber).write(0_u32);
    }
pub unsafe fn Get_Protocol(this: *mut Self) -> tProtocolEnum {
        return (tProtocolEnum_PROTOCOL_IPX);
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
        let mut IpxData: _IPX_ADDRESS_DATA = <_IPX_ADDRESS_DATA>::default();
        s = (unsafe { cnc_wspipx_socket(6, 2, 1000) });
        if ((s) == ((-1_i32) as u32)) {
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
        Addr.sa_family = 6_u16;
        let mut err: i32 = (unsafe {
            cnc_wspipx_bind(
                s,
                ((&mut Addr as *mut SOCKADDR_IPX) as *mut sockaddr).cast_const(),
                cbAddr,
            )
        });
        if ((err) == (-1_i32)) {
            (unsafe { cnc_wspipx_closesocket(s) });
            return (false);
        }
        {
            let mut __tmp_4 = { ((&mut IpxData as *mut _IPX_ADDRESS_DATA) as *mut c_void) };
            let mut byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<_IPX_ADDRESS_DATA>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        IpxData.adapternum = card_number;
        cbOpt = (::std::mem::size_of::<_IPX_ADDRESS_DATA>() as i32);
        err = (unsafe {
            cnc_wspipx_getsockopt(
                s,
                1000,
                16391,
                ((&mut IpxData as *mut _IPX_ADDRESS_DATA) as *mut c_char),
                (&mut cbOpt as *mut i32),
            )
        });
        if ((err) == (-1_i32)) {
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
            if !(unsafe { WinsockInterfaceClass::Init(this as *mut WinsockInterfaceClass) }) {
                return (false);
            };
        }
        (*this).IPXSocketNumber = socketnum;
        addr.sa_family = 6_u16;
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
        if (((*this).Socket) == (!0_u32 as u32)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to create IPX socket - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { GetLastError() }).into()]),
                )
            });
            (unsafe { OutputDebugString((out.as_mut_ptr()).cast_const()) });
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
                ((&mut addr as *mut SOCKADDR_IPX) as *const sockaddr),
                16,
            )
        }) == (-1_i32))
        {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: IPX socket bind failed with error code %d.\n".as_ptr(),
                    Box::new([(unsafe { GetLastError() }).into()]),
                )
            });
            (unsafe { OutputDebugString((out.as_mut_ptr()).cast_const()) });
            (unsafe { cnc_wspipx_closesocket((*this).Socket) });
            return (false);
        }
        let mut optval: u32 = (true as u32);
        let mut packet_type: i32 = 4;
        if ((unsafe {
            let _optval: *const c_char =
                ((&mut optval as *mut u32) as *mut c_char).cast_const();
            let _optlen: i32 = (::std::mem::size_of::<u32>() as i32);
            cnc_wspipx_setsockopt((*this).Socket, 65535, 32, _optval, _optlen)
        }) == (-1_i32))
        {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX socket option SO_BROADCAST - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { GetLastError() }).into()]),
                )
            });
            (unsafe { OutputDebugString((out.as_mut_ptr()).cast_const()) });
        }
        err = (unsafe {
            let _optval: *const c_char =
                ((&mut packet_type as *mut i32) as *mut c_char).cast_const();
            let _optlen: i32 = (::std::mem::size_of::<i32>() as i32);
            cnc_wspipx_setsockopt((*this).Socket, 1000, 16384, _optval, _optlen)
        });
        if ((err as u32) == (!0_u32 as u32)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX protocol option IPX_PTYPE - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { GetLastError() }).into()]),
                )
            });
            (unsafe { OutputDebugString((out.as_mut_ptr()).cast_const()) });
        }
        err = (unsafe {
            let _optval: *const c_char =
                ((&mut packet_type as *mut i32) as *mut c_char).cast_const();
            let _optlen: i32 = (::std::mem::size_of::<i32>() as i32);
            cnc_wspipx_setsockopt((*this).Socket, 1000, 16385, _optval, _optlen)
        });
        if ((err as u32) == (!0_u32 as u32)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX protocol option IPX_FILTERTYPE - error code %d.\n"
                        .as_ptr(),
                    Box::new([(unsafe { GetLastError() }).into()]),
                )
            });
            (unsafe { OutputDebugString((out.as_mut_ptr()).cast_const()) });
        }
        (unsafe { WinsockInterfaceClass::Set_Socket_Options(this as *mut WinsockInterfaceClass) });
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
            return (1);
        }
        'switch: {
            match { (((lParam) >> (16)) & (65535)) } {
                __v if __v == 1 => {
                    rc = ((lParam) & (65535));
                    if ((rc) != (0)) {
                        (unsafe {
                            let _socket: u32 = (*this).Socket;
                            WinsockInterfaceClass::Clear_Socket_Error(this as *mut WinsockInterfaceClass, _socket)
                        });
                        return (0);
                    }
                    addr_len = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
                    rc = (unsafe {
                        let _s: u32 = (*this).Socket;
                        let _buf: *mut c_char =
                            ((*this).ReceiveBuffer.as_mut_ptr() as *mut c_char);
                        let _len: i32 = (::std::mem::size_of::<[u8; 1024]>() as i32);
                        cnc_wspipx_recvfrom(
                            _s,
                            _buf,
                            _len,
                            0,
                            ((&mut addr as *mut SOCKADDR_IPX) as *mut sockaddr),
                            (&mut addr_len as *mut i32),
                        )
                    });
                    if ((rc) == (-1_i32)) {
                        if ((unsafe { WSAGetLastError() }) != (10035)) {
                            (unsafe {
                                let _socket: u32 = (*this).Socket;
                                WinsockInterfaceClass::Clear_Socket_Error(this as *mut WinsockInterfaceClass, _socket)
                            });
                        }
                        return (0);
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
                        if (!({
                            let mut sa = core::slice::from_raw_parts(
                                (netnum.as_mut_ptr() as *const c_void) as *const u8,
                                ::std::mem::size_of::<[u8; 4]>(),
                            );
                            let mut sb = core::slice::from_raw_parts(
                                ((*this).BroadcastNet.as_mut_ptr() as *const c_void)
                                    as *const u8,
                                ::std::mem::size_of::<[u8; 4]>(),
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
                            && (!({
                                let mut sa = core::slice::from_raw_parts(
                                    (nodenum.as_mut_ptr() as *const c_void) as *const u8,
                                    ::std::mem::size_of::<[u8; 6]>(),
                                );
                                let mut sb = core::slice::from_raw_parts(
                                    ((*this).MyNode.as_mut_ptr() as *const c_void)
                                        as *const u8,
                                    ::std::mem::size_of::<[u8; 6]>(),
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
                            return (0);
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
                        (unsafe {
                            DynamicVectorClass_tWinsockBufferType_ptr_::Add(
                                &raw mut (*this).InBuffers,
                                packet,
                            )
                        });
                    }
                    return (0);
                }
                __v if __v == 2 => {
                    rc = ((lParam) & (65535));
                    if ((rc) != (0)) {
                        (unsafe {
                            let _socket: u32 = (*this).Socket;
                            WinsockInterfaceClass::Clear_Socket_Error(this as *mut WinsockInterfaceClass, _socket)
                        });
                        return (0);
                    }
                    'loop_: while ((unsafe {
                        DynamicVectorClass_tWinsockBufferType_ptr_::Count(
                            &raw const (*this).OutBuffers,
                        )
                    }) != (0))
                    {
                        let mut packetnum: i32 = 0;
                        packet = (*(unsafe {
                            DynamicVectorClass_tWinsockBufferType_ptr_::operator_index_5(
                                &raw mut (*this).OutBuffers,
                                packetnum,
                            )
                        }));
                        addr.sa_family = 6_u16;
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
                            let _to: *const sockaddr =
                                ((&mut addr as *mut SOCKADDR_IPX) as *mut sockaddr).cast_const();
                            let _tolen: i32 = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
                            cnc_wspipx_sendto((*this).Socket, _buf, _len, 0, _to, _tolen)
                        });
                        if ((rc) == (-1_i32)) {
                            if ((unsafe { WSAGetLastError() }) != (10035)) {
                                (unsafe {
                                    let _socket: u32 = (*this).Socket;
                                    WinsockInterfaceClass::Clear_Socket_Error(this as *mut WinsockInterfaceClass, _socket)
                                });
                                break;
                            }
                        }
                        (unsafe {
                            DynamicVectorClass_tWinsockBufferType_ptr_::Delete(
                                &raw mut (*this).OutBuffers,
                                packetnum,
                            )
                        });
                        {
                            let mut __p = packet;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    return (0);
                }
                _ => {}
            }
        };
        return (0);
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

pub unsafe fn __cpp2rust_init_globals() {
    *record_0_get();
}
