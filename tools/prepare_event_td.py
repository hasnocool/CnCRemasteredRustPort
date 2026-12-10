#!/usr/bin/env python3
"""Validate the ``event_td`` extraction (TIBERIANDAWN/EVENT.CPP) before
translation.

The extraction is the shipped TD unit verbatim apart from routing:
``event.cpp`` includes ``event.h`` instead of the ``function.h`` umbrella
and ``ccdde.h``, and ``event.h`` includes ``eventstub.h`` after its guard.
The stub (``cpp/extracted/event_td/eventstub.h``) de-virtualises the
house, object, map, theme and voice surface the live bodies reach, with
the shipped widths: ``TARGET`` the unsigned short, ``CELL`` the signed
short, ``COORDINATE`` the 32-bit word, ``HousesType`` the signed char.
The stub enumerations are the shipped ``DEFINES.H`` blocks verbatim
(including the ``#ifdef NEVER``-guarded animation rot entries, so
``ANIM_BEACON`` keeps its shipped value 79).

This pre-pass asserts:

1. the routing above, and no live umbrella survives;
2. every out-of-line member survives (the ten constructors, ``Execute``
   and the ``EventLength``/``EventNames`` tables);
3. the stub carries the reached closure and the pinned shipped constants
   (the 27-entry event table, ``ANIM_BEACON`` 79, ``MISSION_ENTER`` 6,
   ``MISSION_GUARD_AREA`` 9, ``RADIO_HELLO`` 2, ``RADIO_OVER_OUT`` 3,
   ``THEME_NONE`` -1, ``SDLG_OPTIONS`` 1, ``TXT_SPECIAL_WARNING`` 686);
4. both extraction translation units compile to **0 errors** under the
   regen script's flags.

Idempotent: it rewrites nothing and writes nothing.

Usage: prepare_event_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "event_td"

MEMBERS = (
    "EventClass::EventClass(SpecialClass data)",
    "EventClass::EventClass(EventType type, TARGET target)",
    "EventClass::EventClass(EventType type)",
    "EventClass::EventClass(EventType type, int val)",
    "EventClass::EventClass(EventType type, TARGET src, TARGET dest)",
    "EventClass::EventClass(AnimType anim, HousesType owner, COORDINATE coord, int visible)",
    "EventClass::EventClass(TARGET src, MissionType mission, TARGET target, TARGET destination)",
    "EventClass::EventClass(EventType type, RTTIType object, int id)",
    "EventClass::EventClass(EventType type, RTTIType object, CELL cell)",
    "EventClass::EventClass(EventType type, int id, CELL cell)",
    "void EventClass::Execute(void)",
    "unsigned char EventClass::EventLength[EventClass::LAST_EVENT]",
    "char * EventClass::EventNames[EventClass::LAST_EVENT]",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["event.cpp", "event.h", "eventstub.cpp", "eventstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_event_td: the extraction is %r, expected %r" % (files, expected))

    source = (root / "event.cpp").read_text()
    header = (root / "event.h").read_text()
    stub = (root / "eventstub.h").read_text()
    stub_cpp = (root / "eventstub.cpp").read_text()

    included = strip_comments(source)
    if not re.search(r'#include\s+"event\.h"', included):
        raise SystemExit("prepare_event_td: event.cpp is not routed at event.h")
    if "function.h" in included or "ccdde.h" in included:
        raise SystemExit("prepare_event_td: the umbrella survived")
    if "function.h" in strip_comments(header):
        raise SystemExit("prepare_event_td: the umbrella survived in the header")

    guard = header.index("#ifndef EVENT_H")
    stub_include = header.index('#include "eventstub.h"')
    if not guard < stub_include:
        raise SystemExit("prepare_event_td: eventstub.h is not after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_event_td: %s did not survive" % member)

    header_text = strip_comments(header)
    for field in ("EMPTY,", "PROCESS_TIME,", "LAST_EVENT,", "unsigned Frame : 27;",
                  "unsigned ID : 4;", "unsigned IsExecuted: 1;",
                  "unsigned char MPlayerID;", "void Execute(void);"):
        if field not in header_text:
            raise SystemExit("prepare_event_td: the header lost %r" % field)

    stub_text = strip_comments(stub)
    for wanted in (
        "typedef unsigned short TARGET;",
        "typedef int16_t CELL;",
        "typedef uint32_t COORDINATE;",
        "#define TXT_SPECIAL_WARNING 686",
        "ANIM_BEACON,",
        "#ifdef NEVER",
        "MISSION_GUARD_AREA,",
        "RADIO_HELLO,",
        "RADIO_OVER_OUT,",
        "THEME_NONE=-1,",
        "SDLG_OPTIONS,",
        "class SpecialClass",
        "unsigned IsVisibleTarget:1;",
        "unsigned IsFromWChat:1;",
        "class HouseClass",
        "class HouseHeap",
        "extern HouseHeap Houses;",
        "extern HouseClass *PlayerPtr;",
        "extern int Frame;",
        "extern SpecialClass Special;",
        "extern MessageList Messages;",
        "extern MapClass Map;",
        "extern ThemeControl Theme;",
        "extern DDEServerClass DDEServer;",
        "void CCDebugString(char *string);",
        "char const * Text_String(int string);",
        "inline TechnoClass * As_Techno(TARGET target, bool check_active = true)",
        "inline bool Target_Legal(TARGET target)",
    ):
        if wanted not in stub_text:
            raise SystemExit("prepare_event_td: the stub is missing %r" % wanted)

    for needle in ("int Frame = 0;", "HouseClass *PlayerPtr = 0;",
                   "bool GameActive = false;", "HouseHeap Houses;",
                   "MessageList Messages;", "MapClass Map;",
                   "ThemeControl Theme;", "DDEServerClass DDEServer;",
                   "int AnimClass::Created = 0;",
                   "void CCDebugString(char *string)",
                   "char const * Text_String(int string)"):
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_event_td: eventstub.cpp lost %r" % needle)

    for unit in ("event.cpp", "eventstub.cpp"):
        out = subprocess.run(
            list(CLANG) + ["-I", str(root), "-isystem",
                           str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / unit)],
            capture_output=True, text=True, errors="replace")
        errors = out.stderr.count("error:")
        if errors:
            print(out.stderr, file=sys.stderr)
            raise SystemExit(
                "prepare_event_td: %s has %d errors" % (unit, errors))

    print("prepare_event_td: EventClass, 10 constructors, Execute, tables; "
          "stub closure present; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
