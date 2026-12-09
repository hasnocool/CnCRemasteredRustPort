#!/usr/bin/env python3
"""Normalise the ``ipxconn_td`` extraction (Tiberian Dawn) for cpp2rust.

``TIBERIANDAWN/IPXCONN.CPP`` is ``IPXConnClass``: the IPX packet connection --
the constructor that pre-computes the bridge address, ``Configure``, the two
listening toggles, ``Send``/``Send_To``/``Broadcast``, and the socket open/close
pair. Measured with ``tools/measure_units.py --defines shipped``: the unit is
**164 own live lines** and its class set is ``['IPXAddressClass',
'IPXConnClass', 'NonSequencedConnClass']``.

What the pre-pass does, idempotently:

1. routes ``"function.h"`` at ``ipxconnstub.h`` and drops the two headers whose
   contents the stub carries (``ipx95.h``, ``tcpip.h``);
2. routes ``ipxconn.h``'s ``"noseqcon.h"``/``"ipxaddr.h"`` at the same stub and
   de-virtualises the class;
3. pins the shipped ``long`` (the ``Handler`` static and ``handler_rm_ptr``) to
   ``int32_t``: Win32 ``long`` is 32 bits;
4. asserts the extraction compiles to **0 errors** under the harness's flags
   (the shipped ``WIN32`` included), that every live member survives, and that
   no umbrella/``ipx95.h``/``tcpip.h`` include, ``virtual``, or unpinned
   ``long`` survived.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_ipxconn_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ipxconn_td"

MEMBERS = (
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

STATICS = (
    "IPXConnClass::Socket",
    "IPXConnClass::ConnectionNum",
    "IPXConnClass::ListenECB",
    "IPXConnClass::ListenBuf",
    "IPXConnClass::SendECB",
    "IPXConnClass::SendBuf",
    "IPXConnClass::Configured",
    "IPXConnClass::SocketOpen",
    "IPXConnClass::Listening",
    "IPXConnClass::PacketLen",
)

STUB_NAMES = (
    "class IPXAddressClass",
    "class NonSequencedConnClass",
    "class TcpipManagerClass",
    "extern TcpipManagerClass Winsock;",
    "int cnc_ipxconn_open_socket(int socket);",
    "int cnc_ipxconn_get_local_target(",
    "void cnc_ipxconn_shut_down(void);",
    "#define IPXERR_SOCKET_ERROR 0x00ff",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "ipxconn.cpp"
    text = source.read_text()
    new = text.replace('#include "function.h"',
                       '#include "ipxconnstub.h"\n#include "ipxconn.h"')
    if '#include "ipxconn.h"' not in new:
        new = new.replace('#include "ipxconnstub.h"',
                          '#include "ipxconnstub.h"\n#include "ipxconn.h"', 1)
    new = re.sub(r'\n#include "ipx95\.h"\n', "\n", new)
    new = re.sub(r'\n#include "tcpip\.h"\n', "\n", new)
    new = re.sub(r"\blong\b", "int32_t", new)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "ipxconn.h"
    text = header.read_text()
    new = text.replace('#include "noseqcon.h"\n#endif\n#include "ipxaddr.h"',
                       '#include "ipxconnstub.h"\n#endif')
    new = re.sub(r"\bvirtual\s+", "", new)
    new = re.sub(r"\blong\b", "int32_t", new)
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
        raise SystemExit("prepare_ipxconn_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "ipxconn.cpp").read_text()
    header = (root / "ipxconn.h").read_text()
    stub = (root / "ipxconnstub.h").read_text()

    for name in ("ipxconn.cpp", "ipxconn.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "ipx95.h", "tcpip.h", "noseqcon.h",
                    "ipxaddr.h"):
            if ('#include "%s"' % bad) in body:
                raise SystemExit("prepare_ipxconn_td: %s still includes %s"
                                 % (name, bad))
        if "virtual" in body:
            raise SystemExit("prepare_ipxconn_td: %s still has a `virtual`" % name)
        if re.search(r"\blong\b", body):
            raise SystemExit("prepare_ipxconn_td: %s still has an unpinned `long`"
                             % name)

    for member in MEMBERS + STATICS:
        if member not in source:
            raise SystemExit("prepare_ipxconn_td: `%s` is missing" % member)
    for member in ("class IPXConnClass : public NonSequencedConnClass",
                   "int32_t Handler;",
                   "int32_t handler_rm_ptr",
                   "IPXAddressClass Address;",
                   "NetNodeType ImmediateAddress;",
                   "char Name[CONN_NAME_MAX];",
                   "static int Send_To(char *buf, int buflen, IPXAddressClass *address,"):
        if member not in header:
            raise SystemExit("prepare_ipxconn_td: `%s` is missing from the header"
                             % member)

    for member in STUB_NAMES:
        if member not in stub:
            raise SystemExit("prepare_ipxconn_td: the stub is missing `%s`" % member)

    stub_body = strip_comments(stub)
    for forbidden in ("IPXConnClass", "function.h", "ipx95.h", "tcpip.h",
                      "WWDebugString"):
        if forbidden in stub_body:
            raise SystemExit("prepare_ipxconn_td: the stub carries `%s`"
                             % forbidden)
    if "virtual" in stub_body:
        raise SystemExit("prepare_ipxconn_td: the stub has a `virtual`")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_ipxconn_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("ipxconn.cpp", "ipxconn.h", "ipxconnstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_ipxconn_td: %s is missing" % (root / name))

    changed = route(root)
    compile_one(root, "ipxconn.cpp")
    compile_one(root, "ipxconnstub.cpp")
    assert_closure(root)

    print("prepare_ipxconn_td: umbrella and IPX headers routed at "
          "ipxconnstub.h, class de-virtualised, `long` pinned, 0 errors, "
          "%d members%s"
          % (len(MEMBERS), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
