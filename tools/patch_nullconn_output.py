#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``nullconn`` translation needs.

``REDALERT/NULLCONN.CPP`` is ``NullModemConnClass``, derived from the Red Alert
``ConnectionClass``. ``tools/prepare_nullconn.py`` de-virtualises the stub (only
``NullModemConnClass`` overrides ``Send``, and the module never dispatches
through the base), so cpp2rust emits two concrete structs. But the derived
struct is emitted with **its own fields only**: cpp2rust does not hoist the
base fields into it, and the unit's live code reads ``MaxPacketLen`` through the
inline ``Actual_Max_Packet``. The constructor also loses the shipped base
constructor call entirely.

The post-pass therefore rebuilds the single concrete struct the shipped class
actually is, using the translated bodies unchanged where they exist:

* base fields hoisted by normalize --hierarchy (hoist_only pair in
  prepare); the rebuilt struct below takes its field list from that
  hoisted derived struct, pub-ified;
* merge the shipped base constructor (eight parameters, the last defaulted)
  with the derived constructor, so ``MaxPacketLen`` and ``SendBuf`` are sized
  from the same pinned 32-bit ``sizeof(CommHeaderType) == 8``;
* merge the shipped base ``Init`` body into the derived ``Init`` (which calls
  ``ConnectionClass::Init()`` in the source);
* restore the derived destructor, which the shipped virtual dispatch runs as
  ``delete [] SendBuf`` followed by the base destructor's ``delete [] PacketBuf``;
* turn both translated ``Vec::from_elem`` allocations into ``std::alloc``
  allocations with the same lengths, so the restored destructor can free them.

The two ``unsigned long`` widths are already pinned by the stub: ``Timeout``
``1200`` and ``RetryDelta`` ``60`` are 32-bit values, ``MaxRetries`` ``-1`` is
``0xFFFFFFFF``.

Every rewrite asserts the translated shape first, and the post-state after.

Usage: patch_nullconn_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE_FIELDS = (
    "MaxPacketLen", "PacketBuf", "MagicNum", "RetryDelta", "MaxRetries",
    "Timeout", "NumRecNoAck", "NumRecAck", "NumSendNoAck", "NumSendAck",
    "LastSeqID", "LastReadID",
)

DERIVED_FIELDS = ("PortHandle", "SendBuf")


def function_span(text: str, signature: str, start: int = 0) -> tuple[int, int]:
    """Return [start, end) of the function whose head is ``signature``."""
    i = text.index(signature, start)
    brace = text.index("{", i)
    depth = 0
    for j in range(brace, len(text)):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                return i, j + 1
    raise SystemExit("patch_nullconn_output: unbalanced braces after %r"
                     % signature)


def body_of(text: str) -> str:
    """The statements between the first top-level braces of a function."""
    brace = text.index("{")
    end = text.rindex("}")
    return text[brace + 1:end]


ALLOC_RE = re.compile(
    r"\(\*this\)\.(\w+) = \(\{ let mut __v: ::std::vec::Vec<c_char> = "
    r"::std::vec::from_elem\(\(0 as c_char\), \(0\.\.\((.*)\)\)\.count\(\)\); "
    r"let __p = __v\.as_mut_ptr\(\); ::std::mem::forget\(__v\); __p \}\);")


def rewrite_allocations(body: str) -> str:
    def repl(m: "re.Match[str]") -> str:
        field, expr = m.group(1), m.group(2)
        # `(0..(EXPR)).count()` -> `EXPR`, the shipped `new char[EXPR]` length.
        return (
            "        let __len = (%s) as usize;\n"
            "        (*this).%s = if __len == 0 {\n"
            "            std::ptr::null_mut()\n"
            "        } else {\n"
            "            std::alloc::alloc(\n"
            "                std::alloc::Layout::from_size_align_unchecked(__len, 1),\n"
            "            ) as *mut c_char\n"
            "        };" % (expr, field))
    return ALLOC_RE.sub(repl, body)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if text.count("pub struct ConnectionClass {") != 1:
        raise SystemExit(
            "patch_nullconn_output: the base struct is missing or duplicated")
    if text.count("pub struct NullModemConnClass {") != 1:
        raise SystemExit(
            "patch_nullconn_output: the derived struct is missing or duplicated")
    if text.count("pub unsafe fn construct(") != 2:
        raise SystemExit(
            "patch_nullconn_output: expected two `construct` definitions")

    # The three shipped value types the unit's own code names.
    preamble_end = text.index("#[repr(C)]")
    preamble = text[:preamble_end]

    def struct_block(name: str) -> str:
        match = re.search(
            r"#\[repr\(C\)\]\n(?:#\[derive\([^\n]*\)\]\n)*"
            r"pub struct %s \{.*?\n\}\n" % name, text, re.S)
        if match is None:
            raise SystemExit(
                "patch_nullconn_output: %s is missing" % name)
        return match.group(0)

    value_types = "".join(
        struct_block(name)
        for name in ("CommHeaderType", "SerialHeaderType", "SerialCRCType"))

    # Verify every flattened field came from the translated structs.
    for field in BASE_FIELDS + DERIVED_FIELDS:
        if ("    %s: " % field) not in text:
            raise SystemExit(
                "patch_nullconn_output: translated field %s is missing" % field)
    if "    pub PacketID: u32," not in text:
        raise SystemExit(
            "patch_nullconn_output: CommHeaderType.PacketID is not 32 bits")

    # The shipped base constructor, then the derived constructor.
    base_i, base_end = function_span(text, "pub unsafe fn construct(")
    derived_i, derived_end = function_span(
        text, "pub unsafe fn construct(", base_end)
    base_body = body_of(text[base_i:base_end])
    derived_body = body_of(text[derived_i:derived_end])
    base_body = rewrite_allocations(base_body)
    derived_body = rewrite_allocations(derived_body)
    if "Actual_Max_Packet(this)" not in derived_body:
        raise SystemExit(
            "patch_nullconn_output: the derived SendBuf length is not "
            "Actual_Max_Packet")

    # The shipped base `Init`, then the derived `Init` that calls it.
    base_init_i, base_init_end = function_span(
        text, "pub unsafe fn Init(this: *mut Self)", base_end)
    derived_init_i, derived_init_end = function_span(
        text, "pub unsafe fn Init(this: *mut Self, mut port_handle:",
        base_init_end)
    base_init_body = body_of(text[base_init_i:base_init_end])
    derived_init_body = body_of(text[derived_init_i:derived_init_end])
    call = "(unsafe { ConnectionClass::Init(this) });"
    if derived_init_body.count(call) != 1:
        raise SystemExit(
            "patch_nullconn_output: the derived Init no longer calls the base "
            "Init")
    derived_init_body = derived_init_body.replace(
        call, "{\n%s\n    }" % base_init_body)

    # The unit's own translated bodies.
    actual_i, actual_end = function_span(
        text, "pub unsafe fn Actual_Max_Packet(this: *mut Self)")
    send_i, send_end = function_span(text, "unsafe fn Send(")
    crc_i, crc_end = function_span(text, "pub unsafe fn Compute_CRC(")
    overhead_i, overhead_end = function_span(
        text, "pub unsafe fn Packet_Overhead_Size()")
    actual = text[actual_i:actual_end]
    send = "pub " + text[send_i:send_end]
    crc = text[crc_i:crc_end]
    overhead = text[overhead_i:overhead_end]

    # Field list from the normalize-hoisted derived struct, pub-ified.
    derived_block = struct_block("NullModemConnClass")
    hoisted_fields = []
    for line in derived_block.splitlines():
        fm = re.match(r"\s*(?:pub\s+)?(\w+)\s*:\s*(.+?),?\s*$", line)
        if fm:
            hoisted_fields.append("    pub %s: %s," % (fm.group(1), fm.group(2)))
    if [re.match(r"\s*(?:pub\s+)?(\w+)\s*:", l).group(1)
            for l in hoisted_fields] != list(BASE_FIELDS + DERIVED_FIELDS):
        raise SystemExit(
            "patch_nullconn_output: hoisted field list drifted: %r"
            % (hoisted_fields,))

    module = """\
%s%s
#[repr(C)]
#[derive(Clone)]
pub struct NullModemConnClass {
%s
}

impl NullModemConnClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numrecieve: i32,
        mut maxlen: i32,
        mut magicnum: u16,
        mut retry_delta: u32,
        mut max_retries: u32,
        mut timeout: u32,
        mut extralen: i32,
    ) {
%s%s    }

    /// `~NullModemConnClass` (`NULLCONN.CPP:91-95`): `delete [] SendBuf`, then
    /// the base destructor's `delete [] PacketBuf` (`CONNECT.CPP:151-159`).
    pub unsafe fn destructor(this: *mut Self) {
        if !(*this).SendBuf.is_null() {
            let __len = NullModemConnClass::Actual_Max_Packet(this) as usize;
            std::alloc::dealloc(
                (*this).SendBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(__len, 1),
            );
            (*this).SendBuf = std::ptr::null_mut();
        }
        if !(*this).PacketBuf.is_null() {
            let __len = (*this).MaxPacketLen as usize;
            std::alloc::dealloc(
                (*this).PacketBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(__len, 1),
            );
            (*this).PacketBuf = std::ptr::null_mut();
        }
    }

%s

    pub unsafe fn Init(
        this: *mut Self,
        mut port_handle: *mut c_void,
    ) {
%s    }

%s

%s

%s
}

pub unsafe fn __cpp2rust_init_globals() {}
""" % (preamble, value_types, "\n".join(hoisted_fields), base_body, derived_body, actual,
       derived_init_body, send, crc, overhead)

    # Post-state assertions.
    if "pub struct ConnectionClass" in module:
        raise SystemExit(
            "patch_nullconn_output: the base struct survived the flattening")
    for field in BASE_FIELDS + DERIVED_FIELDS:
        if module.count("    pub %s: " % field) != 1:
            raise SystemExit(
                "patch_nullconn_output: field %s not flattened exactly once"
                % field)
    for signature, expected in (
            ("pub unsafe fn construct(", 1),
            ("pub unsafe fn destructor(", 1),
            ("pub unsafe fn Init(", 1),
            ("pub unsafe fn Send(", 1),
            ("pub unsafe fn Compute_CRC(", 1),
            ("pub unsafe fn Packet_Overhead_Size(", 1)):
        if module.count(signature) != expected:
            raise SystemExit(
                "patch_nullconn_output: %r appears %d times" %
                (signature, module.count(signature)))
    if "::std::vec::Vec" in module or "libcc2rs" in module:
        raise SystemExit(
            "patch_nullconn_output: a runtime allocation helper survived")
    if module.count("std::alloc::alloc(") != 2:
        raise SystemExit(
            "patch_nullconn_output: expected two sized allocations")

    dest.write_text(module)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
