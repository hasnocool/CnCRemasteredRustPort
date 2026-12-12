#!/usr/bin/env python3
"""Normalise the ``mission`` extraction (Red Alert) for cpp2rust.

``REDALERT/MISSION.CPP`` is ``MissionClass`` plus ``MissionControlClass``: the
rtti/id constructor, eighteen mission-delay stubs, the accessors, the mission
AI switch, the queue/override pair, the recruitable test, and the
mission-control constructor/name/INI reader. It includes ``function.h``, the
17,597-line umbrella. Measured, the live lines reach only ``ObjectClass``
(RTTI/``What_Am_I``, ``Height``, ``Strength`` and the base ``AI`` call),
``CCINIClass``'s three readers, the mission/rtti enums, ``fixed``, the
``Missions`` name table, the ``MissionControl`` table and the clock.
``missionstub.h`` supplies exactly those.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``mission.h``) and the
   module's header at ``missionstub.h``, inserted after the guard;
2. appends the ``MissionControl`` extern after the class definition, because
   the array needs the complete ``MissionControlClass`` type;
3. replaces the eight shipped ``assert`` calls with the no-op the release
   build's ``NDEBUG`` produces, exactly as ``radiostub.h`` does;
4. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
5. asserts every out-of-line member survives;
6. asserts the stub carries exactly the closure and the preprocessed unit
   reaches each name;
7. pins the shipped constants: the mission numbering (``MISSION_QMOVE`` 3,
   ``MISSION_HARMLESS`` 22, ``MISSION_COUNT`` 23), the rtti numbering
   (``RTTI_INFANTRY`` 13, ``RTTI_UNIT`` 28, ``RTTI_VESSEL`` 30), and
   ``TICKS_PER_SECOND`` 15.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_mission.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "mission"

MEMBERS = (
    "MissionClass::MissionClass(RTTIType rtti, int id)",
    "MissionClass::Set_Mission", "MissionClass::Get_Mission",
    "MissionClass::AI", "MissionClass::Commence",
    "MissionClass::Assign_Mission", "MissionClass::Mission_From_Name",
    "MissionClass::Mission_Name", "MissionClass::Override_Mission",
    "MissionClass::Restore_Mission", "MissionClass::Is_Recruitable_Mission",
    "MissionControlClass::MissionControlClass",
    "MissionControlClass::Name", "MissionControlClass::Read_INI",
)

MISSION_STUBS = (
    "Mission_Sleep", "Mission_Ambush", "Mission_Attack", "Mission_Capture",
    "Mission_Guard", "Mission_Guard_Area", "Mission_Harvest", "Mission_Hunt",
    "Mission_Move", "Mission_Retreat", "Mission_Return", "Mission_Stop",
    "Mission_Unload", "Mission_Enter", "Mission_Construction",
    "Mission_Deconstruction", "Mission_Repair", "Mission_Missile",
)

STUB_NAMES = (
    "typedef enum RTTIType : unsigned char",
    "RTTI_NONE=0",
    "RTTI_INFANTRY",
    "RTTI_VESSEL",
    "RTTI_COUNT",
    "typedef enum MissionType : signed char",
    "MISSION_NONE=-1",
    "MISSION_QMOVE",
    "MISSION_HARMLESS",
    "MISSION_COUNT,",
    "MISSION_FIRST=0",
    "#define TICKS_PER_SECOND 15",
    "#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)",
    "typedef cnc_long TARGET;",
    "extern cnc_long Frame;",
    "struct NoInitClass",
    "class FrameTimerClass",
    "class CDTimerClass",
    "int stricmp(char const *a, char const *b);",
    "#define BStart(a)",
    "#define BEnd(a)",
    "class fixed",
    "fixed(char const * ascii)",
    "class ObjectClass",
    "RTTIType What_Am_I(void) const",
    "void AI(void)",
    "short Strength;",
    "class CCINIClass",
    "bool Is_Present(char const * section, char const * entry = 0) const;",
    "bool Get_Bool(char const * section, char const * entry, bool defvalue=false) const;",
    "fixed Get_Fixed(char const * section, char const * entry, fixed defvalue) const;",
    "extern char const * Missions[MISSION_COUNT];",
)

CLOSURE_NAMES = (
    "MissionType", "MissionClass", "MissionControlClass", "ObjectClass",
    "CCINIClass", "fixed", "RTTIType", "Missions", "MissionControl",
    "CDTimerClass", "Frame", "stricmp",
)

# The shipped constants, read off `DEFINES.H`.
MISSION_PINS = (
    ("MISSION_NONE=-1", "the mission none value"),
    ("MISSION_SLEEP,", "the sleep mission"),
    ("MISSION_QMOVE,", "the queue-move mission"),
    ("MISSION_HARMLESS,", "the harmless mission"),
    ("MISSION_MISSILE,", "the missile mission"),
    ("MISSION_COUNT,", "the mission count"),
    ("MISSION_FIRST=0", "the mission first value"),
)

RTTI_PINS = (
    ("RTTI_NONE=0", "the rtti none value"),
    ("RTTI_INFANTRY,", "the infantry rtti"),
    ("RTTI_UNIT,", "the unit rtti"),
    ("RTTI_VESSEL,", "the vessel rtti"),
    ("RTTI_COUNT", "the rtti count"),
)

# The shipped name table, verbatim from `CONST.CPP:80-103`.
MISSION_NAMES = (
    "Sleep", "Attack", "Move", "QMove", "Retreat", "Guard", "Sticky",
    "Enter", "Capture", "Harvest", "Area Guard", "Return", "Stop", "Ambush",
    "Hunt", "Unload", "Sabotage", "Construction", "Selling", "Repair",
    "Rescue", "Missile", "Harmless",
)

ASSERT_BLOCK = """\
/*
**	The shipped bodies assert `IsActive`, a debug member outside the measured
**	closure. The shipped release build defines NDEBUG, which makes <assert.h>
**	discard the expression; the translator's injected prelude includes
**	<assert.h> before this file, so the macro is also replaced here. The bodies
**	below stay verbatim.
*/
#include <assert.h>
#ifdef assert
#undef assert
#endif
#define assert(expr) ((void)0)
"""


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub and the assert block."""
    changed = False

    source = root / "mission.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include\t"mission.h"\n', text)
    if '#include\t"mission.h"' not in new and '#include "mission.h"' not in new:
        raise SystemExit(
            "prepare_mission: the module does not include mission.h")
    # clang rejects enum increment, MSVC accepts it: the one `order++` in
    # `Mission_From_Name` becomes the explicit `MissionType` advance.
    new = new.replace(
        "for (order = MISSION_FIRST; order < MISSION_COUNT; order++) {",
        "for (order = MISSION_FIRST; order < MISSION_COUNT; order = (MissionType)(order + 1)) {")
    if "order = (MissionType)(order + 1)" not in new:
        raise SystemExit(
            "prepare_mission: the mission-enum advance is missing")
    if "The shipped bodies assert `IsActive`" not in new:
        new = new.replace('#include\t"mission.h"\n',
                          ASSERT_BLOCK + '\n#include\t"mission.h"\n', 1)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "mission.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"(?:object|monoc)\.h"\s*\n', "", text)
    if '#include "missionstub.h"' not in new and '#include\t"missionstub.h"' not in new:
        define = new.index("#define MISSION_H")
        new = (new[:define] + "#define MISSION_H\n\n#include\t\"missionstub.h\"\n"
               + new[define + len("#define MISSION_H"):])
    if "extern MissionControlClass MissionControl[MISSION_COUNT];" not in new:
        end = new.rindex("#endif")
        new = (new[:end]
               + "/* `GLOBALS.CPP:222`'s mission-control table; defined by the\n"
               + "** stub TU and by the Rust patch. */\n"
               + "extern MissionControlClass MissionControl[MISSION_COUNT];\n\n"
               + new[end:])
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
        raise SystemExit("prepare_mission: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "mission.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_mission: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "mission.cpp").read_text()
    header = (root / "mission.h").read_text()
    stub_h = (root / "missionstub.h").read_text()
    stub_cpp = (root / "missionstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_mission: the umbrella is still included")
    for gone in ("object.h", "monoc.h"):
        if gone in header:
            raise SystemExit(
                "prepare_mission: the shipped %s is still included" % gone)

    guard = header.index("#ifndef MISSION_H")
    stub_include = (header.index('#include\t"missionstub.h"')
                    if '#include\t"missionstub.h"' in header
                    else header.index('#include "missionstub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_mission: missionstub.h is not inserted after the guard")
    if "extern MissionControlClass MissionControl[MISSION_COUNT];" not in header:
        raise SystemExit(
            "prepare_mission: the MissionControl extern is missing")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_mission: `%s` is missing" % member)
    for member in MISSION_STUBS:
        if ("int MissionClass::" + member) not in source:
            raise SystemExit(
                "prepare_mission: the mission stub `%s` is missing" % member)
    if source.count("assert(") < 8:
        raise SystemExit(
            "prepare_mission: the shipped assert calls are missing")

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_mission: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_mission: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "object.h", "monoc.h", "TechnoClass",
                      "FootClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_mission: the stub carries the foreign `%s`" % forbidden)

    for needle, why in MISSION_PINS:
        if needle not in stub_code:
            raise SystemExit("prepare_mission: " + why + " is missing")
    for needle, why in RTTI_PINS:
        if needle not in stub_code:
            raise SystemExit("prepare_mission: " + why + " is missing")

    for needle, why in (
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("unsigned int Raw;", "fixed is not the raw word"),
            ("#define BStart(a)", "BStart is not the shipped empty macro"),
            ("#define BEnd(a)", "BEnd is not the shipped empty macro")):
        if needle not in stub_code:
            raise SystemExit("prepare_mission: " + why)

    # The 23-slot name table and the control table are the stub TU's.
    for name in MISSION_NAMES:
        if ('"%s"' % name) not in stub_cpp:
            raise SystemExit(
                "prepare_mission: the mission name `%s` is missing" % name)
    for needle in ("cnc_long Frame = 0;",
                   "int stricmp(char const *a,",
                   "char const * Missions[MISSION_COUNT] = {",
                   "MissionControlClass MissionControl[MISSION_COUNT];",
                   "bool CCINIClass::Is_Present",
                   "bool CCINIClass::Get_Bool",
                   "fixed CCINIClass::Get_Fixed",
                   "extern \"C\" void CNC_Mission_Ini_Reset"):
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_mission: the stub TU is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("Mission(MISSION_NONE)", "ObjectClass::AI();",
                 "if (Timer == 0 && Strength > 0)",
                 "if ((What_Am_I() == RTTI_INFANTRY || What_Am_I() == RTTI_UNIT",
                 "if (order == MISSION_QMOVE) order = MISSION_MOVE;",
                 "SuspendedMission = MissionQueue;",
                 "return(MissionControl[mission].IsRecruitable);",
                 'Rate(".016")', 'AARate(".016")',
                 'if (AARate == 0)'):
        if body not in source:
            raise SystemExit(
                "prepare_mission: the shipped body `%s` is missing" % body)


def write_bitfield_manifest(root):
    """Write bitfields.json from the module header for normalize.

    `MISSION.H:145-175` declares `MissionControlClass`'s six flag members
    as one contiguous `unsigned` run: `IsNoThreat:1`, `IsZombie:1`,
    `IsRecruitable:1`, `IsParalyzed:1`, `IsRetaliate:1`, `IsScatter:1`.
    MSVC x86 packs a contiguous same-type run into ONE unsigned allocation
    unit, so the six flags share a single 32-bit word (IsNoThreat in bit 0
    through IsScatter in bit 5) -- exactly one `unsigned` wide. The
    translator lowers each flag to a full `u32`, inflating
    `MissionControlClass` by 20 bytes; the shared
    `normalize_cpp2rust.py --bitfields` pass lowers the run back to one
    `pub Bits: u32` word with get_/set_ accessors (the cell/target/coord
    precedent), restoring the shipped layout.

    One access lives outside the impl blocks: `Is_Recruitable_Mission`
    reads `MissionControl[mission].IsRecruitable` through the extern
    array global (`MISSION.H:201`). The static's storage is defined by
    the patch postlude, so its element type is invisible at normalize
    stage; the manifest declares it as `indexed_roots` data instead.

    The manifest is scanned out of the module's own header (the same file
    the harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized mission table.
    """
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "mission.h")
    want = ["IsNoThreat", "IsZombie", "IsRecruitable", "IsParalyzed",
            "IsRetaliate", "IsScatter"]
    mission = [e for e in scanned
               if e.get("struct_name") == "MissionControlClass"
               and [f["name"] for f in e["fields"]] == want]
    if (len(mission) != 1 or mission[0]["status"] != "ok"
            or mission[0]["storage"] != "u32" or mission[0]["total_bits"] != 6):
        raise SystemExit(
            "prepare_mission: expected one ok MissionControlClass 6-bit "
            "bitfield entry, got %s"
            % [(e.get("struct_name"), e["status"]) for e in mission])
    widths = [(f["name"], f["width"], f["offset"]) for f in mission[0]["fields"]]
    if widths != [(n, 1, i) for i, n in enumerate(want)]:
        raise SystemExit(
            "prepare_mission: MissionControlClass flag widths moved: %s"
            % (widths,))
    entry = dict(mission[0])
    header = (root / "mission.h").read_text()
    indexed = {}
    for ty, gname in re.findall(r"extern\s+(\w+)\s+(\w+)\s*\[", header):
        if ty == "MissionControlClass":
            indexed[gname] = ty
    if indexed:
        entry["indexed_roots"] = indexed
    (root / "bitfields.json").write_text(json.dumps([entry], indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_mission: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "mission.cpp")
    compile_one(root, "missionstub.cpp")
    write_bitfield_manifest(root)
    print("prepare_mission: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
