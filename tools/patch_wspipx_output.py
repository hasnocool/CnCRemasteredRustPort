#!/usr/bin/env python3
"""Apply the closure-specific fixes the `WSPIPX` translation needs.

`cpp/extracted/wspipx/wspipx_translate.cpp` is the de-virtualized
`IPXInterfaceClass`: one concrete class with the reached
`WinsockInterfaceClass` members flattened in, and the shipped bodies
(`Get_Network_Card_Address`, `Open_Socket`, `Message_Handler`, plus
`IPXAddressClass`'s `Set_Address`/`Get_Address`) verbatim. The translator still
needs what every class migration needs:

1. **The constructor is stripped.** `normalize_cpp2rust.py` drops the
   `DefaultConstructibleUnsafe` impl. The constructor's whole job is the
   flattened base initialisation plus the three address arrays. It is
   re-emitted here.
2. **The base members are unresolved calls.** `Init`, `Close_Socket`,
   `Set_Socket_Options` and `Clear_Socket_Error` are flattened base bodies, so
   the class calls them without a definition. They are spelled here over the
   same `cnc_wspipx_*` socket ABI the C++ stub calls.
3. **The Winsock/IPX ABI is numbered.** cpp2rust suffixes every call to an
   external function (`cnc_wspipx_socket_0`); the definitions carry the
   unsuffixed ABI names, so the suffixes are removed.
4. **`OutputDebugString` is also numbered**, and is re-emitted here.
5. **The socket surface itself** (`cnc_wspipx_*`) is one state shared by the
   C++ extraction (whose wrappers call these symbols) and the Rust
   translation. The harness and the unit tests drive it through the
   `cnc_wspipx_stub_*` controls at the end, including the queue control that
   puts an outgoing packet where the shipped callers elsewhere would.

The shape is asserted before any rewrite, so a translation that drifts fails
naming the member instead of publishing a plausible-looking file.

Usage: patch_wspipx_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


REQUIRED = (
    "pub struct IPXInterfaceClass",
    "InBuffers: PacketList",
    "OutBuffers: PacketList",
    "WinsockInitialised: bool",
    "Socket: u32",
    "ReceiveBuffer: [u8; 1024]",
    "BroadcastNet: [u8; 4]",
    "BroadcastNode: [u8; 6]",
    "MyNode: [u8; 6]",
    "IPXSocketNumber: u32",
    "pub unsafe fn Get_Network_Card_Address",
    "pub unsafe fn Open_Socket",
    "pub unsafe fn Message_Handler",
    "pub unsafe fn Set_Address",
    "pub unsafe fn Get_Address",
    "cnc_wspipx_socket_",
    "cnc_wspipx_closesocket_",
    "cnc_wspipx_bind_",
    "cnc_wspipx_setsockopt_",
    "cnc_wspipx_getsockopt_",
    "cnc_wspipx_recvfrom_",
    "cnc_wspipx_sendto_",
    "cnc_wspipx_last_error_",
    "cnc_wspipx_htons_",
    "cnc_wspipx_memcmp_",
    "OutputDebugString_",
    "libc::SOCK_DGRAM",
    "libc::SOL_SOCKET",
    "4294967295_u32 as u32",
)

APPENDIX = r'''

// ---------------------------------------------------------------------------
// The flattened base members, the stripped constructor, the shared Win32/IPX
// stub, and the harness view. Everything below is re-emitted or stub closure;
// it is not shipped arithmetic.
// ---------------------------------------------------------------------------

pub unsafe fn OutputDebugString(_string: *mut c_char) {}

impl IPXInterfaceClass {
    /// The shipped constructor: the flattened base fields, then the three
    /// address arrays at their broadcast defaults.
    pub unsafe fn construct(this: *mut Self) {
        (*this).InBuffers = <PacketList>::default();
        (*this).OutBuffers = <PacketList>::default();
        (*this).WinsockInitialised = false;
        (*this).Socket = 0xFFFF_FFFFu32;
        (*this).BroadcastNet = [0xffu8; 4];
        (*this).BroadcastNode = [0xffu8; 6];
        (*this).MyNode = [0xffu8; 6];
    }

    /// `WinsockInterfaceClass::Init` (`WSPROTO.CPP:289`): discard the queues,
    /// start Winsock, then require its major/minor to match.
    pub unsafe fn Init(this: *mut Self) -> bool {
        if (*this).WinsockInitialised {
            return true;
        }
        (*this).Socket = 0xFFFF_FFFFu32;
        while PacketList::Count(&raw const (*this).InBuffers) != 0 {
            let packet = *(PacketList::operator_index_5(&raw mut (*this).InBuffers, 0));
            if !packet.is_null() {
                std::mem::drop(Box::from_raw(packet));
            }
            PacketList::Delete(&raw mut (*this).InBuffers, 0);
        }
        while PacketList::Count(&raw const (*this).OutBuffers) != 0 {
            let packet = *(PacketList::operator_index_5(&raw mut (*this).OutBuffers, 0));
            if !packet.is_null() {
                std::mem::drop(Box::from_raw(packet));
            }
            PacketList::Delete(&raw mut (*this).OutBuffers, 0);
        }
        let mut info: [u8; 512] = [0u8; 512];
        let version: u16 = 0x0101;
        let rc = cnc_wspipx_wsa_startup(version, info.as_mut_ptr() as *mut c_void);
        if rc != 0 {
            return false;
        }
        let reported = u16::from_ne_bytes([info[0], info[1]]);
        if (reported & 0x00ff) != (version & 0x00ff) || (reported >> 8) != (version >> 8) {
            return false;
        }
        (*this).WinsockInitialised = true;
        true
    }

    /// `WinsockInterfaceClass::Close_Socket` (`WSPROTO.CPP:158`).
    pub unsafe fn Close_Socket(this: *mut Self) {
        if (*this).Socket != 0xFFFF_FFFFu32 {
            cnc_wspipx_closesocket((*this).Socket);
            (*this).Socket = 0xFFFF_FFFFu32;
        }
    }

    /// `WinsockInterfaceClass::Set_Socket_Options` (`WSPROTO.CPP:561`).
    pub unsafe fn Set_Socket_Options(this: *mut Self) -> bool {
        let mut receive: i32 = 1024 * 128;
        let mut transmit: i32 = 1024 * 128;
        cnc_wspipx_setsockopt(
            (*this).Socket,
            0xFFFF,
            0x1002,
            &mut receive as *mut i32 as *const c_void,
            4,
        );
        cnc_wspipx_setsockopt(
            (*this).Socket,
            0xFFFF,
            0x1001,
            &mut transmit as *mut i32 as *const c_void,
            4,
        );
        true
    }

    /// `WinsockInterfaceClass::Clear_Socket_Error` (`WSPROTO.CPP:531`).
    pub unsafe fn Clear_Socket_Error(_this: *mut Self, socket: u32) {
        let mut error: u32 = 0;
        let mut size: i32 = 4;
        cnc_wspipx_getsockopt(
            socket,
            0xFFFF,
            0x1007,
            &mut error as *mut u32 as *mut c_void,
            &mut size as *mut i32,
        );
        error = 0;
        cnc_wspipx_setsockopt(
            socket,
            0xFFFF,
            0x1007,
            &mut error as *mut u32 as *const c_void,
            size,
        );
    }
}

// --- the harness / unit-test view of the object ---------------------------

impl IPXInterfaceClass {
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

    /// The shipped callers elsewhere in the game (`WSPROTO.CPP`'s `WriteTo`)
    /// are what put an outgoing packet in the queue; this control does the
    /// same shape for the differential harness.
    pub unsafe fn stub_queue_outgoing(this: *mut Self, data: *const u8, len: i32,
                                      netnum: *const u8, nodenum: *const u8,
                                      is_broadcast: i32) {
        let packet = Box::leak(Box::new(<tWinsockBufferType>::default()))
            as *mut tWinsockBufferType;
        (*packet).BufferLen = len.clamp(0, 1024);
        (*packet).IsBroadcast = is_broadcast != 0;
        (*packet).Address = [0u8; 64];
        if !netnum.is_null() {
            std::ptr::copy_nonoverlapping(netnum, (*packet).Address.as_mut_ptr(), 4);
        }
        if !nodenum.is_null() {
            std::ptr::copy_nonoverlapping(nodenum, (*packet).Address.as_mut_ptr().add(4), 6);
        }
        if !data.is_null() && (*packet).BufferLen > 0 {
            std::ptr::copy_nonoverlapping(data, (*packet).Buffer.as_mut_ptr(),
                                          (*packet).BufferLen as usize);
        }
        PacketList::Add(&raw mut (*this).OutBuffers, &packet);
    }

    pub unsafe fn stub_socket(this: *mut Self) -> u32 {
        (*this).Socket
    }

    pub unsafe fn stub_initialised(this: *mut Self) -> bool {
        (*this).WinsockInitialised
    }

    pub unsafe fn stub_ipx_socket_number(this: *mut Self) -> u32 {
        (*this).IPXSocketNumber
    }

    pub unsafe fn stub_broadcast_net_byte(this: *mut Self, offset: i32) -> u8 {
        (*this).BroadcastNet[offset as usize]
    }

    pub unsafe fn stub_broadcast_node_byte(this: *mut Self, offset: i32) -> u8 {
        (*this).BroadcastNode[offset as usize]
    }

    pub unsafe fn stub_my_node_byte(this: *mut Self, offset: i32) -> u8 {
        (*this).MyNode[offset as usize]
    }
}

// --- the shared Win32/IPX stub --------------------------------------------

struct WspipxStubState {
    next_socket: u32,
    socket_count: i32,
    socket_fail: i32,
    socket_fail_at: i32,
    bind_count: i32,
    bind_error: i32,
    bind_fail_at: i32,
    bind_family: [u16; 4],
    bind_netnum: [[u8; 4]; 4],
    bind_nodenum: [[u8; 6]; 4],
    bind_socket: [u16; 4],
    close_count: i32,
    getsockopt_count: i32,
    adapter_error: i32,
    requested_adapter: i32,
    adapter_netnum: [u8; 4],
    adapter_nodenum: [u8; 6],
    broadcast_option: i32,
    ptype: i32,
    filterptype: i32,
    rcvbuf: i32,
    sndbuf: i32,
    error_clears: i32,
    error_sets: i32,
    recv_ready: bool,
    recv_len: i32,
    recv_netnum: [u8; 4],
    recv_nodenum: [u8; 6],
    recv_data: [u8; 1024],
    recv_error: i32,
    send_error: i32,
    sent_count: i32,
    sent_len: i32,
    sent_socket: u16,
    sent_netnum: [u8; 4],
    sent_nodenum: [u8; 6],
    sent_data: [u8; 1024],
    last_error: i32,
}

impl WspipxStubState {
    const fn fresh() -> Self {
        WspipxStubState {
            next_socket: 0x51,
            socket_count: 0,
            socket_fail: 0,
            socket_fail_at: 0,
            bind_count: 0,
            bind_error: 0,
            bind_fail_at: 0,
            bind_family: [0; 4],
            bind_netnum: [[0; 4]; 4],
            bind_nodenum: [[0; 6]; 4],
            bind_socket: [0; 4],
            close_count: 0,
            getsockopt_count: 0,
            adapter_error: 0,
            requested_adapter: 0,
            adapter_netnum: [0x11, 0x22, 0x33, 0x44],
            adapter_nodenum: [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff],
            broadcast_option: 0,
            ptype: 0,
            filterptype: 0,
            rcvbuf: 0,
            sndbuf: 0,
            error_clears: 0,
            error_sets: 0,
            recv_ready: false,
            recv_len: 0,
            recv_netnum: [0; 4],
            recv_nodenum: [0; 6],
            recv_data: [0; 1024],
            recv_error: 0,
            send_error: 0,
            sent_count: 0,
            sent_len: 0,
            sent_socket: 0,
            sent_netnum: [0; 4],
            sent_nodenum: [0; 6],
            sent_data: [0; 1024],
            last_error: 0,
        }
    }
}

static mut WSPIPX_STUB: WspipxStubState = WspipxStubState::fresh();

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_socket(_domain: i32, _type: i32,
                                           _protocol: i32) -> u32 {
    WSPIPX_STUB.socket_count += 1;
    if WSPIPX_STUB.socket_fail != 0
        || (WSPIPX_STUB.socket_fail_at > 0
            && WSPIPX_STUB.socket_count == WSPIPX_STUB.socket_fail_at)
    {
        return 0xFFFF_FFFFu32;
    }
    WSPIPX_STUB.next_socket
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_closesocket(_socket: u32) -> i32 {
    WSPIPX_STUB.close_count += 1;
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_bind(_socket: u32, name: *const c_void,
                                         _namelen: i32) -> i32 {
    let index = (WSPIPX_STUB.bind_count.clamp(0, 3)) as usize;
    if !name.is_null() {
        let base = name as *const u8;
        WSPIPX_STUB.bind_family[index] = *(base as *const u16);
        for offset in 0..4 {
            WSPIPX_STUB.bind_netnum[index][offset] = *base.add(2 + offset);
        }
        for offset in 0..6 {
            WSPIPX_STUB.bind_nodenum[index][offset] = *base.add(6 + offset);
        }
        WSPIPX_STUB.bind_socket[index] = *(base.add(12) as *const u16);
    }
    WSPIPX_STUB.bind_count += 1;
    if WSPIPX_STUB.bind_error != 0
        || (WSPIPX_STUB.bind_fail_at > 0
            && WSPIPX_STUB.bind_count == WSPIPX_STUB.bind_fail_at)
    {
        -1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_setsockopt(
    _socket: u32,
    _level: i32,
    optname: i32,
    optval: *const c_void,
    _optlen: i32,
) -> i32 {
    if !optval.is_null() {
        match optname {
            0x0020 => WSPIPX_STUB.broadcast_option = *(optval as *const i32),
            0x4000 => WSPIPX_STUB.ptype = *(optval as *const i32),
            0x4001 => WSPIPX_STUB.filterptype = *(optval as *const i32),
            0x1002 => WSPIPX_STUB.rcvbuf = *(optval as *const i32),
            0x1001 => WSPIPX_STUB.sndbuf = *(optval as *const i32),
            0x1007 => WSPIPX_STUB.error_sets += 1,
            _ => {}
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_getsockopt(
    _socket: u32,
    _level: i32,
    optname: i32,
    optval: *mut c_void,
    optlen: *mut i32,
) -> i32 {
    if optname == 0x1007 {
        WSPIPX_STUB.error_clears += 1;
        if !optval.is_null() {
            *(optval as *mut i32) = 0;
        }
        if !optlen.is_null() {
            *optlen = 4;
        }
        return 0;
    }
    if optname != 0x4007 {
        return -1;
    }
    WSPIPX_STUB.getsockopt_count += 1;
    if WSPIPX_STUB.adapter_error != 0 {
        WSPIPX_STUB.last_error = WSPIPX_STUB.adapter_error;
        return -1;
    }
    if !optval.is_null() {
        let data = optval as *mut u8;
        let requested_adapter = *(optval as *const i32);
        WSPIPX_STUB.requested_adapter = requested_adapter;
        for offset in 0..4 {
            *data.add(4 + offset) = WSPIPX_STUB.adapter_netnum[offset];
        }
        for offset in 0..6 {
            *data.add(8 + offset) = WSPIPX_STUB.adapter_nodenum[offset];
        }
        *data.add(14) = 0;
        *data.add(15) = 1;
        *(data.add(16) as *mut i32) = 1500;
        *(data.add(20) as *mut u32) = 0;
    }
    if !optlen.is_null() {
        *optlen = 24;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_recvfrom(
    _socket: u32,
    buf: *mut c_char,
    len: i32,
    _flags: i32,
    from: *mut c_void,
    fromlen: *mut i32,
) -> i32 {
    if WSPIPX_STUB.recv_error != 0 {
        WSPIPX_STUB.last_error = WSPIPX_STUB.recv_error;
        return -1;
    }
    if !WSPIPX_STUB.recv_ready {
        return 0;
    }
    let count = WSPIPX_STUB.recv_len.min(len).max(0);
    if !buf.is_null() && count > 0 {
        std::ptr::copy_nonoverlapping(WSPIPX_STUB.recv_data.as_ptr(), buf as *mut u8,
                                      count as usize);
    }
    if !from.is_null() {
        let base = from as *mut u8;
        *(base as *mut u16) = 6;
        for offset in 0..4 {
            *base.add(2 + offset) = WSPIPX_STUB.recv_netnum[offset];
        }
        for offset in 0..6 {
            *base.add(6 + offset) = WSPIPX_STUB.recv_nodenum[offset];
        }
        *(base.add(12) as *mut u16) = 0;
    }
    if !fromlen.is_null() {
        *fromlen = 14;
    }
    count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_sendto(
    _socket: u32,
    buf: *const c_char,
    len: i32,
    _flags: i32,
    to: *const c_void,
    _tolen: i32,
) -> i32 {
    if WSPIPX_STUB.send_error != 0 {
        WSPIPX_STUB.last_error = WSPIPX_STUB.send_error;
        return -1;
    }
    let count = len.clamp(0, 1024);
    if !buf.is_null() && count > 0 {
        std::ptr::copy_nonoverlapping(buf as *const u8, WSPIPX_STUB.sent_data.as_mut_ptr(),
                                      count as usize);
    }
    WSPIPX_STUB.sent_len = count;
    if !to.is_null() {
        let base = to as *const u8;
        for offset in 0..4 {
            WSPIPX_STUB.sent_netnum[offset] = *base.add(2 + offset);
        }
        for offset in 0..6 {
            WSPIPX_STUB.sent_nodenum[offset] = *base.add(6 + offset);
        }
        WSPIPX_STUB.sent_socket = *(base.add(12) as *const u16);
    }
    WSPIPX_STUB.sent_count += 1;
    count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_last_error() -> i32 {
    WSPIPX_STUB.last_error
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_wsa_startup(_version: u16, data: *mut c_void) -> i32 {
    if !data.is_null() {
        *(data as *mut u16) = 0x0101;
        *(data as *mut u16).add(1) = 0x0101;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_wsa_cleanup() -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_htons(value: u16) -> u16 {
    if cfg!(target_endian = "big") { value } else { value.swap_bytes() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_memcmp(a: *const c_void, b: *const c_void,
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
pub unsafe extern "C" fn cnc_wspipx_stub_reset() {
    WSPIPX_STUB = WspipxStubState::fresh();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_socket_fail(fail: i32) {
    WSPIPX_STUB.socket_fail = fail;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_socket_fail_at(call: i32) {
    WSPIPX_STUB.socket_fail_at = call;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_bind_error(error: i32) {
    WSPIPX_STUB.bind_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_bind_fail_at(call: i32) {
    WSPIPX_STUB.bind_fail_at = call;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_getsockopt_error(error: i32) {
    WSPIPX_STUB.adapter_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_adapter(netnum: *const u8, nodenum: *const u8) {
    if !netnum.is_null() {
        std::ptr::copy_nonoverlapping(netnum, WSPIPX_STUB.adapter_netnum.as_mut_ptr(), 4);
    }
    if !nodenum.is_null() {
        std::ptr::copy_nonoverlapping(nodenum, WSPIPX_STUB.adapter_nodenum.as_mut_ptr(), 6);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_recv(data: *const u8, len: i32,
                                                  netnum: *const u8, nodenum: *const u8) {
    let count = len.clamp(0, 1024) as usize;
    if !data.is_null() {
        std::ptr::copy_nonoverlapping(data, WSPIPX_STUB.recv_data.as_mut_ptr(), count);
    }
    if !netnum.is_null() {
        std::ptr::copy_nonoverlapping(netnum, WSPIPX_STUB.recv_netnum.as_mut_ptr(), 4);
    }
    if !nodenum.is_null() {
        std::ptr::copy_nonoverlapping(nodenum, WSPIPX_STUB.recv_nodenum.as_mut_ptr(), 6);
    }
    WSPIPX_STUB.recv_len = count as i32;
    WSPIPX_STUB.recv_ready = true;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_clear_recv() {
    WSPIPX_STUB.recv_ready = false;
    WSPIPX_STUB.recv_len = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_recv_error(error: i32) {
    WSPIPX_STUB.recv_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_set_send_error(error: i32) {
    WSPIPX_STUB.send_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_socket_count() -> i32 {
    WSPIPX_STUB.socket_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_close_count() -> i32 {
    WSPIPX_STUB.close_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_count() -> i32 {
    WSPIPX_STUB.bind_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_family(index: i32) -> u16 {
    WSPIPX_STUB.bind_family[index.clamp(0, 3) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_net_byte(index: i32, offset: i32) -> u8 {
    WSPIPX_STUB.bind_netnum[index.clamp(0, 3) as usize][offset.clamp(0, 3) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_node_byte(index: i32, offset: i32) -> u8 {
    WSPIPX_STUB.bind_nodenum[index.clamp(0, 3) as usize][offset.clamp(0, 5) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_bind_socket(index: i32) -> u16 {
    WSPIPX_STUB.bind_socket[index.clamp(0, 3) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_getsockopt_count() -> i32 {
    WSPIPX_STUB.getsockopt_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_requested_adapter() -> i32 {
    WSPIPX_STUB.requested_adapter
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_broadcast_option() -> i32 {
    WSPIPX_STUB.broadcast_option
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_ptype() -> i32 {
    WSPIPX_STUB.ptype
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_filterptype() -> i32 {
    WSPIPX_STUB.filterptype
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_rcvbuf() -> i32 {
    WSPIPX_STUB.rcvbuf
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sndbuf() -> i32 {
    WSPIPX_STUB.sndbuf
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_error_clears() -> i32 {
    WSPIPX_STUB.error_clears
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_error_sets() -> i32 {
    WSPIPX_STUB.error_sets
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_count() -> i32 {
    WSPIPX_STUB.sent_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_len() -> i32 {
    WSPIPX_STUB.sent_len
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_byte(index: i32) -> u8 {
    WSPIPX_STUB.sent_data[index.clamp(0, 1023) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_net_byte(offset: i32) -> u8 {
    WSPIPX_STUB.sent_netnum[offset.clamp(0, 3) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_node_byte(offset: i32) -> u8 {
    WSPIPX_STUB.sent_nodenum[offset.clamp(0, 5) as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_sent_socket() -> u16 {
    WSPIPX_STUB.sent_socket
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspipx_stub_last_error() -> i32 {
    WSPIPX_STUB.last_error
}
'''


def fail(message: str) -> None:
    print("patch_wspipx_output: " + message, file=sys.stderr)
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
    if "impl DestructibleUnsafe for IPXInterfaceClass" in text:
        fail("the destructor impl survived the normaliser")
    if "pub struct IPXInterfaceClass {" not in text:
        fail("the IPXInterfaceClass struct is missing")

    # cpp2rust numbers calls to external functions; the stub carries the plain
    # ABI names.
    text = re.sub(r"\bcnc_wspipx_([a-z_]+)_[0-9]+\b", r"cnc_wspipx_\1", text)
    text = re.sub(r"\bOutputDebugString_[0-9]+\b", "OutputDebugString", text)

    # The Winsock constants the translation still spells through `libc`.
    text = text.replace("libc::SOCK_DGRAM", "2")
    text = text.replace("libc::SOL_SOCKET", "0xFFFF")

    # `long` is Win32's 32-bit word; `Message_Handler` is the only i64 the
    # Linux translator emits for it.
    if text.count(") -> i64 {") != 1:
        fail("the Message_Handler return shape changed")
    text = text.replace(") -> i64 {", ") -> i32 {")
    if text.count("as i64") != 8:
        fail("the Message_Handler return statements changed shape")
    text = text.replace("as i64", "as i32")

    text = text.rstrip("\n") + "\n" + APPENDIX

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived the patch")
    if text.count("pub struct IPXInterfaceClass {") != 1:
        fail("the IPXInterfaceClass struct is duplicated")
    if "pub unsafe fn construct(this: *mut Self)" not in text:
        fail("the constructor was not re-emitted")
    if "pub unsafe fn Init(this: *mut Self) -> bool" not in text:
        fail("Init was not re-emitted")
    if "pub unsafe fn Close_Socket(this: *mut Self)" not in text:
        fail("Close_Socket was not re-emitted")
    if text.count("#[no_mangle]") < 30:
        fail("the stub ABI is incomplete")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_wspipx_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
