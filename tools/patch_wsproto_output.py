#!/usr/bin/env python3
"""Apply the closure-specific fixes the `WSPROTO` translation needs.

`cpp/extracted/wsproto/wsproto.cpp` is the shipped `WinsockInterfaceClass`: one
class, de-virtualized, with `DynamicVectorClass<WinsockBufferType *>` replaced by
the concrete `PacketList` and the Winsock calls routed onto the `cnc_wsproto_*`
stub ABI. The translator emits the twelve bodies; six mechanical things still
have to be put back or spelled:

1. **The constructor and destructor are stripped.** `normalize_cpp2rust.py`
   drops the runtime `DefaultConstructibleUnsafe`/`DestructibleUnsafe` impls.
   The constructor's body is `WinsockInitialised=false`, `ASync` invalid and
   `Socket` invalid (`WSPROTO.CPP:75-80`); the destructor is `Close()`
   (`:97-100`). Both are re-emitted.
2. **The Winsock ABI is numbered.** cpp2rust suffixes every call to an external
   function (`cnc_wsproto_wsa_startup_8`); the definitions carry the plain ABI
   names, so the suffixes are removed.
3. **The extern globals arrive as `LazyCell` accesses.** `MainWindow` and
   `Keyboard` are statics here, and the `LazyCell::force_mut` wrappers are
   unwrapped.
4. **The Win32 option words are `libc`'s Linux values.** `SOL_SOCKET` and
   `SO_ERROR` are pinned to the shipped Windows values (`0xFFFF`, `0x1007`) so
   the C++ extraction and the Rust stub read the same option numbers.
5. **The temporary `Init` buffer is freed through the C heap.** The translator
   leaks a `Box<[c_char]>` and frees it through `Box::from_raw` of a slice sized
   by `malloc_usable_size`; the shipped `delete[] buffer` is `cnc_free`.
6. **`Message_Handler` returns Win32's 32-bit `long`**, not `i64`.

The socket surface itself (`cnc_wsproto_*`) is one state shared by the C++
extraction (whose macros call these symbols) and the Rust translation. The
harness and the unit tests drive it through the `cnc_wsproto_stub_*` controls at
the end.

The shape is asserted before any rewrite, so a translation that drifts fails
naming the member instead of publishing a plausible-looking file.

Usage: patch_wsproto_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


REQUIRED = (
    "pub struct WinsockInterfaceClass",
    "InBuffers: PacketList",
    "OutBuffers: PacketList",
    "WinsockInitialised: bool",
    "Socket: u32",
    "ASync: *mut c_void",
    "ReceiveBuffer: [u8; 1024]",
    "pub unsafe fn Close(this",
    "pub unsafe fn Close_Socket(this",
    "pub unsafe fn Start_Listening(this",
    "pub unsafe fn Stop_Listening(this",
    "pub unsafe fn Discard_In_Buffers(this",
    "pub unsafe fn Discard_Out_Buffers(this",
    "pub unsafe fn Init(this",
    "pub unsafe fn Read(",
    "pub unsafe fn WriteTo(",
    "pub unsafe fn Broadcast(",
    "pub unsafe fn Clear_Socket_Error(",
    "pub unsafe fn Set_Socket_Options(this",
    "cnc_wsproto_wsa_startup_8",
    "cnc_wsproto_wsa_async_select_5",
    "cnc_wsproto_wsa_cancel_async_request_7",
    "cnc_wsproto_closesocket_4",
    "cnc_wsproto_getsockopt_13",
    "cnc_wsproto_setsockopt_14",
    "cnc_sprintf(",
    "MainWindow_2",
    "Keyboard_1",
    "size_of::<IPXAddressClass>()",
    "size_of::<[u8; 64]>()",
)

# The three shipped `delete [] buffer` sites in `Init`, after normalisation.
FREED_BUFFER = """{
                let mut __p = buffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };"""
FREED_BUFFER_LAST = """{
            let mut __p = buffer;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<c_char>(),
                )))
            }
        };"""
FREED_FIXED = "{ let mut __p = buffer; if !__p.is_null() { cnc_free(__p as *mut c_void) } };"

APPENDIX = r'''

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
'''


def fail(message: str) -> None:
    print("patch_wsproto_output: " + message, file=sys.stderr)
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
    if "impl DestructibleUnsafe for WinsockInterfaceClass" in text:
        fail("the destructor impl survived the normaliser")

    # cpp2rust numbers calls to external functions; the stub carries the plain
    # ABI names.
    text = re.sub(r"\bcnc_wsproto_([a-z_]+)_[0-9]+\b", r"cnc_wsproto_\1", text)
    text = re.sub(r"\b(WWDebugString|OutputDebugString|SendMessage)_[0-9]+\b",
                  r"\1", text)

    # The Win32 option words, pinned to the shipped Windows values.
    if text.count("libc::SOL_SOCKET") != 4:
        fail("the SOL_SOCKET spellings changed shape")
    text = text.replace("libc::SOL_SOCKET", "0xFFFFi32")
    if text.count("libc::SO_ERROR") != 2:
        fail("the SO_ERROR spellings changed shape")
    text = text.replace("libc::SO_ERROR", "0x1007i32")

    # Extern globals arrive as `LazyCell` accesses because cpp2rust cannot see
    # their definitions. They are statics here.
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_2))",
        "MainWindow_2",
    )
    text = text.replace(
        "&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_1)))",
        "Keyboard_1",
    )
    if "std::cell::LazyCell::force_mut(" in text:
        fail("a LazyCell spelling survived the unwrapping")

    # `new char[...]` / `delete [] buffer` is the C heap's, not a leaked Box.
    if text.count(FREED_BUFFER) != 2:
        fail("the two early `delete [] buffer` sites changed shape")
    text = text.replace(FREED_BUFFER, FREED_FIXED)
    if text.count(FREED_BUFFER_LAST) != 1:
        fail("the success-path `delete [] buffer` site changed shape")
    text = text.replace(FREED_BUFFER_LAST, FREED_FIXED)

    # `long` is Win32's 32-bit word; `Message_Handler` is the only i64 the
    # Linux translator emits for it.
    if text.count(") -> i64 {") != 1:
        fail("the Message_Handler return shape changed")
    text = text.replace(") -> i64 {", ") -> i32 {")
    if text.count("return ((1) as i64);") != 1:
        fail("the Message_Handler return statement changed shape")
    text = text.replace("return ((1) as i64);", "return 1;")

    text = text.rstrip("\n") + "\n" + APPENDIX

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived the patch")
    if "malloc_usable_size" in text:
        fail("a leaked-Box free survived the patch")
    if text.count("pub struct WinsockInterfaceClass {") != 1:
        fail("the WinsockInterfaceClass struct is duplicated")
    if "pub unsafe fn construct(this: *mut Self)" not in text:
        fail("the constructor was not re-emitted")
    if "pub unsafe fn destructor(this: *mut Self)" not in text:
        fail("the destructor was not re-emitted")
    if text.count("#[no_mangle]") < 25:
        fail("the stub ABI is incomplete")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_wsproto_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
