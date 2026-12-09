#!/usr/bin/env python3
"""Make the TD `packet` closure translatable.

`TIBERIANDAWN/PACKET.CPP` / `PACKET.H` is `PacketClass` -- the linked list of
`FieldClass` entries serialised to (and parsed back from) the COMMS wire
format. The Tiberian Dawn copy is the live half: the Red Alert copy of the
file compiles itself out with `#if (0)`, so the wire round trip this crate
carries only exists on the TD side (`cnc_packet_td`).

The closure is four files (`packet.cpp`/`packet.h` plus the `field` closure
they reach into). `tools/prepare_packet_td.py` asserts the TD provenance and
then does to the shipped files exactly what `tools/prepare_packet.py` does to
the Red Alert twin's (the two games' copies differ only in a dead `#if (0)`
wrapper, an include, and a pragma):

1. **Provenance.** `packet.cpp` carries the TD spellings: the commented-out
   `//#include <mem.h>`, the `#pragma warning(disable:4996)`, and the wire
   shapes -- the two-`unsigned short` header read at `PACKET.CPP:103-108` and
   written at `202-205`, the `FIELD_HEADER_SIZE` record copies at `127` and
   `221`, and the dword alignment pads at `142` and `233`. `packet.h` spells
   the default `PacketClass(short id = 0)` (`PACKET.H:46`), the eight inline
   `Add_Field` overloads (`PACKET.H:65-72`), the eight `Get_Field` overloads
   (`PACKET.H:79-86`) and the private state (`PACKET.H:90-94`).
2. **Route the byte-order dependency.** `field.h` includes `<winsock.h>`
   (`FIELD.H:38`) for the `htons`/`ntohs` family the wire format is spelled
   with; the win32shim deliberately does not provide it, so the include is
   routed at POSIX's `<arpa/inet.h>` (`<stdint.h>` comes along for the width
   pins).
3. **Pin Win32 `long` to 32 bits**, in all four files: `TYPE_LONG` fields
   record `sizeof(data)` (`FIELD.CPP:82`) and the wire carries four bytes;
   the `Add_Field`/`Get_Field` `long` overloads (`PACKET.H:69-70,83-84`) and
   the typed reads of the stored value (`PACKET.CPP:384,432`) pin with it.
4. **Replace MSVC's `min` macro.** `Get_Field(id, void *, int &)` copies
   `min(field->Size, length)` (`PACKET.CPP:457`) -- an `unsigned short` and an
   `int`, so `std::min` is no answer; the macro is spelled `cnc_min` so both
   halves of the differential harness share the definition.
5. **Publish the field's member set.** `packet.cpp` walks the field list
   through `field->Next`, reads `field->Data`/`field->Size`, looks entries up
   by `field->ID` -- all `private` in `FieldClass` (`FIELD.H:74-79`),
   reachable only through `friend class PacketClass` (`FIELD.H:56`). Access
   is not layout, so publishing the section changes nothing on the wire.

Idempotent: rewrites the extraction in place, and asserts afterwards that no
unpinned spelling and no `winsock.h` include survives.

Usage: prepare_packet_td.py [DIR]
"""
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "packet_td"

# The field's `private:` section, and the `public:` spelling this closure
# needs instead: the packet reaches the whole member set through its
# friendship, and access is not layout.
ACCESS_PIN = ("\tprivate:", "\tpublic:")

# MSVC's `min` macro, which `<windows.h>` drags in and the shipped source uses
# unqualified (`PACKET.CPP:457`).
MIN_MACRO = ("/*\n**\tcpp2rust pre-pass: MSVC's `min` macro, which"
             " `<windows.h>` supplies.\n*/\n"
             "#define cnc_min(a, b) (((a) < (b)) ? (a) : (b))\n")

# TD provenance: needles that are in the shipped Tiberian Dawn copy and not in
# the Red Alert one (whose whole body is `#if (0)`), plus the wire shapes the
# format is pinned by. Grouped by the file that carries them; a needle counts
# as present when either its raw or its pinned spelling survives.
PACKET_CPP_PROVENANCE = [
    ("//#include <mem.h>", None),
    ("#pragma warning(disable:4996)", None),
    # The wire header: two big-endian unsigned shorts, read (`103-108`) and
    # written (`202-205`).
    ("Size = *(unsigned short *)curbuf;", None),
    ("Size = ntohs(Size);", None),
    ("ID   = ntohs(ID);", None),
    ("*(unsigned short *)curbuf = (unsigned short)htons((unsigned short)size);",
     None),
    ("*(short *)curbuf = htons(ID);", None),
    # The per-field wire record: the header image, the value, the pad.
    ("memcpy(field, curbuf, FIELD_HEADER_SIZE);", None),
    ("int pad = (4 - (ntohs(field->Size) & 3)) & 3;", None),
    ("memcpy(curbuf, current, FIELD_HEADER_SIZE);", None),
    ("int pad = (4 - (ntohs(current->Size) & 3)) & 3;", None),
    # The typed `long` reads (`PACKET.CPP:384,432`).
    ("data = *((long *)field->Data);",
     "data = *((int32_t *)field->Data);"),
    ("data = *((unsigned long *)field->Data);",
     "data = *((uint32_t *)field->Data);"),
    # MSVC's `min`, before or after the replacement (`PACKET.CPP:457`).
    ("min(field->Size, length)", "cnc_min(field->Size, length)"),
]

PACKET_H_PROVENANCE = [
    # The default id (`PACKET.H:46-51`).
    ("PacketClass(short id = 0)", None),
    # The typed `long` overloads (`PACKET.H:69-70,83-84`).
    ("bool Get_Field(char *id, long &data);",
     "bool Get_Field(char *id, int32_t &data);"),
    ("void Add_Field(char *field, long data) {Add_Field(new FieldClass(field, data));};",
     "void Add_Field(char *field, int32_t data) {Add_Field(new FieldClass(field, data));};"),
    ("void Add_Field(char *field, unsigned long data) {Add_Field(new FieldClass(field, data));};",
     "void Add_Field(char *field, uint32_t data) {Add_Field(new FieldClass(field, data));};"),
]

# The eight inline `Add_Field` overloads (`PACKET.H:65-72`) and the eight
# `Get_Field` declarations (`PACKET.H:79-86`): the C++ surface the wire round
# trip is driven through.
ADD_OVERLOADS = (
    "void Add_Field(char *field, char data) {Add_Field(new FieldClass(field, data));};",
    "void Add_Field(char *field, unsigned char data) {Add_Field(new FieldClass(field, data));};",
    "void Add_Field(char *field, short data) {Add_Field(new FieldClass(field, data));};",
    "void Add_Field(char *field, unsigned short data) {Add_Field(new FieldClass(field, data));};",
    "void Add_Field(char *field, void *data, int length) {Add_Field(new FieldClass(field, data, length));};",
)
GET_DECLS = (
    "bool Get_Field(char *id, char &data);",
    "bool Get_Field(char *id, unsigned char &data);",
    "bool Get_Field(char *id, short &data);",
    "bool Get_Field(char *id, unsigned short &data);",
    "bool Get_Field(char *id, char *data);",
    "bool Get_Field(char *id, void *data, int &length);",
)


def pin(text: str) -> str:
    """The width-pin rewrite, applied to a needle (`pin_widths` order)."""
    return (text.replace("unsigned long", "uint32_t")
                .replace("long data", "int32_t data")
                .replace("long &data", "int32_t &data")
                .replace("(long)", "(int32_t)")
                .replace("(long *)", "(int32_t *)")
                .replace("(unsigned long *)", "(uint32_t *)"))


def assert_provenance(root: Path) -> None:
    """This extraction is the Tiberian Dawn packet closure, wire shapes intact."""
    cpp = (root / "packet.cpp").read_text()
    header = (root / "packet.h").read_text()
    field_h = (root / "field.h").read_text()
    if "FIELD_HEADER_SIZE" not in field_h or "sizeof(FieldClass)" not in field_h:
        raise SystemExit("prepare_packet_td: field.h lost FIELD_HEADER_SIZE")
    for name, text, needles in (("packet.cpp", cpp, PACKET_CPP_PROVENANCE),
                                ("packet.h", header, PACKET_H_PROVENANCE)):
        for raw, pinned in needles:
            want = (raw, pinned) if pinned else (raw,)
            if not any(w in text for w in want):
                raise SystemExit(
                    f"prepare_packet_td: {name} lost the shipped shape {raw!r}")
    for decl in ADD_OVERLOADS:
        if decl not in header and pin(decl) not in header:
            raise SystemExit(
                f"prepare_packet_td: packet.h lost the Add_Field overload {decl!r}")
    for decl in GET_DECLS:
        if decl not in header and pin(decl) not in header:
            raise SystemExit(
                f"prepare_packet_td: packet.h lost the Get_Field overload {decl!r}")
    for name in ("Size", "ID", "Head", "Current"):
        if f"{name};" not in header:
            raise SystemExit(
                f"prepare_packet_td: packet.h lost the private member {name}")


def spell_msvc_min(root: Path) -> None:
    """`min` is MSVC's macro; `PACKET.CPP:457` calls it unqualified."""
    path = root / "packet.cpp"
    text = path.read_text()
    if "cnc_min(a, b)" in text:
        return
    if "min(field->Size, length)" not in text:
        raise SystemExit("prepare_packet_td: the shipped `min` call is missing")
    text = text.replace("min(field->Size, length)", "cnc_min(field->Size, length)", 1)
    anchor = "#include <string.h>"
    if anchor not in text:
        raise SystemExit("prepare_packet_td: the <string.h> include to extend is gone")
    text = text.replace(anchor, anchor + "\n" + MIN_MACRO, 1)
    path.write_text(text)


def route_byte_order(root: Path) -> None:
    for name in ("field.h", "field.cpp", "packet.h", "packet.cpp"):
        path = root / name
        text = path.read_text()
        if "#include <arpa/inet.h>" not in text and name == "field.h":
            if "#include <winsock.h>" not in text:
                raise SystemExit(f"{name} has no byte-order include")
            text = text.replace("#include <winsock.h>",
                                "#include <arpa/inet.h>\n#include <stdint.h>", 1)
            path.write_text(text)


def pin_widths(root: Path) -> None:
    for name in ("field.h", "field.cpp", "packet.h", "packet.cpp"):
        path = root / name
        text = path.read_text()
        text = text.replace("unsigned long", "uint32_t")
        # The bare `long` spellings are the ones the field's own constructors
        # match exactly, so they are pinned to the same 32-bit type the field
        # crate pins them to.
        text = text.replace("long data", "int32_t data")
        text = text.replace("long &data", "int32_t &data")
        text = text.replace("(long)", "(int32_t)")
        # The cast spelling, which the field's stored value is read back
        # through (`PACKET.CPP:384,432`): an unpinned one reads eight bytes
        # out of the four the constructor stored.
        text = text.replace("(long *)", "(int32_t *)")
        text = text.replace("(unsigned long *)", "(uint32_t *)")
        path.write_text(text)


def publish_members(root: Path) -> None:
    header = root / "field.h"
    text = header.read_text()
    old, new = ACCESS_PIN
    if new in text and old not in text:
        return
    if text.count(old) != 1:
        raise SystemExit(
            f"prepare_packet_td: expected one `private:` section in field.h, "
            f"found {text.count(old)}")
    text = text.replace(old, new, 1)
    header.write_text(text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_packet_td: {root} is not a directory", file=sys.stderr)
        return 1
    for name in ("packet.cpp", "packet.h", "field.cpp", "field.h"):
        if not (root / name).exists():
            raise SystemExit(f"prepare_packet_td: {root / name} is missing")

    assert_provenance(root)
    route_byte_order(root)
    spell_msvc_min(root)
    pin_widths(root)
    publish_members(root)

    # Nothing unpinned may survive anywhere in the closure.
    for name in ("packet.cpp", "packet.h", "field.cpp", "field.h"):
        text = (root / name).read_text()
        for bad in ("unsigned long", "signed long", "winsock.h"):
            if bad in text:
                raise SystemExit(f"prepare_packet_td: {name} still has '{bad}'")
        for bad in ("long data", "long &data", "(long)", "(long *)",
                    "(unsigned long *)"):
            if bad in text:
                raise SystemExit(f"prepare_packet_td: {name} still has '{bad}'")
    # The member set is published, and the class's own layout is untouched.
    header = (root / "field.h").read_text()
    if "\tprivate:" in header:
        raise SystemExit("prepare_packet_td: field.h still has a private section")

    # The TD provenance survived the rewrite (in its pinned spellings).
    assert_provenance(root)
    print("prepare_packet_td: TD provenance asserted (TD-only spellings, wire "
          "header/record/pad shapes, the overload set), byte order routed to "
          "<arpa/inet.h>, `long` pinned to 32 bits, MSVC `min` replaced, and "
          "the field's member set published")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
