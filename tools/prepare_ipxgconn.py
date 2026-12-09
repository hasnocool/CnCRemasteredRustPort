#!/usr/bin/env python3
"""Normalise the ``ipxgconn`` extraction (Red Alert) for cpp2rust.

``REDALERT/IPXGCONN.CPP`` is ``IPXGlobalConnClass``: the multi-system IPX
connection -- the constructor that sizes the packet for the global header,
``Send_Packet``/``Receive_Packet``/``Get_Packet``, the address-embedded
``Send``, the ACK-building ``Service_Receive_Queue``, and ``Set_Bridge``.
Measured with ``tools/measure_units.py --defines shipped``: the unit is **175
own live lines** and its class set is ``['IPXAddressClass', 'IPXConnClass',
'IPXGlobalConnClass']``.

The closure is the unit's own source/header plus the base
``REDALERT/IPXCONN.CPP``/``IPXCONN.H`` (the ``IPXConnClass`` in the class
set). What the pre-pass does, idempotently:

1. routes ``ipxgconn.cpp``'s ``"function.h"`` at ``ipxgconnstub.h`` and adds
   its own header;
2. routes ``ipxconn.cpp``'s ``"function.h"`` at ``ipxgconnstub.h`` and drops
   its ``ipx95.h``/``tcpip.h``/``fakesock.h`` includes;
3. routes ``ipxconn.h``'s ``connect.h``/``ipxaddr.h`` includes at the stub;
4. de-virtualises both class headers;
5. pins the shipped ``long`` to 32 bits: Win32 ``long`` is 32 bits;
6. asserts the extraction compiles to **0 errors** under the harness's flags
   (the shipped ``WIN32`` included), that every live member survives, and that
   no umbrella/``ipx95.h``/``tcpip.h``/``fakesock.h``/``connect.h``/
   ``ipxaddr.h`` include, ``virtual``, or unpinned ``long`` survived.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_ipxgconn.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ipxgconn"

MEMBERS = (
    "IPXGlobalConnClass::IPXGlobalConnClass",
    "IPXGlobalConnClass::Send_Packet",
    "IPXGlobalConnClass::Receive_Packet",
    "IPXGlobalConnClass::Get_Packet",
    "IPXGlobalConnClass::Send",
    "IPXGlobalConnClass::Service_Receive_Queue",
    "IPXGlobalConnClass::Set_Bridge",
)

BASE_MEMBERS = (
    "IPXConnClass::IPXConnClass",
    "IPXConnClass::Init",
    "IPXConnClass::Configure",
    "IPXConnClass::Start_Listening",
    "IPXConnClass::Stop_Listening",
    "IPXConnClass::Send",
    "IPXConnClass::Open_Socket",
    "IPXConnClass::Close_Socket",
    "IPXConnClass::Send_To",
    "IPXConnClass::Broadcast",
)

BASE_STATICS = (
    "IPXConnClass::Socket",
    "IPXConnClass::ConnectionNum",
    "IPXConnClass::Configured",
    "IPXConnClass::PacketLen",
)

STUB_NAMES = (
    "class IPXAddressClass",
    "class CommBufferClass",
    "class ConnectionClass",
    "class TcpipManagerClass",
    "extern TcpipManagerClass Winsock;",
    "int cnc_ipxgconn_open_socket(int socket);",
    "int cnc_ipxgconn_get_local_target(",
    "int cnc_ipxgconn_send_packet(",
    "void cnc_ipxgconn_shut_down(void);",
    "#define IPXERR_SOCKET_ERROR 0x00ff",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def pin_longs(text: str) -> str:
    text = re.sub(r"\bunsigned\s+long\b", "uint32_t", text)
    return re.sub(r"\blong\b", "int32_t", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "ipxgconn.cpp"
    text = source.read_text()
    new = text
    if '#include "function.h"' in new:
        new = new.replace('#include "function.h"',
                          '#include "ipxgconnstub.h"\n#include "ipxgconn.h"')
    new = pin_longs(new)
    if new != text:
        source.write_text(new)
        changed = True

    base = root / "ipxconn.cpp"
    text = base.read_text()
    new = text.replace('#include "function.h"', '#include "ipxgconnstub.h"')
    new = re.sub(r'\n#include "ipx95\.h"\n', "\n", new)
    new = re.sub(r'\n#include "tcpip\.h"\n', "\n", new)
    new = re.sub(r'\n#include "fakesock\.h"\n', "\n", new)
    new = pin_longs(new)
    if new != text:
        base.write_text(new)
        changed = True

    base_header = root / "ipxconn.h"
    text = base_header.read_text()
    new = text.replace('#include "connect.h"', '#include "ipxgconnstub.h"')
    new = new.replace('#include "ipxaddr.h"', '')
    new = re.sub(r"\bvirtual\s+", "", new)
    new = pin_longs(new)
    if new != text:
        base_header.write_text(new)
        changed = True

    header = root / "ipxgconn.h"
    text = header.read_text()
    new = re.sub(r"\bvirtual\s+", "", text)
    new = pin_longs(new)
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_ipxgconn: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "ipxgconn.cpp").read_text()
    header = (root / "ipxgconn.h").read_text()
    base = (root / "ipxconn.cpp").read_text()
    base_header = (root / "ipxconn.h").read_text()
    stub = (root / "ipxgconnstub.h").read_text()

    for name in ("ipxgconn.cpp", "ipxgconn.h", "ipxconn.cpp", "ipxconn.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "ipx95.h", "tcpip.h", "fakesock.h",
                    "connect.h", "ipxaddr.h"):
            if ('#include "%s"' % bad) in body:
                raise SystemExit("prepare_ipxgconn: %s still includes %s"
                                 % (name, bad))
        if "virtual" in body:
            raise SystemExit("prepare_ipxgconn: %s still has a `virtual`" % name)
        if re.search(r"\blong\b", body):
            raise SystemExit("prepare_ipxgconn: %s still has an unpinned `long`"
                             % name)

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_ipxgconn: `%s` is missing" % member)
    for member in ("typedef struct {\n\tCommHeaderType Header;",
                   "class IPXGlobalConnClass : public IPXConnClass",
                   "IPXAddressClass LastAddress[4];",
                   "uint32_t LastPacketID[4];",
                   "int LastRXIndex;",
                   "unsigned short ProductID;",
                   "NetNumType BridgeNet;",
                   "NetNodeType BridgeNode;",
                   "int IsBridge;"):
        if member not in header:
            raise SystemExit("prepare_ipxgconn: `%s` is missing from ipxgconn.h"
                             % member)
    if "IPXAddressClass Address;" in header.split("GlobalHeaderType")[1].split("}")[0]:
        raise SystemExit("prepare_ipxgconn: GlobalHeaderType still has an Address")

    for member in BASE_MEMBERS + BASE_STATICS:
        if member not in base:
            raise SystemExit("prepare_ipxgconn: `%s` is missing" % member)
    for member in ("class IPXConnClass : public ConnectionClass",
                   "IPXAddressClass Address;",
                   "NetNodeType ImmediateAddress;",
                   "char Name[CONN_NAME_MAX];",
                   "static int Send_To(char *buf, int buflen, IPXAddressClass *address,"):
        if member not in base_header:
            raise SystemExit("prepare_ipxgconn: `%s` is missing from ipxconn.h"
                             % member)

    for member in STUB_NAMES:
        if member not in stub:
            raise SystemExit("prepare_ipxgconn: the stub is missing `%s`" % member)

    stub_body = strip_comments(stub)
    for forbidden in ("IPXConnClass", "IPXGlobalConnClass", "function.h",
                      "ipx95.h", "tcpip.h"):
        if forbidden in stub_body:
            raise SystemExit("prepare_ipxgconn: the stub carries `%s`"
                             % forbidden)
    if "virtual" in stub_body:
        raise SystemExit("prepare_ipxgconn: the stub has a `virtual`")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_ipxgconn: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("ipxgconn.cpp", "ipxgconn.h", "ipxconn.cpp", "ipxconn.h",
                 "ipxgconnstub.h", "ipxgconnstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_ipxgconn: %s is missing" % (root / name))

    changed = route(root)
    compile_one(root, "ipxconn.cpp")
    compile_one(root, "ipxgconn.cpp")
    compile_one(root, "ipxgconnstub.cpp")
    assert_closure(root)

    print("prepare_ipxgconn: umbrella and IPX headers routed at "
          "ipxgconnstub.h, classes de-virtualised, `long` pinned, 0 errors, "
          "%d members%s"
          % (len(MEMBERS), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
