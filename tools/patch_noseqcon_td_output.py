#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``noseqcon`` translation needs.

``TIBERIANDAWN/NOSEQCON.CPP`` is ``NonSequencedConnClass``, derived from the
Tiberian Dawn ``ConnectionClass`` with a ``CommBufferClass`` queue member.
``tools/prepare_noseqcon_td.py`` de-virtualises the closure, so cpp2rust emits
three concrete structs. But the derived struct is emitted with **its own
fields only**: cpp2rust does not hoist the base fields into it, and the unit's
live code reads ``MaxPacketLen``/``PacketBuf``/``MagicNum``/``RetryDelta``/
``MaxRetries``/``Timeout`` directly. The constructor also loses the shipped
base constructor call, and the two queue services are emitted without ``pub``.

The post-pass therefore rebuilds the single concrete class the shipped source
actually is, using the translated bodies unchanged where they exist:

* flatten the six base fields in front of the queue and counters;
* merge the shipped base constructor with the derived constructor, so
  ``MaxPacketLen`` is set before the ``CommBufferClass`` is sized from it;
* restore a destructor that frees the queue (its buffers, entry arrays and
  index arrays) and the base staging buffer;
* route the inherited clock and hardware send onto the crate's recorders:
  ``ConnectionClass::Time()`` -> ``crate::tick_count_time()`` and
  ``ConnectionClass::Send`` -> ``crate::rec_send``;
* make the two queue services public for the typed wrapper.

Every rewrite asserts the translated shape first, and the post-state after.

Usage: patch_noseqcon_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE_FIELDS = ("MaxPacketLen", "PacketBuf", "MagicNum", "RetryDelta",
               "MaxRetries", "Timeout")
DERIVED_FIELDS = ("Queue", "NumRecNoAck", "NumRecAck", "NumSendNoAck",
                  "NumSendAck", "LastSeqID", "LastReadID")


def block_end(text: str, start: int) -> int:
    """Return the index just past the brace that closes ``text[start] == '{'``."""
    depth = 0
    for i in range(start, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
    raise SystemExit("patch_noseqcon_td_output: unbalanced braces")


def struct_span(text: str, name: str) -> tuple[int, int]:
    marker = "pub struct %s {" % name
    start = text.index(marker)
    # include the preceding `#[repr(C)]` and `#[derive(...)]` lines
    attributes = text.rfind("#[repr(C)]", 0, start)
    return attributes, block_end(text, text.index("{", start))


def function_span(text: str, signature: str, start: int = 0) -> tuple[int, int]:
    i = text.index(signature, start)
    brace = text.index("{", i)
    return i, block_end(text, brace)


def body_of(text: str) -> str:
    brace = text.index("{")
    end = text.rindex("}")
    return text[brace + 1:end]


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # --- shape assertions before any rewrite ------------------------------
    for name in ("ConnectionClass", "CommBufferClass",
                 "NonSequencedConnClass"):
        if text.count("pub struct %s {" % name) != 1:
            raise SystemExit(
                "patch_noseqcon_td_output: %s is missing or duplicated" % name)
    if text.count("pub unsafe fn construct(") != 3:
        raise SystemExit(
            "patch_noseqcon_td_output: expected three `construct` definitions")
    if "NoseqconStubTime_0()" not in text:
        raise SystemExit(
            "patch_noseqcon_td_output: the clock recorder call is missing")
    if text.count("ConnectionClass::Send(") != 2:
        raise SystemExit(
            "patch_noseqcon_td_output: expected the two inherited Send calls")
    for field in BASE_FIELDS + DERIVED_FIELDS:
        if re.search(r"\n    (?:pub )?%s: " % field, text) is None:
            raise SystemExit(
                "patch_noseqcon_td_output: translated field %s is missing"
                % field)
    if "    pub PacketID: u32," not in text:
        raise SystemExit(
            "patch_noseqcon_td_output: CommHeaderType.PacketID is not 32 bits")

    # --- extract the base constructor body and the base struct span --------
    base_start, base_struct_end = struct_span(text, "ConnectionClass")
    impl_start = text.index("impl ConnectionClass {", base_struct_end)
    impl_end = block_end(text, text.index("{", impl_start))
    base_ctor_i, base_ctor_end = function_span(
        text, "pub unsafe fn construct(", text.index("impl ConnectionClass {"))
    base_ctor = body_of(text[base_ctor_i:base_ctor_end])
    if "(*this).PacketBuf = " not in base_ctor or "MaxPacketLen" not in base_ctor:
        raise SystemExit(
            "patch_noseqcon_td_output: the base constructor lost its body")

    # Drop the base struct and its impl; it is flattened into the derived.
    text = text[:base_start] + text[impl_end:]
    text = re.sub(r"\n{3,}", "\n\n", text, count=1)

    # --- flatten the base fields into the derived struct -------------------
    derived_start, derived_end = struct_span(text, "NonSequencedConnClass")
    derived = text[derived_start:derived_end]
    if "    pub Queue: " not in derived:
        raise SystemExit(
            "patch_noseqcon_td_output: the derived struct lost its queue")
    base_decls = (
        "    pub MaxPacketLen: i32,\n"
        "    pub PacketBuf: *mut c_char,\n"
        "    pub MagicNum: u16,\n"
        "    pub RetryDelta: u32,\n"
        "    pub MaxRetries: u32,\n"
        "    pub Timeout: u32,\n"
    )
    derived = derived.replace("    pub Queue: ", base_decls + "    pub Queue: ", 1)
    for name in ("NumRecNoAck", "NumRecAck", "NumSendNoAck", "NumSendAck",
                 "LastSeqID", "LastReadID"):
        derived = re.sub(r"\n    (%s: )" % name, r"\n    pub \1", derived)
    text = text[:derived_start] + derived + text[derived_end:]

    # --- merge the base constructor into the derived one -------------------
    derived_ctor_i, derived_ctor_end = function_span(
        text, "pub unsafe fn construct(", derived_end)
    derived_ctor = text[derived_ctor_i:derived_ctor_end]
    body = body_of(derived_ctor)
    marker = "        (&raw mut (*this).Queue).write(std::ptr::null_mut());\n"
    if body.count(marker) != 1:
        raise SystemExit(
            "patch_noseqcon_td_output: the derived constructor shape changed")
    body = base_ctor + body
    text = (text[:derived_ctor_i] + text[derived_ctor_i:derived_ctor_end]
            .replace(body_of(derived_ctor), body) + text[derived_ctor_end:])

    # --- restore the destructors ------------------------------------------
    derived_dtor = """\
impl NonSequencedConnClass {
    /// `~NonSequencedConnClass` (`NOSEQCON.CPP:98-101`): `delete Queue`,
    /// then the base destructor's `delete [] PacketBuf`.
    pub unsafe fn destructor(this: *mut Self) {
        if !(*this).Queue.is_null() {
            CommBufferClass::destructor((*this).Queue);
            ::std::mem::drop(Box::from_raw((*this).Queue));
            (*this).Queue = std::ptr::null_mut();
        }
        if !(*this).PacketBuf.is_null() && (*this).MaxPacketLen > 0 {
            std::alloc::dealloc(
                (*this).PacketBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(
                    (*this).MaxPacketLen as usize, 1),
            );
            (*this).PacketBuf = std::ptr::null_mut();
        }
    }
}"""
    queue_dtor = """\
impl CommBufferClass {
    /// `~CommBufferClass` (`COMBUF.CPP:118-137`): free every entry buffer,
    /// then the entry arrays and the index arrays.
    pub unsafe fn destructor(this: *mut Self) {
        let max_send = (*this).MaxSend;
        let max_receive = (*this).MaxReceive;
        let packet_size = (*this).MaxPacketSize as usize;
        for i in 0..max_send {
            let __p = (*(*this).SendQueue.offset(i as isize)).Buffer;
            if !__p.is_null() && packet_size != 0 {
                std::alloc::dealloc(
                    __p as *mut u8,
                    std::alloc::Layout::from_size_align_unchecked(packet_size, 1),
                );
            }
        }
        for i in 0..max_receive {
            let __p = (*(*this).ReceiveQueue.offset(i as isize)).Buffer;
            if !__p.is_null() && packet_size != 0 {
                std::alloc::dealloc(
                    __p as *mut u8,
                    std::alloc::Layout::from_size_align_unchecked(packet_size, 1),
                );
            }
        }
        if !(*this).SendQueue.is_null() && max_send > 0 {
            std::alloc::dealloc(
                (*this).SendQueue as *mut u8,
                std::alloc::Layout::array::<SendQueueType>(max_send as usize).unwrap(),
            );
        }
        if !(*this).ReceiveQueue.is_null() && max_receive > 0 {
            std::alloc::dealloc(
                (*this).ReceiveQueue as *mut u8,
                std::alloc::Layout::array::<ReceiveQueueType>(max_receive as usize).unwrap(),
            );
        }
        if !(*this).SendIndex.is_null() && max_send > 0 {
            std::alloc::dealloc(
                (*this).SendIndex as *mut u8,
                std::alloc::Layout::array::<i32>(max_send as usize).unwrap(),
            );
        }
        if !(*this).ReceiveIndex.is_null() && max_receive > 0 {
            std::alloc::dealloc(
                (*this).ReceiveIndex as *mut u8,
                std::alloc::Layout::array::<i32>(max_receive as usize).unwrap(),
            );
        }
        (*this).SendQueue = std::ptr::null_mut();
        (*this).ReceiveQueue = std::ptr::null_mut();
        (*this).SendIndex = std::ptr::null_mut();
        (*this).ReceiveIndex = std::ptr::null_mut();
    }
}"""
    if text.count("#[repr(C)]\n#[derive(Clone)]\npub struct NonSequencedConnClass {") != 1:
        raise SystemExit(
            "patch_noseqcon_td_output: the derived struct header changed")
    text = text.replace(
        "#[repr(C)]\n#[derive(Clone)]\npub struct NonSequencedConnClass {",
        queue_dtor + "\n\n" + derived_dtor
        + "\n\n#[repr(C)]\n#[derive(Clone)]\npub struct NonSequencedConnClass {", 1)

    # --- route the inherited clock and send onto the crate recorders -------
    text = text.replace("(unsafe { ConnectionClass::Magic_Num(this) })",
                        "(*this).MagicNum")
    text = text.replace("ConnectionClass::Time()", "crate::tick_count_time()")
    # The two inherited `Send` calls: drop the `this` receiver and forward the
    # buffer and length to the crate recorder.
    while True:
        i = text.find("ConnectionClass::Send(")
        if i < 0:
            break
        open_paren = text.index("(", i)
        depth = 0
        j = open_paren
        while j < len(text):
            if text[j] == "(":
                depth += 1
            elif text[j] == ")":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        args = text[open_paren + 1:j]
        parts = []
        depth = 0
        cur = ""
        for ch in args:
            if ch == "(":
                depth += 1
            elif ch == ")":
                depth -= 1
            if ch == "," and depth == 0:
                parts.append(cur)
                cur = ""
            else:
                cur += ch
        parts.append(cur)
        parts = [part.strip() for part in parts if part.strip()]
        if len(parts) != 3 or parts[0] != "this":
            raise SystemExit(
                "patch_noseqcon_td_output: unexpected Send argument list %r"
                % (parts,))
        text = text[:i] + "crate::rec_send(%s, %s)" % (parts[1], parts[2]) + text[j + 1:]
    if "ConnectionClass::Send(" in text:
        raise SystemExit(
            "patch_noseqcon_td_output: an inherited Send call survived")
    text = text.replace("NoseqconStubTime_0()", "crate::tick_count_time()")

    # --- public queue services --------------------------------------------
    for name in ("Service_Send_Queue", "Service_Receive_Queue"):
        text = text.replace("unsafe fn %s(" % name,
                            "pub unsafe fn %s(" % name)

    # --- post-state assertions --------------------------------------------
    if "pub struct ConnectionClass" in text or "impl ConnectionClass" in text:
        raise SystemExit(
            "patch_noseqcon_td_output: the base class survived the flattening")
    if "NoseqconStubTime_0" in text:
        raise SystemExit(
            "patch_noseqcon_td_output: the clock binding survived")
    derived_start, derived_end = struct_span(text, "NonSequencedConnClass")
    derived = text[derived_start:derived_end]
    for field in BASE_FIELDS + DERIVED_FIELDS:
        if derived.count("    pub %s: " % field) != 1:
            raise SystemExit(
                "patch_noseqcon_td_output: field %s not flattened exactly once"
                % field)
    if text.count("pub unsafe fn construct(") != 2:
        raise SystemExit(
            "patch_noseqcon_td_output: expected two concrete constructors")
    for member in ("pub unsafe fn destructor(", "pub unsafe fn Init(",
                   "pub unsafe fn Send_Packet(", "pub unsafe fn Receive_Packet(",
                   "pub unsafe fn Get_Packet(", "pub unsafe fn Service_Send_Queue(",
                   "pub unsafe fn Service_Receive_Queue("):
        if text.count(member) < 1:
            raise SystemExit(
                "patch_noseqcon_td_output: `%s` is missing" % member)
    if text.count("std::alloc::dealloc(") != 7:
        raise SystemExit(
            "patch_noseqcon_td_output: expected seven frees in the destructors")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(
            "patch_noseqcon_td_output: unbalanced braces (%d)" % depth)

    dest.write_text(text)
    print("patch_noseqcon_td_output: wrote %s (%d bytes)" % (dest, len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
