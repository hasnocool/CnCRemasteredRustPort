#!/usr/bin/env python3
"""Apply the closure-specific fixes the `WSPUDP` translation needs.

`cpp/extracted/wspudp/wspudp_translate.cpp` is the de-virtualized
`UDPInterfaceClass`: one concrete class with the reached
`WinsockInterfaceClass` members flattened in, and the three shipped bodies
(`Set_Broadcast_Address`, `Open_Socket`, `Broadcast`, `Message_Handler`)
verbatim. The translator still needs what every class migration needs:

1. **The constructor and destructor are stripped.** `normalize_cpp2rust.py`
   drops the runtime `DefaultConstructibleUnsafe`/`DestructibleUnsafe` impls.
   The constructor's whole job is the base zeroing plus
   `Socket(INVALID_SOCKET)`; the destructor's is the two address-list drains and
   `Close()`. Both are re-emitted here, with the address arrays allocated by
   `cnc_malloc` (the C heap `new unsigned char[4]` uses) and released by
   `cnc_free`.
2. **The base members are unresolved calls.** `Init`, `Close`,
   `Close_Socket`, `Set_Socket_Options` and `Clear_Socket_Error` are base
   bodies, so the flattened class calls them without a definition. They are
   spelled here over the same `cnc_wspudp_*` socket ABI the C++ stub calls.
3. **The Winsock ABI is numbered.** cpp2rust suffixes every call to an
   external function (`cnc_wspudp_socket_4`); the definitions carry the
   unsuffixed ABI names, so the suffixes are removed.
4. **The `extern` globals arrive as `LazyCell` accesses.** `planewestwood`,
   `MainWindow` and `Keyboard` are declared here as the Win32-width statics,
   and the `LazyCell::force_mut` wrappers are unwrapped.
5. **`sscanf` is the fixed-arity parser** the translate header maps it to, and
   `memcmp` the local spelling; both are defined here.
6. **The socket surface itself** (`cnc_wspudp_*`) is one state shared by the
   C++ extraction (whose inline wrappers call these symbols) and the Rust
   translation. The harness and the unit tests drive it through the
   `cnc_wspudp_stub_*` controls at the end.

The shape is asserted before any rewrite, so a translation that drifts fails
naming the member instead of publishing a plausible-looking file.

Usage: patch_wspudp_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


REQUIRED = (
    "pub struct UDPInterfaceClass",
    "BroadcastAddresses: AddressList",
    "LocalAddresses: AddressList",
    "InBuffers: PacketList",
    "OutBuffers: PacketList",
    "WinsockInitialised: bool",
    "Socket: u32",
    "ReceiveBuffer: [u8; 1024]",
    "pub unsafe fn Set_Broadcast_Address(this",
    "pub unsafe fn Open_Socket(this",
    "pub unsafe fn Broadcast(this",
    "pub unsafe fn Message_Handler(\n",
    "cnc_sprintf(",
    "cnc_wspudp_recvfrom_",
    "cnc_wspudp_sendto_",
    "cnc_wspudp_last_error_",
    "cnc_wspudp_scan_ip_",
    "cnc_wspudp_memcmp_",
    "(*host_info).h_addr_list",
    "PlanetWestwoodPortNumber_2",
    "MainWindow_1",
    "Keyboard_0",
    "4294967295_u32 as u32",
)

# The two address-array allocations are the shipped `new unsigned char[4]`; the
# translator lowers `new` into a leaked `Vec`, which `delete` cannot free
# correctly. They are the C heap's, like the matching frees.
ALLOC = ("({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, "
         "(0..4_usize).count()); let __p = __v.as_mut_ptr(); "
         "::std::mem::forget(__v); __p })")

# The one surviving address free is Open_Socket's local-address drain; the
# destructor's two were dropped with the runtime impl and are re-emitted below.
ADDRESS_FREE = """                let mut __p =
                    (*(unsafe { AddressList::operator_index(&raw mut (*this).LocalAddresses, 0) }));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }"""

ADDRESS_FREE_FIXED = """                let mut __p =
                    (*(unsafe { AddressList::operator_index(&raw mut (*this).LocalAddresses, 0) }));
                if !__p.is_null() {
                    cnc_free(__p as *mut c_void)
                }"""

APPENDIX = r'''

// ---------------------------------------------------------------------------
// The flattened base members, the stripped constructor/destructor, and the
// shared Winsock stub. Everything below is re-emitted or stub closure; it is
// not shipped arithmetic.
// ---------------------------------------------------------------------------

/// The `WSPUDP.CPP` globals, at their Win32 widths.
static mut PlanetWestwoodPortNumber_2: i32 = 1234;
static mut MainWindow_1: *mut c_void = std::ptr::null_mut();

/// `KeyboardClass` is an empty translated record; the wrapper's `Check` is the
/// only member and it is a side effect.
static mut KEYBOARD_STORAGE: KeyboardClass = KeyboardClass {};
static mut Keyboard_0: *mut KeyboardClass = &raw mut KEYBOARD_STORAGE;

impl KeyboardClass {
    /// `WWKeyboardClass::Check` (`KEY.CPP`): not this unit's arithmetic, only
    /// the per-packet message-pump call `Broadcast` makes.
    pub unsafe fn Check(_this: *mut Self) -> u16 {
        WSPUDP_STUB.keyboard_checks += 1;
        0
    }
}

pub unsafe fn WWDebugString(_string: *mut c_char) {}

pub unsafe fn OutputDebugString(_string: *mut c_char) {}

/// `SendMessage(MainWindow, WM_UDPASYNCEVENT, 0, FD_WRITE)` -- the self-post
/// `Broadcast` makes so the write pump runs. Counted, not dispatched.
pub unsafe fn SendMessage(_window: *mut c_void, _message: u32, _wparam: u32,
                          lparam: i32) -> i32 {
    WSPUDP_STUB.send_message_count += 1;
    lparam
}

impl UDPInterfaceClass {
    /// The shipped constructor: list storage zeroed and `Socket` invalid.
    pub unsafe fn construct(this: *mut Self) {
        (*this).BroadcastAddresses = <AddressList>::default();
        (*this).LocalAddresses = <AddressList>::default();
        (*this).InBuffers = <PacketList>::default();
        (*this).OutBuffers = <PacketList>::default();
        (*this).WinsockInitialised = false;
        (*this).Socket = 0xFFFF_FFFFu32;
        (*this).ReceiveBuffer = [0u8; 1024];
    }

    /// `~UDPInterfaceClass`: drain both address lists, then `Close()`.
    pub unsafe fn destructor(this: *mut Self) {
        while AddressList::Count(&raw const (*this).BroadcastAddresses) != 0 {
            let __p = *(AddressList::operator_index(&raw mut (*this).BroadcastAddresses, 0));
            if !__p.is_null() {
                cnc_free(__p as *mut c_void);
            }
            AddressList::Delete(&raw mut (*this).BroadcastAddresses, 0);
        }
        while AddressList::Count(&raw const (*this).LocalAddresses) != 0 {
            let __p = *(AddressList::operator_index(&raw mut (*this).LocalAddresses, 0));
            if !__p.is_null() {
                cnc_free(__p as *mut c_void);
            }
            AddressList::Delete(&raw mut (*this).LocalAddresses, 0);
        }
        UDPInterfaceClass::Close(this);
    }

    /// `WinsockInterfaceClass::Init` (`WSPROTO.CPP:289`): the WSAStartup gate.
    pub unsafe fn Init(this: *mut Self) -> bool {
        if (*this).WinsockInitialised {
            return true;
        }
        if cnc_wspudp_wsa_startup(0x0101, std::ptr::null_mut()) != 0 {
            return false;
        }
        (*this).WinsockInitialised = true;
        true
    }

    /// `WinsockInterfaceClass::Close` (`WSPROTO.CPP:117`).
    pub unsafe fn Close(this: *mut Self) {
        if !(*this).WinsockInitialised {
            return;
        }
        UDPInterfaceClass::Close_Socket(this);
        cnc_wspudp_wsa_cleanup();
        (*this).WinsockInitialised = false;
    }

    /// `WinsockInterfaceClass::Close_Socket` (`WSPROTO.CPP:158`).
    pub unsafe fn Close_Socket(this: *mut Self) {
        if (*this).Socket != 0xFFFF_FFFFu32 {
            cnc_wspudp_closesocket((*this).Socket);
            (*this).Socket = 0xFFFF_FFFFu32;
        }
    }

    /// `WinsockInterfaceClass::Set_Socket_Options` (`WSPROTO.CPP:561`).
    pub unsafe fn Set_Socket_Options(this: *mut Self) -> bool {
        let enabled: i32 = 1;
        cnc_wspudp_setsockopt(
            (*this).Socket,
            0xFFFF,
            0x0020,
            &enabled as *const i32 as *const c_void,
            4,
        );
        true
    }

    /// `WinsockInterfaceClass::Clear_Socket_Error` (`WSPROTO.CPP:531`).
    pub unsafe fn Clear_Socket_Error(_this: *mut Self, socket: u32) {
        let mut error: i32 = 0;
        let mut size: i32 = 4;
        cnc_wspudp_getsockopt(
            socket,
            0xFFFF,
            0x1007,
            &mut error as *mut i32 as *mut c_void,
            &mut size as *mut i32,
        );
    }
}

// --- the unit-test / harness view of the object ---------------------------

impl UDPInterfaceClass {
    pub unsafe fn stub_broadcast_count(this: *mut Self) -> i32 {
        AddressList::Count(&raw const (*this).BroadcastAddresses)
    }

    pub unsafe fn stub_local_count(this: *mut Self) -> i32 {
        AddressList::Count(&raw const (*this).LocalAddresses)
    }

    pub unsafe fn stub_in_count(this: *mut Self) -> i32 {
        PacketList::Count(&raw const (*this).InBuffers)
    }

    pub unsafe fn stub_out_count(this: *mut Self) -> i32 {
        PacketList::Count(&raw const (*this).OutBuffers)
    }

    pub unsafe fn stub_broadcast_byte(this: *mut Self, index: i32, offset: i32) -> u8 {
        let pointer = *(AddressList::operator_index(
            &raw mut (*this).BroadcastAddresses,
            index,
        ));
        *pointer.offset(offset as isize)
    }

    pub unsafe fn stub_local_byte(this: *mut Self, index: i32, offset: i32) -> u8 {
        let pointer = *(AddressList::operator_index(
            &raw mut (*this).LocalAddresses,
            index,
        ));
        *pointer.offset(offset as isize)
    }

    pub unsafe fn stub_packet_len(this: *mut Self, incoming: bool, index: i32) -> i32 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index(list, index));
        (*packet).BufferLen
    }

    pub unsafe fn stub_packet_byte(this: *mut Self, incoming: bool, index: i32,
                                   offset: i32) -> u8 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index(list, index));
        (*packet).Buffer[offset as usize]
    }

    pub unsafe fn stub_packet_address_byte(this: *mut Self, incoming: bool,
                                           index: i32, offset: i32) -> u8 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index(list, index));
        (*packet).Address[offset as usize]
    }

    pub unsafe fn stub_packet_broadcast(this: *mut Self, index: i32) -> bool {
        let packet = *(PacketList::operator_index(&raw mut (*this).OutBuffers, index));
        (*packet).IsBroadcast
    }

    pub unsafe fn stub_socket(this: *mut Self) -> u32 {
        (*this).Socket
    }

    pub unsafe fn stub_initialised(this: *mut Self) -> bool {
        (*this).WinsockInitialised
    }
}

// --- the shared Winsock stub ----------------------------------------------

struct WspudpStubState {
    next_socket: u32,
    socket_created: i32,
    socket_fail: i32,
    bound_port: u16,
    bind_count: i32,
    bind_error: i32,
    linger_onoff: u16,
    linger_linger: u16,
    broadcast_option: i32,
    last_error: i32,
    recv_ready: bool,
    recv_len: i32,
    recv_addr: u32,
    recv_data: [u8; 1024],
    recv_error: i32,
    send_error: i32,
    sent_count: i32,
    sent_len: i32,
    sent_addr: u32,
    sent_data: [u8; 1024],
    send_message_count: i32,
    keyboard_checks: i32,
    error_clears: i32,
}

impl WspudpStubState {
    const fn fresh() -> Self {
        WspudpStubState {
            next_socket: 0x51,
            socket_created: 0,
            socket_fail: 0,
            bound_port: 0,
            bind_count: 0,
            bind_error: 0,
            linger_onoff: 0,
            linger_linger: 0,
            broadcast_option: 0,
            last_error: 0,
            recv_ready: false,
            recv_len: 0,
            recv_addr: 0,
            recv_data: [0u8; 1024],
            recv_error: 0,
            send_error: 0,
            sent_count: 0,
            sent_len: 0,
            sent_addr: 0,
            sent_data: [0u8; 1024],
            send_message_count: 0,
            keyboard_checks: 0,
            error_clears: 0,
        }
    }
}

static mut WSPUDP_STUB: WspudpStubState = WspudpStubState::fresh();

/// The host's local-address list `Open_Socket` walks. Two addresses, in the
/// shipped byte order (network order, read back as the code's `%d.%d...`).
static mut WSPUDP_HOST_ADDRESSES: [u32; 3] =
    [0x0302_010Au32, 0x0700_A8C0u32, 0];
static mut WSPUDP_HOST_POINTERS: [*mut c_char; 3] = [
    std::ptr::null_mut(),
    std::ptr::null_mut(),
    std::ptr::null_mut(),
];
static mut WSPUDP_HOSTENT: hostent = hostent {
    h_name: std::ptr::null_mut(),
    h_aliases: std::ptr::null_mut(),
    h_addrtype: 2,
    h_length: 4,
    h_addr_list: std::ptr::null_mut(),
};
static mut WSPUDP_HOSTNAME: [u8; 12] = *b"cnc-udp-host";

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_socket(_domain: i32, _type: i32,
                                           _protocol: i32) -> u32 {
    WSPUDP_STUB.socket_created += 1;
    if WSPUDP_STUB.socket_fail != 0 {
        return 0xFFFF_FFFFu32;
    }
    WSPUDP_STUB.next_socket
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_closesocket(_socket: u32) -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_bind(_socket: u32, name: *const c_void,
                                         _namelen: i32) -> i32 {
    WSPUDP_STUB.bind_count += 1;
    if !name.is_null() {
        let family = *(name as *const u16);
        let port = *((name as *const u8).add(2) as *const u16);
        if family == 2 {
            WSPUDP_STUB.bound_port = port;
        }
    }
    if WSPUDP_STUB.bind_error != 0 {
        -1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_setsockopt(
    _socket: u32,
    _level: i32,
    optname: i32,
    optval: *const c_void,
    _optlen: i32,
) -> i32 {
    if !optval.is_null() {
        if optname == 0x0080 {
            WSPUDP_STUB.linger_onoff = *(optval as *const u16);
            WSPUDP_STUB.linger_linger = *((optval as *const u8).add(2) as *const u16);
        } else if optname == 0x0020 {
            WSPUDP_STUB.broadcast_option = *(optval as *const i32);
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_getsockopt(
    _socket: u32,
    _level: i32,
    _optname: i32,
    optval: *mut c_void,
    optlen: *mut i32,
) -> i32 {
    WSPUDP_STUB.error_clears += 1;
    if !optval.is_null() {
        *(optval as *mut i32) = 0;
    }
    if !optlen.is_null() {
        *optlen = 4;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_gethostname(name: *mut c_char, namelen: i32) -> i32 {
    if name.is_null() || namelen <= 0 {
        return 0;
    }
    let mut copied = 0usize;
    while copied < (namelen as usize - 1)
        && copied < WSPUDP_HOSTNAME.len()
        && WSPUDP_HOSTNAME[copied] != 0
    {
        *name.add(copied) = WSPUDP_HOSTNAME[copied] as c_char;
        copied += 1;
    }
    *name.add(copied) = 0;
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_gethostbyname(_name: *const c_char) -> *mut hostent {
    WSPUDP_HOST_POINTERS[0] =
        std::ptr::addr_of_mut!(WSPUDP_HOST_ADDRESSES[0]) as *mut c_char;
    WSPUDP_HOST_POINTERS[1] =
        std::ptr::addr_of_mut!(WSPUDP_HOST_ADDRESSES[1]) as *mut c_char;
    WSPUDP_HOST_POINTERS[2] = std::ptr::null_mut();
    WSPUDP_HOSTENT = hostent {
        h_name: WSPUDP_HOSTNAME.as_mut_ptr() as *mut c_char,
        h_aliases: std::ptr::null_mut(),
        h_addrtype: 2,
        h_length: 4,
        h_addr_list: WSPUDP_HOST_POINTERS.as_mut_ptr(),
    };
    &raw mut WSPUDP_HOSTENT
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_recvfrom(
    _socket: u32,
    buf: *mut c_char,
    len: i32,
    _flags: i32,
    from: *mut c_void,
    fromlen: *mut i32,
) -> i32 {
    if WSPUDP_STUB.recv_error != 0 {
        return -1;
    }
    if !WSPUDP_STUB.recv_ready {
        return 0;
    }
    let count = WSPUDP_STUB.recv_len.min(len).max(0);
    if !buf.is_null() {
        std::ptr::copy_nonoverlapping(WSPUDP_STUB.recv_data.as_ptr(), buf as *mut u8,
                                      count as usize);
    }
    if !from.is_null() {
        let base = from as *mut u8;
        *(base as *mut u16) = 2;
        *(base.add(2) as *mut u16) = 0;
        *(base.add(4) as *mut u32) = WSPUDP_STUB.recv_addr;
        for offset in 8..16 {
            *base.add(offset) = 0;
        }
    }
    if !fromlen.is_null() {
        *fromlen = 16;
    }
    count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_sendto(
    _socket: u32,
    buf: *const c_char,
    len: i32,
    _flags: i32,
    to: *const c_void,
    _tolen: i32,
) -> i32 {
    if WSPUDP_STUB.send_error != 0 {
        WSPUDP_STUB.last_error = WSPUDP_STUB.send_error;
        return -1;
    }
    let count = len.clamp(0, 1024);
    if !buf.is_null() {
        std::ptr::copy_nonoverlapping(buf as *const u8, WSPUDP_STUB.sent_data.as_mut_ptr(),
                                      count as usize);
    }
    WSPUDP_STUB.sent_len = count;
    if !to.is_null() {
        WSPUDP_STUB.sent_addr = *((to as *const u8).add(4) as *const u32);
    }
    WSPUDP_STUB.sent_count += 1;
    count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_last_error() -> i32 {
    WSPUDP_STUB.last_error
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_wsa_startup(_version: u16, _data: *mut c_void) -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_wsa_cleanup() -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_htons(value: u16) -> u16 {
    if cfg!(target_endian = "big") { value } else { value.swap_bytes() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_htonl(value: u32) -> u32 {
    if cfg!(target_endian = "big") { value } else { value.swap_bytes() }
}

/// The fixed-arity spelling of the shipped
/// `sscanf(ip_addr, "%hhu.%hhu.%hhu.%hhu", ...)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_scan_ip(
    source: *const c_char,
    _format: *const c_char,
    a: *mut u8,
    b: *mut u8,
    c: *mut u8,
    d: *mut u8,
) -> i32 {
    if source.is_null() || a.is_null() || b.is_null() || c.is_null() || d.is_null() {
        return 0;
    }
    let mut index = 0usize;
    let out = [a, b, c, d];
    let mut parsed = 0;
    for slot in out.iter() {
        while *source.add(index) == ' ' as c_char || *source.add(index) == '\t' as c_char {
            index += 1;
        }
        let mut value: u32 = 0;
        let mut digits = 0;
        loop {
            let byte = *source.add(index);
            if byte < '0' as c_char || byte > '9' as c_char {
                break;
            }
            value = value.wrapping_mul(10).wrapping_add((byte - '0' as c_char) as u32);
            index += 1;
            digits += 1;
        }
        if digits == 0 {
            break;
        }
        **slot = value as u8;
        parsed += 1;
        if *source.add(index) == '.' as c_char {
            index += 1;
        } else {
            break;
        }
    }
    parsed
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_memcmp(a: *const c_void, b: *const c_void,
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
pub unsafe extern "C" fn cnc_wspudp_stub_reset() {
    WSPUDP_STUB = WspudpStubState::fresh();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_socket_fail(fail: i32) {
    WSPUDP_STUB.socket_fail = fail;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_bind_error(error: i32) {
    WSPUDP_STUB.bind_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_recv_error(error: i32) {
    WSPUDP_STUB.recv_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_recv(data: *const u8, len: i32,
                                                  address: u32) {
    let count = len.clamp(0, 1024) as usize;
    if !data.is_null() {
        std::ptr::copy_nonoverlapping(data, WSPUDP_STUB.recv_data.as_mut_ptr(), count);
    }
    WSPUDP_STUB.recv_len = count as i32;
    WSPUDP_STUB.recv_addr = address;
    WSPUDP_STUB.recv_ready = true;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_clear_recv() {
    WSPUDP_STUB.recv_ready = false;
    WSPUDP_STUB.recv_len = 0;
    WSPUDP_STUB.recv_addr = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_send_error(error: i32) {
    WSPUDP_STUB.send_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_bind_count() -> i32 {
    WSPUDP_STUB.bind_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_bound_port() -> u16 {
    WSPUDP_STUB.bound_port
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_linger_onoff() -> u16 {
    WSPUDP_STUB.linger_onoff
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_linger_linger() -> u16 {
    WSPUDP_STUB.linger_linger
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_broadcast_option() -> i32 {
    WSPUDP_STUB.broadcast_option
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_sent_count() -> i32 {
    WSPUDP_STUB.sent_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_sent_len() -> i32 {
    WSPUDP_STUB.sent_len
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_sent_byte(index: i32) -> u8 {
    WSPUDP_STUB.sent_data[index as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_sent_addr() -> u32 {
    WSPUDP_STUB.sent_addr
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_send_message_count() -> i32 {
    WSPUDP_STUB.send_message_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_keyboard_checks() -> i32 {
    WSPUDP_STUB.keyboard_checks
}

/// The C++ stub's `KeyboardClass::Check` reports the same side effect into the
/// one shared counter.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_note_keyboard_check() {
    WSPUDP_STUB.keyboard_checks += 1;
}

/// The C++ stub's `SendMessage` reports the same self-post into the one shared
/// counter.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_note_send_message() {
    WSPUDP_STUB.send_message_count += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_error_clears() -> i32 {
    WSPUDP_STUB.error_clears
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_last_error() -> i32 {
    WSPUDP_STUB.last_error
}
'''


def fail(message: str) -> None:
    print("patch_wspudp_output: " + message, file=sys.stderr)
    raise SystemExit(1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = src.read_text()

    for required in REQUIRED:
        if required not in text:
            fail("translation lost %r" % required)
    if "impl DestructibleUnsafe for UDPInterfaceClass" in text:
        fail("the destructor impl survived the normaliser")

    # cpp2rust numbers calls to external functions; the stub carries the plain
    # ABI names.
    text = re.sub(r"\bcnc_wspudp_([a-z_]+)_[0-9]+\b", r"cnc_wspudp_\1", text)
    text = re.sub(r"\b(WWDebugString|OutputDebugString|SendMessage)_[0-9]+\b",
                  r"\1", text)

    # The Winsock constants the translation still spells through `libc`.
    text = text.replace("libc::SOCK_DGRAM", "2")
    text = text.replace("libc::SOL_SOCKET", "0xFFFF")

    # Extern globals arrive as `LazyCell` accesses because cpp2rust cannot see
    # their definitions. They are statics here.
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut (\w+),?\s*\)\)",
        r"\1",
        text,
    )
    if "LazyCell" in text:
        fail("a LazyCell spelling survived the unwrapping")

    # `new unsigned char[4]` and the matching `delete[]` are the C heap's.
    if text.count(ALLOC) != 2:
        fail("the two address allocations changed shape")
    text = text.replace(ALLOC, "(cnc_malloc(4) as *mut u8)")
    if text.count(ADDRESS_FREE) != 1:
        fail("the address free block changed shape")
    text = text.replace(ADDRESS_FREE, ADDRESS_FREE_FIXED)

    # `long` is Win32's 32-bit word, pinned to `cnc_long` (i32) before
    # translation; `Message_Handler` already returns i32 in the raw output.
    if not re.search(r"pub unsafe fn Message_Handler\(.*?\) -> i32 \{", text, re.S):
        fail("the Message_Handler return shape changed")
    if text.count(") -> i64 {") != 0 or text.count("as i64") != 0:
        fail("the Message_Handler return statements changed shape")

    # Every remaining `Box::from_raw` is the `new WinsockBufferType` packet,
    # allocated by `Box::leak(Box::new(..))`; its free is correct.

    text = text.rstrip("\n") + "\n" + APPENDIX

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived the patch")
    if text.count("pub struct UDPInterfaceClass {") != 1:
        fail("the UDPInterfaceClass struct is duplicated")
    if "pub unsafe fn destructor(this: *mut Self)" not in text:
        fail("the destructor was not re-emitted")
    if "pub unsafe fn construct(this: *mut Self)" not in text:
        fail("the constructor was not re-emitted")
    if text.count("#[no_mangle]") < 30:
        fail("the stub ABI is incomplete")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_wspudp_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
