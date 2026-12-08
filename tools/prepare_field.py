#!/usr/bin/env python3
"""Make the `field` closure's byte-order helpers available.

`field.h` includes `<winsock.h>` for the four network byte-order helpers
(`htons`, `htonl`, `ntohs`, `ntohl`) the packet wire format is serialised with.
The win32shim deliberately does not provide `<winsock.h>`, because the modules
that include it call the sockets API directly and therefore cannot be migrated
by translation alone -- but this one only wants the byte-order convention, which
POSIX provides under the same names in `<arpa/inet.h>`. The values agree: both
spell "big-endian on the wire", and the wire format is what the differential
test pins.

The header also pulls `<windows.h>` for nothing this closure uses; the shim's
copy is parseable, so it stays.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
`winsock.h` include survives.

Usage: prepare_field.py [DIR]
"""
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "field"


def pin_widths(root: Path) -> None:
    """Pin Win32 `long` to 32 bits, where the field's data half uses it.

    `FieldClass(id, long data)` records `sizeof(data)` as the field's size, so
    an unpinned translation would make a `TYPE_LONG` field eight bytes wide on
    x86_64 Linux -- and the packet wire format is four bytes. The same pin the
    other modules in this migration apply, for the same reason.
    """
    for name in ("field.h", "field.cpp"):
        path = root / name
        text = path.read_text()
        text = text.replace("unsigned long", "uint32_t")
        text = text.replace("long data", "int32_t data")
        text = text.replace("(long)", "(int32_t)")
        path.write_text(text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_field: {root} is not a directory", file=sys.stderr)
        return 1

    header = root / "field.h"
    text = header.read_text()
    if "#include <arpa/inet.h>" not in text:
        if "#include <winsock.h>" not in text:
            print("prepare_field: no winsock.h include to replace",
                  file=sys.stderr)
            return 1
        text = text.replace("#include <winsock.h>", "#include <arpa/inet.h>", 1)
        header.write_text(text)
    if "#include <stdint.h>" not in (root / "field.h").read_text():
        path = root / "field.h"
        path.write_text(path.read_text().replace(
            "#include <arpa/inet.h>", "#include <arpa/inet.h>\n#include <stdint.h>", 1))
    pin_widths(root)

    for name in ("field.h", "field.cpp"):
        text = (root / name).read_text()
        if "winsock.h" in text:
            print(f"prepare_field: {name} still includes winsock.h",
                  file=sys.stderr)
            return 1
    print("prepare_field: field routed to <arpa/inet.h> for "
          "htons/honl/ntohs/ntohl, and `long` pinned to 32 bits")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())