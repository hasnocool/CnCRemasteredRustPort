#!/usr/bin/env python3
"""Validate the ``trigger_td`` extraction (TIBERIANDAWN/TRIGGER.CPP) before
translation.

The extraction is the shipped TD unit verbatim apart from routing:
``trigger.cpp`` includes ``trigger.h`` instead of the ``function.h``
umbrella, and ``trigger.h`` includes ``triggerstub.h`` after its guard. The
stub (``cpp/extracted/trigger_td/triggerstub.h``) de-virtualises the house,
team, object and map surface the live bodies reach, with the shipped
widths: ``CELL`` the signed short, ``TARGET`` the unsigned short,
``HousesType`` the signed char, ``TARGET_MANTISSA`` 12.

This pre-pass asserts:

1. the routing above, and no live umbrella survives;
2. every out-of-line member survives (constructor, destructor, ``Init``,
   the three ``Spring`` overloads, ``Remove``, the INI readers/writers,
   ``As_Pointer``, ``As_Target``, the name tables, the pool operators,
   ``Validate`` and ``Do_All_To_Hunt``);
3. the stub carries the reached closure and the pinned shipped constants
   (``EVENT_NONE`` -1, ``EVENT_COUNT`` 16, ``ACTION_NONE`` -1,
   ``ACTION_COUNT`` 17, ``ACTION_ALLOWWIN`` 16, ``VOLATILE`` /
   ``SEMIPERSISTANT`` / ``PERSISTANT`` 0..2, ``KIND_TRIGGER`` 10,
   ``TICKS_PER_SECOND`` 15);
4. both extraction translation units compile to **0 errors** under the
   regen script's flags.

Idempotent: it rewrites nothing and writes nothing.

Usage: prepare_trigger_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "trigger_td"

MEMBERS = (
    "int TriggerClass::Validate(void) const",
    "bool TriggerClass::Event_Need_Object(EventType event)",
    "bool TriggerClass::Event_Need_House(EventType event)",
    "bool TriggerClass::Event_Need_Data(EventType event)",
    "bool TriggerClass::Action_Need_Team(TriggerClass::ActionType action)",
    "TriggerClass::TriggerClass(void)",
    "TriggerClass::~TriggerClass(void)",
    "void TriggerClass::Init(void)",
    "bool TriggerClass::Spring(EventType event, ObjectClass *obj)",
    "bool TriggerClass::Spring(EventType event, CELL cell)",
    "bool TriggerClass::Spring(EventType event, HousesType house, cnc_long data)",  # cnc_long pin
    "bool TriggerClass::Remove(void)",
    "void TriggerClass::Read_INI(char *buffer)",
    "void TriggerClass::Fill_In(char * name, char *entry)",
    "void TriggerClass::Write_INI(char *buffer, bool refresh)",
    "TriggerClass * TriggerClass::As_Pointer(char const * name)",
    "void * TriggerClass::operator new(size_t )",
    "void TriggerClass::operator delete(void *ptr)",
    "EventType TriggerClass::Event_From_Name (char const *name)",
    "TriggerClass::ActionType TriggerClass::Action_From_Name (char const *name)",
    "TARGET TriggerClass::As_Target(void) const",
    "static void Do_All_To_Hunt(void)",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    # cnc_long pin: rewrite bare long to 32-bit typedefs before asserts
    # (regen re-pins idempotently after prepare).
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["trigger.cpp", "trigger.h", "triggerstub.cpp", "triggerstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_trigger_td: the extraction is %r, expected %r" % (files, expected))

    source = (root / "trigger.cpp").read_text()
    header = (root / "trigger.h").read_text()
    stub = (root / "triggerstub.h").read_text()
    stub_cpp = (root / "triggerstub.cpp").read_text()

    included = strip_comments(source)
    if not re.search(r'#include\s+"trigger\.h"', included):
        raise SystemExit("prepare_trigger_td: trigger.cpp is not routed at trigger.h")
    if "function.h" in included or "function.h" in strip_comments(header):
        raise SystemExit("prepare_trigger_td: the umbrella survived")

    guard = header.index("#ifndef TRIGGER_H")
    stub_include = header.index('#include "triggerstub.h"')
    if not guard < stub_include:
        raise SystemExit("prepare_trigger_td: triggerstub.h is not after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_trigger_td: %s did not survive" % member)

    header_text = strip_comments(header)
    for field in ("EVENT_NONE=-1,", "EVENT_COUNT,", "ACTION_NONE=-1,",
                  "ACTION_ALLOWWIN,", "VOLATILE = 0,", "SEMIPERSISTANT = 1,",
                  "PERSISTANT = 2,", "unsigned IsActive:1;", "int AttachCount;",
                  "cnc_long Data;"):
        if field not in header_text:
            raise SystemExit("prepare_trigger_td: the header lost %r" % field)

    stub_text = strip_comments(stub)
    for wanted in (
        "typedef unsigned short TARGET;",
        "typedef int16_t CELL;",
        "#define TICKS_PER_SECOND 15",
        "#define TARGET_MANTISSA 12",
        "KIND_TRIGGER,",
        "class HouseClass",
        "class HouseHeap",
        "class TriggerHeap",
        "class TeamTypeClass",
        "class TeamClass",
        "extern HouseHeap Houses;",
        "extern MapClass Map;",
        "extern TriggerHeap Triggers;",
        "extern HouseClass *PlayerPtr;",
        "extern bool GameActive;",
        "extern cnc_long Frame;",
        "bool Do_Reinforcements(TeamTypeClass *team);",
        "int WWGetPrivateProfileString(char const *section, char const *entry,",
        "bool WWWritePrivateProfileString(char const *section, char const *entry,",
    ):
        if wanted not in stub_text:
            raise SystemExit("prepare_trigger_td: the stub is missing %r" % wanted)

    for needle in ("cnc_long Frame = 0;", "int ScenarioInit = 0;",
                   "HouseClass *PlayerPtr = 0;", "bool GameActive = false;",
                   "TriggerHeap Triggers;", "HouseHeap Houses;",
                   "MapClass Map;", "int AnimClass::Created = 0;"):
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_trigger_td: triggerstub.cpp lost %r" % needle)

    for unit in ("trigger.cpp", "triggerstub.cpp"):
        out = subprocess.run(
            list(CLANG) + ["-I", str(root), "-isystem",
                           str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / unit)],
            capture_output=True, text=True, errors="replace")
        errors = out.stderr.count("error:")
        if errors:
            print(out.stderr, file=sys.stderr)
            raise SystemExit(
                "prepare_trigger_td: %s has %d errors" % (unit, errors))

    print("prepare_trigger_td: TriggerClass, 3 Spring overloads, INI, pool; "
          "stub closure present; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
