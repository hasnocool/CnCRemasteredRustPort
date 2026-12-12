#!/usr/bin/env python3
"""Normalise the ``logic_td`` extraction for cpp2rust.

``TIBERIANDAWN/LOGIC.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 84 own live lines, and its live
bodies are ``LogicClass::AI`` and ``LogicClass::Clear_Recently_Created_Bits``.
``Debug_Dump`` is inside ``#ifdef CHEAT_KEYS`` and contributes no own live line.

The closure is supplied by ``logicstub.h``: the reached ``ObjectClass`` surface
(the four concrete subclasses flattened onto it), ``HouseClass``'s flags and
eight scan words, the ``TeamClass``/``FactoryClass``/``MapClass`` virtual
entries, the ``TFixedIHeapClass`` ``Count``/``Ptr`` surface and the
``LayerClass`` vector's ``Count``/``operator[]``. The external calls are
declared there and defined in ``logicstub.cpp`` as recorders for the
differential harness.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``logic.h``) and drops the
   duplicate include;
2. routes ``layer.h`` at ``logicstub.h`` after ``LOGIC_H``'s guard;
3. re-spells the three MSVC enum increments ``house++`` as
   ``house = (HousesType)(house + 1)`` (the shipped tree relies on an MSVC
   extension; clang rejects it even with ``-fms-extensions``);
4. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both TUs;
5. asserts every closure member still survives preprocessing and that the stub
   carries exactly that closure -- no ``function.h`` or ``layer.h``;
6. compiles a probe that static-asserts the shipped values: ``GAME_NORMAL`` 0,
   ``HOUSE_GOOD`` 0, ``HOUSE_NEUTRAL`` 2, ``HOUSE_JP`` 3, ``HOUSE_MULTI1`` 4,
   ``HOUSE_MULTI6`` 9, ``HOUSE_COUNT`` 10, ``HOUSE_FIRST`` 0,
   ``TICKS_PER_SECOND`` 15 and ``TICKS_PER_MINUTE`` 900.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_logic_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "logic_td"

CLOSURE = (
    "LogicClass", "LayerClass", "DynamicVectorClass", "ObjectClass",
    "UnitClass", "InfantryClass", "AircraftClass", "BuildingClass",
    "HouseClass", "TeamClass", "FactoryClass", "MapClass", "ObjectTypeClass",
    "FramesPerSecond", "GameToPlay", "CrateMaker", "CrateTimer",
    "Map", "Teams", "Units", "Infantry", "Aircraft", "Buildings", "Factories",
    "IsLocked", "IsDiscoveredByPlayer", "IsInLimbo", "IsRecentlyCreated",
    "House", "Class", "NewUScan", "NewActiveUScan", "NewIScan",
    "NewActiveIScan", "NewAScan", "NewActiveAScan", "NewBScan",
    "NewActiveBScan", "Place_Random_Crate", "As_Pointer", "Expired",
    "Random_Pick", "IRandom", "GAME_NORMAL",
    "HOUSE_MULTI1", "HOUSE_NEUTRAL", "HOUSE_JP", "HOUSE_FIRST", "HOUSE_COUNT",
    "Clear_Recently_Created_Bits",
)

SOURCE_CLOSURE = (
    "LogicClass::AI(void)",
    "LogicClass::Clear_Recently_Created_Bits(void)",
    "FramesPerSecond++",
    "GameToPlay != GAME_NORMAL",
    "CrateTimer.Expired()",
    "Map.Place_Random_Crate()",
    "Random_Pick(7, 15)",
    "Teams.Count()",
    "Teams.Ptr(index)->AI()",
    "ObjectClass * obj = (*this)[index]",
    "obj->AI()",
    "Units.Count()",
    "Infantry.Count()",
    "Aircraft.Count()",
    "Buildings.Count()",
    "Map.Logic()",
    "Factories.Count()",
    "HouseClass::As_Pointer",
    "HouseClass::Recalc_Attributes",
    "obj->IsRecentlyCreated = false",
)

STUB_NAMES = (
    "class ObjectClass",
    "class UnitClass : public ObjectClass",
    "class InfantryClass : public ObjectClass",
    "class AircraftClass : public ObjectClass",
    "class BuildingClass : public ObjectClass",
    "class HouseClass",
    "class TeamClass",
    "class FactoryClass",
    "class MapClass",
    "class TCountDownTimerClass",
    "class DynamicVectorClass",
    "class LayerClass : public DynamicVectorClass<ObjectClass *>",
    "class TFixedIHeapClass",
    "extern GameType GameToPlay;",
    "extern bool CrateMaker;",
    "extern MapClass Map;",
    "extern cnc_long Frame;",
    "extern TCountDownTimerClass CrateTimer;",
    "GAME_NORMAL = 0",
    "HOUSE_GOOD = 0",
    "HOUSE_FIRST = HOUSE_GOOD",
    "TICKS_PER_SECOND 15",
    "TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)",
)

STUB_DEFINES = (
    "ObjectClass::ObjectClass",
    "void ObjectClass::AI",
    "void TeamClass::AI",
    "void FactoryClass::AI",
    "void HouseClass::AI",
    "HouseClass *HouseClass::As_Pointer",
    "int MapClass::Place_Random_Crate",
    "void MapClass::Logic",
    "int IRandom(int minval, int maxval)",
    "CNC_LogicCpp_Reset",
    "CNC_LogicCpp_House_Scan",
    "CNC_LogicCpp_Timer_Value",
)

PROBE = r"""
#include "logic.h"
static_assert((int)GAME_NORMAL == 0, "GAME_NORMAL");
static_assert((int)HOUSE_GOOD == 0, "HOUSE_GOOD");
static_assert((int)HOUSE_NEUTRAL == 2, "HOUSE_NEUTRAL");
static_assert((int)HOUSE_JP == 3, "HOUSE_JP");
static_assert((int)HOUSE_MULTI1 == 4, "HOUSE_MULTI1");
static_assert((int)HOUSE_MULTI6 == 9, "HOUSE_MULTI6");
static_assert((int)HOUSE_COUNT == 10, "HOUSE_COUNT");
static_assert((int)HOUSE_FIRST == 0, "HOUSE_FIRST");
static_assert(TICKS_PER_SECOND == 15, "TICKS_PER_SECOND");
static_assert(TICKS_PER_MINUTE == 900, "TICKS_PER_MINUTE");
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
    new = data.replace(b'#include\t"function.h"', b'#include\t"logic.h"', 1)
    new = new.replace(b'#include\t"logic.h"\n#include\t"logic.h"',
                      b'#include\t"logic.h"', 1)
    if b'#include\t"logic.h"' not in new:
        raise SystemExit(
            "prepare_logic_td: the module no longer includes logic.h")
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

    source = root / "logic.cpp"
    data = source.read_bytes()
    new = data.replace(b"house++) {",
                       b"house = (HousesType)(house + 1)) {")
    if b"house++) {" in new:
        raise SystemExit(
            "prepare_logic_td: an MSVC enum increment survived the rewrite")
    if new != data:
        source.write_bytes(new)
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
        raise SystemExit("prepare_logic_td: %s does not compile to 0 errors: %s"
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
        raise SystemExit("prepare_logic_td: the shipped constants drifted: %s"
                         % result.stderr.strip())


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "logic.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_logic_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "logic.cpp").read_text(errors="replace")
    header = (root / "logic.h").read_text(errors="replace")
    stub_h = (root / "logicstub.h").read_text(errors="replace")
    stub_cpp = (root / "logicstub.cpp").read_text(errors="replace")

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_logic_td: the umbrella is still included")
    if '"layer.h"' in header:
        raise SystemExit("prepare_logic_td: the shipped layer.h is still included")
    if "house++) {" in source:
        raise SystemExit(
            "prepare_logic_td: the MSVC enum increment is still present")

    guard = header.index("#ifndef LOGIC_H")
    stub_include = header.index('#include\t"logicstub.h"')
    define = header.index("#define LOGIC_H")
    if not (guard < define < stub_include):
        raise SystemExit(
            "prepare_logic_td: logicstub.h is not inserted after the guard")

    for member in (
            "class LogicClass : public LayerClass",
            "void AI(void);",
            "void Clear_Recently_Created_Bits(void);"):
        if member not in header:
            raise SystemExit("prepare_logic_td: `%s` is missing" % member)

    if "#ifdef CHEAT_KEYS" not in source:
        raise SystemExit(
            "prepare_logic_td: the shipped Debug_Dump guard is missing")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_logic_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_logic_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_logic_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_logic_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "layer.h", "vector.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_logic_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("GAME_NORMAL = 0", "GAME_NORMAL is not the shipped 0"),
            ("HOUSE_GOOD = 0", "HOUSE_GOOD is not the shipped 0"),
            ("HOUSE_FIRST = HOUSE_GOOD", "HOUSE_FIRST is not HOUSE_GOOD"),
            ("TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not the shipped 15"),
            ("TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)",
             "TICKS_PER_MINUTE is not seconds * 60")):
        if needle not in stub_h:
            raise SystemExit("prepare_logic_td: " + why)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_logic_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "logic.cpp")
    compile_one(root, "logicstub.cpp")
    compile_probe(root)
    assert_closure(root)

    print("prepare_logic_td: umbrella routed at logicstub.h; "
          "0 errors, 2 TUs, %d closure names verified, 10 shipped constants pinned%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
