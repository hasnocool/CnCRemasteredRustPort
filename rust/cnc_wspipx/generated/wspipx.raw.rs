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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub struct SOCKADDR_IPX {
    pub sa_family: u16,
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {
    pub NetworkNumber: [u8; 4],
    pub NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn Set_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_1 = { (net as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_3 = { (node as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, ::std::mem::size_of::<[u8; 6]>())
            }
            __tmp_2
        };
    }
    pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_4 = { (net as *mut ::libc::c_void) };
            let mut __tmp_5 = { ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, ::std::mem::size_of::<[u8; 4]>())
            }
            __tmp_4
        };
        {
            let mut __tmp_6 = { (node as *mut ::libc::c_void) };
            let mut __tmp_7 = { ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, ::std::mem::size_of::<[u8; 6]>())
            }
            __tmp_6
        };
    }
}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NetworkNumber).write([0_u8; 4]);
        (&raw mut (*this).NodeAddress).write([0_u8; 6]);
        {
            let mut __tmp_8 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_8 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_8
        };
        {
            let mut __tmp_9 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_9 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 6]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_9
        };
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
pub struct DynamicVectorClass_tWinsockBufferType_ptr_ {
    pub Items: [*mut tWinsockBufferType; 16],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_tWinsockBufferType_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for DynamicVectorClass_tWinsockBufferType_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_tWinsockBufferType_ptr_ =
                    <DynamicVectorClass_tWinsockBufferType_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WinsockInterfaceClass {
    pub WinsockInitialised: bool,
    pub Socket: u32,
    pub ReceiveBuffer: [u8; 1024],
    pub InBuffers: DynamicVectorClass_tWinsockBufferType_ptr_,
    pub OutBuffers: DynamicVectorClass_tWinsockBufferType_ptr_,
}
impl DefaultConstructibleUnsafe for WinsockInterfaceClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).WinsockInitialised).write(false);
        (&raw mut (*this).Socket).write((!0_u32 as u32));
        (&raw mut (*this).ReceiveBuffer).write([0_u8; 1024]);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).InBuffers);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).OutBuffers);
        {
            let mut __tmp_10 = { ((*this).ReceiveBuffer.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_10 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 1024]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_10
        };
    }
}
impl Default for WinsockInterfaceClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WinsockInterfaceClass = <WinsockInterfaceClass>::zero_init();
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
)]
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
    pub LastDebug: [libc::c_char; 128],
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
                LastDebug: [(0 as libc::c_char); 128],
                HtonsCalls: 0_i32,
            }
        }
    }
}
pub static mut record_0: std::cell::LazyCell<WspipxStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <WspipxStubRecord>::default() });
impl WinsockInterfaceClass {
    pub unsafe fn Init(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .InitCalls
            .postfix_inc();
        (*this).WinsockInitialised =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InitResult) != (0));
        return (*this).WinsockInitialised;
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Clear_Socket_Error(this: *mut Self, mut cnc_wspipx_socket: u32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .ClearErrorCalls
            .postfix_inc();
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Set_Socket_Options(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .SetOptionsCalls
            .postfix_inc();
        return true;
    }
}
pub unsafe fn cnc_wspipx_socket_1(mut af: i32, mut type_: i32, mut protocol: i32) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .SocketCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SocketLastAF = af;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SocketLastType = type_;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SocketLastProtocol = protocol;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SocketResult as u32);
}
pub unsafe fn cnc_wspipx_bind_2(mut s: u32, mut addr: *const sockaddr, mut namelen: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .BindCalls
        .postfix_inc();
    if !(addr).is_null() {
        let mut ipx: *const SOCKADDR_IPX = (addr as *const SOCKADDR_IPX);
        {
            let mut __tmp_11 = { ((*ipx).sa_netnum.as_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_11,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .BindLastNetnum
                        .as_mut_ptr() as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .BindLastNetnum
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        {
            let mut __tmp_12 = { ((*ipx).sa_nodenum.as_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_12,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .BindLastNodenum
                        .as_mut_ptr() as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 6]>(),
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .BindLastNodenum
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        {
            let mut __tmp_13 = { ((&(*ipx).sa_socket as *const u16) as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 2]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_13,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .BindLastSocket
                        .as_mut_ptr() as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 2]>(),
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .BindLastSocket
                .as_mut_ptr() as *mut ::libc::c_void)
        };
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).BindResult;
}
pub unsafe fn cnc_wspipx_getsockopt_3(
    mut s: u32,
    mut level: i32,
    mut optname: i32,
    mut optval: *mut libc::c_char,
    mut optlen: *mut i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .GetSockOptCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).GetSockOptResult) == (0))
        && (!(optval).is_null())
    {
        let mut data: *mut _IPX_ADDRESS_DATA = (optval as *mut _IPX_ADDRESS_DATA);
        {
            let mut __tmp_14 = { ((*data).netnum.as_mut_ptr() as *mut ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .ScriptNetnum
                        .as_mut_ptr() as *const ::libc::c_void),
                    __tmp_14,
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            __tmp_14
        };
        {
            let mut __tmp_15 = { ((*data).nodenum.as_mut_ptr() as *mut ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .ScriptNodenum
                        .as_mut_ptr() as *const ::libc::c_void),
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
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).GetSockOptResult;
}
pub unsafe fn cnc_wspipx_setsockopt_4(
    mut s: u32,
    mut level: i32,
    mut optname: i32,
    mut optval: *const libc::c_char,
    mut optlen: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .SetSockOptCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SetSockOptLastLevel = level;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SetSockOptLastOptName = optname;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SetSockOptResult;
}
pub unsafe fn cnc_wspipx_closesocket_5(mut s: u32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .CloseSocketCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn cnc_wspipx_htons_6(mut hostshort: u16) -> u16 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .HtonsCalls
        .postfix_inc();
    return (((((hostshort as i32) & (255)) << (8)) | (((hostshort as i32) >> (8)) & (255)))
        as u16);
}
pub unsafe fn GetLastError_7() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).GetLastErrorVal;
}
pub unsafe fn WSAGetLastError_8() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WSAGetLastErrorVal;
}
pub unsafe fn cnc_wspipx_recvfrom_9(
    mut s: u32,
    mut buf: *mut libc::c_char,
    mut len: i32,
    mut flags: i32,
    mut from: *mut sockaddr,
    mut fromlen: *mut i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .RecvFromCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).RecvFromResult) > (0)) {
        let mut n: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).RecvFromResult;
        if ((n) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).RecvFillLen)) {
            n = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).RecvFillLen;
        }
        if ((n) > (len)) {
            n = len;
        }
        if (!(buf).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_16 = { (buf as *mut ::libc::c_void) };
                let mut __tmp_17 = { (n as usize) };
                if __tmp_17 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                            .RecvFill
                            .as_mut_ptr() as *const ::libc::c_void),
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
                let mut __tmp_18 = { ((*ipx).sa_netnum.as_mut_ptr() as *mut ::libc::c_void) };
                if ::std::mem::size_of::<[u8; 4]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                            .RecvAddrNet
                            .as_mut_ptr() as *const ::libc::c_void),
                        __tmp_18,
                        ::std::mem::size_of::<[u8; 4]>(),
                    )
                }
                __tmp_18
            };
            {
                let mut __tmp_19 = { ((*ipx).sa_nodenum.as_mut_ptr() as *mut ::libc::c_void) };
                if ::std::mem::size_of::<[u8; 6]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                            .RecvAddrNode
                            .as_mut_ptr() as *const ::libc::c_void),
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
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).RecvFromResult;
}
pub unsafe fn cnc_wspipx_sendto_10(
    mut s: u32,
    mut buf: *const libc::c_char,
    mut len: i32,
    mut flags: i32,
    mut to: *const sockaddr,
    mut tolen: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .SendToCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SendToLastLen = len;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SendToResult;
}
pub unsafe fn OutputDebugString_11(mut text: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .DebugStringCalls
        .postfix_inc();
    if !(text).is_null() {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastDebug
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (text),
            )
        });
    }
}
pub unsafe fn CNC_WSPIPX_Record_Get_12() -> *mut WspipxStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        as *mut WspipxStubRecord);
}
pub unsafe fn CNC_WSPIPX_Record_Reset_13() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            as *mut WspipxStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<WspipxStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            as *mut WspipxStubRecord) as *mut ::libc::c_void)
    };
}
pub unsafe fn CNC_WSPIPX_Socket_Set_14(mut result: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SocketResult = result;
}
pub unsafe fn CNC_WSPIPX_Bind_Set_15(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).BindResult = result;
}
pub unsafe fn CNC_WSPIPX_GetSockOpt_Set_16(
    mut result: i32,
    mut netnum: *const u8,
    mut nodenum: *const u8,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).GetSockOptResult = result;
    if !(netnum).is_null() {
        {
            let mut __tmp_20 = { (netnum as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_20,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .ScriptNetnum
                        .as_mut_ptr() as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .ScriptNetnum
                .as_mut_ptr() as *mut ::libc::c_void)
        };
    }
    if !(nodenum).is_null() {
        {
            let mut __tmp_21 = { (nodenum as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_21,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .ScriptNodenum
                        .as_mut_ptr() as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 6]>(),
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .ScriptNodenum
                .as_mut_ptr() as *mut ::libc::c_void)
        };
    }
}
pub unsafe fn CNC_WSPIPX_SetSockOpt_Set_17(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SetSockOptResult = result;
}
pub unsafe fn CNC_WSPIPX_GetLastError_Set_18(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).GetLastErrorVal = value;
}
pub unsafe fn CNC_WSPIPX_WSAGetLastError_Set_19(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WSAGetLastErrorVal = value;
}
pub unsafe fn CNC_WSPIPX_RecvFrom_Set_20(
    mut result: i32,
    mut fill: *const u8,
    mut fill_len: i32,
    mut netnum: *const u8,
    mut nodenum: *const u8,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).RecvFromResult = result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).RecvFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = if ((fill_len) > (64)) { 64 } else { fill_len };
        {
            let mut __tmp_22 = { (fill as *const ::libc::c_void) };
            let mut __tmp_23 = { (n as usize) };
            if __tmp_23 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_22,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .RecvFill
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_23,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .RecvFill
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).RecvFillLen = n;
    }
    if !(netnum).is_null() {
        {
            let mut __tmp_24 = { (netnum as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 4]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_24,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .RecvAddrNet
                        .as_mut_ptr() as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 4]>(),
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .RecvAddrNet
                .as_mut_ptr() as *mut ::libc::c_void)
        };
    }
    if !(nodenum).is_null() {
        {
            let mut __tmp_25 = { (nodenum as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 6]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_25,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .RecvAddrNode
                        .as_mut_ptr() as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 6]>(),
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .RecvAddrNode
                .as_mut_ptr() as *mut ::libc::c_void)
        };
    }
}
pub unsafe fn CNC_WSPIPX_SendTo_Set_21(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).SendToResult = result;
}
pub unsafe fn CNC_WSPIPX_Init_Set_22(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InitResult = result;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXInterfaceClass {
    BroadcastNet: [u8; 4],
    BroadcastNode: [u8; 6],
    MyNode: [u8; 6],
    IPXSocketNumber: u32,
}
impl IPXInterfaceClass {
    pub unsafe fn Get_Protocol(this: *mut Self) -> tProtocolEnum {
        return (tProtocolEnum_PROTOCOL_IPX);
    }
    pub unsafe fn Protocol_Event_Message(this: *mut Self) -> i32 {
        return ((1024) + (115));
    }
}
impl DefaultConstructibleUnsafe for IPXInterfaceClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).BroadcastNet).write([0_u8; 4]);
        (&raw mut (*this).BroadcastNode).write([0_u8; 6]);
        (&raw mut (*this).MyNode).write([0_u8; 6]);
        (&raw mut (*this).IPXSocketNumber).write(0_u32);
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
        let mut IpxData: _IPX_ADDRESS_DATA = <_IPX_ADDRESS_DATA>::default();
        s = (unsafe { cnc_wspipx_socket_1(6, libc::SOCK_DGRAM, 1000) });
        if ((s) == ((-1_i32) as u32)) {
            assert!(((s) != ((-1_i32) as u32)));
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
        Addr.sa_family = 6_u16;
        let mut err: i32 = (unsafe {
            cnc_wspipx_bind_2(
                s,
                ((&mut Addr as *mut SOCKADDR_IPX) as *mut sockaddr).cast_const(),
                cbAddr,
            )
        });
        if ((err) == (-1_i32)) {
            assert!(((err) != (-1_i32)));
            (unsafe { cnc_wspipx_closesocket_5(s) });
            return (false);
        }
        {
            let mut __tmp_4 = { ((&mut IpxData as *mut _IPX_ADDRESS_DATA) as *mut ::libc::c_void) };
            let byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<_IPX_ADDRESS_DATA>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        IpxData.adapternum = card_number;
        cbOpt = (::std::mem::size_of::<_IPX_ADDRESS_DATA>() as i32);
        err = (unsafe {
            cnc_wspipx_getsockopt_3(
                s,
                1000,
                16391,
                ((&mut IpxData as *mut _IPX_ADDRESS_DATA) as *mut libc::c_char),
                (&mut cbOpt as *mut i32),
            )
        });
        if ((err) == (-1_i32)) {
            assert!(((err) != (-1_i32)));
            (unsafe { cnc_wspipx_closesocket_5(s) });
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
        (unsafe { cnc_wspipx_closesocket_5(s) });
        return (true);
    }
}
impl IPXInterfaceClass {
    pub unsafe fn Open_Socket(this: *mut Self, mut socketnum: u32) -> bool {
        let mut addr: SOCKADDR_IPX = <SOCKADDR_IPX>::default();
        let mut delay: bool = true;
        let mut err: i32 = 0_i32;
        if !((*this).WinsockInitialised) {
            if !(unsafe { WinsockInterfaceClass::Init(this) }) {
                return (false);
            };
        }
        (*this).IPXSocketNumber = socketnum;
        addr.sa_family = 6_u16;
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
        addr.sa_socket = (unsafe { cnc_wspipx_htons_6((socketnum as u16)) });
        (*this).Socket = (unsafe { cnc_wspipx_socket_1(6, libc::SOCK_DGRAM, 1000) });
        if (((*this).Socket) == (!0_u32 as u32)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_23(
                    out.as_mut_ptr(),
                    c"TS: Failed to create IPX socket - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { GetLastError_7() }).into()]),
                )
            });
            (unsafe { OutputDebugString_11((out.as_mut_ptr()).cast_const()) });
            assert!((((*this).Socket) != (!0_u32 as u32)));
            (unsafe { cnc_wspipx_closesocket_5((*this).Socket) });
            return (false);
        }
        if !(unsafe {
            IPXInterfaceClass::Get_Network_Card_Address(this, 0, (&mut addr as *mut SOCKADDR_IPX))
        }) {
            (unsafe { cnc_wspipx_closesocket_5((*this).Socket) });
            return (false);
        }
        if ((unsafe {
            cnc_wspipx_bind_2(
                (*this).Socket,
                ((&mut addr as *mut SOCKADDR_IPX) as *const sockaddr),
                16,
            )
        }) == (-1_i32))
        {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_23(
                    out.as_mut_ptr(),
                    c"TS: IPX socket bind failed with error code %d.\n".as_ptr(),
                    Box::new([(unsafe { GetLastError_7() }).into()]),
                )
            });
            (unsafe { OutputDebugString_11((out.as_mut_ptr()).cast_const()) });
            assert!(false);
            (unsafe { cnc_wspipx_closesocket_5((*this).Socket) });
            return (false);
        }
        let mut optval: u32 = (true as u32);
        let mut packet_type: i32 = 4;
        if ((unsafe {
            let _optval: *const libc::c_char =
                ((&mut optval as *mut u32) as *mut libc::c_char).cast_const();
            let _optlen: i32 = (::std::mem::size_of::<u32>() as i32);
            cnc_wspipx_setsockopt_4((*this).Socket, libc::SOL_SOCKET, 32, _optval, _optlen)
        }) == (-1_i32))
        {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_23(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX socket option SO_BROADCAST - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { GetLastError_7() }).into()]),
                )
            });
            (unsafe { OutputDebugString_11((out.as_mut_ptr()).cast_const()) });
            assert!(false);
        }
        err = (unsafe {
            let _optval: *const libc::c_char =
                ((&mut packet_type as *mut i32) as *mut libc::c_char).cast_const();
            let _optlen: i32 = (::std::mem::size_of::<i32>() as i32);
            cnc_wspipx_setsockopt_4((*this).Socket, 1000, 16384, _optval, _optlen)
        });
        if ((err as u32) == (!0_u32 as u32)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_23(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX protocol option IPX_PTYPE - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { GetLastError_7() }).into()]),
                )
            });
            (unsafe { OutputDebugString_11((out.as_mut_ptr()).cast_const()) });
            assert!(((err as u32) != (!0_u32 as u32)));
        }
        err = (unsafe {
            let _optval: *const libc::c_char =
                ((&mut packet_type as *mut i32) as *mut libc::c_char).cast_const();
            let _optlen: i32 = (::std::mem::size_of::<i32>() as i32);
            cnc_wspipx_setsockopt_4((*this).Socket, 1000, 16385, _optval, _optlen)
        });
        if ((err as u32) == (!0_u32 as u32)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_23(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX protocol option IPX_FILTERTYPE - error code %d.\n"
                        .as_ptr(),
                    Box::new([(unsafe { GetLastError_7() }).into()]),
                )
            });
            (unsafe { OutputDebugString_11((out.as_mut_ptr()).cast_const()) });
            assert!(((err as u32) != (!0_u32 as u32)));
        }
        (unsafe { WinsockInterfaceClass::Set_Socket_Options(this) });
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
                            WinsockInterfaceClass::Clear_Socket_Error(this, _socket)
                        });
                        return (0);
                    }
                    addr_len = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
                    rc = (unsafe {
                        let _s: u32 = (*this).Socket;
                        let _buf: *mut libc::c_char =
                            ((*this).ReceiveBuffer.as_mut_ptr() as *mut libc::c_char);
                        let _len: i32 = (::std::mem::size_of::<[u8; 1024]>() as i32);
                        cnc_wspipx_recvfrom_9(
                            _s,
                            _buf,
                            _len,
                            0,
                            ((&mut addr as *mut SOCKADDR_IPX) as *mut sockaddr),
                            (&mut addr_len as *mut i32),
                        )
                    });
                    if ((rc) == (-1_i32)) {
                        if ((unsafe { WSAGetLastError_8() }) != (10035)) {
                            (unsafe {
                                let _socket: u32 = (*this).Socket;
                                WinsockInterfaceClass::Clear_Socket_Error(this, _socket)
                            });
                        }
                        return (0);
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
                        if (!({
                            let sa = core::slice::from_raw_parts(
                                (netnum.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                                ::std::mem::size_of::<[u8; 4]>(),
                            );
                            let sb = core::slice::from_raw_parts(
                                ((*this).BroadcastNet.as_mut_ptr() as *const ::libc::c_void)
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
                                let sa = core::slice::from_raw_parts(
                                    (nodenum.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                                    ::std::mem::size_of::<[u8; 6]>(),
                                );
                                let sb = core::slice::from_raw_parts(
                                    ((*this).MyNode.as_mut_ptr() as *const ::libc::c_void)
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
                            WinsockInterfaceClass::Clear_Socket_Error(this, _socket)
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
                            (unsafe { cnc_wspipx_htons_6(((*this).IPXSocketNumber as u16)) });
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
                            let _to: *const sockaddr =
                                ((&mut addr as *mut SOCKADDR_IPX) as *mut sockaddr).cast_const();
                            let _tolen: i32 = (::std::mem::size_of::<SOCKADDR_IPX>() as i32);
                            cnc_wspipx_sendto_10((*this).Socket, _buf, _len, 0, _to, _tolen)
                        });
                        if ((rc) == (-1_i32)) {
                            if ((unsafe { WSAGetLastError_8() }) != (10035)) {
                                (unsafe {
                                    let _socket: u32 = (*this).Socket;
                                    WinsockInterfaceClass::Clear_Socket_Error(this, _socket)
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
                            let __p = packet;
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_0);
}
