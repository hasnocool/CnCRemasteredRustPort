#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``connect`` translation needs.

``TIBERIANDAWN/CONNECT.CPP`` is the shipped ``ConnectionClass``. cpp2rust lowers
a class with pure virtual members as a **trait** and emits the pure members as
body-less trait methods, which is not a translation of a concrete class and
does not compile. The post-pass rebuilds the concrete struct the unit's live
code actually uses:

* the six shipped data fields (``MaxPacketLen``, ``PacketBuf``, ``MagicNum``,
  ``RetryDelta``, ``MaxRetries``, ``Timeout``);
* the two pure virtual queue services, lowered to result slots plus call
  counters, so ``Service`` keeps the shipped ``&&`` short-circuit and the
  harness can observe whether ``Service_Receive_Queue`` was called at all;
* the shipped enum values (``PACKET_DATA_ACK`` 0, ``PACKET_DATA_NOACK`` 1,
  ``PACKET_ACK`` 2, ``PACKET_COUNT`` 3), which cpp2rust dropped;
* the constructor's ``new char[MaxPacketLen]`` as an allocation whose size is
  the pinned 32-bit ``sizeof(CommHeaderType)`` + ``maxlen``;
* the destructor as the matching deallocation.

``ConnectionClass::Time`` reads the global ``TickCount``, which is not this
unit's storage; it is routed onto the crate's writable clock knob.

Every assertion is a shape assertion read off the shipped source, and the
post-state is asserted after the rewrites.

Usage: patch_connect_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = ("MaxPacketLen", "PacketBuf", "MagicNum", "RetryDelta",
          "MaxRetries", "Timeout")

TRAIT_OLD = """pub unsafe trait ConnectionClass {
    pub unsafe fn construct("""

TRAIT_NEW = """pub type ConnectionClass_ConnectionEnum = u32;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_ACK: ConnectionClass_ConnectionEnum = 0;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK: ConnectionClass_ConnectionEnum = 1;
pub const ConnectionClass_ConnectionEnum_PACKET_ACK: ConnectionClass_ConnectionEnum = 2;
pub const ConnectionClass_ConnectionEnum_PACKET_COUNT: ConnectionClass_ConnectionEnum = 3;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConnectionClass {
    pub MaxPacketLen: i32,
    pub PacketBuf: *mut c_char,
    pub MagicNum: u16,
    pub RetryDelta: u32,
    pub MaxRetries: u32,
    pub Timeout: u32,
    // The pure virtual queue services, lowered to result slots so the shipped
    // `Service` branch and its `&&` short-circuit stay verbatim. The counters
    // make the dispatch observable to the differential harness.
    pub Service_Send_Queue_Result: i32,
    pub Service_Receive_Queue_Result: i32,
    pub Service_Send_Queue_Calls: u32,
    pub Service_Receive_Queue_Calls: u32,
}

impl ConnectionClass {
    /// The shipped `new char[MaxPacketLen]`; the size is the pinned Win32
    /// `sizeof(CommHeaderType)` (8) plus `maxlen`.
    pub unsafe fn destructor(&mut self) {
        if !self.PacketBuf.is_null() {
            let __len = self.MaxPacketLen as usize;
            std::alloc::dealloc(
                self.PacketBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(__len, 1),
            );
            self.PacketBuf = std::ptr::null_mut();
        }
    }

    pub unsafe fn construct("""

ZERO_OLD = "        (&raw mut (*this).Timeout).write(0_u32);\n"
ZERO_NEW = ZERO_OLD + """        (&raw mut (*this).Service_Send_Queue_Result).write(0_i32);
        (&raw mut (*this).Service_Receive_Queue_Result).write(0_i32);
        (&raw mut (*this).Service_Send_Queue_Calls).write(0_u32);
        (&raw mut (*this).Service_Receive_Queue_Calls).write(0_u32);
"""

ALLOC_OLD = """        (*this).PacketBuf = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((*this).MaxPacketLen as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
"""
ALLOC_NEW = """        let __len = (*this).MaxPacketLen as usize;
        (*this).PacketBuf = if __len == 0 {
            std::ptr::null_mut()
        } else {
            std::alloc::alloc(std::alloc::Layout::from_size_align_unchecked(__len, 1))
                as *mut c_char
        };
"""

PURE_OLD = """    unsafe fn Send_Packet(&mut self, buf: *mut c_void, buflen: i32, ack_req: i32) -> i32;
    unsafe fn Receive_Packet(&mut self, buf: *mut c_void, buflen: i32) -> i32;
    unsafe fn Get_Packet(&mut self, buf: *mut c_void, buflen: *mut i32) -> i32;
"""

TAIL_OLD = """    unsafe fn Service_Send_Queue(&mut self) -> i32;
    unsafe fn Service_Receive_Queue(&mut self) -> i32;
    unsafe fn Send(&mut self, buf: *mut c_char, buflen: i32) -> i32;
}
"""

TAIL_NEW = """    unsafe fn Service_Send_Queue(&mut self) -> i32 {
        self.Service_Send_Queue_Calls += 1;
        self.Service_Send_Queue_Result
    }
    unsafe fn Service_Receive_Queue(&mut self) -> i32 {
        self.Service_Receive_Queue_Calls += 1;
        self.Service_Receive_Queue_Result
    }
    unsafe fn Send(&mut self, _buf: *mut c_char, _buflen: i32) -> i32 { 0 }
}
"""

TIME_OLD = ("TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut("
            "&mut *&raw mut TickCount_0)))")
TIME_NEW = "crate::tick_count_time()"

SECOND_IMPL_RE = re.compile(
    r"\nimpl ConnectionClass \{\nunsafe fn destructor\(&mut self\) \{.*?"
    r"\n\}\n\npub unsafe fn __cpp2rust_init_globals\(\) \{",
    re.S)


def assert_shape(text: str) -> None:
    if "pub unsafe trait ConnectionClass {" not in text:
        raise SystemExit(
            "patch_connect_td_output: cpp2rust no longer lowers the class as a trait")
    if text.count(TRAIT_OLD) != 1:
        raise SystemExit(
            "patch_connect_td_output: the trait/constructor shape changed")
    if text.count("pub struct CommHeaderType {") != 1:
        raise SystemExit(
            "patch_connect_td_output: the packet header struct is missing or duplicated")
    if "pub PacketID: u32," not in text:
        raise SystemExit(
            "patch_connect_td_output: CommHeaderType.PacketID is not the shipped 32 bits")
    for name in ("ConnectionClass_ConnectionEnum_PACKET_COUNT",
                 "Commands_1_get_mut", "pub unsafe fn Command_Name"):
        if name not in text:
            raise SystemExit("patch_connect_td_output: missing %s" % name)
    for member, expected in (
            ("pub unsafe fn construct", 1),
            ("unsafe fn Service(&mut self)", 2),
            ("pub unsafe fn Time()", 2),
            ("pub unsafe fn Command_Name", 2)):
        if text.count(member) != expected:
            raise SystemExit(
                "patch_connect_td_output: `%s` is not defined exactly twice "
                "(trait + impl) as expected" % member)
    if text.count(ZERO_OLD) != 1:
        raise SystemExit(
            "patch_connect_td_output: the constructor field initialisation shape changed")
    if text.count(ALLOC_OLD) != 1:
        raise SystemExit(
            "patch_connect_td_output: the PacketBuf allocation shape changed")
    if text.count(PURE_OLD) != 1:
        raise SystemExit(
            "patch_connect_td_output: the pure virtual declaration block changed")
    if text.count(TAIL_OLD) != 1:
        raise SystemExit(
            "patch_connect_td_output: the queue-service declaration block changed")
    if text.count(TIME_OLD) != 2:
        raise SystemExit(
            "patch_connect_td_output: the TickCount call shape changed")
    if not SECOND_IMPL_RE.search(text):
        raise SystemExit(
            "patch_connect_td_output: the duplicate translation impl is missing")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # The duplicate impl cpp2rust emits for the out-of-line members. Its
    # `Service`/`Time`/`Command_Name` are the trait's copies again; the first
    # impl carries the canonical versions. Its `destructor` moved up.
    text = SECOND_IMPL_RE.sub(
        "\n\npub unsafe fn __cpp2rust_init_globals() {", text, count=1)

    text = text.replace("use std::ffi::{c_char, c_void};",
                        "use std::ffi::c_char;")
    text = text.replace(TRAIT_OLD, TRAIT_NEW)
    text = text.replace(ZERO_OLD, ZERO_NEW)
    text = text.replace(ALLOC_OLD, ALLOC_NEW)
    text = text.replace(PURE_OLD, "")
    text = text.replace(TAIL_OLD, TAIL_NEW)
    text = text.replace(TIME_OLD, TIME_NEW)
    text = text.replace("    unsafe fn Service(&mut self) -> i32 {",
                        "    pub unsafe fn Service(&mut self) -> i32 {", 1)
    text = text.replace("    *Commands_1_get();", "    let _ = Commands_1_get();")

    # Post-state assertions: the concrete struct and every restored member.
    if "pub unsafe trait ConnectionClass" in text:
        raise SystemExit(
            "patch_connect_td_output: the trait lowering survived")
    start = text.index("pub struct ConnectionClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field in FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_connect_td_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*pub \w+\s*:", body)) != 10:
        raise SystemExit(
            "patch_connect_td_output: ConnectionClass does not carry exactly the "
            "ten lowered fields")
    if text.count("pub unsafe fn construct") != 1:
        raise SystemExit(
            "patch_connect_td_output: the constructor is missing or duplicated")
    for member in ("unsafe fn destructor(&mut self)",
                   "unsafe fn Service(&mut self)",
                   "pub unsafe fn Time() -> u32",
                   "pub unsafe fn Command_Name"):
        if text.count(member) != 1:
            raise SystemExit(
                "patch_connect_td_output: `%s` is missing or duplicated" % member)
    for needle, why in (
            ("self.Service_Send_Queue_Calls += 1;", "the send counter"),
            ("self.Service_Receive_Queue_Calls += 1;", "the receive counter"),
            ("ConnectionClass_ConnectionEnum_PACKET_COUNT: "
             "ConnectionClass_ConnectionEnum = 3;", "PACKET_COUNT = 3"),
            ("crate::tick_count_time()", "the clock route"),
            ("std::alloc::alloc(", "the constructor allocation"),
            ("std::alloc::dealloc(", "the destructor deallocation")):
        if needle not in text:
            raise SystemExit("patch_connect_td_output: " + why + " is missing")
    if "TickCount_0" in text or "use std::ffi::{c_char, c_void};" in text:
        raise SystemExit(
            "patch_connect_td_output: a dangling translation binding survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(
            "patch_connect_td_output: unbalanced braces (%d)" % depth)

    dest.write_text(text)
    print("patch_connect_td_output: wrote %s (%d bytes)" % (dest, len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
