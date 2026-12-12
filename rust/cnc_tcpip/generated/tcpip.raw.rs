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
    pub h_addr: *mut libc::c_char,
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
pub struct LINGER {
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
    Default,
)]
pub struct WSAData {
    pub wVersion: u16,
    pub wHighVersion: u16,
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CNC_TCPIP_Record {
    pub WsaStartupCalls: i32,
    pub WsaStartupResult: i32,
    pub WsaVersion: u16,
    pub WsacleanupCalls: i32,
    pub CancelCalls: i32,
    pub CancelLast: *mut ::libc::c_void,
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
    pub AsyncResult: *mut ::libc::c_void,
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
pub static mut MainWindow_1: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut keyboard_instance_2: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut Keyboard_0: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut keyboard_instance_2))
            as *mut KeyboardClass)
    });
pub static mut PlanetWestwoodIPAddress_3: std::cell::LazyCell<[libc::c_char; 40]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"206.154.108.87\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0")
    });
pub static mut PlanetWestwoodPortNumber_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1234 });
pub static mut PlanetWestwoodIsHost_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut record_6: std::cell::LazyCell<CNC_TCPIP_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_TCPIP_Record>::default() });
impl KeyboardClass {
    pub unsafe fn Check(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
            .KeyboardChecks
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).KeyboardResult);
    }
}
pub unsafe fn WSAStartup_7(mut version: u16, mut data: *mut WSAData) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .WsaStartupCalls
        .postfix_inc();
    if !(data).is_null() {
        (*data).wVersion = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).WsaVersion;
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).WsaStartupResult);
}
pub unsafe fn WSACleanup_8() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .WsacleanupCalls
        .postfix_inc();
    return (0);
}
pub unsafe fn WSACancelAsyncRequest_9(mut request: *mut ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .CancelCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).CancelLast = request;
    return (0);
}
pub unsafe fn cnc_tcpip_socket_10(mut family: i32, mut type_: i32, mut protocol: i32) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .SocketCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SocketFamily = family;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SocketType = type_;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SocketProtocol = protocol;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SocketResult as u32);
}
pub unsafe fn cnc_tcpip_bind_11(mut sock: u32, mut addr: *mut sockaddr, mut addrlen: i32) -> i32 {
    let mut in_: *mut sockaddr_in = (addr as *mut sockaddr_in);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .BindCalls
        .postfix_inc();
    if !(in_).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).BindPort = (*in_).sin_port;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).BindAddr =
            (*in_).sin_addr.s_addr;
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).BindResult);
}
pub unsafe fn cnc_tcpip_setsockopt_12(
    mut sock: u32,
    mut level: i32,
    mut optname: i32,
    mut optval: *const libc::c_char,
    mut optlen: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .SetsockoptCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SetsockoptLevel = level;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SetsockoptOptname = optname;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SetsockoptValue = 0;
    if (!(optval).is_null()) && ((optlen) >= (4)) {
        {
            let mut __tmp_0 = { (optval as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
                        .SetsockoptValue as *mut i32) as *mut ::libc::c_void),
                    4_usize,
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SetsockoptValue
                as *mut i32) as *mut ::libc::c_void)
        };
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SetsockoptResult);
}
pub unsafe fn cnc_tcpip_getsockopt_13(
    mut sock: u32,
    mut level: i32,
    mut optname: i32,
    mut optval: *mut libc::c_char,
    mut optlen: *mut i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .GetsockoptCalls
        .postfix_inc();
    if ((!(optval).is_null()) && (!(optlen).is_null())) && ((*optlen) >= (4)) {
        {
            let mut __tmp_1 = { (optval as *mut ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
                        .GetsockoptValue as *mut u32)
                        as *const ::libc::c_void),
                    __tmp_1,
                    4_usize,
                )
            }
            __tmp_1
        };
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).GetsockoptResult);
}
pub unsafe fn cnc_tcpip_accept_14(
    mut sock: u32,
    mut addr: *mut sockaddr,
    mut addrlen: *mut i32,
) -> u32 {
    let mut in_: *mut sockaddr_in = (addr as *mut sockaddr_in);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .AcceptCalls
        .postfix_inc();
    if !(in_).is_null() {
        (*in_).sin_family = 2_u16;
        (*in_).sin_port = (unsafe { cnc_tcpip_htons_15(4000_u16) });
        (*in_).sin_addr.s_addr =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AcceptAddr;
    }
    if !(addrlen).is_null() {
        (*addrlen) = (::std::mem::size_of::<sockaddr_in>() as i32);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AcceptResult as u32);
}
pub unsafe fn cnc_tcpip_closesocket_16(mut sock: u32) -> i32 {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).CloseSocketCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).CloseSocketLast
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).CloseSocketCalls)
                as usize] = sock;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .CloseSocketCalls
        .postfix_inc();
    return (0);
}
pub unsafe fn WSAAsyncGetHostByAddr_17(
    mut window: *mut ::libc::c_void,
    mut msg: u32,
    mut addr: *const libc::c_char,
    mut len: i32,
    mut type_: i32,
    mut buf: *mut libc::c_char,
    mut buflen: i32,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .AsyncGetByAddrCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncLastLen = len;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncLastType = type_;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncResult
        as *mut ::libc::c_void);
}
pub unsafe fn WSAAsyncGetHostByName_18(
    mut window: *mut ::libc::c_void,
    mut msg: u32,
    mut name: *mut libc::c_char,
    mut buf: *mut libc::c_char,
    mut buflen: i32,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .AsyncGetByNameCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncResult
        as *mut ::libc::c_void);
}
pub unsafe fn WSAAsyncSelect_19(
    mut sock: u32,
    mut window: *mut ::libc::c_void,
    mut msg: u32,
    mut event: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .AsyncSelectCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncSelectSocket = sock;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncSelectMsg = msg;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncSelectEvent = event;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncSelectResult);
}
pub unsafe fn cnc_tcpip_recvfrom_20(
    mut sock: u32,
    mut buf: *mut libc::c_char,
    mut len: i32,
    mut flags: i32,
    mut from: *mut sockaddr,
    mut fromlen: *mut i32,
) -> i32 {
    let mut in_: *mut sockaddr_in = (from as *mut sockaddr_in);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .RecvfromCalls
        .postfix_inc();
    if !(in_).is_null() {
        (*in_).sin_family = 2_u16;
        (*in_).sin_addr.s_addr =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvfromAddr;
    }
    if !(fromlen).is_null() {
        (*fromlen) = (::std::mem::size_of::<sockaddr_in>() as i32);
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvfromResult) > (0))
        && (!(buf).is_null())
    {
        let mut n: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvfromResult;
        if ((n) > (len)) {
            n = len;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*buf.offset((i) as isize)) =
                        ((if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
                            .RecvFillLen)
                            > (0))
                        {
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvFill
                                [((i)
                                    % ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
                                        .RecvFillLen)) as usize]
                                as i32)
                        } else {
                            0
                        }) as libc::c_char);
                }
                i.postfix_inc();
            }
        }
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvfromResult);
}
pub unsafe fn cnc_tcpip_sendto_21(
    mut sock: u32,
    mut buf: *const libc::c_char,
    mut len: i32,
    mut flags: i32,
    mut to: *mut sockaddr,
    mut tolen: i32,
) -> i32 {
    let mut in_: *mut sockaddr_in = (to as *mut sockaddr_in);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .SendtoCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendtoLen = len;
    if !(in_).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendtoPort = (*in_).sin_port;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendtoAddr =
            (*in_).sin_addr.s_addr;
    }
    if (!(buf).is_null()) && ((len) > (0)) {
        let mut n: i32 = len;
        if ((n) > (32)) {
            n = 32;
        }
        {
            let mut __tmp_2 = { (buf as *const ::libc::c_void) };
            let mut __tmp_3 = { (n as usize) };
            if __tmp_3 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_2,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
                        .SendtoData
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_3,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
                .SendtoData
                .as_mut_ptr() as *mut ::libc::c_void)
        };
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendtoResult);
}
pub unsafe fn cnc_tcpip_last_error_22() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .LastErrorCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).LastErrorResult);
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
pub unsafe fn cnc_tcpip_inet_addr_24(mut cp: *const libc::c_char) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .InetAddrCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).InetAddrResult);
}
pub unsafe fn cnc_tcpip_inet_ntoa_25(mut addr: in_addr) -> *mut libc::c_char {
    let mut p: *mut u8 = ((&mut addr.s_addr as *mut u32) as *mut u8);
    let mut out: *mut libc::c_char =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buf_26)).as_mut_ptr();
    {
        let mut part: i32 = 0;
        'loop_: while ((part) < (4)) {
            'for_body: {
                let mut v: u32 = ((*p.offset((part) as isize)) as u32);
                let mut digits: [libc::c_char; 4] = [(0 as libc::c_char); 4];
                let mut nd: i32 = 0;
                if ((v) == (0_u32)) {
                    digits[(nd.postfix_inc()) as usize] = ('0' as libc::c_char);
                }
                'loop_: while ((v) > (0_u32)) {
                    digits[(nd.postfix_inc()) as usize] = (((('0' as libc::c_char) as u32)
                        .wrapping_add(((v).wrapping_rem(10_u32))))
                        as libc::c_char);
                    v = (v).wrapping_div(10_u32);
                }
                'loop_: while ((nd) > (0)) {
                    (*out.postfix_inc()) = digits[(*nd.prefix_dec()) as usize];
                }
                if ((part) < (3)) {
                    (*out.postfix_inc()) = ('.' as libc::c_char);
                }
            }
            part.postfix_inc();
        }
    }
    (*out) = (0 as libc::c_char);
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut buf_26)).as_mut_ptr();
}
static mut buf_26: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub unsafe fn SendMessage_27(
    mut window: *mut ::libc::c_void,
    mut msg: u32,
    mut wparam: u32,
    mut lparam: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        .SendMessageCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendMessageMsg = msg;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendMessageLParam = lparam;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendMessageResult);
}
pub unsafe fn CNC_TCPIP_Record_Get_28() -> *mut CNC_TCPIP_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
        as *mut CNC_TCPIP_Record);
}
pub unsafe fn CNC_TCPIP_Record_Reset_29() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
            as *mut CNC_TCPIP_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_TCPIP_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
            as *mut CNC_TCPIP_Record) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).WsaVersion = 257_u16;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SocketResult = 7_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AcceptResult = 9_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncResult =
        (4660 as *mut ::libc::c_void);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).InetAddrResult = 16909060_u32;
}
pub unsafe fn CNC_TCPIP_WsaStartup_Set_30(mut result: i32, mut version: u16) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).WsaStartupResult = result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).WsaVersion = version;
}
pub unsafe fn CNC_TCPIP_Socket_Result_Set_31(mut result: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SocketResult = result;
}
pub unsafe fn CNC_TCPIP_Bind_Result_Set_32(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).BindResult = result;
}
pub unsafe fn CNC_TCPIP_Setsockopt_Result_Set_33(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SetsockoptResult = result;
}
pub unsafe fn CNC_TCPIP_Getsockopt_Value_Set_34(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).GetsockoptValue = value;
}
pub unsafe fn CNC_TCPIP_Accept_Result_Set_35(mut result: u32, mut addr: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AcceptResult = result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AcceptAddr = addr;
}
pub unsafe fn CNC_TCPIP_AsyncSelect_Result_Set_36(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncSelectResult = result;
}
pub unsafe fn CNC_TCPIP_Async_Result_Set_37(mut result: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).AsyncResult = result;
}
pub unsafe fn CNC_TCPIP_Recvfrom_Set_38(
    mut result: i32,
    mut addr: u32,
    mut fill: *const u8,
    mut fill_len: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvfromResult = result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvfromAddr = addr;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = fill_len;
        if ((n) > (32)) {
            n = 32;
        }
        {
            let mut __tmp_4 = { (fill as *const ::libc::c_void) };
            let mut __tmp_5 = { (n as usize) };
            if __tmp_5 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_4,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
                        .RecvFill
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_5,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_6))
                .RecvFill
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).RecvFillLen = n;
    }
}
pub unsafe fn CNC_TCPIP_Sendto_Result_Set_39(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendtoResult = result;
}
pub unsafe fn CNC_TCPIP_LastError_Set_40(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).LastErrorResult = result;
}
pub unsafe fn CNC_TCPIP_InetAddr_Result_Set_41(mut result: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).InetAddrResult = result;
}
pub unsafe fn CNC_TCPIP_Keyboard_Result_Set_42(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).KeyboardResult = result;
}
pub unsafe fn CNC_TCPIP_SendMessage_Result_Set_43(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_6)).SendMessageResult = result;
}
pub unsafe fn CNC_TCPIP_MainWindow_Set_44(mut window: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)) = window;
}
pub unsafe fn CNC_TCPIP_MainWindow_Get_45() -> *mut ::libc::c_void {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1));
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
struct TcpipManagerClass_HostType {
    pub Addr: in_addr,
    pub DotAddr: [libc::c_char; 16],
    pub Name: [libc::c_char; 255],
}
impl Default for TcpipManagerClass_HostType {
    fn default() -> Self {
        unsafe {
            TcpipManagerClass_HostType {
                Addr: <in_addr>::default(),
                DotAddr: [(0 as libc::c_char); 16],
                Name: [(0 as libc::c_char); 255],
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
struct TcpipManagerClass_InternetBufferType {
    pub Buffer: [libc::c_char; 1024],
    pub DataLength: i32,
    pub InUse: bool,
}
impl Default for TcpipManagerClass_InternetBufferType {
    fn default() -> Self {
        unsafe {
            TcpipManagerClass_InternetBufferType {
                Buffer: [(0 as libc::c_char); 1024],
                DataLength: 0_i32,
                InUse: false,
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
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TcpipManagerClass {
    WinsockInitialised: i32,
    WinsockInfo: WSAData,
    ListenSocket: u32,
    ConnectSocket: u32,
    UDPSocket: u32,
    ClientIPAddress: in_addr,
    Async: *mut ::libc::c_void,
    HostBuff: [libc::c_char; 1024],
    ClientName: [libc::c_char; 128],
    ReceiveBuffer: [libc::c_char; 1024],
    IsServer: i32,
    Connected: i32,
    Server: TcpipManagerClass_HostType,
    HostAddress: [libc::c_char; 40],
    ConnectStatus: TcpipManagerClass_ConnectStatusEnum,
    UseUDP: i32,
    UDPIPAddress: in_addr,
    SocketReceiveBuffer: i32,
    SocketSendBuffer: i32,
    ReceiveBuffers: [TcpipManagerClass_InternetBufferType; 16],
    TransmitBuffers: [TcpipManagerClass_InternetBufferType; 16],
    TXBufferHead: i32,
    TXBufferTail: i32,
    RXBufferHead: i32,
    RXBufferTail: i32,
}
impl TcpipManagerClass {
    pub unsafe fn Get_Connected(this: *mut Self) -> i32 {
        return ((*this).Connected);
    }
    pub unsafe fn Get_Connection_Status(this: *mut Self) -> TcpipManagerClass_ConnectStatusEnum {
        return ((*this).ConnectStatus);
    }
}
impl DefaultConstructibleUnsafe for TcpipManagerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).WinsockInitialised).write(0_i32);
        (&raw mut (*this).WinsockInfo).write(<WSAData>::default());
        (&raw mut (*this).ListenSocket).write(0_u32);
        (&raw mut (*this).ConnectSocket).write(0_u32);
        (&raw mut (*this).UDPSocket).write(0_u32);
        (&raw mut (*this).ClientIPAddress).write(<in_addr>::default());
        (&raw mut (*this).Async).write(std::ptr::null_mut());
        (&raw mut (*this).HostBuff).write([(0 as libc::c_char); 1024]);
        (&raw mut (*this).ClientName).write([(0 as libc::c_char); 128]);
        (&raw mut (*this).ReceiveBuffer).write([(0 as libc::c_char); 1024]);
        (&raw mut (*this).IsServer).write(0_i32);
        (&raw mut (*this).Connected).write(0_i32);
        (&raw mut (*this).Server).write(<TcpipManagerClass_HostType>::default());
        (&raw mut (*this).HostAddress).write([(0 as libc::c_char); 40]);
        (&raw mut (*this).ConnectStatus).write(0_u32);
        (&raw mut (*this).UseUDP).write(0_i32);
        (&raw mut (*this).UDPIPAddress).write(<in_addr>::default());
        (&raw mut (*this).SocketReceiveBuffer).write(0_i32);
        (&raw mut (*this).SocketSendBuffer).write(0_i32);
        (&raw mut (*this).ReceiveBuffers)
            .write([<TcpipManagerClass_InternetBufferType>::default(); 16]);
        (&raw mut (*this).TransmitBuffers)
            .write([<TcpipManagerClass_InternetBufferType>::default(); 16]);
        (&raw mut (*this).TXBufferHead).write(0_i32);
        (&raw mut (*this).TXBufferTail).write(0_i32);
        (&raw mut (*this).RXBufferHead).write(0_i32);
        (&raw mut (*this).RXBufferTail).write(0_i32);
        (*this).WinsockInitialised = 0;
        (*this).Connected = 0;
        (*this).UseUDP = 1;
        (*this).SocketReceiveBuffer = 4096;
        (*this).SocketSendBuffer = 4096;
    }
}
pub static mut Server_46: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut Winsock_47: std::cell::LazyCell<TcpipManagerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: TcpipManagerClass = <TcpipManagerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut Winsock_47,
                ))
            });
            __static
        }
    });
impl DestructibleUnsafe for TcpipManagerClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { TcpipManagerClass::Close(this) });
    }
}
impl TcpipManagerClass {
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
}
impl TcpipManagerClass {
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
}
impl TcpipManagerClass {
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
}
impl TcpipManagerClass {
    pub unsafe fn Read(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        mut buffer_len: i32,
    ) -> i32 {
        let mut bytes_copied: i32 = 0;
        let mut dest_buf: *mut libc::c_char = (buffer as *mut libc::c_char);
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
            )
        });
        if (*this).ReceiveBuffers[((*this).RXBufferTail) as usize].InUse {
            {
                let mut __tmp_0 = {
                    ((*this).ReceiveBuffers[((*this).RXBufferTail) as usize]
                        .Buffer
                        .as_mut_ptr() as *const ::libc::c_void)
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
}
impl TcpipManagerClass {
    pub unsafe fn Write(this: *mut Self, mut buffer: *mut ::libc::c_void, mut buffer_len: i32) {
        let mut source_buf: *mut libc::c_char = (buffer as *mut libc::c_char);
        if !((*this).TransmitBuffers[((*this).TXBufferHead) as usize].InUse) {
            {
                let mut __tmp_2 = {
                    ((*this).TransmitBuffers[((*this).TXBufferHead) as usize]
                        .Buffer
                        .as_mut_ptr() as *mut ::libc::c_void)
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
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
                    (((1024) + (105)) as u32),
                    0_u32,
                    (2 as i32),
                )
            });
        } else {
            (unsafe {
                SendMessage_27(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
                    (((1024) + (104)) as u32),
                    0_u32,
                    (2 as i32),
                )
            });
        }
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_0))),
            )
        });
    }
}
impl TcpipManagerClass {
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
                libc::IPPROTO_TCP,
                libc::TCP_NODELAY,
                ((&mut delay as *mut bool) as *mut libc::c_char).cast_const(),
                4,
            )
        });
        (unsafe {
            let _sock: u32 = (*this).ConnectSocket;
            let _optval: *const libc::c_char =
                ((&mut (*this).SocketReceiveBuffer as *mut i32) as *mut libc::c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, libc::SOL_SOCKET, 4098, _optval, 4)
        });
        (unsafe {
            let _sock: u32 = (*this).ConnectSocket;
            let _optval: *const libc::c_char =
                ((&mut (*this).SocketSendBuffer as *mut i32) as *mut libc::c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, libc::SOL_SOCKET, 4100, _optval, 4)
        });
        {
            let mut __tmp_5 =
                { ((&mut (*this).ClientIPAddress as *mut in_addr) as *mut ::libc::c_void) };
            let mut __tmp_6 =
                { ((&mut addr.sin_addr.s_addr as *mut u32) as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, 4_usize)
            }
            __tmp_5
        };
        {
            let mut __tmp_7 =
                { ((&mut (*this).UDPIPAddress as *mut in_addr) as *mut ::libc::c_void) };
            let mut __tmp_8 =
                { ((&mut addr.sin_addr.s_addr as *mut u32) as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_8, __tmp_7, 4_usize)
            }
            __tmp_7
        };
        (*this).Async = (unsafe {
            WSAAsyncGetHostByAddr_17(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
                (((1024) + (102)) as u32),
                ((&mut addr.sin_addr as *mut in_addr) as *const libc::c_char),
                4,
                2,
                (&mut (*this).HostBuff[(0) as usize] as *mut libc::c_char),
                1024,
            )
        });
        if ((unsafe {
            WSAAsyncSelect_19(
                (*this).ConnectSocket,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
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
        (*this).UDPSocket = (unsafe { cnc_tcpip_socket_10(libc::AF_INET, libc::SOCK_DGRAM, 0) });
        if (((*this).UDPSocket) == (!0_u32 as u32)) {
            return (0);
        }
        addr.sin_family = 2_u16;
        addr.sin_port = (unsafe {
            cnc_tcpip_htons_15(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodPortNumber_4))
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
            let _optval: *const libc::c_char =
                ((&mut (*this).SocketReceiveBuffer as *mut i32) as *mut libc::c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, libc::SOL_SOCKET, 4098, _optval, 4)
        });
        (unsafe {
            let _sock: u32 = (*this).UDPSocket;
            let _optval: *const libc::c_char =
                ((&mut (*this).SocketSendBuffer as *mut i32) as *mut libc::c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, libc::SOL_SOCKET, 4100, _optval, 4)
        });
        if ((unsafe {
            WSAAsyncSelect_19(
                (*this).UDPSocket,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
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
}
impl TcpipManagerClass {
    pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut ::libc::c_void,
        mut message: u32,
        mut _a2: u32,
        mut lParam: i32,
    ) {
        let mut hentry: *mut hostent = std::ptr::null_mut();
        let mut addr: sockaddr_in = <sockaddr_in>::default();
        let mut event: i32 = 0_i32;
        let mut rc: i32 = 0_i32;
        let mut addr_len: i32 = 0_i32;
        switch!(match message {
            __v if __v == (((1024) + (102)) as u32) => {
                if ((*this).IsServer != 0) {
                    (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONNECTING;
                    if (((((lParam) as u32) & (65535_u32)) as i32) == (0)) {
                        hentry = ((&mut (*this).HostBuff[(0) as usize] as *mut libc::c_char)
                            as *mut libc::c_char as *mut hostent);
                        (unsafe {
                            strcpy_48(
                                (&mut (*this).ClientName[(0) as usize] as *mut libc::c_char),
                                ((*hentry).h_name).cast_const(),
                            )
                        });
                    }
                    (*this).Async = std::ptr::null_mut();
                    return;
                } else {
                    (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONTACTING_SERVER;
                    if (((((lParam) as u32) & (65535_u32)) as i32) == (0)) {
                        hentry = ((&mut (*this).HostBuff[(0) as usize] as *mut libc::c_char)
                            as *mut libc::c_char as *mut hostent);
                        (unsafe {
                            strcpy_48(
                                (*this).Server.Name.as_mut_ptr(),
                                ((*hentry).h_name).cast_const(),
                            )
                        });
                    } else {
                        (*this).Server.Name[(0) as usize] = (0 as libc::c_char);
                    }
                    (*this).Async = std::ptr::null_mut();
                    return;
                }
            }
            __v if __v == (((1024) + (103)) as u32) => {
                if (((((lParam) as u32) & (65535_u32)) as i32) == (0)) {
                    hentry = ((&mut (*this).HostBuff[(0) as usize] as *mut libc::c_char)
                        as *mut libc::c_char as *mut hostent);
                    {
                        let mut __tmp_9 = {
                            ((&mut ((*this).Server.Addr.s_addr) as *mut u32) as *mut ::libc::c_void)
                        };
                        let mut __tmp_10 = { ((*hentry).h_addr as *const ::libc::c_void) };
                        if 4_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, 4_usize)
                        }
                        __tmp_9
                    };
                    {
                        let mut __tmp_11 = {
                            ((&mut (*this).UDPIPAddress as *mut in_addr) as *mut ::libc::c_void)
                        };
                        let mut __tmp_12 = { ((*hentry).h_addr as *const ::libc::c_void) };
                        if 4_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_12, __tmp_11, 4_usize)
                        }
                        __tmp_11
                    };
                    (unsafe {
                        let ___dest: *mut libc::c_char = (*this).Server.DotAddr.as_mut_ptr();
                        let ___src: *const libc::c_char =
                            (unsafe { cnc_tcpip_inet_ntoa_25((*this).Server.Addr) }).cast_const();
                        strcpy_48(___dest, ___src)
                    });
                    (*this).ConnectStatus = TcpipManagerClass_ConnectStatusEnum_CONNECTED_OK;
                    (*this).Connected = 1;
                } else {
                    (*this).Server.Name[(0) as usize] = (0 as libc::c_char);
                    (unsafe { strcpy_48((*this).Server.DotAddr.as_mut_ptr(), c"????".as_ptr()) });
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
                switch!(match event {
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
                            let _buf: *mut libc::c_char = (*this).ReceiveBuffer.as_mut_ptr();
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
                                ((&mut (*this).UDPIPAddress as *mut in_addr) as *mut ::libc::c_void)
                            };
                            let mut __tmp_14 = {
                                ((&mut addr.sin_addr.s_addr as *mut u32) as *const ::libc::c_void)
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
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlanetWestwoodPortNumber_4,
                                    )) as u16),
                                )
                            });
                            {
                                let mut __tmp_15 = {
                                    ((&mut addr.sin_addr.s_addr as *mut u32) as *mut ::libc::c_void)
                                };
                                let mut __tmp_16 = {
                                    ((&mut (*this).UDPIPAddress as *mut in_addr)
                                        as *const ::libc::c_void)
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
                                    let _buf: *const libc::c_char = ((*this).TransmitBuffers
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
                });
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
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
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
        });
    }
}
impl TcpipManagerClass {
    pub unsafe fn Copy_To_In_Buffer(this: *mut Self, mut bytes: i32) {
        if !((*this).ReceiveBuffers[((*this).RXBufferHead) as usize].InUse) {
            {
                let mut __tmp_17 = {
                    ((*this).ReceiveBuffers[((*this).RXBufferHead) as usize]
                        .Buffer
                        .as_mut_ptr() as *mut ::libc::c_void)
                };
                let mut __tmp_18 =
                    { ((*this).ReceiveBuffer.as_mut_ptr() as *const ::libc::c_void) };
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
}
impl TcpipManagerClass {
    pub unsafe fn Set_Host_Address(this: *mut Self, mut address: *mut libc::c_char) {
        (unsafe { strcpy_48((*this).HostAddress.as_mut_ptr(), (address).cast_const()) });
    }
}
impl TcpipManagerClass {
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
        (*this).UDPSocket = (unsafe { cnc_tcpip_socket_10(libc::AF_INET, libc::SOCK_DGRAM, 0) });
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
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodPortNumber_4))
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
            let _optval: *const libc::c_char =
                ((&mut (*this).SocketReceiveBuffer as *mut i32) as *mut libc::c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, libc::SOL_SOCKET, 4098, _optval, 4)
        });
        (unsafe {
            let _sock: u32 = (*this).UDPSocket;
            let _optval: *const libc::c_char =
                ((&mut (*this).SocketSendBuffer as *mut i32) as *mut libc::c_char).cast_const();
            cnc_tcpip_setsockopt_12(_sock, libc::SOL_SOCKET, 4100, _optval, 4)
        });
        if ((unsafe {
            WSAAsyncSelect_19(
                (*this).UDPSocket,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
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
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIPAddress_3))
                    .as_mut_ptr())
                .cast_const(),
            )
        });
        {
            let mut __tmp_20 =
                { ((&mut (*this).UDPIPAddress as *mut in_addr) as *mut ::libc::c_void) };
            let mut __tmp_21 =
                { ((&mut (*this).Server.Addr.s_addr as *mut u32) as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_21, __tmp_20, 4_usize)
            }
            __tmp_20
        };
        if (((*this).Server.Addr.s_addr) == (4294967295_u32)) {
            (unsafe {
                strcpy_48(
                    (*this).Server.Name.as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlanetWestwoodIPAddress_3))
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*this).Async = (unsafe {
                let _name: *mut libc::c_char = (*this).Server.Name.as_mut_ptr();
                let _buf: *mut libc::c_char = (*this).HostBuff.as_mut_ptr();
                WSAAsyncGetHostByName_18(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_1)),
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
}
impl TcpipManagerClass {
    pub unsafe fn Close_Socket(this: *mut Self, mut s: u32) {
        let mut ling: LINGER = <LINGER>::default();
        ling.l_onoff = 0_u16;
        ling.l_linger = 0_u16;
        (unsafe {
            let _optval: *const libc::c_char =
                ((&mut ling as *mut LINGER) as *mut libc::c_char).cast_const();
            let _optlen: i32 = (::std::mem::size_of::<LINGER>() as i32);
            cnc_tcpip_setsockopt_12(s, libc::SOL_SOCKET, 128, _optval, _optlen)
        });
        (unsafe { cnc_tcpip_closesocket_16(s) });
    }
}
impl TcpipManagerClass {
    pub unsafe fn Set_Protocol_UDP(this: *mut Self, mut state: i32) {
        (*this).UseUDP = state;
    }
}
impl TcpipManagerClass {
    pub unsafe fn Clear_Socket_Error(this: *mut Self, mut cnc_tcpip_socket: u32) {
        let mut error_code: u32 = 0_u32;
        let mut length: i32 = 4;
        (unsafe {
            cnc_tcpip_getsockopt_13(
                cnc_tcpip_socket,
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                ((&mut error_code as *mut u32) as *mut libc::c_char),
                (&mut length as *mut i32),
            )
        });
        error_code = 0_u32;
        (unsafe {
            cnc_tcpip_setsockopt_12(
                cnc_tcpip_socket,
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                ((&mut error_code as *mut u32) as *mut libc::c_char).cast_const(),
                length,
            )
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const MainWindow_1);
    std::cell::LazyCell::force(&*&raw const keyboard_instance_2);
    std::cell::LazyCell::force(&*&raw const Keyboard_0);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodIPAddress_3);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodPortNumber_4);
    std::cell::LazyCell::force(&*&raw const PlanetWestwoodIsHost_5);
    std::cell::LazyCell::force(&*&raw const record_6);
    std::cell::LazyCell::force(&*&raw const Server_46);
    std::cell::LazyCell::force(&*&raw const Winsock_47);
}
