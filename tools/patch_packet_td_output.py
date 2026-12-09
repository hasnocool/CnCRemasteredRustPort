#!/usr/bin/env python3
"""Apply the closure-specific fixes the `PacketClass` translation needs.

`TIBERIANDAWN/PACKET.CPP` is `PacketClass`: the linked list of `FieldClass`
entries that is serialised to (and parsed back from) the COMMS wire format.
`tools/prepare_packet_td.py` gets it as far as compiling C++ (the TD
provenance asserted, the byte-order dependency routed at `<arpa/inet.h>`,
Win32 `long` pinned in every spelling, MSVC's `min` macro replaced, and the
field's member set published so the packet can reach the list it walks).

The asserts are the shipped wire shapes: at least four typed accesses through
the caller-owned wire buffer (the header read `PACKET.CPP:103-108` and the
header write `202-205`), and at least six typed reads of the field's stored
value (the eight `Get_Field` overloads, `PACKET.CPP:284-457`).

This pass mirrors `tools/patch_packet_output.py` fix for fix -- the two
games' copies of PACKET.CPP are the same live code (the RA copy compiles
itself out with `#if (0)`), so the translations have the same shape.

The translation needs one class of fix, and it is the second of the four
non-obvious hazards this migration records:

**Unaligned accesses.** The wire buffer is a `char *` the caller owns, and the
field's stored value is a `new char[Size]` block -- so a `*(curbuf as *mut
u16)` or a `*((*field).Data as *mut i32)` is a *typed* dereference of memory
whose alignment is one byte. On x86_64 that happens to work, and on any target
with alignment checking it is undefined behaviour; the debug build's
precondition check catches it in Rust, so both the reads and the writes go
through `read_unaligned`/`write_unaligned` -- the same fix the LCW and CRC slices
apply, and for the same reason.

**The two allocations the destructors reclaim.** `~PacketClass` walks the field
list and `delete`s every entry, and `~FieldClass` frees the value block its
constructor allocated. cpp2rust lowers both destructors as traits the
normaliser strips, so they are re-emitted in the wrapper over the same bodies,
each free spelled with the length its matching `new[]` made.

Usage: patch_packet_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

def widen_unaligned(text: str) -> tuple[str, int]:
    """Every typed dereference of the wire buffer becomes an unaligned one.

    The serialiser *assigns* through the buffer pointer and the parser reads
    from it, so the two shapes are widened separately: an assignment becomes
    `write_unaligned(p, value)`, and a read becomes `read_unaligned(p as *const
    T)`. The assignment has to be done first -- its left-hand side is also a
    read-shaped expression, and widening it first would corrupt the statement.
    """
    assigns = re.compile(r"\(\*\(curbuf as \*mut (\w+)\)\)\s*=\s*(.*?);")
    text, writes = assigns.subn(
        r"std::ptr::write_unaligned(curbuf as *mut \1, \2);", text)
    reads = re.compile(r"\(\*\(curbuf as \*mut (\w+)\)\)")
    text, reads_n = reads.subn(
        r"std::ptr::read_unaligned(curbuf as *const \1)", text)
    return text, writes + reads_n


def widen_field_reads(text: str) -> str:
    """The getters read the field's allocated block through a typed pointer."""
    pattern = re.compile(
        r"\(\*\(\(\*field\)\.Data as \*mut (\w+)\)\)")
    text, n = pattern.subn(
        r"std::ptr::read_unaligned(((*field).Data) as *const \1)", text)
    return text, n


def publish_api(text: str) -> str:
    """Make the packet's own state reachable from the wrapper.

    cpp2rust leaves every non-virtual member private, and the wrapper reads the
    head of the field list (to take ownership of the fields the parse
    constructor built) and the id -- so the four fields the shipped class keeps
    `private` are published, which changes nothing about the layout and nothing
    about the wire.
    """
    marker = "pub struct PacketClass {"
    i = text.index(marker)
    j = text.index("\n}", i)
    body = text[i:j]
    published = body
    for name in ("Size", "ID", "Head", "Current"):
        published = published.replace(f"\n    {name}:", f"\n    pub {name}:")
    if published == body:
        raise SystemExit("patch_packet_td_output: no PacketClass field was published")
    return text[:i] + published + text[j:]


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct PacketClass {" not in text:
        raise SystemExit("patch_packet_td_output: the PacketClass struct is missing")
    if "impl FieldClass {" not in text:
        raise SystemExit("patch_packet_td_output: the FieldClass impl is missing")

    text, n = widen_unaligned(text)
    if n < 4:
        raise SystemExit(
            f"patch_packet_td_output: widened {n} wire-buffer accesses, expected >= 4")
    text, m = widen_field_reads(text)
    if m < 6:
        raise SystemExit(
            f"patch_packet_td_output: widened {m} field reads, expected >= 6")

    # Nothing the same shape may survive: a typed dereference of one-byte
    # aligned memory is the bug this pass exists for.
    for bad in re.findall(r"\(\*\(curbuf as \*mut \w+\)\)", text):
        raise SystemExit(
            f"patch_packet_td_output: a typed wire-buffer deref survived: {bad}")
    for bad in re.findall(r"\(\*\(\(\*field\)\.Data as \*mut \w+\)\)", text):
        raise SystemExit(
            f"patch_packet_td_output: a typed field deref survived: {bad}")

    text = publish_api(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(f"patch_packet_td_output: braces unbalanced by {depth}")

    dest.write_text(text)
    print(f"patch_packet_td_output: {n} wire accesses and {m} field reads widened, "
          f"{len(text)} bytes written to {dest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())