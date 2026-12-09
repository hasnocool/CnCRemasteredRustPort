#!/usr/bin/env python3
"""Normalise the ``logic`` extraction for cpp2rust.

``REDALERT/LOGIC.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured with
``tools/measure_units.py --defines shipped REDALERT/LOGIC.CPP``: the unit is
**113 own live lines**, and the class set its own lines spell is
``['HouseClass', 'LogicClass', 'ObjectClass', 'TriggerClass']``. The live bodies
are ``LogicClass::AI``, ``LogicClass::Detach`` and
``LogicClass::Clear_Recently_Created_Bits``; ``Debug_Dump`` is inside
``#ifdef CHEAT_KEYS`` and contributes no own live line.

The closure is supplied by ``logicstub.h``: the reached ``ObjectClass`` surface
(the four ``AbstractClass`` flags flattened to plain words), ``HouseClass``'s
scan flags, ``TriggerClass::Spring``, the ``ScenarioClass`` timer/flags surface,
the ``SessionClass`` player vector, the ``MapClass`` display entries, the
``SpecialClass``/``RulesClass`` values, the ``TeamClass``/``FactoryClass``
virtual entries, ``ChronalVortexClass::AI``, the ``TFixedIHeapClass``
``Count``/``Ptr`` surface, the ``LayerClass`` vector's
``Count``/``operator[]``/``Delete``, and the enums and constants the unit
spells. The external calls are declared there and defined in ``logicstub.cpp``
as recorders for the differential harness.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``logic.h``), removes the
   ``vortex.h`` include and collapses the duplicate ``logic.h`` include;
2. routes ``layer.h`` at ``logicstub.h`` after ``LOGIC_H``'s guard;
3. re-spells the three MSVC enum increments ``house++`` as
   ``house = (HousesType)(house + 1)`` (the shipped tree relies on an MSVC
   extension; clang rejects it even with ``-fms-extensions``);
4. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both TUs;
5. asserts every closure member still survives preprocessing and that the stub
   carries exactly that closure -- no ``function.h``, ``layer.h`` or
   ``vortex.h``;
6. compiles a probe that static-asserts the shipped values: ``HOUSE_GOOD`` 8,
   ``HOUSE_BAD`` 9, ``HOUSE_NEUTRAL`` 10, ``HOUSE_JP`` 11, ``HOUSE_MULTI1`` 12,
   ``HOUSE_MULTI6`` 17, ``HOUSE_COUNT`` 20, ``HOUSE_FIRST`` 0,
   ``GAME_NORMAL`` 0, ``GAME_GLYPHX_MULTIPLAYER`` 8, ``TEVENT_GLOBAL_SET`` 27,
   ``TEVENT_GLOBAL_CLEAR`` 28, ``TEVENT_ALL_BRIDGES_DESTROYED`` 31,
   ``TEVENT_TIME`` 13, ``TEVENT_MISSION_TIMER_EXPIRED`` 14, ``VOX_TIME_1`` 85,
   ``VOX_TIME_40`` 77, ``VOC_KABOOM15`` 51, ``WARHEAD_AP`` 2, ``BENCH_AI`` 3,
   ``TICKS_PER_SECOND`` 15, ``TICKS_PER_MINUTE`` 900, ``RTTI_TRIGGER`` 26 and
   the four-byte ``TARGET``.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_logic.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "logic"

CLOSURE = (
    "LogicClass", "LayerClass", "DynamicVectorClass", "ObjectClass",
    "ObjectTypeClass", "HouseClass", "TriggerClass", "ScenarioClass",
    "SpecialClass", "RulesClass", "SessionClass", "MapClass", "TeamClass",
    "FactoryClass", "ChronalVortexClass", "NodeNameType", "CDTimerClass",
    "FrameTimerClass", "TEventType", "VoxType", "VocType", "WarheadType",
    "RTTIType", "GameType", "HousesType",
    "Scen", "Special", "Rule", "Session", "Map", "Teams", "Factories",
    "LogicTriggers", "LogicTriggerID", "TimeQuake", "ChronalVortex",
    "PlayerPtr", "Frame", "FramesPerSecond",
    "Do_Fade_AI", "IsGlobalChanged", "IsBridgeChanged", "MissionTimer",
    "ShroudTimer", "Is_Active", "Stop", "Spring", "FlasherTimer",
    "Flag_To_Redraw", "Encroach_Shadow", "Logic", "IsShadowGrow",
    "ShroudRate", "QuakeDamagePercent", "Type", "Players", "ID", "IsHuman",
    "IsActive", "As_Pointer", "Recalc_Attributes", "AI", "Class_Of",
    "MaxStrength", "Take_Damage", "Strength", "IsInLimbo",
    "IsRecentlyCreated", "Count", "Ptr", "Delete", "operator[]", "Speak",
    "Sound_Effect", "Shake_The_Screen", "Is_Target_Trigger", "As_Trigger",
    "Build_Target", "GAME_GLYPHX_MULTIPLAYER", "TEVENT_GLOBAL_SET",
    "TEVENT_GLOBAL_CLEAR",
    "TEVENT_ALL_BRIDGES_DESTROYED", "TEVENT_TIME",
    "TEVENT_MISSION_TIMER_EXPIRED", "VOX_NONE", "VOX_TIME_1", "VOX_TIME_40",
    "VOC_KABOOM15", "WARHEAD_AP", "HOUSE_GOOD", "HOUSE_COUNT", "HOUSE_FIRST",
    "HOUSE_MULTI1", "HOUSE_NEUTRAL", "HOUSE_JP",
)

SOURCE_CLOSURE = (
    "void LogicClass::AI(void)",
    "void LogicClass::Detach(TARGET target, bool )",
    "void LogicClass::Clear_Recently_Created_Bits(void)",
    "FramesPerSecond++",
    "Scen.Do_Fade_AI()",
    "LogicTriggerID < LogicTriggers.Count()",
    "TriggerClass * trig = LogicTriggers[LogicTriggerID]",
    "trig->Spring(TEVENT_GLOBAL_SET)",
    "Scen.MissionTimer.Is_Active()",
    "Scen.MissionTimer == 0",
    "Scen.MissionTimer.Stop()",
    "Map.Flag_To_Redraw(true)",
    "Special.IsShadowGrow && Rule.ShroudRate != 0",
    "Session.Type != GAME_GLYPHX_MULTIPLAYER",
    "HouseClass::As_Pointer(Session.Players[i]->Player.ID)",
    "Map.Encroach_Shadow(player_ptr)",
    "Teams.Ptr(index)->AI()",
    "Sound_Effect(VOC_KABOOM15)",
    "Shake_The_Screen(8)",
    "ChronalVortex.AI()",
    "ObjectClass * obj = (*this)[index]",
    "obj->Class_Of().MaxStrength * Rule.QuakeDamagePercent",
    "obj->Take_Damage(damage, 0, WARHEAD_AP, 0, true)",
    "HouseClass::Recalc_Attributes()",
    "Map.Logic()",
    "Factories.Ptr(index)->AI()",
    "Is_Target_Trigger(target)",
    "As_Trigger(target) == LogicTriggers[index]",
    "LogicTriggers.Delete(index)",
    "obj->IsRecentlyCreated = false",
)

STUB_NAMES = (
    "class ObjectClass",
    "class HouseClass",
    "class TriggerClass",
    "class ScenarioClass",
    "class SpecialClass",
    "class RulesClass",
    "class SessionClass",
    "class MapClass",
    "class TeamClass",
    "class FactoryClass",
    "class ChronalVortexClass",
    "class NodeNameType",
    "class CDTimerClass",
    "class FrameTimerClass",
    "class DynamicVectorClass",
    "class LayerClass : public DynamicVectorClass<ObjectClass *>",
    "class TFixedIHeapClass",
    "typedef enum TEventType",
    "typedef enum VoxType",
    "typedef enum VocType",
    "typedef enum WarheadType",
    "typedef enum HousesType",
    "typedef enum GameEnum",
    "typedef enum RTTIType",
    "extern ScenarioClass Scen;",
    "extern SpecialClass Special;",
    "extern RulesClass Rule;",
    "extern DynamicVectorClass<TriggerClass *> LogicTriggers;",
    "extern bool TimeQuake;",
    "extern ChronalVortexClass ChronalVortex;",
    "extern HouseClass * PlayerPtr;",
    "extern SessionClass Session;",
    "extern MapClass Map;",
    "extern TFixedIHeapClass<TeamClass> Teams;",
    "extern TFixedIHeapClass<FactoryClass> Factories;",
    "extern cnc_long Frame;",
    "HOUSE_GOOD,",
    "HOUSE_BAD,",
    "HOUSE_NEUTRAL,",
    "HOUSE_JP,",
    "HOUSE_MULTI1,",
    "HOUSE_MULTI6,",
    "HOUSE_COUNT,",
    "HOUSE_FIRST=0",
    "GAME_NORMAL,",
    "GAME_GLYPHX_MULTIPLAYER",
    "TICKS_PER_SECOND 15",
    "TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)",
)

STUB_DEFINES = (
    "ObjectClass::ObjectClass",
    "void ObjectClass::AI",
    "int ObjectClass::Take_Damage",
    "bool TriggerClass::Spring",
    "void TeamClass::AI",
    "void FactoryClass::AI",
    "void HouseClass::AI",
    "HouseClass * HouseClass::As_Pointer",
    "void HouseClass::Recalc_Attributes",
    "void ScenarioClass::Do_Fade_AI",
    "void MapClass::Flag_To_Redraw",
    "void MapClass::Encroach_Shadow",
    "void MapClass::Logic",
    "void ChronalVortexClass::AI",
    "int Sound_Effect",
    "void Speak",
    "void Shake_The_Screen",
    "TriggerClass * As_Trigger",
    "CNC_LogicCpp_Reset",
    "CNC_LogicCpp_Record",
    "CNC_LogicCpp_Add_Object",
)

PROBE = r"""
#include "logic.h"
static_assert((int)HOUSE_GOOD == 8, "HOUSE_GOOD");
static_assert((int)HOUSE_BAD == 9, "HOUSE_BAD");
static_assert((int)HOUSE_NEUTRAL == 10, "HOUSE_NEUTRAL");
static_assert((int)HOUSE_JP == 11, "HOUSE_JP");
static_assert((int)HOUSE_MULTI1 == 12, "HOUSE_MULTI1");
static_assert((int)HOUSE_MULTI6 == 17, "HOUSE_MULTI6");
static_assert((int)HOUSE_COUNT == 20, "HOUSE_COUNT");
static_assert((int)HOUSE_FIRST == 0, "HOUSE_FIRST");
static_assert((int)GAME_NORMAL == 0, "GAME_NORMAL");
static_assert((int)GAME_GLYPHX_MULTIPLAYER == 8, "GAME_GLYPHX_MULTIPLAYER");
static_assert((int)TEVENT_TIME == 13, "TEVENT_TIME");
static_assert((int)TEVENT_MISSION_TIMER_EXPIRED == 14, "TEVENT_MISSION_TIMER_EXPIRED");
static_assert((int)TEVENT_ANY == 8, "TEVENT_ANY");
static_assert((int)TEVENT_GLOBAL_SET == 27, "TEVENT_GLOBAL_SET");
static_assert((int)TEVENT_GLOBAL_CLEAR == 28, "TEVENT_GLOBAL_CLEAR");
static_assert((int)TEVENT_ALL_BRIDGES_DESTROYED == 31, "TEVENT_ALL_BRIDGES_DESTROYED");
static_assert((int)VOX_NONE == -1, "VOX_NONE");
static_assert((int)VOX_TIME_1 == 85, "VOX_TIME_1");
static_assert((int)VOX_TIME_2 == 84, "VOX_TIME_2");
static_assert((int)VOX_TIME_3 == 83, "VOX_TIME_3");
static_assert((int)VOX_TIME_4 == 82, "VOX_TIME_4");
static_assert((int)VOX_TIME_5 == 81, "VOX_TIME_5");
static_assert((int)VOX_TIME_10 == 80, "VOX_TIME_10");
static_assert((int)VOX_TIME_20 == 79, "VOX_TIME_20");
static_assert((int)VOX_TIME_30 == 78, "VOX_TIME_30");
static_assert((int)VOX_TIME_40 == 77, "VOX_TIME_40");
static_assert((int)VOC_KABOOM15 == 51, "VOC_KABOOM15");
static_assert((int)WARHEAD_AP == 2, "WARHEAD_AP");
static_assert((int)BENCH_AI == 3, "BENCH_AI");
static_assert((int)RTTI_TRIGGER == 26, "RTTI_TRIGGER");
static_assert(TICKS_PER_SECOND == 15, "TICKS_PER_SECOND");
static_assert(TICKS_PER_MINUTE == 900, "TICKS_PER_MINUTE");
static_assert(sizeof(TARGET) == 4, "TARGET is the Win32 four bytes");
static_assert(sizeof(CELL) == 2, "CELL is the Win32 two bytes");
static_assert(TARGET_MANTISSA == 24, "TARGET_MANTISSA");
int main() { return(0); }
"""


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and the base header; return whether anything changed."""
    changed = False

    source = root / "logic.cpp"
    data = source.read_bytes()
    new = re.sub(rb'#include\s+"function\.h"[^\n]*\n',
                 b'#include\t"logic.h"\n', data, count=1)
    new = re.sub(rb'#include\s+"vortex\.h"[^\n]*\n', b'', new)
    seen = False
    lines = []
    for line in new.splitlines(keepends=True):
        if re.match(rb'#include\s+"logic\.h"', line):
            if seen:
                continue
            seen = True
        lines.append(line)
    new = b''.join(lines)
    new = new.replace(b"house++", b"house = (HousesType)(house + 1)")
    if b'#include\t"logic.h"' not in new:
        raise SystemExit(
            "prepare_logic: the module no longer includes logic.h")
    if new != data:
        source.write_bytes(new)
        changed = True

    header = root / "logic.h"
    data = header.read_bytes()
    new = data.replace(b'#include\t"layer.h"', b'#include\t"logicstub.h"', 1)
    if b'"logicstub.h"' not in new:
        if b"#define LOGIC_H\n" in new:
            new = new.replace(b"#define LOGIC_H\n",
                              b'#define LOGIC_H\n#include\t"logicstub.h"\n', 1)
        else:
            new = new.replace(b"#define LOGIC_H\r\n",
                              b'#define LOGIC_H\r\n#include\t"logicstub.h"\r\n', 1)
    if new != data:
        header.write_bytes(new)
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
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_logic: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def compile_probe(root: Path) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.TemporaryDirectory() as directory:
        probe = Path(directory) / "probe.cpp"
        probe.write_text(PROBE)
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-fsyntax-only", str(probe)],
            capture_output=True, text=True, errors="replace", timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_logic: the shipped constants drifted: %s"
                         % result.stderr.strip())


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "logic.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_logic: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "logic.cpp").read_text(errors="replace")
    header = (root / "logic.h").read_text(errors="replace")
    stub_h = (root / "logicstub.h").read_text(errors="replace")
    stub_cpp = (root / "logicstub.cpp").read_text(errors="replace")

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_logic: the umbrella is still included")
    if "vortex.h" in source or "vortex.h" in header:
        raise SystemExit("prepare_logic: the shipped vortex.h is still included")
    if '"layer.h"' in header:
        raise SystemExit("prepare_logic: the shipped layer.h is still included")
    if "house++" in source:
        raise SystemExit(
            "prepare_logic: the MSVC enum increment is still present")
    if source.count('#include\t"logic.h"') != 1:
        raise SystemExit(
            "prepare_logic: logic.cpp does not include logic.h exactly once")

    guard = header.index("#ifndef LOGIC_H")
    stub_include = header.index('#include\t"logicstub.h"')
    define = header.index("#define LOGIC_H")
    if not (guard < define < stub_include):
        raise SystemExit(
            "prepare_logic: logicstub.h is not inserted after the guard")

    for member in (
            "class LogicClass : public LayerClass",
            "void AI(void);",
            "void Detach(TARGET target, bool all=true);",
            "void Clear_Recently_Created_Bits(void);"):
        if member not in header:
            raise SystemExit("prepare_logic: `%s` is missing" % member)

    if "#ifdef CHEAT_KEYS" not in source:
        raise SystemExit(
            "prepare_logic: the shipped Debug_Dump guard is missing")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_logic: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_logic: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_logic: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_logic: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "layer.h", "vector.h", "vortex.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_logic: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("HOUSE_GOOD,", "HOUSE_GOOD is not the shipped enumerator"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is not the shipped enumerator"),
            ("HOUSE_FIRST=0", "HOUSE_FIRST is not 0"),
            ("GAME_NORMAL,", "GAME_NORMAL is not the shipped enumerator"),
            ("GAME_GLYPHX_MULTIPLAYER", "the multiplayer game type is missing"),
            ("TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not the shipped 15"),
            ("TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)",
             "TICKS_PER_MINUTE is not seconds * 60")):
        if needle not in stub_h:
            raise SystemExit("prepare_logic: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_logic: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "logic.cpp")
    compile_one(root, "logicstub.cpp")
    compile_probe(root)
    assert_closure(root)

    print("prepare_logic: umbrella routed at logicstub.h; "
          "0 errors, 2 TUs, %d closure names verified, 30 shipped constants pinned%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
