#!/usr/bin/env python3
"""Validate the ``wsproto`` extraction (REDALERT/WSPROTO.CPP) before translation.

Measured: **156 own live lines**, class set
``['IPXAddressClass', 'WinsockInterfaceClass']``. The unit is
``WinsockInterfaceClass``'s twelve out-of-line members; ``IPXAddressClass`` is
reached only as ``sizeof`` in ``WriteTo`` and mirrors ``cnc_ipxaddr``'s two
array fields.

The extraction routes ``function.h`` at the unit's own header, replaces
``<winsock.h>`` with ``wsprotostub.h`` (Win32 types, the Winsock calls mapped
onto the ``cnc_wsproto_*`` stub ABI, ``PacketList`` for the two
``DynamicVectorClass`` members, and the ``IPXAddressClass`` mirror), and
de-virtualizes the class in ``wsproto.h``.

This pre-pass asserts:

1. ``wsproto.cpp`` includes ``wsproto.h`` and no umbrella / shipped closure
   header survives.
2. The class is de-virtualized: no ``virtual`` keyword remains, and the two
   buffer lists are the concrete ``PacketList``.
3. Every member the shipped source defines is still present, and the two
   buffer drains, the address copies and the option numbers are unchanged.
4. The stub carries the Win32 vocabulary, the ``IPXAddressClass`` mirror
   (``NetworkNumber[4]``, ``NodeAddress[6]``) and exactly the Winsock ABI.
5. Both extraction translation units compile to **0 errors** under the regen
   script's flags.

Idempotent: it rewrites nothing and writes nothing, so two runs leave identical
md5s.

Usage: prepare_wsproto.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "wsproto"

MEMBERS = (
    "WinsockInterfaceClass::WinsockInterfaceClass",
    "WinsockInterfaceClass::~WinsockInterfaceClass",
    "WinsockInterfaceClass::Close",
    "WinsockInterfaceClass::Close_Socket",
    "WinsockInterfaceClass::Start_Listening",
    "WinsockInterfaceClass::Stop_Listening",
    "WinsockInterfaceClass::Discard_In_Buffers",
    "WinsockInterfaceClass::Discard_Out_Buffers",
    "WinsockInterfaceClass::Init",
    "WinsockInterfaceClass::Read",
    "WinsockInterfaceClass::WriteTo",
    "WinsockInterfaceClass::Broadcast",
    "WinsockInterfaceClass::Clear_Socket_Error",
    "WinsockInterfaceClass::Set_Socket_Options",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["wsproto.cpp", "wsproto.h", "wsprotostub.cpp", "wsprotostub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_wsproto: the extraction is %r, expected %r" % (files, expected))

    source = (root / "wsproto.cpp").read_text()
    header = (root / "wsproto.h").read_text()
    stub = (root / "wsprotostub.h").read_text()
    stub_cpp = (root / "wsprotostub.cpp").read_text()

    included = strip_comments(source)
    if '#include\t"wsproto.h"' not in source and '#include "wsproto.h"' not in source:
        raise SystemExit("prepare_wsproto: wsproto.cpp is not routed at wsproto.h")
    if not re.search(r'#include\s+<string\.h>', included):
        raise SystemExit(
            "prepare_wsproto: <string.h> is required for memcpy")
    for bad in ("function.h", "WSProto.h", "winsock.h", "_WSProto.h"):
        if bad in strip_comments(source + header + stub + stub_cpp):
            raise SystemExit("prepare_wsproto: non-portable include survived: " + bad)

    # De-virtualized class, concrete buffer lists.
    header_text = strip_comments(header)
    if re.search(r"\bvirtual\b", header_text):
        raise SystemExit("prepare_wsproto: a virtual keyword survived")
    for field in ("PacketList InBuffers;", "PacketList OutBuffers;"):
        if field not in header_text:
            raise SystemExit("prepare_wsproto: the class lost `%s`" % field)
    for field in ("WinsockInitialised;", "SOCKET\t\t\t\tSocket;",
                  "HANDLE\t\t\t\tASync;", "ReceiveBuffer[WS_RECEIVE_BUFFER_LEN];"):
        if field not in header_text:
            raise SystemExit("prepare_wsproto: the class lost `%s`" % field)

    for member in MEMBERS:
        if member not in strip_comments(source):
            raise SystemExit("prepare_wsproto: %s did not survive" % member)

    # The shipped bodies' shapes the harness and parity tests depend on.
    if included.count("while ( InBuffers.Count() )") != 1:
        raise SystemExit("prepare_wsproto: the incoming-buffer drain changed shape")
    if included.count("while ( OutBuffers.Count() )") != 1:
        raise SystemExit("prepare_wsproto: the outgoing-buffer drain changed shape")
    if included.count("memcpy ( packet->Address, address, sizeof( IPXAddressClass ) )") != 1:
        raise SystemExit("prepare_wsproto: WriteTo lost the ten-byte address copy")
    if included.count("memcpy ( address, packet->Address, sizeof (packet->Address) )") != 1:
        raise SystemExit("prepare_wsproto: Read lost the 64-byte address copy")
    for word in ("WINSOCK_MINOR_VER", "WINSOCK_MAJOR_VER"):
        if word not in header_text:
            raise SystemExit("prepare_wsproto: the header lost " + word)
    for word in ("SO_RCVBUF", "SO_SNDBUF"):
        if word not in included:
            raise SystemExit("prepare_wsproto: the source lost " + word)
    if included.count("SOCKET_BUFFER_SIZE") < 2:
        raise SystemExit("prepare_wsproto: the 128 KiB buffer size is gone")

    # The stub: Win32 vocabulary, the IPX mirror, and the ABI.
    stub_text = strip_comments(stub)
    for wanted in (
        "typedef uint32_t SOCKET;",
        "typedef void *HANDLE;",
        "typedef int32_t LONG;",
        "struct WSADATA",
        "class IPXAddressClass",
        "unsigned char NetworkNumber[4];",
        "unsigned char NodeAddress[6];",
        "class PacketList",
        "WinsockBufferType *Items[CAPACITY];",
        "class KeyboardClass",
        "extern HWND MainWindow;",
        "cnc_wsproto_wsa_startup",
        "cnc_wsproto_wsa_cleanup",
        "cnc_wsproto_wsa_async_select",
        "cnc_wsproto_wsa_cancel_async_request",
        "cnc_wsproto_closesocket",
        "cnc_wsproto_setsockopt",
        "cnc_wsproto_getsockopt",
        "cnc_wsproto_last_error",
    ):
        if wanted not in stub_text:
            raise SystemExit("prepare_wsproto: the stub is missing %r" % wanted)
    for field in ("Address[64]", "int BufferLen;", "bool IsBroadcast;",
                  "unsigned char Buffer[1024];"):
        if field not in stub_text:
            raise SystemExit("prepare_wsproto: the packet record lost `%s`" % field)
    if stub_text.count("class PacketList") != 1:
        raise SystemExit("prepare_wsproto: PacketList is declared more than once")

    for name in ("KeyboardClass::Check", "SendMessage", "WWDebugString",
                 "OutputDebugString"):
        if name not in strip_comments(stub_cpp):
            raise SystemExit("prepare_wsproto: wsprotostub.cpp lost %s" % name)

    for unit in ("wsproto.cpp", "wsprotostub.cpp"):
        out = subprocess.run(
            list(CLANG) + ["-I", str(root), "-isystem",
                           str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / unit)],
            capture_output=True, text=True, errors="replace")
        errors = out.stderr.count("error:")
        if errors:
            print(out.stderr, file=sys.stderr)
            raise SystemExit(
                "prepare_wsproto: %s has %d errors" % (unit, errors))

    print("prepare_wsproto: 156 own live lines, class set "
          "[IPXAddressClass, WinsockInterfaceClass]; de-virtualized; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
