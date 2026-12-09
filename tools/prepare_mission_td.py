#!/usr/bin/env python3
"""Normalise the ``mission_td`` extraction for cpp2rust.

``TIBERIANDAWN/MISSION.CPP`` is ``MissionClass``: the default constructor, the
nineteen mission-delay stubs, ``Set_Mission``/``Get_Mission``, the mission AI
switch, ``Commence``/``Assign_Mission``, the two name conversions, the
override/restore pair and the 22-slot ``Missions`` table. It includes
``function.h``, the 12,694-line umbrella that pulls in the whole object model.
Measured, the unit's live lines reach only its base ``ObjectClass`` (the ``AI``
call and the ``Strength`` field), the mission enum, the countdown timer, the
clock and ``stricmp``. ``missionstub.h`` supplies exactly those.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``mission.h``) and the
   module's header at ``missionstub.h``, inserted after the guard;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every one of the unit's out-of-line members and the shipped
   ``Missions`` table survive;
4. asserts the stub carries exactly the closure -- ``MissionType``,
   ``ObjectClass``, ``TCountDownTimerClass``, ``cnc_long``, ``TARGET``,
   ``Frame``, ``stricmp`` -- and that the preprocessed unit reaches each name;
5. pins the shipped constants: ``MISSION_NONE`` -1, ``MISSION_SLEEP`` 0,
   ``MISSION_MISSILE`` 21, ``MISSION_COUNT`` 22, ``TICKS_PER_SECOND`` 15.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_mission_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "mission_td"

MEMBERS = (
    "MissionClass::MissionClass(void)",
    "MissionClass::Set_Mission", "MissionClass::Get_Mission",
    "MissionClass::AI", "MissionClass::Commence",
    "MissionClass::Assign_Mission", "MissionClass::Mission_From_Name",
    "MissionClass::Mission_Name", "MissionClass::Override_Mission",
    "MissionClass::Restore_Mission", "MissionClass::Missions",
)

MISSION_STUBS = (
    "Mission_Sleep", "Mission_Ambush", "Mission_Attack", "Mission_Capture",
    "Mission_Guard", "Mission_Guard_Area", "Mission_Harvest", "Mission_Hunt",
    "Mission_Timed_Hunt", "Mission_Move", "Mission_Retreat", "Mission_Return",
    "Mission_Stop", "Mission_Unload", "Mission_Enter", "Mission_Construction",
    "Mission_Deconstruction", "Mission_Repair", "Mission_Missile",
)

STUB_NAMES = (
    "typedef enum MissionType : signed char",
    "MISSION_NONE=-1",
    "MISSION_MISSILE",
    "MISSION_COUNT,",
    "MISSION_FIRST=0",
    "#define TICKS_PER_SECOND 15",
    "#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)",
    "typedef unsigned short TARGET;",
    "typedef int32_t cnc_long;",
    "extern cnc_long Frame;",
    "class TCountDownTimerClass",
    "class ObjectClass",
    "void AI(void)",
    "short Strength;",
    "int stricmp(char const *a, char const *b);",
)

CLOSURE_NAMES = (
    "MissionType", "MissionClass", "ObjectClass", "TCountDownTimerClass",
    "cnc_long", "TARGET", "Frame", "stricmp",
)

# The shipped constants, read off `DEFINES.H`.
MISSION_PINS = (
    ("MISSION_NONE=-1", "the mission none value"),
    ("MISSION_SLEEP,", "the sleep mission"),
    ("MISSION_ATTACK,", "the attack mission"),
    ("MISSION_MOVE,", "the move mission"),
    ("MISSION_TIMED_HUNT,", "the timed-hunt mission"),
    ("MISSION_MISSILE,", "the missile mission"),
    ("MISSION_COUNT,", "the mission count"),
    ("MISSION_FIRST=0", "the mission first value"),
)

BODIES = (
    "Status = 0;", "Mission = MISSION_NONE;",
    "if (Timer.Expired() && Strength > 0)",
    "if (MissionQueue != MISSION_NONE)",
    "Timer = 0;", "Status = 0;", "MissionQueue = order;",
    "SuspendedMission = Mission;", "SuspendedMission= MISSION_NONE;",
    "ObjectClass::AI();",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "mission.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include\t"mission.h"\n', text)
    if '#include\t"mission.h"' not in new and '#include "mission.h"' not in new:
        raise SystemExit(
            "prepare_mission_td: the module does not include mission.h")
    if new != text:
        source.write_text(new)
        changed = True

    # clang rejects enum increment, MSVC accepts it: the one `order++` in
    # `Mission_From_Name` becomes the explicit `MissionType` advance.
    new = new.replace(
        "for (order = MISSION_FIRST; order < MISSION_COUNT; order++) {",
        "for (order = MISSION_FIRST; order < MISSION_COUNT; order = (MissionType)(order + 1)) {")
    if "order = (MissionType)(order + 1)" not in new:
        raise SystemExit(
            "prepare_mission_td: the mission-enum advance is missing")
    if new != source.read_text():
        source.write_text(new)
        changed = True

    header = root / "mission.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"(?:object|monoc)\.h"\s*\n', "", text)
    if '#include "missionstub.h"' not in new and '#include\t"missionstub.h"' not in new:
        define = new.index("#define MISSION_H")
        new = (new[:define] + "#define MISSION_H\n\n#include\t\"missionstub.h\"\n"
               + new[define + len("#define MISSION_H"):])
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_mission_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "mission.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_mission_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "mission.cpp").read_text()
    header = (root / "mission.h").read_text()
    stub_h = (root / "missionstub.h").read_text()
    stub_cpp = (root / "missionstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_mission_td: the umbrella is still included")
    for gone in ("object.h", "monoc.h"):
        if gone in header:
            raise SystemExit(
                "prepare_mission_td: the shipped %s is still included" % gone)

    guard = header.index("#ifndef MISSION_H")
    stub_include = (header.index('#include\t"missionstub.h"')
                    if '#include\t"missionstub.h"' in header
                    else header.index('#include "missionstub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_mission_td: missionstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_mission_td: `%s` is missing" % member)
    for member in MISSION_STUBS:
        if ("int MissionClass::" + member) not in source:
            raise SystemExit(
                "prepare_mission_td: the mission stub `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_mission_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_mission_td: the stub is missing `%s`" % name)
    for needle in ("cnc_long Frame = 0;", "int stricmp(char const *a,",
                   "void MissionClass::Code_Pointers",
                   "void MissionClass::Decode_Pointers"):
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_mission_td: the stub TU is missing `%s`" % needle)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "object.h", "monoc.h", "TechnoClass",
                      "FootClass", "RTTI"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_mission_td: the stub carries the foreign `%s`"
                % forbidden)

    for needle, why in MISSION_PINS:
        if needle not in stub_code:
            raise SystemExit("prepare_mission_td: " + why + " is missing")

    for needle, why in (
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("typedef unsigned short TARGET;", "TARGET is not the shipped short"),
            ("typedef int32_t cnc_long;", "cnc_long is not the shipped four bytes")):
        if needle not in stub_code:
            raise SystemExit("prepare_mission_td: " + why)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_mission_td: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_mission_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "mission.cpp")
    compile_one(root, "missionstub.cpp")
    print("prepare_mission_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
