#!/usr/bin/env python3
"""Restore and pin the Tiberian Dawn rules constructors after normalisation.

``TIBERIANDAWN/RULES.CPP`` is 52 own live lines: ``DifficultyClass``'s default
constructor and ``RulesClass``'s default constructor, both pure initialiser
lists. The normaliser drops cpp2rust's ``DefaultConstructibleUnsafe`` trait
impls, which is where the translator put both bodies, so this pass:

1. **asserts the shipped shape** -- ``DiffType``/``DIFF_COUNT`` and every field
   of both classes, in declaration order, at the shipped width;
2. **reads the constructor bodies back from the raw translation** and asserts
   every shipped initialiser, member by member, before it rewrites anything.
   The translator's zeroing of ``TeslaRatio``/``TeslaLimit`` (absent from the
   shipped initialiser list) is the shipped global's static-zero value:
   ``Rule`` is a global at ``GLOBALS.CPP:316``;
3. **restores both constructors** as inherent ``construct`` functions and makes
   ``Default`` call them, so the checked-in translation is not a zeroed stub;
4. **rewrites the only trait-qualified call** inside the ``Diff`` array
   initialiser -- ``DefaultConstructibleUnsafe::default_constructor`` becomes
   ``DifficultyClass::construct``, because the trait impl the normaliser dropped
   no longer exists.

The raw file is read from ``cpp/extracted/rules_td/rules.raw.rs``, which
``tools/regen_rules_td.sh`` leaves in place while this pass runs.

Usage: patch_rules_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
RAW = REPO / "cpp" / "extracted" / "rules_td" / "rules.raw.rs"

# Fields of `DifficultyClass` (`RULES.H:40-56`), in declaration order.
DIFFICULTY_FIELDS = (
    ("FirepowerBias", "f32"), ("GroundspeedBias", "f32"),
    ("AirspeedBias", "f32"), ("ArmorBias", "f32"), ("ROFBias", "f32"),
    ("CostBias", "f32"), ("BuildSpeedBias", "f32"), ("RepairDelay", "f32"),
    ("BuildDelay", "f32"), ("IsBuildSlowdown", "u32"),
    ("IsWallDestroyer", "u32"), ("IsContentScan", "u32"),
)

# Fields of `RulesClass` (`RULES.H:58-271`), in declaration order.
RULES_FIELDS = (
    ("BaseSizeAdd", "i32"), ("PowerSurplus", "i32"),
    ("AttackInterval", "i32"), ("AttackDelay", "i32"),
    ("PowerEmergencyFraction", "u16"), ("HelipadRatio", "u16"),
    ("HelipadLimit", "i32"), ("TeslaRatio", "u16"), ("TeslaLimit", "i32"),
    ("AARatio", "u16"), ("AALimit", "i32"), ("DefenseRatio", "u16"),
    ("DefenseLimit", "i32"), ("WarRatio", "u16"), ("WarLimit", "i32"),
    ("BarracksRatio", "u16"), ("BarracksLimit", "i32"),
    ("RefineryLimit", "i32"), ("RefineryRatio", "u16"),
    ("AirstripRatio", "u16"), ("AirstripLimit", "i32"), ("MaxIQ", "i32"),
    ("IQSuperWeapons", "i32"), ("IQProduction", "i32"), ("IQGuardArea", "i32"),
    ("IQRepairSell", "i32"), ("IQCrush", "i32"), ("IQScatter", "i32"),
    ("IQContentScan", "i32"), ("IQAircraft", "i32"), ("IQHarvester", "i32"),
    ("IQSellBack", "i32"), ("InfantryReserve", "i32"),
    ("InfantryBaseMult", "i32"), ("IsComputerParanoid", "bool"),
    ("AllowSuperWeapons", "bool"),
)

# The shipped initialiser list, as the translator's member writes
# (`RULES.CPP:52-66`, `:104-141`). `TeslaRatio`/`TeslaLimit` are absent from the
# shipped list and are zeroed by static initialisation before the global
# constructor runs.
DIFFICULTY_VALUES = (
    ("FirepowerBias", "1_f32"), ("GroundspeedBias", "1_f32"),
    ("AirspeedBias", "1_f32"), ("ArmorBias", "1_f32"), ("ROFBias", "1_f32"),
    ("CostBias", "1_f32"), ("BuildSpeedBias", "1_f32"),
    ("RepairDelay", "0.02_f32"), ("BuildDelay", "0.03_f32"),
    ("IsBuildSlowdown", "(false as u32)"), ("IsWallDestroyer", "(true as u32)"),
    ("IsContentScan", "(false as u32)"),
)

RULES_VALUES = (
    ("BaseSizeAdd", "3"), ("PowerSurplus", "50"), ("AttackInterval", "3"),
    ("AttackDelay", "5"), ("PowerEmergencyFraction", "192_u16"),
    ("HelipadRatio", "30_u16"), ("HelipadLimit", "5"),
    ("TeslaRatio", "0_u16"), ("TeslaLimit", "0_i32"),
    ("AARatio", "36_u16"), ("AALimit", "10"), ("DefenseRatio", "102_u16"),
    ("DefenseLimit", "40"), ("WarRatio", "25_u16"), ("WarLimit", "2"),
    ("BarracksRatio", "40_u16"), ("BarracksLimit", "2"),
    ("RefineryLimit", "4"), ("RefineryRatio", "40_u16"),
    ("AirstripRatio", "30_u16"), ("AirstripLimit", "5"), ("MaxIQ", "5"),
    ("IQSuperWeapons", "4"), ("IQProduction", "5"), ("IQGuardArea", "4"),
    ("IQRepairSell", "1"), ("IQCrush", "2"), ("IQScatter", "3"),
    ("IQContentScan", "4"), ("IQAircraft", "4"), ("IQHarvester", "2"),
    ("IQSellBack", "2"), ("InfantryReserve", "3000"),
    ("InfantryBaseMult", "1"), ("IsComputerParanoid", "true"),
    ("AllowSuperWeapons", "true"),
)

DIFF_ARRAY_NEEDLE = "(&raw mut (*this).Diff).write(std::array::from_fn::<_, 3, _>"


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_rules_td_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_struct(text: str, name: str, fields) -> None:
    body = struct_body(text, name)
    for field, width in fields:
        pattern = r"\n\s*pub\s+%s:\s*%s," % (re.escape(field), re.escape(width))
        if not re.search(pattern, body):
            found = re.search(r"\n\s*pub\s+%s:\s*([^,]+),"
                              % re.escape(field), body)
            seen = found.group(1).strip() if found else "absent"
            raise SystemExit(
                "patch_rules_td_output: %s::%s is %s, the shipped width is %s"
                % (name, field, seen, width))
    count = len(re.findall(r"\n\s*pub\s+\w+:", body))
    if count != len(fields) + (1 if name == "RulesClass" else 0):
        raise SystemExit(
            "patch_rules_td_output: %s has %d fields, the shipped header has %d"
            % (name, count, len(fields) + (1 if name == "RulesClass" else 0)))


def assert_shape(text: str) -> None:
    for needle, why in (
            ("pub type DiffType = u8;", "DiffType is not the shipped u8"),
            ("pub const DiffType_DIFF_COUNT: DiffType = 3;",
             "DIFF_COUNT is not the shipped 3"),
            ("pub const DiffType_DIFF_HARD: DiffType = 2;",
             "DIFF_HARD is not the shipped 2")):
        if needle not in text:
            raise SystemExit("patch_rules_td_output: " + why)

    assert_struct(text, "DifficultyClass", DIFFICULTY_FIELDS)
    assert_struct(text, "RulesClass", RULES_FIELDS)
    rules = struct_body(text, "RulesClass")
    if not re.search(r"\n\s*pub\s+Diff:\s*\[DifficultyClass; 3\],", rules):
        raise SystemExit(
            "patch_rules_td_output: RulesClass::Diff is not the shipped 3-element "
            "DifficultyClass array")

    for name in ("DifficultyClass", "RulesClass"):
        if text.count("impl Default for %s {" % name) != 1:
            raise SystemExit(
                "patch_rules_td_output: %s's Default impl is not exactly one" % name)
    if text.count("std::mem::zeroed()") != 2:
        raise SystemExit(
            "patch_rules_td_output: the two empty Default bodies are not the "
            "normaliser's shape")
    if "construct(" in text:
        raise SystemExit(
            "patch_rules_td_output: a construct method already exists; the "
            "translation was not freshly normalised")


def raw_body(raw: str, name: str) -> str:
    match = re.search(
        r"impl DefaultConstructibleUnsafe for %s \{\n"
        r"    unsafe fn default_constructor\(this: \*mut Self\) \{\n"
        r"(.*?)\n    \}\n\}"
        % re.escape(name), raw, re.S)
    if not match:
        raise SystemExit(
            "patch_rules_td_output: the raw %s constructor body is missing" % name)
    return match.group(1)


def assert_raw(raw: str) -> None:
    difficulty = raw_body(raw, "DifficultyClass")
    for field, value in DIFFICULTY_VALUES:
        needle = "(&raw mut (*this).%s).write(%s);" % (field, value)
        if needle not in difficulty:
            raise SystemExit(
                "patch_rules_td_output: DifficultyClass::%s is not the shipped %s"
                % (field, value))
    if difficulty.count("(&raw mut (*this).") != len(DIFFICULTY_VALUES):
        raise SystemExit(
            "patch_rules_td_output: DifficultyClass initialises %d members, the "
            "shipped header has %d"
            % (difficulty.count("(&raw mut (*this)."), len(DIFFICULTY_VALUES)))

    rules = raw_body(raw, "RulesClass")
    for field, value in RULES_VALUES:
        needle = "(&raw mut (*this).%s).write(%s);" % (field, value)
        if needle not in rules:
            raise SystemExit(
                "patch_rules_td_output: RulesClass::%s is not the shipped %s"
                % (field, value))
    if rules.count("(&raw mut (*this).") != len(RULES_VALUES) + 1:
        raise SystemExit(
            "patch_rules_td_output: RulesClass initialises %d members plus Diff, "
            "the shipped header has %d plus Diff"
            % (rules.count("(&raw mut (*this)."), len(RULES_VALUES)))
    if DIFF_ARRAY_NEEDLE not in rules:
        raise SystemExit(
            "patch_rules_td_output: RulesClass does not initialise the Diff array")


def constructor(name: str, body: str) -> str:
    """The raw constructor body, restored as an inherent `construct`."""
    body = body.replace("<DifficultyClass>::zero_init()", "std::mem::zeroed()")
    body = body.replace(
        "DefaultConstructibleUnsafe::default_constructor(&raw mut __v);",
        "DifficultyClass::construct(&raw mut __v);")
    if "DefaultConstructibleUnsafe" in body or "zero_init" in body:
        raise SystemExit(
            "patch_rules_td_output: the %s constructor still names the removed "
            "trait" % name)
    return (
        "impl %s {\n"
        "    /// `RULES.CPP`'s default constructor for `%s`, body verbatim.\n"
        "    pub unsafe fn construct(this: *mut Self) {\n"
        "%s\n"
        "    }\n"
        "}\n" % (name, name, body)
    )


def default_block(name: str) -> str:
    return (
        "impl Default for %s {\n"
        "    fn default() -> Self {\n"
        "        unsafe {\n"
        "            let mut __v: %s = std::mem::zeroed();\n"
        "            %s::construct(&raw mut __v);\n"
        "            __v\n"
        "        }\n"
        "    }\n"
        "}\n" % (name, name, name)
    )


def replace_default(text: str, name: str, addition: str) -> str:
    pattern = re.compile(
        r"impl Default for %s \{\n.*?\n\}\n" % re.escape(name), re.S)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_rules_td_output: %s's Default impl cannot be rewritten" % name)
    return pattern.sub(addition + default_block(name), text, count=1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if not RAW.is_file():
        raise SystemExit(
            "patch_rules_td_output: the raw translation %s is missing" % RAW)
    raw = RAW.read_text()

    assert_shape(text)
    assert_raw(raw)

    text = replace_default(
        text, "DifficultyClass",
        constructor("DifficultyClass", raw_body(raw, "DifficultyClass")))
    text = replace_default(
        text, "RulesClass",
        constructor("RulesClass", raw_body(raw, "RulesClass")))

    for name in ("DifficultyClass", "RulesClass"):
        if text.count("pub unsafe fn construct(this: *mut Self)") != 2:
            raise SystemExit(
                "patch_rules_td_output: a constructor was not published")
        if "impl Default for %s {" % name not in text:
            raise SystemExit(
                "patch_rules_td_output: %s's Default impl was dropped" % name)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_rules_td_output: a libc-qualified name survived")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_rules_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_rules_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
