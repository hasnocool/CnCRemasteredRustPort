#!/usr/bin/env python3
"""Prepare the ``tcpip`` (Red Alert) extraction for cpp2rust.

`TIBERIANDAWN/TCPIP.CPP` includes `function.h` and `tcpip.h`. Measured with
`tools/measure_units.py --defines shipped`: **382 own live lines** --
the TIBERIANDAWN unit is live under `FORCE_WINSOCK` (defined 1 in
TCPIP.H; the RA `#ifdef WIN32` guard is gone), so it is translated, not
documented away. The `*Class` set reaching it is `TcpipManagerClass`.

What the pre-pass does:

1. derives `tcpip.cpp` from the pristine `TCPIP.CPP`, routing the
   `function.h` include at `tcpipstub.h` (the stub carries the Winsock
   and Win32 surface the bodies call, as recorders);
2. derives `tcpip.h` from the pristine `TCPIP.H`, inserting
   `#include "tcpipstub.h"` after the `FORCE_WINSOCK` define so the class
   declaration sees SOCKET/WSADATA/HWND and friends;
3. asserts every live member is still present;
4. compiles both translation units under the exact flags
   `regen_tcpip_td.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_tcpip_td.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "tcpip_td"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "TCPIP.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "TCPIP.H"

MEMBERS = (
    "TcpipManagerClass::TcpipManagerClass",
    "TcpipManagerClass::~TcpipManagerClass",
    "TcpipManagerClass::Close",
    "TcpipManagerClass::Init",
    "TcpipManagerClass::Start_Server",
    "TcpipManagerClass::Read",
    "TcpipManagerClass::Write",
    "TcpipManagerClass::Add_Client",
    "TcpipManagerClass::Message_Handler",
    "TcpipManagerClass::Copy_To_In_Buffer",
    "TcpipManagerClass::Set_Host_Address",
    "TcpipManagerClass::Start_Client",
    "TcpipManagerClass::Close_Socket",
    "TcpipManagerClass::Set_Protocol_UDP",
    "TcpipManagerClass::Clear_Socket_Error",
)

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
    "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS",
    "-ftrivial-auto-var-init=zero",
]


def derive_cpp(text: str) -> str:
    old = '#include "function.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_tcpip_td: function.h include not found once")
    return text.replace(old, '#include "tcpipstub.h"', 1)


def derive_header(text: str) -> str:
    anchor = "#define FORCE_WINSOCK\t\t\t\t1\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_tcpip_td: FORCE_WINSOCK define not found once")
    return text.replace(anchor, anchor + '\n#include "tcpipstub.h"\n', 1)


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_tcpip_td_prepare.o")
    cmd = FLAGS + ["-I", str(root), "-isystem", str(ROOT / "cpp" / "win32shim"),
                   "-c", str(root / name), "-o", str(out)]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_tcpip_td: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    header = derive_header(PRISTINE_H.read_text())
    (root / "tcpip.h").write_text(header)
    text = derive_cpp(PRISTINE_CPP.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_tcpip_td: missing body {member!r}")
    if '#include "function.h"' in text:
        raise SystemExit("prepare_tcpip_td: umbrella survived")
    dest = root / "tcpip.cpp"
    dest.write_text(text)
    for name in ("tcpipstub.cpp", "tcpip.cpp"):
        compile_check(root, name)
    print(f"prepare_tcpip_td: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
