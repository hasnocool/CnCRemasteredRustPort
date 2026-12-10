#!/usr/bin/env python3
"""Normalise the ``ipxmgr_td`` extraction (Tiberian Dawn) for cpp2rust.

``TIBERIANDAWN/IPXMGR.CPP`` is ``IPXManagerClass``: the IPX connection manager.
Measured with ``tools/measure_units.py --defines shipped``: own live lines (TD unit, 1969-line source), class set ``['ConnectionClass', 'IPXAddressClass', 'IPXConnClass',
'IPXGlobalConnClass', 'IPXManagerClass']``.

What the pre-pass does, idempotently:

1. routes ``"function.h"`` at ``ipxmgrstub.h`` and drops the ``wwlib32.h``,
   ``ipx95.h`` and ``tcpip.h`` includes (the stub carries them; the
   WINSOCK_IPX and DOS `fakesock.h` branches stay verbatim, compiled out
   under the shipped defines);
2. routes ``ipxmgr.h``'s four includes at the stub, de-virtualises the
   class, widens the three 1-bit fields to `unsigned int`, and pins the
   shipped `long Handler` / `Get_RM_IPX_Size` return to `int32_t`;
3. asserts the extraction compiles to **0 errors** under the harness
   flags (shipped WIN32 included) for both TUs, that every live member
   survives, and that no umbrella include, `virtual`, or unpinned
   `long Handler` survived.

Usage: prepare_ipxmgr.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ipxmgr_td"

MEMBERS = (
    "IPXManagerClass::IPXManagerClass",
    "IPXManagerClass::~IPXManagerClass",
    "IPXManagerClass::Init",
    "IPXManagerClass::Is_IPX",
    "IPXManagerClass::Set_Timing",
    "IPXManagerClass::Create_Connection",
    "IPXManagerClass::Delete_Connection",
    "IPXManagerClass::Num_Connections",
    "IPXManagerClass::Connection_ID",
    "IPXManagerClass::Connection_Name",
    "IPXManagerClass::Connection_Address",
    "IPXManagerClass::Connection_Index",
    "IPXManagerClass::Send_Global_Message",
    "IPXManagerClass::Get_Global_Message",
    "IPXManagerClass::Send_Private_Message",
    "IPXManagerClass::Get_Private_Message",
    "IPXManagerClass::Service",
    "IPXManagerClass::Get_Bad_Connection",
    "IPXManagerClass::Global_Num_Send",
    "IPXManagerClass::Global_Num_Receive",
    "IPXManagerClass::Private_Num_Send",
    "IPXManagerClass::Private_Num_Receive",
    "IPXManagerClass::Set_Socket",
    "IPXManagerClass::Response_Time",
    "IPXManagerClass::Global_Response_Time",
    "IPXManagerClass::Reset_Response_Time",
    "IPXManagerClass::Oldest_Send",
    "IPXManagerClass::Set_Bridge",
    "IPXManagerClass::Configure_Debug",
    "IPXManagerClass::Mono_Debug_Print",
    "IPXManagerClass::Alloc_RealMode_Mem",
    "IPXManagerClass::Free_RealMode_Mem",
)

STUB_NAMES = (
    "class ConnManClass",
    "class IPXAddressClass",
    "class CommBufferClass",
    "class ConnectionClass",
    "class IPXConnClass\n",
    "class IPXGlobalConnClass\n",
    "class TcpipManagerClass",
    "extern TcpipManagerClass Winsock;",
    "int cnc_ipxmgr_td_ipx_spx_installed(void);",
    "int cnc_ipxmgr_td_queue_num_send(int slot);",
    "void cnc_ipxmgr_td_conn_configure_record(",
    "#define GAME_INTERNET 4",
    "#define GameToPlay (cnc_ipxmgr_td_game_to_play_obj())",
    "#define WWLIB32_H 1",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "ipxmgr_td.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"', '#include "ipxmgr_td.h"', text)
    new = re.sub(r'\n#include "wwlib32\.h"[^\n]*\n', "\n", new)
    new = re.sub(r'\n#include "ipx95\.h"\n', "\n", new)
    new = re.sub(r'\n#include "tcpip\.h"\n', "\n", new)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "ipxmgr_td.h"
    text = header.read_text()
    new = text.replace('#include "ipxconn.h"\n#include "ipxgconn.h"\n#include "ipxaddr.h"\n#include "connmgr.h"',
                       '#include "ipxmgrstub.h"')
    new = re.sub(r"\bvirtual\s+", "", new)
    new = new.replace("long Get_RM_IPX_Size(void);",
                      "int32_t Get_RM_IPX_Size(void);")
    new = new.replace("\t\tlong Handler;", "\t\tint32_t Handler;")
    new = re.sub(r"unsigned int (IPXStatus|Listening|RealMemAllocd) : 1;",
                 r"unsigned int \1;", new)
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
             "-isystem", str(REPO / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_ipxmgr_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "ipxmgr_td.cpp").read_text()
    header = (root / "ipxmgr_td.h").read_text()
    stub = (root / "ipxmgrstub.h").read_text()

    for name in ("ipxmgr_td.cpp", "ipxmgr_td.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "wwlib32.h", "ipx95.h", "tcpip.h",
                    "ipxconn.h", "ipxgconn.h", "ipxaddr.h", "connmgr.h"):
            if ('#include "%s"' % bad) in body:
                raise SystemExit("prepare_ipxmgr_td: %s still includes %s"
                                 % (name, bad))
        if "virtual" in body:
            raise SystemExit("prepare_ipxmgr_td: %s still has a `virtual`" % name)

    if re.search(r"\blong Handler\b", strip_comments(header)):
        raise SystemExit("prepare_ipxmgr_td: unpinned `long Handler` in header")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_ipxmgr_td: `%s` is missing" % member)
    for member in ("class IPXManagerClass : public ConnManClass",
                   "int32_t Handler;",
                   "unsigned int IPXStatus;",
                   "IPXConnClass * Connection[CONNECT_MAX];",
                   "IPXGlobalConnClass *GlobalChannel;"):
        if member not in header:
            raise SystemExit("prepare_ipxmgr_td: `%s` is missing from the header"
                             % member)
    for member in STUB_NAMES:
        if member not in stub:
            raise SystemExit("prepare_ipxmgr_td: the stub is missing `%s`" % member)
    stub_body = strip_comments(stub)
    for forbidden in ("IPXManagerClass", "function.h", "ipx95.h", "tcpip.h",
                      "wwlib32.h", "ipxmgr.h"):
        if forbidden in stub_body:
            raise SystemExit("prepare_ipxmgr_td: the stub carries `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_ipxmgr_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("ipxmgr_td.cpp", "ipxmgr_td.h", "ipxmgrstub.h", "ipxmgrstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_ipxmgr_td: %s is missing" % (root / name))
    changed = route(root)
    compile_one(root, "ipxmgr_td.cpp")
    compile_one(root, "ipxmgrstub.cpp")
    assert_closure(root)
    print("prepare_ipxmgr_td: umbrella routed at ipxmgr_td.h, class "
          "de-virtualised, bitfields widened, `long` pinned, 0 errors, "
          "%d members%s" % (len(MEMBERS), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
