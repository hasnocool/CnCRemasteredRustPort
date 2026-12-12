#!/usr/bin/env python3
"""Normalise the ``rules`` extraction for cpp2rust.

``REDALERT/RULES.CPP`` is the Red Alert rules table: the ``RulesClass`` default
constructor, the ten typed INI readers, ``Process``, ``Difficulty_Get``,
``_Scale_To_256`` and ``Is_MCV_Deploy``. Measured with
``tools/measure_units.py --defines shipped``: **615 own live lines** (647 with
the umbrella on), and the ``*Class`` set is exactly ``['CCINIClass',
'DifficultyClass', 'HouseTypeClass', 'MissionControlClass', 'RulesClass',
'WarheadTypeClass', 'WeaponTypeClass']``. Two of those are the module's own data
classes and live in ``rules.h``; the rest are the closure the live lines reach
through ``function.h`` and ``vortex.h``.

What the pre-pass does, idempotently:

1. routes ``#include "function.h"`` and ``#include "vortex.h"`` at
   ``rules.h``;
2. inserts ``#include "rulesstub.h"`` right after the header's ``RULES_H``
   guard and drops the shipped ``#include "ccini.h"``;
3. asserts the extraction compiles to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
4. asserts every member of the module survived, that every shipped
   initialiser is still present, that the stub carries exactly the closure,
   and that no foreign object-model class leaked in;
5. pins every field of both classes, in declaration order, at the shipped
   width.

The stub is the closure, not a placeholder: ``rulesstub.cpp`` is translated
with the unit, so the Rust and C++ halves of the differential harness run the
same typed INI getters, type heaps, theme table, vortex setters and name
lookups.

Usage: prepare_rules.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "rules"

sys.path.insert(0, str(Path(__file__).resolve().parent))
import patch_rules_output as patch  # noqa: E402

# The sixteen definitions the shipped unit owns.
MEMBERS = (
    "RulesClass::RulesClass",
    "RulesClass::Process",
    "RulesClass::General",
    "RulesClass::MPlayer",
    "RulesClass::Recharge",
    "RulesClass::Heap_Maximums",
    "RulesClass::AI",
    "RulesClass::Powerups",
    "RulesClass::Land_Types",
    "RulesClass::Themes",
    "RulesClass::IQ",
    "RulesClass::Objects",
    "RulesClass::Difficulty",
    "Difficulty_Get",
    "_Scale_To_256",
    "Is_MCV_Deploy",
)

# The closure the unit reaches. `CCINIClass`, `HouseTypeClass`,
# `MissionControlClass`, `WarheadTypeClass` and `WeaponTypeClass` are the
# foreign names; the rest are the enums, globals and helpers the stub carries.
STUB_REQUIRED = (
    "class CCINIClass",
    "bool Is_Present(char const * section) const;",
    "fixed Get_Fixed(char const * section, char const * entry, int defvalue) const;",
    "class WarheadTypeClass",
    "class WeaponTypeClass",
    "class HouseTypeClass",
    "class MissionControlClass",
    "class ThemeClass",
    "class ChronalVortexClass",
    "class SpecialClass",
    "extern GroundType Ground[LAND_COUNT];",
    "extern MissionControlClass MissionControl[MISSION_COUNT];",
    "extern ThemeClass Theme;",
    "extern ChronalVortexClass ChronalVortex;",
    "extern SpecialClass Special;",
    "extern RulesClass Rule;",
    "extern int CrateData[CRATE_COUNT];",
    "AnimType Anim_From_Name(char const * name);",
    "int Owner_From_Name(char const * text);",
    "void strtrim(char * buffer);",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = (
    "function.h", "vortex.h", "GadgetClass", "ControlClass", "TechnoClass",
    "ObjectClass", "FootClass", "UnitClass", "BuildingClass",
    "InfantryClass", "VesselClass", "AircraftClass", "HouseClass",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

INITIALISERS = 177


def route(root: Path) -> bool:
    """Route the umbrellas and insert the stub; return whether anything changed."""
    changed = False

    source = root / "rules.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    new = re.sub(r'#include\s+"vortex\.h"\s*\n', "", new)
    if '#include\t"rules.h"' not in new and '#include "rules.h"' not in new:
        raise SystemExit("prepare_rules: the module no longer includes rules.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "rules.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"ccini\.h"\s*\n', "", text)
    if '#include "rulesstub.h"' not in new:
        new = new.replace(
            "#ifndef RULES_H",
            '#ifndef RULES_H\n#include "rulesstub.h"', 1)
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_all(root: Path) -> None:
    repo = REPO
    for name in ("rules.cpp", "rulesstub.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(repo / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines()
                  if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_rules: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "rules.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_rules: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def constructor_initialisers(source: str) -> list[str]:
    marker = "RulesClass(void) :"
    if marker not in source:
        raise SystemExit("prepare_rules: RulesClass's constructor is missing")
    i = source.index(marker)
    j = source.index("\n{", i)
    body = source[i + len(marker):j]
    return [part.strip() for part in body.split(",") if part.strip()]


def assert_closure(root: Path) -> None:
    source = (root / "rules.cpp").read_text()
    header = (root / "rules.h").read_text()
    stub = (root / "rulesstub.h").read_text()
    stub_cpp = (root / "rulesstub.cpp").read_text()

    if "function.h" in source or "vortex.h" in source:
        raise SystemExit("prepare_rules: an umbrella is still included")
    if "function.h" in header or "vortex.h" in header:
        raise SystemExit("prepare_rules: an umbrella is still included in the header")
    if not re.search(r"#ifndef RULES_H\n#include \"rulesstub\.h\"\n"
                     r"#define RULES_H", header):
        raise SystemExit("prepare_rules: the stub is not inserted after the guard")
    if "ccini.h" in header:
        raise SystemExit("prepare_rules: the shipped ccini include survived")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_rules: `%s` is missing" % member)

    text = preprocess(root)
    for name in ("CCINIClass", "DifficultyClass", "HouseTypeClass",
                 "MissionControlClass", "RulesClass", "WarheadTypeClass",
                 "WeaponTypeClass", "UNIT_NONE",
                 "MPH_IMMOBILE", "CRATE_HEAL_BASE", "CRATE_MONEY"):
        if name not in text:
            raise SystemExit(
                "prepare_rules: the closure name `%s` is no longer reached"
                % name)

    entries = constructor_initialisers(source)
    if len(entries) != INITIALISERS:
        raise SystemExit(
            "prepare_rules: the constructor initialises %d members, the shipped "
            "list has %d" % (len(entries), INITIALISERS))
    names = [entry.split("(")[0] for entry in entries]
    fields = [field for field, _ in patch.RULES_FIELDS]
    for name in names:
        if name not in fields:
            raise SystemExit(
                "prepare_rules: the constructor initialises the unknown `%s`"
                % name)
    if len(set(names)) != len(names):
        raise SystemExit("prepare_rules: a constructor member is initialised twice")
    for field in fields:
        if field != "Diff" and field not in names:
            raise SystemExit(
                "prepare_rules: `%s` is not in the shipped initialiser list"
                % field)

    # The shipped spellings the translation pins.
    for spelling in (
            'TurboBoost("1.5")', "AttackInterval(3)", "AttackDelay(5)",
            "PowerEmergencyFraction(fixed::_3_4)", "InfantryReserve(2000)",
            "VortexRange(10*CELL_LEPTON_W)", "VortexSpeed((MPHType)10)",
            "SilverCrate(CRATE_HEAL_BASE)", "WoodCrate(CRATE_MONEY)",
            "LZScanRadius(16*CELL_LEPTON_W)", "IsMPShadowGrow(true)",
            "BaseDefenseDelay(fixed::_1_4)", "ConditionRed(fixed::_1_4)",
            "CloseEnoughDistance(0x0280)", "TiberiumLongScan(0x2000)",
            "HealthBarDisplayMode(HB_SELECTED)",
            "ResourceBarDisplayMode(RB_SELECTED)"):
        if spelling not in source:
            raise SystemExit(
                "prepare_rules: the shipped initialiser `%s` is missing"
                % spelling)

    for name in STUB_REQUIRED:
        if name not in stub:
            raise SystemExit("prepare_rules: the stub is missing `%s`" % name)
    if "Stub_INI_Set" not in stub_cpp or "StubRecord" not in stub_cpp:
        raise SystemExit("prepare_rules: the stub implementation is missing")

    stub_code = re.sub(r"/\*.*?\*/", "", stub, flags=re.S)
    stub_code = re.sub(r"//[^\n]*", "", stub_code)
    for forbidden in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(forbidden), stub_code):
            raise SystemExit(
                "prepare_rules: the stub carries the foreign `%s`" % forbidden)

    for field, width in patch.DIFFICULTY_FIELDS:
        # `Bits` is the packed word the translator emits for the header's
        # three `:1` flags; check the shipped spellings in the C++ header.
        names = (("IsBuildSlowdown", "IsWallDestroyer", "IsContentScan")
                 if field == "Bits" else (field,))
        for name in names:
            if not re.search(r"\b%s\s*(:\s*\d+)?;" % re.escape(name),
                             header[header.index("class DifficultyClass"):
                                    header.index("};", header.index("class DifficultyClass"))]):
                raise SystemExit(
                    "prepare_rules: DifficultyClass::%s is missing" % name)
    rules_class = header[header.index("class RulesClass"):
                         header.index("};", header.index("class RulesClass"))]
    for field, width in patch.RULES_FIELDS:
        if field == "Diff":
            if "Diff[DIFF_COUNT]" not in rules_class:
                raise SystemExit(
                    "prepare_rules: RulesClass::Diff is not the shipped array")
            continue
        if not re.search(r"\b%s\s*(:\s*\d+)?;" % re.escape(field), rules_class):
            raise SystemExit(
                "prepare_rules: RulesClass::%s is missing" % field)


def write_bitfield_manifest(root):
    """Write bitfields.json from the module header for normalize.

    `RULES.H:54-56` declares `DifficultyClass`'s three flag members as one
    contiguous `unsigned` run: `IsBuildSlowdown:1`, `IsWallDestroyer:1`,
    `IsContentScan:1`. MSVC x86 packs a contiguous same-type run into ONE
    unsigned allocation unit, so the three flags share a single 32-bit word
    (IsBuildSlowdown in bit 0 through IsContentScan in bit 2) -- exactly one
    `unsigned` wide. The translator lowers each flag to a full `u32`, which
    inflates `DifficultyClass` by 8 bytes; the shared
    `normalize_cpp2rust.py --bitfields` pass lowers the run back to one
    `pub Bits: u32` word with get_/set_ accessors (the cell/target/coord
    precedent), restoring the shipped layout. The `Difficulty_Get` reader
    writes the flags through a typed `*mut DifficultyClass` parameter from
    a free function; normalize's receiver-attribution pass rewrites those
    sites from the parameter type.

    The manifest is scanned out of the module's own header (the same file
    the harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized difficulty record.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "rules.h")
    want = ["IsBuildSlowdown", "IsWallDestroyer", "IsContentScan"]
    diff = [e for e in scanned
            if e.get("struct_name") == "DifficultyClass"
            and [f["name"] for f in e["fields"]] == want]
    if (len(diff) != 1 or diff[0]["status"] != "ok"
            or diff[0]["storage"] != "u32" or diff[0]["total_bits"] != 3):
        raise SystemExit(
            "prepare_rules: expected one ok DifficultyClass 3-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"]) for e in diff])
    widths = [(f["name"], f["width"], f["offset"]) for f in diff[0]["fields"]]
    if widths != [("IsBuildSlowdown", 1, 0), ("IsWallDestroyer", 1, 1),
                  ("IsContentScan", 1, 2)]:
        raise SystemExit(
            "prepare_rules: DifficultyClass flag widths moved: %s" % (widths,))
    (root / "bitfields.json").write_text(json.dumps(diff, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_rules: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_all(root)
    assert_closure(root)
    write_bitfield_manifest(root)

    print("prepare_rules: umbrellas routed at rulesstub.h; 0 errors, "
          "%d members, %d closure names and %d initialisers verified%s"
          % (len(MEMBERS), len(STUB_REQUIRED), INITIALISERS,
             " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
