extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
)]
pub struct WSADATA {
    pub wVersion: u16,
    pub wHighVersion: u16,
    pub szDescription: [libc::c_char; 257],
    pub szSystemStatus: [libc::c_char; 129],
    pub iMaxSockets: u16,
    pub iMaxUdpDg: u16,
    pub lpVendorInfo: *mut libc::c_char,
}
impl Default for WSADATA {
    fn default() -> Self {
        unsafe {
            WSADATA {
                wVersion: 0_u16,
                wHighVersion: 0_u16,
                szDescription: [(0 as libc::c_char); 257],
                szSystemStatus: [(0 as libc::c_char); 129],
                iMaxSockets: 0_u16,
                iMaxUdpDg: 0_u16,
                lpVendorInfo: std::ptr::null_mut(),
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
    pub NetworkNumber: [u8; 4],
    pub NodeAddress: [u8; 6],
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
pub type anon_0 = u32;
pub const anon_0_CAPACITY: anon_0 = 64;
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
        if (((*this).ActiveCount) >= (anon_0_CAPACITY as i32)) {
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
pub struct KeyboardClass {}
pub type tProtocolEnum = u32;
pub const tProtocolEnum_PROTOCOL_NONE: tProtocolEnum = 0;
pub const tProtocolEnum_PROTOCOL_IPX: tProtocolEnum = 1;
pub const tProtocolEnum_PROTOCOL_UDP: tProtocolEnum = 2;
pub type WinsockInterfaceClass_ConnectStatusEnum = u32;
pub const WinsockInterfaceClass_ConnectStatusEnum_CONNECTED_OK:
    WinsockInterfaceClass_ConnectStatusEnum = 0;
pub const WinsockInterfaceClass_ConnectStatusEnum_NOT_CONNECTING:
    WinsockInterfaceClass_ConnectStatusEnum = 1;
pub const WinsockInterfaceClass_ConnectStatusEnum_CONNECTING:
    WinsockInterfaceClass_ConnectStatusEnum = 2;
pub const WinsockInterfaceClass_ConnectStatusEnum_UNABLE_TO_CONNECT_TO_SERVER:
    WinsockInterfaceClass_ConnectStatusEnum = 3;
pub const WinsockInterfaceClass_ConnectStatusEnum_CONTACTING_SERVER:
    WinsockInterfaceClass_ConnectStatusEnum = 4;
pub const WinsockInterfaceClass_ConnectStatusEnum_SERVER_ADDRESS_LOOKUP_FAILED:
    WinsockInterfaceClass_ConnectStatusEnum = 5;
pub const WinsockInterfaceClass_ConnectStatusEnum_RESOLVING_HOST_ADDRESS:
    WinsockInterfaceClass_ConnectStatusEnum = 6;
pub const WinsockInterfaceClass_ConnectStatusEnum_UNABLE_TO_ACCEPT_CLIENT:
    WinsockInterfaceClass_ConnectStatusEnum = 7;
pub const WinsockInterfaceClass_ConnectStatusEnum_UNABLE_TO_CONNECT:
    WinsockInterfaceClass_ConnectStatusEnum = 8;
pub const WinsockInterfaceClass_ConnectStatusEnum_CONNECTION_LOST:
    WinsockInterfaceClass_ConnectStatusEnum = 9;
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
pub struct WinsockInterfaceClass {
    InBuffers: PacketList,
    OutBuffers: PacketList,
    WinsockInitialised: bool,
    Socket: u32,
    ASync: *mut ::libc::c_void,
    ReceiveBuffer: [u8; 1024],
    ConnectStatus: WinsockInterfaceClass_ConnectStatusEnum,
}
impl WinsockInterfaceClass {
    pub unsafe fn Set_Broadcast_Address(this: *mut Self, mut _a0: *mut ::libc::c_void) {}
    pub unsafe fn Get_Protocol(this: *mut Self) -> tProtocolEnum {
        return (tProtocolEnum_PROTOCOL_NONE);
    }
    pub unsafe fn Protocol_Event_Message(this: *mut Self) -> i32 {
        return (0);
    }
    pub unsafe fn Open_Socket(this: *mut Self, mut _a0: u32) -> bool {
        return (false);
    }
    pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut ::libc::c_void,
        mut _a1: u32,
        mut _a2: u32,
        mut _a3: i32,
    ) -> i32 {
        return (1);
    }
    pub unsafe fn Get_Connection_Status(
        this: *mut Self,
    ) -> WinsockInterfaceClass_ConnectStatusEnum {
        return ((*this).ConnectStatus);
    }
}
impl DefaultConstructibleUnsafe for WinsockInterfaceClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).InBuffers);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).OutBuffers);
        (&raw mut (*this).WinsockInitialised).write(false);
        (&raw mut (*this).Socket).write(0_u32);
        (&raw mut (*this).ASync).write(std::ptr::null_mut());
        (&raw mut (*this).ReceiveBuffer).write([0_u8; 1024]);
        (&raw mut (*this).ConnectStatus).write(0_u32);
        (*this).WinsockInitialised = false;
        (*this).ASync = ((-1_i32 as i64) as *mut ::libc::c_void);
        (*this).Socket = (4294967295_u32 as u32);
    }
}
impl DestructibleUnsafe for WinsockInterfaceClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { WinsockInterfaceClass::Close(this) });
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Close(this: *mut Self) {
        if !((*this).WinsockInitialised) {
            return;
        }
        (unsafe { WinsockInterfaceClass::Stop_Listening(this) });
        (unsafe { WinsockInterfaceClass::Close_Socket(this) });
        (unsafe { cnc_wsproto_wsa_cleanup_3() });
        (*this).WinsockInitialised = false;
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Close_Socket(this: *mut Self) {
        if (((*this).Socket) != (4294967295_u32 as u32)) {
            (unsafe { cnc_wsproto_closesocket_4((*this).Socket) });
            (*this).Socket = (4294967295_u32 as u32);
        }
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Start_Listening(this: *mut Self) -> bool {
        if ((unsafe {
            let _socket: u32 = (*this).Socket;
            let _message: u32 =
                ((unsafe { WinsockInterfaceClass::Protocol_Event_Message(this) }) as u32);
            cnc_wsproto_wsa_async_select_5(
                _socket,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_2)),
                _message,
                ((1) | (2)),
            )
        }) == (-1_i32))
        {
            (unsafe { WWDebugString_6((c"TS: Async select failed.\n".as_ptr()).cast_mut()) });
            ();
            (unsafe { cnc_wsproto_wsa_cancel_async_request_7((*this).ASync) });
            (*this).ASync = ((-1_i32 as i64) as *mut ::libc::c_void);
            return (false);
        }
        return (true);
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Stop_Listening(this: *mut Self) {
        if (((*this).ASync) != ((-1_i32 as i64) as *mut ::libc::c_void)) {
            (unsafe { cnc_wsproto_wsa_cancel_async_request_7((*this).ASync) });
            (*this).ASync = ((-1_i32 as i64) as *mut ::libc::c_void);
        }
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Discard_In_Buffers(this: *mut Self) {
        let mut packet: *mut tWinsockBufferType = std::ptr::null_mut();
        'loop_: while ((unsafe { PacketList::Count(&raw const (*this).InBuffers) }) != 0) {
            packet = (*(unsafe { PacketList::operator_index_5(&raw mut (*this).InBuffers, 0) }));
            {
                let __p = packet;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (unsafe { PacketList::Delete(&raw mut (*this).InBuffers, 0) });
        }
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Discard_Out_Buffers(this: *mut Self) {
        let mut packet: *mut tWinsockBufferType = std::ptr::null_mut();
        'loop_: while ((unsafe { PacketList::Count(&raw const (*this).OutBuffers) }) != 0) {
            packet = (*(unsafe { PacketList::operator_index_5(&raw mut (*this).OutBuffers, 0) }));
            {
                let __p = packet;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (unsafe { PacketList::Delete(&raw mut (*this).OutBuffers, 0) });
        }
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Init(this: *mut Self) -> bool {
        let mut version: i16 = 0_i16;
        let mut rc: i32 = 0_i32;
        if (*this).WinsockInitialised {
            return (true);
        }
        let mut buffer: *mut libc::c_char = Box::leak(
            (0..(::std::mem::size_of::<WSADATA>() as usize).wrapping_add(1024_usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        let mut winsock_info: *mut WSADATA =
            ((&mut (*buffer.offset((0) as isize)) as *mut libc::c_char) as *mut WSADATA);
        (*this).Socket = (4294967295_u32 as u32);
        (*this).ASync = ((-1_i32 as i64) as *mut ::libc::c_void);
        (unsafe { WinsockInterfaceClass::Discard_In_Buffers(this) });
        (unsafe { WinsockInterfaceClass::Discard_Out_Buffers(this) });
        version = ((((1) << (8)) | (1)) as i16);
        rc = (unsafe {
            cnc_wsproto_wsa_startup_8((version as u16), (winsock_info as *mut ::libc::c_void))
        });
        if ((rc) != (0)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_9(
                    out.as_mut_ptr(),
                    c"TS: Winsock failed to initialise - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wsproto_last_error_10() }).into()]),
                )
            });
            (unsafe { OutputDebugString_11(out.as_mut_ptr()) });
            {
                let __p = buffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            return (false);
        }
        if ((((*winsock_info).wVersion as i32) & (255)) != ((version as i32) & (255)))
            || ((((*winsock_info).wVersion as i32) >> (8)) != ((version as i32) >> (8)))
        {
            (unsafe {
                OutputDebugString_11(
                    (c"TS: Winsock version is less than 1.1\n".as_ptr()).cast_mut(),
                )
            });
            {
                let __p = buffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            return (false);
        }
        (*this).WinsockInitialised = true;
        {
            let __p = buffer;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
        return (true);
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Read(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        buffer_len: *mut i32,
        mut address: *mut ::libc::c_void,
        address_len: *mut i32,
    ) -> i32 {
        (*address_len) = (*address_len);
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_1))),
            )
        });
        if ((unsafe { PacketList::Count(&raw const (*this).InBuffers) }) == (0)) {
            return (0);
        }
        let mut packetnum: i32 = 0;
        let mut packet: *mut tWinsockBufferType =
            (*(unsafe { PacketList::operator_index_5(&raw mut (*this).InBuffers, packetnum) }));
        ();
        ();
        {
            let mut __tmp_0 = { ((*packet).Buffer.as_mut_ptr() as *const ::libc::c_void) };
            let mut __tmp_1 = { ((*packet).BufferLen as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
            }
            buffer
        };
        {
            let mut __tmp_2 = { ((*packet).Address.as_mut_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 64]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_2, address, ::std::mem::size_of::<[u8; 64]>())
            }
            address
        };
        (*buffer_len) = (*packet).BufferLen;
        (unsafe { PacketList::Delete(&raw mut (*this).InBuffers, packetnum) });
        {
            let __p = packet;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (*buffer_len);
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn WriteTo(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        mut buffer_len: i32,
        mut address: *mut ::libc::c_void,
    ) {
        let mut packet: *mut tWinsockBufferType =
            (Box::leak(Box::new(<tWinsockBufferType>::default())) as *mut tWinsockBufferType);
        {
            let mut __tmp_3 = { ((*packet).Buffer.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_4 = { (buffer).cast_const() };
            let mut __tmp_5 = { (buffer_len as usize) };
            if __tmp_5 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
            }
            __tmp_3
        };
        (*packet).BufferLen = buffer_len;
        (*packet).IsBroadcast = false;
        {
            let mut __tmp_6 = { ((*packet).Address.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_7 = { (address).cast_const() };
            if ::std::mem::size_of::<IPXAddressClass>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_7,
                    __tmp_6,
                    ::std::mem::size_of::<IPXAddressClass>(),
                )
            }
            __tmp_6
        };
        (unsafe { PacketList::Add(&raw mut (*this).OutBuffers, &packet) });
        (unsafe {
            SendMessage_12(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_2)),
                ((unsafe { WinsockInterfaceClass::Protocol_Event_Message(this) }) as u32),
                0_u32,
                (2 as i32),
            )
        });
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_1))),
            )
        });
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Broadcast(this: *mut Self, mut buffer: *mut ::libc::c_void, mut buffer_len: i32) {
        let mut packet: *mut tWinsockBufferType =
            (Box::leak(Box::new(<tWinsockBufferType>::default())) as *mut tWinsockBufferType);
        {
            let mut __tmp_8 = { ((*packet).Buffer.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_9 = { (buffer).cast_const() };
            let mut __tmp_10 = { (buffer_len as usize) };
            if __tmp_10 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, __tmp_10)
            }
            __tmp_8
        };
        (*packet).BufferLen = buffer_len;
        (*packet).IsBroadcast = true;
        (unsafe { PacketList::Add(&raw mut (*this).OutBuffers, &packet) });
        (unsafe {
            SendMessage_12(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_2)),
                ((unsafe { WinsockInterfaceClass::Protocol_Event_Message(this) }) as u32),
                0_u32,
                (2 as i32),
            )
        });
        (unsafe {
            KeyboardClass::Check(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_1))),
            )
        });
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Clear_Socket_Error(this: *mut Self, mut socket: u32) {
        let mut error_code: u32 = 0_u32;
        let mut length: i32 = 4;
        (unsafe {
            cnc_wsproto_getsockopt_13(
                socket,
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                ((&mut error_code as *mut u32) as *mut libc::c_char),
                (&mut length as *mut i32),
            )
        });
        error_code = 0_u32;
        (unsafe {
            cnc_wsproto_setsockopt_14(
                socket,
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                ((&mut error_code as *mut u32) as *mut libc::c_char).cast_const(),
                length,
            )
        });
    }
}
impl WinsockInterfaceClass {
    pub unsafe fn Set_Socket_Options(this: *mut Self) -> bool {
        let mut err: i32 = (unsafe {
            cnc_wsproto_setsockopt_14(
                (*this).Socket,
                libc::SOL_SOCKET,
                4098,
                ((&raw mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut socket_receive_buffer_size_16,
                )) as *mut i32) as *mut libc::c_char)
                    .cast_const(),
                4,
            )
        });
        if ((err as u32) == (4294967295_u32 as u32)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_9(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX socket option SO_RCVBUF - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wsproto_last_error_10() }).into()]),
                )
            });
            (unsafe { OutputDebugString_11(out.as_mut_ptr()) });
            ();
        }
        err = (unsafe {
            cnc_wsproto_setsockopt_14(
                (*this).Socket,
                libc::SOL_SOCKET,
                4097,
                ((&raw mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut socket_transmit_buffer_size_15,
                )) as *mut i32) as *mut libc::c_char)
                    .cast_const(),
                4,
            )
        });
        if ((err as u32) == (4294967295_u32 as u32)) {
            let mut out: [libc::c_char; 128] = [(0 as libc::c_char); 128];
            (unsafe {
                sprintf_9(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX socket option SO_SNDBUF - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wsproto_last_error_10() }).into()]),
                )
            });
            (unsafe { OutputDebugString_11(out.as_mut_ptr()) });
            ();
        }
        return (true);
    }
}
static mut socket_transmit_buffer_size_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1024) * (128)) });
static mut socket_receive_buffer_size_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1024) * (128)) });
pub unsafe fn __cpp2rust_init_globals() {}
