#!/usr/bin/env python3
"""Make the Tiberian Dawn `field` closure translatable.

`TIBERIANDAWN/FIELD.CPP` / `FIELD.H` is `FieldClass` -- one typed field of the
network packet wire: a four-character id, a data-type tag, a size, and the
value, plus the `Host_To_Net`/`Net_To_Host` pair the packet format is
serialised with. The Tiberian Dawn copy is the live half of the pair the
migration splits by game: the Red Alert copy of `PACKET.CPP` compiles itself
out with `#if (0)`, but this one is real code and it is what `cnc_packet_td`
consumes.

So the pre-pass does to the shipped files exactly what `tools/prepare_field.py`
does to the Red Alert twin, plus the provenance pins that say this extraction
*is* the Tiberian Dawn copy:

1. **Provenance.** `field.cpp` carries the TD-only
   `#pragma warning(disable:4996)` (ST - 12/18/2018), which the RA copy does
   not; `field.h` spells the wire constants the packet format is pinned by:
   `FIELD_HEADER_SIZE` (`FIELD.H:40`) and the eight `TYPE_*` tags
   (`FIELD.H:42-49`, with `TYPE_CHUNK` valued 20). All are asserted before
   anything is rewritten.
2. **Route the byte-order dependency.** `field.h:38` includes `<winsock.h>`
   for the four network byte-order helpers (`htons`, `htonl`, `ntohs`,
   `ntohl`). The win32shim deliberately does not provide it; POSIX spells the
   same convention in `<arpa/inet.h>`, so the include is routed there (and
   `<stdint.h>` is added for the width pins below).
3. **Pin Win32 `long` to 32 bits.** `FieldClass(char *id, long data)` records
   `sizeof(data)` as the field's size (`FIELD.CPP:78-86`), and the wire format
   is four bytes -- an unpinned translation would make a `TYPE_LONG` field
   eight bytes wide on x86_64 Linux.

Idempotent: it rewrites the extraction in place and asserts afterwards that no
`winsock.h` include and no unpinned `long` spelling survives, and that the
TYPE tags keep their shipped values.

Usage: prepare_field_td.py [DIR]
"""
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "field_td"

# The TD provenance pins: the line only the Tiberian Dawn copy carries, and
# the wire constants exactly as `TIBERIANDAWN/FIELD.H` spells them.
TD_PRAGMA = "#pragma warning(disable:4996)"
HEADER_SIZE_DEFINE = "#define\tFIELD_HEADER_SIZE\t(sizeof(FieldClass) - (sizeof(void *) * 2))"
TYPE_TAGS = {
    "TYPE_CHAR": "1",
    "TYPE_UNSIGNED_CHAR": "2",
    "TYPE_SHORT": "3",
    "TYPE_UNSIGNED_SHORT": "4",
    "TYPE_LONG": "5",
    "TYPE_UNSIGNED_LONG": "6",
    "TYPE_STRING": "7",
    "TYPE_CHUNK": "20",
}
# The nine constructor declarations the shipped header spells (`FIELD.H:61-69`).
CTOR_DECLS = (
    "FieldClass(void) {};",
    "FieldClass(char *id, char data);",
    "FieldClass(char *id, unsigned char data);",
    "FieldClass(char *id, short data);",
    "FieldClass(char *id, unsigned short data);",
    "FieldClass(char *id, long data);",
    "FieldClass(char *id, unsigned long data);",
    "FieldClass(char *id, char *data);",
    "FieldClass(char *id, void *data, int length);",
)


def ctor_decl_present(header: str, decl: str) -> bool:
    """The declaration, in its shipped spelling or its pinned one.

    `pin_widths` rewrites the two `long` overloads in place, and the script is
    idempotent -- so after the first run only the pinned spellings survive.
    """
    pinned = (decl.replace("unsigned long data", "uint32_t data")
                  .replace("long data", "int32_t data"))
    return decl in header or pinned in header


def assert_provenance(root: Path) -> None:
    """This extraction is the Tiberian Dawn copy, with its wire constants."""
    cpp = (root / "field.cpp").read_text()
    if TD_PRAGMA not in cpp:
        raise SystemExit(
            "prepare_field_td: field.cpp lost the TD-only "
            "`#pragma warning(disable:4996)`; this is not the TD copy")
    header = (root / "field.h").read_text()
    # The FIELD_HEADER_SIZE spelling uses spaces rather than the tab the RA
    # copy uses, so match on the two halves.
    if "FIELD_HEADER_SIZE" not in header or "sizeof(FieldClass)" not in header:
        raise SystemExit("prepare_field_td: field.h lost FIELD_HEADER_SIZE")
    for name, value in TYPE_TAGS.items():
        for line in header.splitlines():
            tokens = line.split()
            if len(tokens) >= 3 and tokens[0] == "#define" and tokens[1] == name:
                if tokens[-1] != value:
                    raise SystemExit(
                        f"prepare_field_td: {name} is {line.split()[-1]}, "
                        f"shipped FIELD.H pins {value}")
                break
        else:
            raise SystemExit(f"prepare_field_td: field.h lost {name}")
    for decl in CTOR_DECLS:
        if not ctor_decl_present(header, decl):
            raise SystemExit(
                f"prepare_field_td: field.h lost the declaration {decl!r}")


def route_byte_order(root: Path) -> None:
    header = root / "field.h"
    text = header.read_text()
    if "#include <arpa/inet.h>" not in text:
        if "#include <winsock.h>" not in text:
            raise SystemExit("prepare_field_td: no winsock.h include to replace")
        text = text.replace("#include <winsock.h>", "#include <arpa/inet.h>", 1)
    if "#include <stdint.h>" not in text:
        text = text.replace(
            "#include <arpa/inet.h>", "#include <arpa/inet.h>\n#include <stdint.h>", 1)
    header.write_text(text)


def pin_widths(root: Path) -> None:
    """Pin Win32 `long` to 32 bits, where the field's data half uses it.

    `FieldClass(char *id, long data)` records `sizeof(data)` as the field's
    size (`TIBERIANDAWN/FIELD.CPP:78-86`), so an unpinned translation would
    make a `TYPE_LONG` field eight bytes wide on x86_64 Linux -- and the wire
    format is four bytes.
    """
    for name in ("field.h", "field.cpp"):
        path = root / name
        text = path.read_text()
        text = text.replace("unsigned long", "uint32_t")
        text = text.replace("long data", "int32_t data")
        text = text.replace("(long)", "(int32_t)")
        # The cast spelling the stored value is read back through in
        # Host_To_Net / Net_To_Host (`FIELD.CPP:149,203`): an unpinned one
        # would read eight bytes out of the four the constructor stored.
        text = text.replace("(unsigned long *)", "(uint32_t *)")
        path.write_text(text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_field_td: {root} is not a directory", file=sys.stderr)
        return 1
    for name in ("field.h", "field.cpp"):
        if not (root / name).exists():
            raise SystemExit(f"prepare_field_td: {root / name} is missing")

    assert_provenance(root)
    route_byte_order(root)
    pin_widths(root)

    for name in ("field.h", "field.cpp"):
        text = (root / name).read_text()
        if "winsock.h" in text:
            raise SystemExit(f"prepare_field_td: {name} still includes winsock.h")
        for bad in ("unsigned long", "signed long", "long data", "(long)",
                    "(long *)", "(unsigned long *)"):
            if bad in text:
                raise SystemExit(
                    f"prepare_field_td: {name} still has '{bad}'")

    # The TD constants survived the rewrite verbatim.
    assert_provenance(root)
    print("prepare_field_td: TD provenance asserted (pragma, FIELD_HEADER_SIZE, "
          "eight TYPE tags), field routed to <arpa/inet.h>, `long` pinned to "
          "32 bits")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
