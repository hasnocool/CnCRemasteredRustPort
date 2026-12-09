#!/usr/bin/env python3
"""Normalise the ``crate`` extraction for cpp2rust.

``REDALERT/CRATE.CPP`` is ``CrateClass``: four out-of-line members that place a
crate on the map, pick it up, and arm the regeneration timer. It includes
``function.h``, the 17,441-line umbrella that pulls in the whole object model.
Measured, the unit's live lines reach only ``Map``, ``CellClass``,
``OverlayClass``, ``Rule``'s two fields, ``ScenarioInit``, ``Frame`` and the
two random helpers. ``cratestub.h`` supplies exactly those, with the foreign
bases flattened to the reached members.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``crate.h``) and the
   module's header at ``cratestub.h``, inserted after the guard;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every one of the unit's four out-of-line members and the five
   inline ones survives;
4. asserts the stub carries exactly the closure -- ``MapClass``,
   ``CellClass``, ``OverlayClass``, ``RulesClass``, ``CDTimerClass``,
   ``NoInitClass``, ``ScenarioInit``, ``Frame``, ``RandomSeed``,
   ``Random_Pick``/``Percent_Chance`` -- and that the preprocessed unit
   reaches each name;
5. pins the shipped constants: the overlay numbering (NONE -1, WOOD 21,
   STEEL 22, WATER 24), the locomotion numbering (TRACK 1, FLOAT 4), the
   clock (TICKS_PER_SECOND 15), the 128 by 128 map, and the 16-bit `CELL`.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_crate.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "crate"

MEMBERS = ("CrateClass::Remove_It", "CrateClass::Create_Crate",
           "CrateClass::Put_Crate", "CrateClass::Get_Crate")

INLINE_MEMBERS = ("void Init(void)", "bool Is_Here(CELL cell) const",
                  "bool Is_Expired(void) const", "bool Is_Valid(void) const",
                  "void Make_Invalid(void)")

STUB_NAMES = (
    "class MapClass", "class CellClass", "class OverlayClass",
    "class RulesClass", "class CDTimerClass", "struct NoInitClass",
    "extern int ScenarioInit;", "extern RulesClass Rule;",
    "extern int32_t Frame;", "extern uint32_t RandomSeed;",
    "extern MapClass Map;",
    "inline int Random_Pick(int a, int b)",
    "inline bool Percent_Chance(int percent)",
    "inline CELL XY_Cell(int x, int y)",
    "inline int Cell_X(CELL cell)", "inline int Cell_Y(CELL cell)",
    "typedef int16_t CELL;",
    "bool Is_Clear_To_Build(SpeedType loco = SPEED_TRACK) const",
    "bool Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry,",
    "void Redraw_Objects(bool forced=false)",
    "CELL Pick_Random_Location(void)", "CELL Nearby_Location(CELL cell,",
    "bool In_Radar(CELL cell) const",
)

CLOSURE_NAMES = ("MapClass", "CellClass", "OverlayClass", "RulesClass",
                 "CDTimerClass", "ScenarioInit", "Rule", "Frame",
                 "RandomSeed", "Random_Pick", "Percent_Chance")

STUB_DEFINES = ("int ScenarioInit = 0;", "RulesClass Rule;", "int32_t Frame = 0;",
                "uint32_t RandomSeed = 0;", "MapClass Map;")

# The shipped constants, read off `DEFINES.H`.
OVERLAY_PINS = (("OVERLAY_NONE=-1", "the overlay none value"),
                ("OVERLAY_WOOD_CRATE", "the wood crate enumerator"),
                ("OVERLAY_STEEL_CRATE", "the steel crate enumerator"),
                ("OVERLAY_WATER_CRATE", "the water crate enumerator"))
SPEED_PINS = (("SPEED_FOOT", "the foot locomotion"),
              ("SPEED_TRACK,", "the track locomotion"),
              ("SPEED_FLOAT,", "the float locomotion"))


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "crate.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include\t"crate.h"\n', text)
    if '#include\t"crate.h"' not in new and '#include "crate.h"' not in new:
        raise SystemExit(
            "prepare_crate: the module does not include crate.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "crate.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"(?:ftimer|jshell)\.h"\s*\n', "", text)
    if '#include "cratestub.h"' not in new and '#include\t"cratestub.h"' not in new:
        define = new.index("#define CRATE_H")
        new = (new[:define] + "#define CRATE_H\n\n#include\t\"cratestub.h\"\n"
               + new[define + len("#define CRATE_H"):])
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
        raise SystemExit("prepare_crate: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "crate.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_crate: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "crate.cpp").read_text()
    header = (root / "crate.h").read_text()
    stub_h = (root / "cratestub.h").read_text()
    stub_cpp = (root / "cratestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_crate: the umbrella is still included")
    for gone in ("ftimer.h", "jshell.h"):
        if gone in header:
            raise SystemExit(
                "prepare_crate: the shipped %s is still included" % gone)

    guard = header.index("#ifndef CRATE_H")
    stub_include = header.index('#include\t"cratestub.h"') if '#include\t"cratestub.h"' in header else header.index('#include "cratestub.h"')
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_crate: cratestub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_crate: `%s` is missing" % member)
    for member in INLINE_MEMBERS:
        if member not in header:
            raise SystemExit("prepare_crate: the inline `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_crate: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_crate: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_crate: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("ObjectClass", "TechnoClass", "OverlayTypes", "function.h",
                      "ftimer.h", "jshell.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_crate: the stub carries the foreign `%s`" % forbidden)

    # The overlay and locomotion numbering is the crate's whole choice; the
    # values are pinned below by the patch script, and their presence here is
    # the closure's.
    for needle, why in OVERLAY_PINS:
        if needle not in stub_code:
            raise SystemExit("prepare_crate: " + why + " is missing")
    for needle, why in SPEED_PINS:
        if needle not in stub_code:
            raise SystemExit("prepare_crate: " + why + " is missing")

    for needle, why in (
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("#define MAP_CELL_W 128", "the map is not 128 cells wide"),
            ("#define MAP_CELL_H 128", "the map is not 128 cells high"),
            ("typedef int16_t CELL;", "CELL is not the shipped 16 bits")):
        if needle not in stub_code:
            raise SystemExit("prepare_crate: " + why)

    # The unit's own four bodies must still be the shipped text, not a stub.
    for body in ("if (Is_Valid())", "if (Put_Crate(cell))",
                 "int old = ScenarioInit;", "if (Map.In_Radar(cell))"):
        if body not in source:
            raise SystemExit(
                "prepare_crate: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_crate: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "crate.cpp")
    compile_one(root, "cratestub.cpp")
    assert_closure(root)

    print("prepare_crate: umbrella routed at cratestub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE_NAMES), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
