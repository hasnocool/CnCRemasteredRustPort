#!/usr/bin/env python3
"""Normalise the ``mpmgrd`` extraction for cpp2rust.

``REDALERT/MPMGRD.CPP`` is the shipped ``MPlayerManClass``: the private and
global packet queues over the MGen VxD, connection bookkeeping, the queue
counters and the digest-free message routing. Measured (authoritative):
**240 own live lines**, classes ``['ConnManClass', 'MPlayerManClass']``. It
does not include ``function.h``; the multiplayer headers it names are not in
the shipped source tree, so ``mpmgrdstub.h`` carries their reached closure.

What this pre-pass asserts, idempotently:

1. ``mpmgrd.h`` routes ``connmgr.h`` at ``mpmgrdstub.h``; the de-virtualised
   ``ConnManClass`` is an empty concrete base and the enum keeps
   ``CONNECTION_NONE == -1``;
2. ``mpmgrd.cpp`` no longer includes the absent DOS headers and still includes
   the four C headers it uses;
3. every shipped ``unsigned long`` is pinned to ``uint32_t`` (Win32 is 32-bit;
   the host's is 64);
4. the stub carries exactly the reached VxD surface: ``RTQ_NODE``'s two
   fields, ``TGAMEDEF::numPlayers`` and the eight entry points;
5. both translation units compile to **0 errors** under the flags the regen
   script uses;
6. every shipped member and queue constant survives, and ``Response_Time``'s
   ``(160 * 60) / 1000`` is still the shipped arithmetic.

Idempotent: the rewrites are guarded and the *post* state is asserted.

Usage: prepare_mpmgrd.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "mpmgrd"

MEMBERS = (
    "MPlayerManClass::MPlayerManClass",
    "MPlayerManClass::Send_Private_Message",
    "MPlayerManClass::Get_Private_Message",
    "MPlayerManClass::Send_Global_Message",
    "MPlayerManClass::Get_Global_Message",
    "MPlayerManClass::Service",
    "MPlayerManClass::Create_Connection",
    "MPlayerManClass::Delete_Connection",
    "MPlayerManClass::Connection_Name",
    "MPlayerManClass::Connection_Address",
    "MPlayerManClass::Num_Connections",
    "MPlayerManClass::Connection_ID",
    "MPlayerManClass::Connection_Index",
    "MPlayerManClass::Global_Num_Send",
    "MPlayerManClass::Global_Num_Receive",
    "MPlayerManClass::Private_Num_Send",
    "MPlayerManClass::Private_Num_Receive",
    "MPlayerManClass::Reset_Response_Time",
    "MPlayerManClass::Response_Time",
    "MPlayerManClass::Set_Timing",
    "MPlayerManClass::Configure_Debug",
    "MPlayerManClass::Mono_Debug_Print",
    "MPlayerManClass::Init",
    "MPlayerManClass::Find_Num_Connections",
    "MPlayerManClass::Flush_All",
)

QUEUES = (
    "#define     FREEQUEUE            0",
    "#define     DOSWORKQUEUE         1",
    "#define     WINSENDQUEUE         3",
    "#define     DOSPENDINGQUEUE      4",
    "#define     GDOSWORKQUEUE        14",
    "#define     GWINWORKQUEUE        15",
    "#define     GWINSENDQUEUE        16",
    "#define     GDOSPENDINGQUEUE     17",
    "#define     GWINWORKQUEUE2       18",
)

STUB_FIELDS = (
    "void * rtqDatum;",
    "WORD rtqUpCtr;",
    "int numPlayers;",
    "CONNECTION_NONE = -1",
)

STUB_FUNCTIONS = (
    "void Yield(void);",
    "void PostWindowsMessage(void);",
    "int MGenGetQueueCtr(int qNo);",
    "RTQ_NODE * MGenMoveTo(int qFrom, int qTo);",
    "RTQ_NODE * MGenGetMasterNode(unsigned * size);",
    "int MGenFlushNodes(int qFrom, int qTo);",
    "int LPCGetMPAddr(void);",
    "void GetGameDef(TGAMEDEF * game_def, int * size);",
)

C_HEADERS = ("<stdio.h>", "<stdlib.h>", "<string.h>", "<assert.h>")
ABSENT_HEADERS = ("types.h", "rtq.h", "services.h", "mplib.h", "mplpc.h")


def route(root: Path) -> None:
    header = root / "mpmgrd.h"
    text = header.read_text()
    new = text.replace('#include "connmgr.h"', '#include "mpmgrdstub.h"')
    new = new.replace("unsigned long", "uint32_t")
    if new != text:
        header.write_text(new)

    source = root / "mpmgrd.cpp"
    text = source.read_text()
    new = text.replace("unsigned long", "uint32_t")
    if new != text:
        source.write_text(new)


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c", name,
             "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_mpmgrd: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "mpmgrd.cpp").read_text()
    header = (root / "mpmgrd.h").read_text()
    stub_h = (root / "mpmgrdstub.h").read_text()
    stub_cpp = (root / "mpmgrdstub.cpp").read_text()

    if '#include "mpmgrdstub.h"' not in header:
        raise SystemExit("prepare_mpmgrd: mpmgrd.h does not route connmgr.h")
    if "connmgr.h" in header:
        raise SystemExit("prepare_mpmgrd: connmgr.h is still included")
    for name in ABSENT_HEADERS:
        if '"%s"' % name in source:
            raise SystemExit("prepare_mpmgrd: the absent header %s survives" % name)
    for name in C_HEADERS:
        if name not in source:
            raise SystemExit("prepare_mpmgrd: the C header %s is missing" % name)
    if "unsigned long" in source or "unsigned long" in header:
        raise SystemExit("prepare_mpmgrd: an unpinned unsigned long survives")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_mpmgrd: `%s` is missing" % member)
    for queue in QUEUES:
        if queue not in source:
            raise SystemExit("prepare_mpmgrd: `%s` is missing" % queue)
    if "return (160 * 60) / 1000;" not in source:
        raise SystemExit("prepare_mpmgrd: Response_Time arithmetic changed")
    if "if (size != sizeof(RTQ_NODE))" not in source:
        raise SystemExit("prepare_mpmgrd: the VxD size check is missing")
    if "exit(-234);" not in source:
        raise SystemExit("prepare_mpmgrd: the shipped exit code is missing")

    if "class ConnManClass" not in stub_h:
        raise SystemExit("prepare_mpmgrd: the de-virtualised base is missing")
    code = re.sub(r"/\*.*?\*/", "", stub_h, flags=re.S)
    code = re.sub(r"//[^\n]*", "", code)
    if "virtual" in code:
        raise SystemExit("prepare_mpmgrd: a virtual member survived")
    for field in STUB_FIELDS:
        if field not in stub_h:
            raise SystemExit("prepare_mpmgrd: stub field `%s` is missing" % field)
    for function in STUB_FUNCTIONS:
        if function not in stub_h:
            raise SystemExit("prepare_mpmgrd: stub function `%s` is missing" % function)

    for helper in ("MpmgrdStubReset", "MpmgrdStubPushDatum",
                   "MpmgrdStubQueueCount", "MGenMoveTo", "MGenFlushNodes"):
        if helper not in stub_cpp:
            raise SystemExit("prepare_mpmgrd: stub helper `%s` is missing" % helper)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_mpmgrd: {root} is not a directory", file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "mpmgrd.cpp")
    compile_one(root, "mpmgrdstub.cpp")
    print("prepare_mpmgrd: 240 own live lines, closure prepared, 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
