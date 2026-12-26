use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WSADATA {
    pub wVersion: u16,
    pub wHighVersion: u16,
    pub szDescription: [c_char; 257],
    pub szSystemStatus: [c_char; 129],
    pub iMaxSockets: u16,
    pub iMaxUdpDg: u16,
    pub lpVendorInfo: *mut c_char,
}
impl Default for WSADATA {
    fn default() -> Self {
        unsafe {
            WSADATA {
                wVersion: 0_u16,
                wHighVersion: 0_u16,
                szDescription: [(0 as c_char); 257],
                szSystemStatus: [(0 as c_char); 129],
                iMaxSockets: 0_u16,
                iMaxUdpDg: 0_u16,
                lpVendorInfo: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXAddressClass {
    pub NetworkNumber: [u8; 4],
    pub NodeAddress: [u8; 6],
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
pub type anon_0 = u32;
pub const anon_0_CAPACITY: anon_0 = 64;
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
#[derive(Clone)]
pub struct WinsockInterfaceClass {
    InBuffers: PacketList,
    OutBuffers: PacketList,
    WinsockInitialised: bool,
    Socket: u32,
    ASync: *mut c_void,
    ReceiveBuffer: [u8; 1024],
    ConnectStatus: WinsockInterfaceClass_ConnectStatusEnum,
}
impl WinsockInterfaceClass {
pub unsafe fn Set_Broadcast_Address(this: *mut Self, mut _a0: *mut c_void) {}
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
        mut _a0: *mut c_void,
        mut _a1: u32,
        mut _a2: u32,
        mut _a3: i32,
    ) -> i32 {
        return 1;
    }
pub unsafe fn Get_Connection_Status(
        this: *mut Self,
    ) -> WinsockInterfaceClass_ConnectStatusEnum {
        return ((*this).ConnectStatus);
    }
pub unsafe fn Close(this: *mut Self) {
        if !((*this).WinsockInitialised) {
            return;
        }
        (unsafe { WinsockInterfaceClass::Stop_Listening(this) });
        (unsafe { WinsockInterfaceClass::Close_Socket(this) });
        (unsafe { cnc_wsproto_wsa_cleanup() });
        (*this).WinsockInitialised = false;
    }
pub unsafe fn Close_Socket(this: *mut Self) {
        if (((*this).Socket) != (4294967295_u32 as u32)) {
            (unsafe { cnc_wsproto_closesocket((*this).Socket) });
            (*this).Socket = (4294967295_u32 as u32);
        }
    }
pub unsafe fn Start_Listening(this: *mut Self) -> bool {
        if ((unsafe {
            let _socket: u32 = (*this).Socket;
            let _message: u32 =
                ((unsafe { WinsockInterfaceClass::Protocol_Event_Message(this) }) as u32);
            cnc_wsproto_wsa_async_select(
                _socket,
                MainWindow_2,
                _message,
                ((1) | (2)),
            )
        }) == (-1_i32))
        {
            (unsafe { WWDebugString((c"TS: Async select failed.\n".as_ptr()).cast_mut()) });
            ();
            (unsafe { cnc_wsproto_wsa_cancel_async_request((*this).ASync) });
            (*this).ASync = ((-1_i32 as i64) as *mut c_void);
            return (false);
        }
        return (true);
    }
pub unsafe fn Stop_Listening(this: *mut Self) {
        if (((*this).ASync) != ((-1_i32 as i64) as *mut c_void)) {
            (unsafe { cnc_wsproto_wsa_cancel_async_request((*this).ASync) });
            (*this).ASync = ((-1_i32 as i64) as *mut c_void);
        }
    }
pub unsafe fn Discard_In_Buffers(this: *mut Self) {
        let mut packet: *mut tWinsockBufferType = std::ptr::null_mut();
        'loop_: while ((unsafe { PacketList::Count(&raw const (*this).InBuffers) }) != 0) {
            packet = (*(unsafe { PacketList::operator_index_5(&raw mut (*this).InBuffers, 0) }));
            {
                let mut __p = packet;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (unsafe { PacketList::Delete(&raw mut (*this).InBuffers, 0) });
        }
    }
pub unsafe fn Discard_Out_Buffers(this: *mut Self) {
        let mut packet: *mut tWinsockBufferType = std::ptr::null_mut();
        'loop_: while ((unsafe { PacketList::Count(&raw const (*this).OutBuffers) }) != 0) {
            packet = (*(unsafe { PacketList::operator_index_5(&raw mut (*this).OutBuffers, 0) }));
            {
                let mut __p = packet;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (unsafe { PacketList::Delete(&raw mut (*this).OutBuffers, 0) });
        }
    }
pub unsafe fn Init(this: *mut Self) -> bool {
        let mut version: i16 = 0_i16;
        let mut rc: i32 = 0_i32;
        if (*this).WinsockInitialised {
            return (true);
        }
        let mut buffer: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(::std::mem::size_of::<WSADATA>() as usize).wrapping_add(1024_usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        let mut winsock_info: *mut WSADATA =
            ((&mut (*buffer.offset((0) as isize)) as *mut c_char) as *mut WSADATA);
        (*this).Socket = (4294967295_u32 as u32);
        (*this).ASync = ((-1_i32 as i64) as *mut c_void);
        (unsafe { WinsockInterfaceClass::Discard_In_Buffers(this) });
        (unsafe { WinsockInterfaceClass::Discard_Out_Buffers(this) });
        version = ((((1) << (8)) | (1)) as i16);
        rc = (unsafe {
            cnc_wsproto_wsa_startup((version as u16), (winsock_info as *mut c_void))
        });
        if ((rc) != (0)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Winsock failed to initialise - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wsproto_last_error() }).into()]),
                )
            });
            (unsafe { OutputDebugString(out.as_mut_ptr()) });
            { let mut __p = buffer; if !__p.is_null() { cnc_free(__p as *mut c_void) } };
            return (false);
        }
        if ((((*winsock_info).wVersion as i32) & (255)) != ((version as i32) & (255)))
            || ((((*winsock_info).wVersion as i32) >> (8)) != ((version as i32) >> (8)))
        {
            (unsafe {
                OutputDebugString(
                    (c"TS: Winsock version is less than 1.1\n".as_ptr()).cast_mut(),
                )
            });
            { let mut __p = buffer; if !__p.is_null() { cnc_free(__p as *mut c_void) } };
            return (false);
        }
        (*this).WinsockInitialised = true;
        { let mut __p = buffer; if !__p.is_null() { cnc_free(__p as *mut c_void) } };
        return (true);
    }
pub unsafe fn Read(
        this: *mut Self,
        mut buffer: *mut c_void,
        buffer_len: *mut i32,
        mut address: *mut c_void,
        address_len: *mut i32,
    ) -> i32 {
        (*address_len) = (*address_len);
        (unsafe {
            KeyboardClass::Check(
                Keyboard_1,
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
            let mut __tmp_0 = { ((*packet).Buffer.as_mut_ptr() as *const c_void) };
            let mut __tmp_1 = { ((*packet).BufferLen as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
            }
            buffer
        };
        {
            let mut __tmp_2 = { ((*packet).Address.as_mut_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 64]>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_2, address, ::std::mem::size_of::<[u8; 64]>())
            }
            address
        };
        (*buffer_len) = (*packet).BufferLen;
        (unsafe { PacketList::Delete(&raw mut (*this).InBuffers, packetnum) });
        {
            let mut __p = packet;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (*buffer_len);
    }
pub unsafe fn WriteTo(
        this: *mut Self,
        mut buffer: *mut c_void,
        mut buffer_len: i32,
        mut address: *mut c_void,
    ) {
        let mut packet: *mut tWinsockBufferType =
            (Box::leak(Box::new(<tWinsockBufferType>::default())) as *mut tWinsockBufferType);
        {
            let mut __tmp_3 = { ((*packet).Buffer.as_mut_ptr() as *mut c_void) };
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
            let mut __tmp_6 = { ((*packet).Address.as_mut_ptr() as *mut c_void) };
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
            SendMessage(
                MainWindow_2,
                ((unsafe { WinsockInterfaceClass::Protocol_Event_Message(this) }) as u32),
                0_u32,
                (2 as i32),
            )
        });
        (unsafe {
            KeyboardClass::Check(
                Keyboard_1,
            )
        });
    }
pub unsafe fn Broadcast(this: *mut Self, mut buffer: *mut c_void, mut buffer_len: i32) {
        let mut packet: *mut tWinsockBufferType =
            (Box::leak(Box::new(<tWinsockBufferType>::default())) as *mut tWinsockBufferType);
        {
            let mut __tmp_8 = { ((*packet).Buffer.as_mut_ptr() as *mut c_void) };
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
            SendMessage(
                MainWindow_2,
                ((unsafe { WinsockInterfaceClass::Protocol_Event_Message(this) }) as u32),
                0_u32,
                (2 as i32),
            )
        });
        (unsafe {
            KeyboardClass::Check(
                Keyboard_1,
            )
        });
    }
pub unsafe fn Clear_Socket_Error(this: *mut Self, mut socket: u32) {
        let mut error_code: u32 = 0_u32;
        let mut length: i32 = 4;
        (unsafe {
            cnc_wsproto_getsockopt(
                socket,
                0xFFFFi32,
                0x1007i32,
                ((&mut error_code as *mut u32) as *mut c_char),
                (&mut length as *mut i32),
            )
        });
        error_code = 0_u32;
        (unsafe {
            cnc_wsproto_setsockopt(
                socket,
                0xFFFFi32,
                0x1007i32,
                ((&mut error_code as *mut u32) as *mut c_char).cast_const(),
                length,
            )
        });
    }
pub unsafe fn Set_Socket_Options(this: *mut Self) -> bool {
        let mut err: i32 = (unsafe {
            cnc_wsproto_setsockopt(
                (*this).Socket,
                0xFFFFi32,
                4098,
                ((&raw mut (*socket_receive_buffer_size_16_get_mut()) as *mut i32) as *mut c_char)
                    .cast_const(),
                4,
            )
        });
        if ((err as u32) == (4294967295_u32 as u32)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX socket option SO_RCVBUF - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wsproto_last_error() }).into()]),
                )
            });
            (unsafe { OutputDebugString(out.as_mut_ptr()) });
            ();
        }
        err = (unsafe {
            cnc_wsproto_setsockopt(
                (*this).Socket,
                0xFFFFi32,
                4097,
                ((&raw mut (*socket_transmit_buffer_size_15_get_mut()) as *mut i32) as *mut c_char)
                    .cast_const(),
                4,
            )
        });
        if ((err as u32) == (4294967295_u32 as u32)) {
            let mut out: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    out.as_mut_ptr(),
                    c"TS: Failed to set IPX socket option SO_SNDBUF - error code %d.\n".as_ptr(),
                    Box::new([(unsafe { cnc_wsproto_last_error() }).into()]),
                )
            });
            (unsafe { OutputDebugString(out.as_mut_ptr()) });
            ();
        }
        return (true);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct socket_transmit_buffer_size_15_SyncCell<T>(T);
impl<T> std::ops::Deref for socket_transmit_buffer_size_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for socket_transmit_buffer_size_15_SyncCell<T> {}
unsafe impl<T> Send for socket_transmit_buffer_size_15_SyncCell<T> {}

unsafe fn __static_init_socket_transmit_buffer_size_15() -> socket_transmit_buffer_size_15_SyncCell<i32> {
    socket_transmit_buffer_size_15_SyncCell(unsafe {  ((1024) * (128))
    })
}

/// The static, initialised exactly once.
pub static socket_transmit_buffer_size_15: std::sync::OnceLock<socket_transmit_buffer_size_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn socket_transmit_buffer_size_15_get() -> &'static i32 {
    &socket_transmit_buffer_size_15.get_or_init(|| unsafe { __static_init_socket_transmit_buffer_size_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn socket_transmit_buffer_size_15_get_mut() -> &'static mut i32 {
    let cell = socket_transmit_buffer_size_15.get_or_init(|| unsafe { __static_init_socket_transmit_buffer_size_15() });
    &mut (*(cell as *const socket_transmit_buffer_size_15_SyncCell<i32> as *mut socket_transmit_buffer_size_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct socket_receive_buffer_size_16_SyncCell<T>(T);
impl<T> std::ops::Deref for socket_receive_buffer_size_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for socket_receive_buffer_size_16_SyncCell<T> {}
unsafe impl<T> Send for socket_receive_buffer_size_16_SyncCell<T> {}

unsafe fn __static_init_socket_receive_buffer_size_16() -> socket_receive_buffer_size_16_SyncCell<i32> {
    socket_receive_buffer_size_16_SyncCell(unsafe {  ((1024) * (128))
    })
}

/// The static, initialised exactly once.
pub static socket_receive_buffer_size_16: std::sync::OnceLock<socket_receive_buffer_size_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn socket_receive_buffer_size_16_get() -> &'static i32 {
    &socket_receive_buffer_size_16.get_or_init(|| unsafe { __static_init_socket_receive_buffer_size_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn socket_receive_buffer_size_16_get_mut() -> &'static mut i32 {
    let cell = socket_receive_buffer_size_16.get_or_init(|| unsafe { __static_init_socket_receive_buffer_size_16() });
    &mut (*(cell as *const socket_receive_buffer_size_16_SyncCell<i32> as *mut socket_receive_buffer_size_16_SyncCell<i32>)).0
}
pub unsafe fn __cpp2rust_init_globals() {}


// ---------------------------------------------------------------------------
// The stripped constructor/destructor, the extern globals, and the shared
// Winsock stub. Everything below is re-emitted or stub closure; it is not
// shipped arithmetic.
// ---------------------------------------------------------------------------

/// The `function.h` globals the shipped bodies reach, at their Win32 widths.
/// `Keyboard` points at a static storage so `Read`/`WriteTo`/`Broadcast` can
/// call `Check`; `MainWindow` is the async-select window.
static mut KEYBOARD_STORAGE: KeyboardClass = KeyboardClass {};
static mut Keyboard_1: *mut KeyboardClass = std::ptr::null_mut();
static mut MainWindow_2: *mut c_void = std::ptr::null_mut();

pub unsafe fn wsproto_init_globals() {
    Keyboard_1 = &raw mut KEYBOARD_STORAGE;
    MainWindow_2 = std::ptr::null_mut();
}

impl KeyboardClass {
    /// `WWKeyboardClass::Check` (`KEY.CPP`): not this unit's arithmetic, only
    /// the per-packet message-pump call `Read`/`WriteTo`/`Broadcast` make.
    pub unsafe fn Check(_this: *mut Self) -> u16 {
        WSPROTO_STUB.keyboard_checks += 1;
        0
    }
}

pub unsafe fn WWDebugString(_string: *mut c_char) {}

pub unsafe fn OutputDebugString(_string: *mut c_char) {}

/// `SendMessage(MainWindow, Protocol_Event_Message(), 0, FD_WRITE)` -- the
/// self-post that starts the write pump. Counted, not dispatched.
pub unsafe fn SendMessage(_window: *mut c_void, _message: u32, _wparam: u32,
                          lparam: i32) -> i32 {
    WSPROTO_STUB.send_message_count += 1;
    lparam
}

impl WinsockInterfaceClass {
    /// The shipped constructor (`WSPROTO.CPP:75-80`): no lists, Winsock not
    /// initialised, async handle and socket invalid.
    pub unsafe fn construct(this: *mut Self) {
        wsproto_init_globals();
        (*this).InBuffers = <PacketList>::default();
        (*this).OutBuffers = <PacketList>::default();
        (*this).WinsockInitialised = false;
        (*this).Socket = 0xFFFF_FFFFu32;
        (*this).ASync = (-1_i32 as i64) as *mut c_void;
        (*this).ReceiveBuffer = [0u8; 1024];
        (*this).ConnectStatus = 0;
    }

    /// The shipped destructor (`WSPROTO.CPP:97-100`): `Close()`.
    pub unsafe fn destructor(this: *mut Self) {
        WinsockInterfaceClass::Close(this);
    }
}

// --- the unit-test / harness view of the object ---------------------------

impl WinsockInterfaceClass {
    pub unsafe fn stub_initialised(this: *mut Self) -> bool {
        (*this).WinsockInitialised
    }

    pub unsafe fn stub_socket(this: *mut Self) -> u32 {
        (*this).Socket
    }

    pub unsafe fn stub_async(this: *mut Self) -> u64 {
        (*this).ASync as u64
    }

    pub unsafe fn stub_set_socket(this: *mut Self, socket: u32) {
        (*this).Socket = socket;
    }

    pub unsafe fn stub_set_async(this: *mut Self, handle: u64) {
        (*this).ASync = handle as *mut c_void;
    }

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

    /// Queue one incoming packet, as the socket pump would. Used by the unit
    /// tests and the differential harness to drive `Read`/`Discard_In_Buffers`.
    pub unsafe fn stub_push_packet(this: *mut Self, incoming: bool, buffer: *const u8,
                                   length: i32, address: *const u8) {
        let mut packet = Box::new(<tWinsockBufferType>::default());
        let count = length.clamp(0, 1024) as usize;
        if !buffer.is_null() {
            std::ptr::copy_nonoverlapping(buffer, (*packet).Buffer.as_mut_ptr(), count);
        }
        if !address.is_null() {
            std::ptr::copy_nonoverlapping(address, (*packet).Address.as_mut_ptr(), 64);
        }
        (*packet).BufferLen = count as i32;
        (*packet).IsBroadcast = false;
        let raw = Box::into_raw(packet);
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        PacketList::Add(list, &raw);
    }
}

// --- the shared Winsock stub ----------------------------------------------

struct WsprotoStubState {
    wsa_version: u16,
    startup_fail: i32,
    startup_count: i32,
    cleanup_count: i32,
    async_fail: i32,
    async_select_count: i32,
    async_socket: u32,
    async_message: u32,
    async_events: i32,
    async_window: u64,
    cancel_count: i32,
    cancel_request: u64,
    close_count: i32,
    closed_socket: u32,
    setsockopt_count: i32,
    getsockopt_count: i32,
    rcvbuf: i32,
    sndbuf: i32,
    setsockopt_fail: i32,
    last_error: i32,
    keyboard_checks: i32,
    send_message_count: i32,
    error_clears: i32,
}

impl WsprotoStubState {
    const fn fresh() -> Self {
        WsprotoStubState {
            wsa_version: 0x0101,
            startup_fail: 0,
            startup_count: 0,
            cleanup_count: 0,
            async_fail: 0,
            async_select_count: 0,
            async_socket: 0,
            async_message: 0,
            async_events: 0,
            async_window: 0,
            cancel_count: 0,
            cancel_request: 0,
            close_count: 0,
            closed_socket: 0,
            setsockopt_count: 0,
            getsockopt_count: 0,
            rcvbuf: 0,
            sndbuf: 0,
            setsockopt_fail: 0,
            last_error: 0,
            keyboard_checks: 0,
            send_message_count: 0,
            error_clears: 0,
        }
    }
}

static mut WSPROTO_STUB: WsprotoStubState = WsprotoStubState::fresh();

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_wsa_startup(version: u16, data: *mut c_void) -> i32 {
    WSPROTO_STUB.startup_count += 1;
    if WSPROTO_STUB.startup_fail != 0 {
        WSPROTO_STUB.last_error = 10091;
        return -1;
    }
    if !data.is_null() {
        *(data as *mut u16) = WSPROTO_STUB.wsa_version;
    }
    let _ = version;
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_wsa_cleanup() -> i32 {
    WSPROTO_STUB.cleanup_count += 1;
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_wsa_async_select(
    socket: u32,
    window: *mut c_void,
    message: u32,
    events: i32,
) -> i32 {
    WSPROTO_STUB.async_select_count += 1;
    WSPROTO_STUB.async_socket = socket;
    WSPROTO_STUB.async_window = window as u64;
    WSPROTO_STUB.async_message = message;
    WSPROTO_STUB.async_events = events;
    if WSPROTO_STUB.async_fail != 0 {
        -1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_wsa_cancel_async_request(request: *mut c_void) -> i32 {
    WSPROTO_STUB.cancel_count += 1;
    WSPROTO_STUB.cancel_request = request as u64;
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_closesocket(socket: u32) -> i32 {
    WSPROTO_STUB.close_count += 1;
    WSPROTO_STUB.closed_socket = socket;
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_setsockopt(
    _socket: u32,
    _level: i32,
    optname: i32,
    optval: *const c_char,
    _optlen: i32,
) -> i32 {
    WSPROTO_STUB.setsockopt_count += 1;
    if !optval.is_null() {
        if optname == 0x1002 {
            WSPROTO_STUB.rcvbuf = *(optval as *const i32);
        } else if optname == 0x1001 {
            WSPROTO_STUB.sndbuf = *(optval as *const i32);
        } else if optname == 0x1007 {
            *(optval as *mut i32) = 0;
        }
    }
    if WSPROTO_STUB.setsockopt_fail != 0 {
        WSPROTO_STUB.last_error = 10042;
        -1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_getsockopt(
    _socket: u32,
    _level: i32,
    _optname: i32,
    optval: *mut c_char,
    optlen: *mut i32,
) -> i32 {
    WSPROTO_STUB.getsockopt_count += 1;
    WSPROTO_STUB.error_clears += 1;
    if !optval.is_null() {
        *(optval as *mut i32) = 0;
    }
    if !optlen.is_null() {
        *optlen = 4;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_last_error() -> i32 {
    WSPROTO_STUB.last_error
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_note_keyboard_check() {
    WSPROTO_STUB.keyboard_checks += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_note_send_message() {
    WSPROTO_STUB.send_message_count += 1;
}

// --- harness / unit-test controls -----------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_reset() {
    WSPROTO_STUB = WsprotoStubState::fresh();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_set_startup_fail(fail: i32) {
    WSPROTO_STUB.startup_fail = fail;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_set_wsa_version(version: u16) {
    WSPROTO_STUB.wsa_version = version;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_set_async_select_fail(fail: i32) {
    WSPROTO_STUB.async_fail = fail;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_set_setsockopt_fail(fail: i32) {
    WSPROTO_STUB.setsockopt_fail = fail;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_set_main_window(window: u64) {
    MainWindow_2 = window as *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_startup_count() -> i32 {
    WSPROTO_STUB.startup_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_cleanup_count() -> i32 {
    WSPROTO_STUB.cleanup_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_async_select_count() -> i32 {
    WSPROTO_STUB.async_select_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_async_socket() -> u32 {
    WSPROTO_STUB.async_socket
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_async_message() -> u32 {
    WSPROTO_STUB.async_message
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_async_events() -> i32 {
    WSPROTO_STUB.async_events
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_async_window() -> u64 {
    WSPROTO_STUB.async_window
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_cancel_count() -> i32 {
    WSPROTO_STUB.cancel_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_cancel_request() -> u64 {
    WSPROTO_STUB.cancel_request
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_close_count() -> i32 {
    WSPROTO_STUB.close_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_closed_socket() -> u32 {
    WSPROTO_STUB.closed_socket
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_setsockopt_count() -> i32 {
    WSPROTO_STUB.setsockopt_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_getsockopt_count() -> i32 {
    WSPROTO_STUB.getsockopt_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_rcvbuf() -> i32 {
    WSPROTO_STUB.rcvbuf
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_sndbuf() -> i32 {
    WSPROTO_STUB.sndbuf
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_keyboard_checks() -> i32 {
    WSPROTO_STUB.keyboard_checks
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_send_message_count() -> i32 {
    WSPROTO_STUB.send_message_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_error_clears() -> i32 {
    WSPROTO_STUB.error_clears
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wsproto_stub_last_error() -> i32 {
    WSPROTO_STUB.last_error
}
