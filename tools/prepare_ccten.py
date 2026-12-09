#!/usr/bin/env python3
"""Normalise the ``ccten`` extraction for cpp2rust.

``REDALERT/CCTEN.CPP`` is the TEN (Total Entertainment Network) connection
control, wrapped whole in ``#if(TEN)``. The shipped build pins that macro to 0
(``REDALERT/DEFINES.H:186``; the comment at ``:177`` warns that only one online
service may be enabled at a time), so the measured live unit is only the nine
fallbacks (published measurement: **35 own live lines**, class set ``[]``):

* ``Init_TEN`` -- ``return (1);``
* ``Shutdown_TEN`` -- empty
* ``Connect_TEN`` -- ``return;``
* ``Destroy_TEN_Connection`` -- ``id = id; error = error;``
* ``Debug_Mono`` -- empty
* ``Send_TEN_Win_Packet`` -- empty
* ``Send_TEN_Alliance`` -- ``whom = whom; ally = ally;``
* ``Send_TEN_Out_Of_Sync`` -- empty
* ``Send_TEN_Packet_Too_Late`` -- empty

Those reach nothing outside themselves: no ``Session``, no ``Ten``, no object
model. The pre-pass routes ``function.h`` at ``ccten.h`` (whose guard includes
``cctenstub.h``), pins ``TEN 0`` in the stub and asserts the extraction still
compiles with 0 errors. Idempotent.

Usage: prepare_ccten.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ccten"

FALLBACKS = (
    "Init_TEN", "Shutdown_TEN", "Connect_TEN", "Destroy_TEN_Connection",
    "Debug_Mono", "Send_TEN_Win_Packet", "Send_TEN_Alliance",
    "Send_TEN_Out_Of_Sync", "Send_TEN_Packet_Too_Late",
)

BODIES = (
    "int Init_TEN(void)",
    "void Shutdown_TEN(void)",
    "void Connect_TEN(void)",
    "void Destroy_TEN_Connection(int id, int error)",
    "void Debug_Mono(void)",
    "void Send_TEN_Win_Packet(void)",
    "void Send_TEN_Alliance(char *whom, int ally)",
    "void Send_TEN_Out_Of_Sync(void)",
    "void Send_TEN_Packet_Too_Late(void)",
    "return (1)",
    "return;",
    "id = id",
    "error = error",
    "whom = whom",
    "ally = ally",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    source = root / "ccten.cpp"
    text = source.read_text()
    new = text.replace('#include "function.h"', '#include "ccten.h"')
    # The TEN-only include block is dead under the shipped `TEN 0`; drop it so
    # the translation unit is exactly the live fallbacks.
    new = new.replace("""#if(TEN)
#ifdef WIN32
#define WINDOWS
#endif
#include "ten.h"
#endif
""", "")
    if new != text:
        source.write_text(new)
        return True
    return False


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("ccten.cpp", "ccten.h", "cctenstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_ccten: %s is missing" % (root / name))

    changed = route(root)

    source = strip_comments((root / "ccten.cpp").read_text())
    header = strip_comments((root / "ccten.h").read_text())
    stub = strip_comments((root / "cctenstub.h").read_text())

    if '#include "ccten.h"' not in source:
        raise SystemExit("prepare_ccten: ccten.cpp is not routed at ccten.h")
    if '#include "cctenstub.h"' not in header:
        raise SystemExit("prepare_ccten: ccten.h does not include cctenstub.h")
    for bad in ("function.h", "FUNCTION.H", "#include \"ten.h\""):
        if bad in source or bad in stub or bad in header:
            raise SystemExit("prepare_ccten: the foreign include survived: " + bad)
    for fallback in FALLBACKS:
        if not re.search(r"\b%s\b" % re.escape(fallback), source):
            raise SystemExit("prepare_ccten: fallback missing: " + fallback)
    for body in BODIES:
        if body not in source:
            raise SystemExit("prepare_ccten: shipped body lost: " + body)
    if "#define TEN\t0" not in stub:
        raise SystemExit("prepare_ccten: TEN is not pinned to 0")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c",
         str(root / "ccten.cpp"), "-o", "/tmp/cnc_ccten_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_ccten: %d errors remain" % errors)

    print("prepare_ccten: function.h routed at the closure stub; TEN pinned "
          "to 0, the nine fallbacks intact, 0 compile errors%s"
          % (" (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
