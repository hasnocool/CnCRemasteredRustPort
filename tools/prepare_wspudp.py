#!/usr/bin/env python3
"""Pre-pass for `cpp/extracted/wspudp/`, the UDP packet transport.

`REDALERT/WSPUDP.CPP` includes `function.h` and, through `WSPROTO.H`,
`<winsock.h>`. The extraction routes the umbrella at the module's own header and
carries the de-virtualized closure in `wspudpstub.h`. This tool:

1. routes `#include "function.h"` at `wspudp.h` and fixes the uppercase header
   spelling on a case-sensitive filesystem (idempotent);
2. inserts `#include "wspudpstub.h"` immediately after the header guard's
   `#define` (K1) if it is not already there;
3. asserts the umbrella is gone, the closure members the shipped bodies name
   are all present, the shipped bodies survive as the harness expects them
   (including the Win32 `unsigned long` width pin), and the translation unit
   keeps the flattened constructor and no base qualifier;
4. compiles `wspudp.cpp`, `wspudpstub.cpp` and `wspudp_translate.cpp` with the
   exact flags `compile_commands.json` uses, requiring zero errors.

Every rewrite is guarded, so a second run leaves the files identical and still
passes the post-condition assertions.

Usage: prepare_wspudp.py cpp/extracted/wspudp
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path


CPP = 'wspudp.cpp'
HEADER = 'wspudp.h'
STUB_H = 'wspudpstub.h'
STUB_CPP = 'wspudpstub.cpp'
TRANSLATE = 'wspudp_translate.cpp'

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-I.", "-c",
]


def fail(message: str) -> None:
    print("prepare_wspudp: " + message, file=sys.stderr)
    raise SystemExit(1)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", "", text)


def rewrite_cpp(text: str) -> str:
    text = text.replace('#include\t"function.h"', '#include\t"wspudp.h"')
    text = text.replace('#include "function.h"', '#include "wspudp.h"')
    text = text.replace('#include\t"WSPUDP.h"', '#include\t"wspudp.h"')
    text = text.replace('#include "WSPUDP.h"', '#include "wspudp.h"')
    return text


def rewrite_header(text: str) -> str:
    if '#include\t"wspudpstub.h"' in text or '#include "wspudpstub.h"' in text:
        return text
    marker = "#define WSPUDP_H"
    if marker not in text:
        fail("the header guard's define is missing")
    body = text.split(marker, 1)[1]
    body = body.replace('#include\t"WSProto.h"', "")
    body = body.replace('#include "WSProto.h"', "")
    body = body.replace("#include\t<nspapi.h>", "")
    body = body.replace("#include <nspapi.h>", "")
    return text.split(marker, 1)[0] + marker + '\n\n#include\t"wspudpstub.h"' + body


def compile_unit(directory: Path, name: str) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        command = FLAGS + [name, "-o", str(Path(tmp) / "out.o")]
        result = subprocess.run(command, cwd=directory, capture_output=True,
                                text=True)
        if result.returncode != 0:
            sys.stderr.write(result.stderr)
            fail("%s does not compile: exit %d" % (name, result.returncode))


def check_cpp(text: str, stripped: str) -> None:
    if "function.h" in stripped:
        fail("the umbrella include survived in " + CPP)
    for include in ('#include\t"wspudp.h"', '#include\t"internet.h"'):
        if include not in text:
            fail("%s lost %r" % (CPP, include))

    required = (
        "UDPInterfaceClass::UDPInterfaceClass",
        "UDPInterfaceClass::~UDPInterfaceClass",
        "UDPInterfaceClass::Set_Broadcast_Address",
        "UDPInterfaceClass::Open_Socket",
        "UDPInterfaceClass::Broadcast",
        "UDPInterfaceClass::Message_Handler",
        "BroadcastAddresses",
        "LocalAddresses",
        "WinsockInitialised",
        "ReceiveBuffer",
        "OutBuffers",
        "InBuffers",
        "Close_Socket",
        "Set_Socket_Options",
        "Clear_Socket_Error",
        "PlanetWestwoodPortNumber",
        "WM_UDPASYNCEVENT",
        "FD_READ",
        "FD_WRITE",
        "WSAEWOULDBLOCK",
        "WSAGETSELECTEVENT",
        "h_addr_list",
        "sprintf",
        "sscanf",
        "memcmp",
        "assert",
    )
    for name in required:
        if name not in stripped:
            fail("%s no longer reaches %r" % (CPP, name))

    # The Win32 `unsigned long` (32 bits) address word is pinned.
    if "uint32_t **addresses" not in stripped:
        fail("the host-address walk is not pinned to the Win32 width")
    if "* ((uint32_t*) a) = address" not in stripped:
        fail("the local-address store is not pinned to the Win32 width")
    if "unsigned long" in stripped:
        fail("a Win32 `unsigned long` width survived in " + CPP)

    # The assertions this unit ships: the address length and the two local
    # loops. They are part of the body the differential harness compiles.
    if "strlen (ip_addr) <= strlen ( \"xxx.xxx.xxx.xxx\" )" not in text:
        fail("Set_Broadcast_Address lost the shipped length assert")
    if stripped.count("while ( BroadcastAddresses.Count() )") != 1:
        fail("the broadcast-address drain changed shape")
    if stripped.count("while ( LocalAddresses.Count() )") < 1:
        fail("the local-address drain changed shape")
    if '"%hhu.%hhu.%hhu.%hhu"' not in text:
        fail("the dotted-quad parse format changed")


def check_header(text: str) -> None:
    marker = "#define WSPUDP_H"
    if marker not in text:
        fail("wspudp.h lost its include guard")
    after = text.split(marker, 1)[1]
    if not re.match(r'\s*#include\s+"wspudpstub\.h"', after):
        fail("wspudp.h does not include the stub inside the guard (K1)")
    if "WSProto.h" in text or "nspapi.h" in text:
        fail("wspudp.h still includes a shipped closure header")
    for required in (
        "class UDPInterfaceClass : public WinsockInterfaceClass",
        "Set_Broadcast_Address",
        "Broadcast",
        "Message_Handler",
        "Open_Socket",
        "PROTOCOL_UDP",
        "WM_UDPASYNCEVENT",
        "BroadcastAddresses",
        "LocalAddresses",
    ):
        if required not in text:
            fail("wspudp.h lost %r" % required)


def check_stub(stub: str) -> None:
    stripped = strip_comments(stub)
    for required in (
        "class WinsockInterfaceClass",
        "class DynamicVectorClass",
        "WinsockBufferType",
        "tWinsockBufferType",
        "ProtocolEnum",
        "PROTOCOL_UDP",
        "WM_UDPASYNCEVENT",
        "WS_RECEIVE_BUFFER_LEN",
        "WinsockInitialised",
        "ReceiveBuffer",
        "InBuffers",
        "OutBuffers",
        "bool Init(void)",
        "void Close(void)",
        "void Close_Socket(void)",
        "bool Set_Socket_Options(void)",
        "void Clear_Socket_Error(SOCKET socket)",
        "cnc_wspudp_socket",
        "cnc_wspudp_bind",
        "cnc_wspudp_sendto",
        "cnc_wspudp_recvfrom",
        "cnc_wspudp_gethostbyname",
        "class KeyboardClass",
        "extern HWND MainWindow",
        "PlanetWestwoodPortNumber",
        "typedef uint32_t SOCKET",
    ):
        if required not in stripped:
            fail("the stub lost %r" % required)
    if "WinsockBufferType::" in stripped:
        fail("the stub grew a member the unit does not reach")
    for name in ("InBuffers", "OutBuffers"):
        if stripped.count(name) != 1:
            fail("the stub does not carry exactly one %s member" % name)


def check_translation(text: str) -> None:
    stripped = strip_comments(text)
    for required in (
        '#include\t"wspudp_translate.h"',
        "UDPInterfaceClass::UDPInterfaceClass (void) : WinsockInitialised(false), Socket(INVALID_SOCKET)",
        "UDPInterfaceClass::~UDPInterfaceClass",
        "UDPInterfaceClass::Set_Broadcast_Address",
        "UDPInterfaceClass::Open_Socket",
        "UDPInterfaceClass::Broadcast",
        "UDPInterfaceClass::Message_Handler",
        "uint32_t **addresses",
        "sscanf ( ip_addr",
        "memcmp (LocalAddresses[i]",
    ):
        if required not in stripped:
            fail("the translation lost %r" % required)
    if "WinsockInterfaceClass::Set_Socket_Options" in stripped:
        fail("the translation still qualifies the flattened base call")
    if "WinsockInterfaceClass()" in stripped:
        fail("the translation still calls the flattened base constructor")


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    directory = Path(sys.argv[1])
    if not directory.is_dir():
        fail("%s is not a directory" % directory)

    cpp_path = directory / CPP
    header_path = directory / HEADER
    cpp = rewrite_cpp(cpp_path.read_text())
    cpp_path.write_text(cpp)
    header = rewrite_header(header_path.read_text())
    header_path.write_text(header)
    from cnc_long import pin_long_file
    for f in sorted(directory.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    cpp = cpp_path.read_text()
    header = header_path.read_text()
    check_cpp(cpp, strip_comments(cpp))
    check_header(header)
    check_stub((directory / STUB_H).read_text())
    check_translation((directory / TRANSLATE).read_text())

    for unit in (CPP, STUB_CPP, TRANSLATE):
        compile_unit(directory, unit)

    print("prepare_wspudp: extraction prepared (%s, %s, %s)"
          % (CPP, STUB_CPP, TRANSLATE))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
