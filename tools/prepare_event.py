#!/usr/bin/env python3
"""Prepare the `event` (Red Alert) extraction for cpp2rust.

`REDALERT/EVENT.CPP` includes `function.h`, the umbrella over the whole
game. Measured with `tools/measure_units.py`: **457 own live lines**.
What the pre-pass does:

1. derives `event.h` from the pristine `EVENT.H`, inserting
   `#include "eventstub.h"` after the include guard (the stub carries the
   scalar typedefs, `SpecialClass`, the target wrappers and the two
   globals the constructors read);
2. routes the `.cpp`'s `function.h` include at `event.h`;
3. **carves out `EventClass::Execute`** -- the unit's only object-model
   reach, a 577-line dispatch into houses, technos, the map, session,
   theme and dialogs. That layer stays in the C++ core; the remainder is
   the twelve constructors and the `EventLength`/`EventNames` tables. The
   carve is the documented route for a unit whose OO layer cannot be
   translated (`cnc_profile`, `cnc_flasher`); no stub replaces it;
4. asserts all twelve constructors and both tables are still present and
   no `Execute` body survives;
5. compiles the extraction under the exact flags `regen_event.sh` uses
   and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_event.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "event"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "EVENT.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "EVENT.H"

MEMBERS = (
    "EventClass::EventClass(SpecialClass data)",
    "EventClass::EventClass(EventType type, TargetClass target)",
    "EventClass::EventClass(EventType type, CELL cell)",
    "EventClass::EventClass(EventType type)\n",
    "EventClass::EventClass(EventType type, int val)",
    "EventClass::EventClass(EventType type, TargetClass src, TargetClass dest)",
    "EventClass::EventClass(AnimType anim, HousesType owner, COORDINATE coord, int visible)",
    "EventClass::EventClass(TargetClass src, MissionType mission, TargetClass target, TargetClass destination)\n",
    "EventClass::EventClass(TargetClass src, MissionType mission, TargetClass target, TargetClass destination, SpeedType speed, MPHType maxspeed)",
    "EventClass::EventClass(EventType type, RTTIType object, int id)",
    "EventClass::EventClass(EventType type, RTTIType object, CELL cell)",
    "EventClass::EventClass(EventType type, int id, CELL cell)",
    "EventClass::EventClass(EventType type, void * ptr, unsigned long size)",
    "unsigned char EventClass::EventLength[EventClass::LAST_EVENT]",
    "char * EventClass::EventNames[EventClass::LAST_EVENT]",
)


def derive_header(text: str) -> str:
    anchor = "#define EVENT_H\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_event: EVENT_H guard not found once")
    return text.replace(anchor, anchor + '\n#include "eventstub.h"\n', 1)


def derive_cpp(text: str) -> str:
    old = '#include "function.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_event: function.h include not found once")
    text = text.replace(old, '#include "event.h"', 1)
    # Carve Execute: from its banner comment to end of file (it is last).
    marker = "void EventClass::Execute(void)"
    idx = text.find(marker)
    if idx < 0:
        raise SystemExit("prepare_event: Execute definition not found")
    banner = text.rfind("/***", 0, idx)
    if banner < 0:
        raise SystemExit("prepare_event: Execute banner not found")
    text = text[:banner].rstrip() + "\n"
    return text


def compile_check(root: Path):
    out = Path("/tmp/cnc_event_prepare.o")
    cmd = [
        "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", str(root / "event.cpp"), "-o", str(out),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_event: compile check failed\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    header = derive_header(PRISTINE_H.read_text())
    (root / "event.h").write_text(header)
    text = derive_cpp(PRISTINE_CPP.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_event: missing body {member!r}")
    # The file banner still *names* Execute in its function list; assert on
    # the definition and the include line instead.
    if "void EventClass::Execute(void)" in text or '#include "function.h"' in text:
        raise SystemExit("prepare_event: Execute definition or umbrella survived")
    dest = root / "event.cpp"
    dest.write_text(text)
    compile_check(root)
    print(f"prepare_event: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
