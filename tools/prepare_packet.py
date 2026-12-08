#!/usr/bin/env python3
"""Make the `packet` closure translatable.

`TIBERIANDAWN/PACKET.CPP` is `PacketClass` -- the linked list of `FieldClass`
entries that is serialised to (and parsed from) the COMMS wire format. It is
the *consumer* `cnc_field` was migrated without: the Red Alert copy of the file
compiles itself out with `#if (0)`, but the Tiberian Dawn copy is live code,
and it is the last unit in the survey's "hybrid-ready" bucket that a
translation can reach. Its class has no inheritance and no virtuals; the only
thing it needs from the platform is the byte-order convention its wire format
is spelled with.

So the closure is four files (`packet.cpp`/`packet.h` plus the `field` closure
they reach into), and this pre-pass does to them what the other wire modules
already needed:

1. **Route the byte-order dependency.** `field.h` includes `<winsock.h>` for
   `htons`/`ntohs`, which the win32shim deliberately does not provide because
   the modules that include it call the sockets API directly. The values agree
   with POSIX's `<arpa/inet.h>`, so the include is routed there -- the same move
   `tools/prepare_field.py` makes for the crate that carries the field.
2. **Pin Win32 `long`** to 32 bits, in both halves: a `TYPE_LONG` field records
   `sizeof(data)` as its size, and the wire format is four bytes.
3. **Publish the field's member set.** `packet.cpp` walks the field list
   through `field->Next`, reads `field->Data` and `field->Size`, and looks
   entries up by `field->ID` -- all of which are `private` in `FieldClass` and
   reachable only through its `friend class PacketClass`. Access is not layout,
   so publishing the section changes nothing about the record on the wire; it
   only removes a name the flattening translation cannot honour.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
unpinned spelling and no `winsock.h` include survives.

Usage: prepare_packet.py [DIR]
"""
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "packet"

# The field's `private:` section, and the `public:` spelling this closure
# needs instead: the packet reaches the whole member set through its
# friendship, and access is not layout.
ACCESS_PIN = ("\tprivate:", "\tpublic:")

# MSVC's `min` macro, which `<windows.h>` drags in and the shipped source uses
# unqualified. POSIX has no such macro, and `std::min` needs two arguments of
# the same type -- `field->Size` is an `unsigned short` and `length` an `int`,
# so the shipped spelling would not compile with it. Spelled as the repo's other
# Win32-ism replacements are, with the crate's own prefix, so both halves of the
# differential test carry the same definition.
MIN_MACRO = ("/*\n**\tcpp2rust pre-pass: MSVC's `min` macro, which"
             " `<windows.h>` supplies.\n*/\n"
             "#define cnc_min(a, b) (((a) < (b)) ? (a) : (b))\n")


def spell_msvc_min(root: Path) -> None:
    """`min` is MSVC's macro, and the shipped source calls it unqualified.

    `PacketClass::Get_Field(id, void *data, int &length)` copies
    `min(field->Size, length)` bytes out of the field -- one `unsigned short`
    and one `int`, which is why `std::min` is not an answer and the Windows
    macro is. Both halves of the differential harness compile this same
    extraction, so they share the definition.
    """
    path = root / "packet.cpp"
    text = path.read_text()
    if "cnc_min(a, b)" in text:
        return
    if "min(field->Size, length)" not in text:
        raise SystemExit("prepare_packet: the shipped `min` call is missing")
    text = text.replace("min(field->Size, length)", "cnc_min(field->Size, length)", 1)
    anchor = "#include <string.h>"
    if anchor not in text:
        raise SystemExit("prepare_packet: the <string.h> include to extend is gone")
    text = text.replace(anchor, anchor + "\n" + MIN_MACRO, 1)
    path.write_text(text)


def route_byte_order(root: Path) -> None:
    for name in ("field.h", "field.cpp", "packet.h", "packet.cpp"):
        path = root / name
        text = path.read_text()
        assert "winsock.h" not in text, f"{name} still includes winsock.h"
        if "#include <arpa/inet.h>" not in text and name == "field.h":
            assert "#include <winsock.h>" in text, f"{name} has no byte-order include"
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
        # through: an unpinned one reads eight bytes out of the four the
        # constructor stored.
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
            f"prepare_packet: expected one `private:` section in field.h, "
            f"found {text.count(old)}")
    text = text.replace(old, new, 1)
    header.write_text(text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_packet: {root} is not a directory", file=sys.stderr)
        return 1
    for name in ("packet.cpp", "packet.h", "field.cpp", "field.h"):
        if not (root / name).exists():
            raise SystemExit(f"prepare_packet: {root / name} is missing")

    route_byte_order(root)
    spell_msvc_min(root)
    pin_widths(root)
    publish_members(root)

    # Nothing unpinned may survive anywhere in the closure.
    for name in ("packet.cpp", "packet.h", "field.cpp", "field.h"):
        text = (root / name).read_text()
        for bad in ("unsigned long", "signed long", "winsock.h"):
            if bad in text:
                raise SystemExit(f"prepare_packet: {name} still has '{bad}'")
        # The remaining `long data` spellings are the ones the field's own
        # constructors match exactly, so they must be pinned too: an unpinned
        # one makes `Add_Field`'s `new FieldClass(field, data)` ambiguous
        # between the int and the unsigned overloads.
        for bad in ("long data", "long &data", "(long)"):
            if bad in text:
                raise SystemExit(f"prepare_packet: {name} still has '{bad}'")
    # The member set is published, and the class's own layout is untouched.
    header = (root / "field.h").read_text()
    if "\tprivate:" in header:
        raise SystemExit("prepare_packet: field.h still has a private section")
    print("prepare_packet: packet routed to <arpa/inet.h> for the byte-order "
          "helpers, `long` pinned to 32 bits, and the field's member set "
          "published (the packet reaches it through its friendship)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())