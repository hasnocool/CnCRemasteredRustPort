#!/usr/bin/env python3
"""Normalise the ``rules_td`` extraction for cpp2rust.

``TIBERIANDAWN/RULES.CPP`` is the Tiberian Dawn rules table: two default
constructors and no other code. It includes ``function.h``, the umbrella that
pulls in the whole object model.

Measured: 52 own live lines, and the class set is exactly
``['DifficultyClass', 'RulesClass']`` -- the module's own two data classes.
There is no foreign object-model class, no virtual call, no drawing and no
table accessor: the only "table" is ``RulesClass::Diff``, an array member the
constructors initialise. The one umbrella name the live code needs is
``DIFF_COUNT`` (``DEFINES.H:222-231``, three difficulty levels), supplied by
``rulesstub.h``.

What the pre-pass does, idempotently:

1. routes ``#include "function.h"`` at ``rules.h``;
2. inserts ``#include "rulesstub.h"`` right after the header's ``RULES_H``
   guard;
3. asserts the extraction compiles to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
4. asserts every member of the module survived, that the stub carries exactly
   ``DiffType``/``DIFF_COUNT``, and that no umbrella name leaked in;
5. pins every shipped constructor initialiser, failing with the member's name.
   ``TeslaRatio``/``TeslaLimit`` are deliberately absent from the shipped
   ``RulesClass`` initialiser list; the shipped ``Rule`` is a global
   (``GLOBALS.CPP:316``), so static zero-initialisation precedes the
   constructor and the translation's zeroing is the observable value.

Usage: prepare_rules_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "rules_td"

# The two definitions the shipped unit owns.
MEMBERS = ("DifficultyClass::DifficultyClass", "RulesClass::RulesClass")

# The closure the measurement names, and the shipped header each name comes
# from. `DIFF_COUNT` survives preprocessing through the stub.
CLOSURE = (
    "DifficultyClass", "RulesClass", "DIFF_COUNT",
    "FirepowerBias", "GroundspeedBias", "AirspeedBias", "ArmorBias", "ROFBias",
    "CostBias", "BuildSpeedBias", "RepairDelay", "BuildDelay",
    "IsBuildSlowdown", "IsWallDestroyer", "IsContentScan",
    "BaseSizeAdd", "PowerSurplus", "AttackInterval", "AttackDelay",
    "PowerEmergencyFraction", "HelipadRatio", "HelipadLimit", "TeslaRatio",
    "TeslaLimit", "AARatio", "AALimit", "DefenseRatio", "DefenseLimit",
    "WarRatio", "WarLimit", "BarracksRatio", "BarracksLimit", "RefineryLimit",
    "RefineryRatio", "AirstripRatio", "AirstripLimit", "MaxIQ",
    "IQSuperWeapons", "IQProduction", "IQGuardArea", "IQRepairSell", "IQCrush",
    "IQScatter", "IQContentScan", "IQAircraft", "IQHarvester", "IQSellBack",
    "InfantryReserve", "InfantryBaseMult", "IsComputerParanoid",
    "AllowSuperWeapons", "Diff",
)

# The shipped initialiser lists, verbatim (`RULES.CPP:52-66`, `:104-141`).
INITIALISERS = (
    "FirepowerBias(1)", "GroundspeedBias(1)", "AirspeedBias(1)",
    "ArmorBias(1)", "ROFBias(1)", "CostBias(1)", "BuildSpeedBias(1)",
    "RepairDelay(0.02f)", "BuildDelay(0.03f)", "IsBuildSlowdown(false)",
    "IsWallDestroyer(true)", "IsContentScan(false)",
    "AttackInterval(3)", "BaseSizeAdd(3)", "PowerSurplus(50)",
    "AttackDelay(5)", "PowerEmergencyFraction(0x00C0)",
    "HelipadRatio(0x1E)", "HelipadLimit(5)", "AARatio(0x0024)",
    "AALimit(10)", "DefenseRatio(0x0066)", "DefenseLimit(40)",
    "WarRatio(0x0019)", "WarLimit(2)", "BarracksRatio(0x0028)",
    "BarracksLimit(2)", "RefineryLimit(4)", "RefineryRatio(0x0028)",
    "AirstripRatio(0x001E)", "AirstripLimit(5)", "MaxIQ(5)",
    "IQSuperWeapons(4)", "IQProduction(5)", "IQGuardArea(4)",
    "IQRepairSell(1)", "IQCrush(2)", "IQScatter(3)", "IQContentScan(4)",
    "IQAircraft(4)", "IQHarvester(2)", "IQSellBack(2)", "InfantryReserve(3000)",
    "InfantryBaseMult(1)", "IsComputerParanoid(true)",
    "AllowSuperWeapons(true)",
)

# The shipped header's fields, in declaration order, with the shipped width.
FIELDS = (
    ("FirepowerBias", "float"), ("GroundspeedBias", "float"),
    ("AirspeedBias", "float"), ("ArmorBias", "float"), ("ROFBias", "float"),
    ("CostBias", "float"), ("BuildSpeedBias", "float"),
    ("RepairDelay", "float"), ("BuildDelay", "float"),
    ("IsBuildSlowdown", "unsigned:1"), ("IsWallDestroyer", "unsigned:1"),
    ("IsContentScan", "unsigned:1"),
    ("BaseSizeAdd", "int"), ("PowerSurplus", "int"),
    ("AttackInterval", "int"), ("AttackDelay", "int"),
    ("PowerEmergencyFraction", "unsigned short"), ("HelipadRatio", "unsigned short"),
    ("HelipadLimit", "int"), ("TeslaRatio", "unsigned short"),
    ("TeslaLimit", "int"), ("AARatio", "unsigned short"), ("AALimit", "int"),
    ("DefenseRatio", "unsigned short"), ("DefenseLimit", "int"),
    ("WarRatio", "unsigned short"), ("WarLimit", "int"),
    ("BarracksRatio", "unsigned short"), ("BarracksLimit", "int"),
    ("RefineryLimit", "int"), ("RefineryRatio", "unsigned short"),
    ("AirstripRatio", "unsigned short"), ("AirstripLimit", "int"),
    ("MaxIQ", "int"), ("IQSuperWeapons", "int"), ("IQProduction", "int"),
    ("IQGuardArea", "int"), ("IQRepairSell", "int"), ("IQCrush", "int"),
    ("IQScatter", "int"), ("IQContentScan", "int"), ("IQAircraft", "int"),
    ("IQHarvester", "int"), ("IQSellBack", "int"), ("InfantryReserve", "int"),
    ("InfantryBaseMult", "int"), ("IsComputerParanoid", "bool"),
    ("AllowSuperWeapons", "bool"), ("Diff", "DifficultyClass[DIFF_COUNT]"),
)

STUB_NAMES = (
    "typedef enum DiffType : unsigned char {",
    "DIFF_EASY", "DIFF_NORMAL", "DIFF_HARD", "DIFF_COUNT", "DIFF_FIRST = 0",
)

UMBRELLA_NAMES = (
    "function.h", "GadgetClass", "ControlClass", "ObjectClass", "HouseClass",
    "WeaponTypeClass", "WarheadTypeClass", "MissionControlClass",
    "CCINIClass", "NoInitClass", "char *", "void",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "rules.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"rules.h"' not in new and '#include "rules.h"' not in new:
        raise SystemExit(
            "prepare_rules_td: the module no longer includes rules.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "rules.h"
    text = header.read_text()
    if '#include "rulesstub.h"' not in text:
        text = text.replace(
            "#ifndef RULES_H",
            '#ifndef RULES_H\n#include "rulesstub.h"', 1)
        header.write_text(text)
        changed = True

    return changed


def compile_one(root: Path) -> None:
    repo = Path(__file__).resolve().parent.parent
    result = subprocess.run(
        list(CLANG) + ["-I", str(root),
                       "-isystem", str(repo / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "rules.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    errors = [line for line in result.stderr.splitlines() if ": error:" in line]
    if result.returncode != 0 or errors:
        raise SystemExit(
            "prepare_rules_td: rules.cpp does not compile to 0 errors: %s"
            % ("\n".join(errors[:5]) or result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "rules.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_rules_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def struct_body(text: str, name: str) -> str:
    marker = "class %s" % name
    if marker not in text:
        raise SystemExit("prepare_rules_td: the %s class is missing" % name)
    i = text.index(marker)
    j = text.index("};", i)
    return text[i:j]


def assert_closure(root: Path) -> None:
    source = (root / "rules.cpp").read_text()
    header = (root / "rules.h").read_text()
    stub = (root / "rulesstub.h").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_rules_td: the umbrella is still included")
    if not re.search(r"#ifndef RULES_H\n#include \"rulesstub\.h\"\n"
                     r"#define RULES_H", header):
        raise SystemExit("prepare_rules_td: the stub is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_rules_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_rules_td: the closure name `%s` is no longer reached"
                % name)
    for spelling in INITIALISERS:
        if spelling not in source:
            raise SystemExit(
                "prepare_rules_td: the shipped initialiser `%s` is missing"
                % spelling)

    for name in STUB_NAMES:
        if name not in stub:
            raise SystemExit(
                "prepare_rules_td: the stub is missing `%s`" % name)
    stub_code = strip_comments(stub)
    for forbidden in UMBRELLA_NAMES:
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_rules_td: the stub carries the foreign `%s`" % forbidden)

    difficulty = struct_body(header, "DifficultyClass")
    rules = struct_body(header, "RulesClass")
    for field, width in FIELDS[:12]:
        if not re.search(r"\b%s\s*(:\s*1)?;" % re.escape(field), difficulty):
            raise SystemExit(
                "prepare_rules_td: DifficultyClass::%s is missing" % field)
    for field, width in FIELDS[12:]:
        if not re.search(r"\b%s(\[DIFF_COUNT\])?;" % re.escape(field), rules):
            raise SystemExit(
                "prepare_rules_td: RulesClass::%s is missing" % field)
    if "Diff[DIFF_COUNT]" not in rules:
        raise SystemExit(
            "prepare_rules_td: RulesClass::Diff is not the shipped array")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_rules_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root)
    assert_closure(root)

    print("prepare_rules_td: umbrella routed at rulesstub.h; "
          "0 errors, %d closure names and %d initialisers verified%s"
          % (len(CLOSURE), len(INITIALISERS),
             " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
