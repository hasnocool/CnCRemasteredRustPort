#!/usr/bin/env python3
"""Restore and pin the Red Alert rules translation after normalisation.

``REDALERT/RULES.CPP`` is 615 own live lines: the ``RulesClass`` default
constructor, the ten INI section readers, ``Process``, the ``Difficulty`` stub,
``Difficulty_Get``, ``_Scale_To_256`` and ``Is_MCV_Deploy``. The normaliser
drops cpp2rust's ``DefaultConstructibleUnsafe`` trait impls, which is where the
translator put the constructor, so this pass:

1. **asserts the shipped shape** -- both classes' fields, in declaration order,
   at the shipped width; the enum counts; the ten readers and the free
   functions;
2. **reads the constructor back from the raw translation** and asserts every
   shipped initialiser, member by member, before it rewrites anything;
3. **restores the constructor** as an inherent ``construct`` and makes
   ``Default`` call it, so the checked-in translation is not a zeroed stub;
4. **rewrites the ``Diff`` array initialiser** -- the dropped
   ``DefaultConstructibleUnsafe`` becomes ``std::mem::zeroed()``, which is the
   shipped global's static-zero value (``RULES.CPP:199-203`` initialises the
   three records through ``DifficultyClass``'s implicit constructor; ``Rule``
   is a global at ``GLOBALS.CPP:316``);
5. **fixes the two translator shapes** the crate needs: the fixed-valued
   ``Get_Fixed`` default argument is passed by address where the translated
   getter takes it by value, and the global initialiser moves non-``Copy``
   statics;
6. **maps the two libc names** the normaliser leaves alone onto the crate's
   closure (``cnc_strcasecmp``, ``cnc_strpbrk``).

The raw file is read from ``cpp/extracted/rules/rules.raw.rs``, which
``tools/regen_rules.sh`` leaves in place while this pass runs.

Usage: patch_rules_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
RAW = REPO / "cpp" / "extracted" / "rules" / "rules.raw.rs"

# `RULES.H:41-58`, in declaration order, with the shipped width.
DIFFICULTY_FIELDS = (
    ("FirepowerBias", "fixed"),
    ("GroundspeedBias", "fixed"),
    ("AirspeedBias", "fixed"),
    ("ArmorBias", "fixed"),
    ("ROFBias", "fixed"),
    ("CostBias", "fixed"),
    ("BuildSpeedBias", "fixed"),
    ("RepairDelay", "fixed"),
    ("BuildDelay", "fixed"),
    # `RULES.H:54-56`'s three `unsigned ...:1` flags share one packed word
    # (see the --bitfields manifest in prepare_rules.py).
    ("Bits", "u32"),
)

# `RULES.H:60-895`, in declaration order, with the shipped width.
RULES_FIELDS = (
    ("TurboBoost", "fixed"), ("AttackInterval", "fixed"),
    ("AttackDelay", "fixed"), ("PowerEmergencyFraction", "fixed"),
    ("BadgerBombCount", "i32"), ("AirstripRatio", "fixed"),
    ("AirstripLimit", "i32"), ("HelipadRatio", "fixed"),
    ("HelipadLimit", "i32"), ("TeslaRatio", "fixed"),
    ("TeslaLimit", "i32"), ("AARatio", "fixed"), ("AALimit", "i32"),
    ("DefenseRatio", "fixed"), ("DefenseLimit", "i32"),
    ("WarRatio", "fixed"), ("WarLimit", "i32"),
    ("BarracksRatio", "fixed"), ("BarracksLimit", "i32"),
    ("RefineryLimit", "i32"), ("RefineryRatio", "fixed"),
    ("BaseSizeAdd", "i32"), ("PowerSurplus", "i32"),
    ("InfantryReserve", "i32"), ("InfantryBaseMult", "i32"),
    ("ChronoDuration", "fixed"), ("WaterCrateChance", "fixed"),
    ("SoloCrateMoney", "i32"), ("GPSTechLevel", "i32"),
    ("UnitCrateType", "UnitType"), ("PatrolTime", "fixed"),
    ("TeamDelay", "fixed"), ("CloakDelay", "fixed"),
    ("GameSpeedBias", "fixed"), ("NervousBias", "fixed"),
    ("VortexRange", "u16"), ("VortexSpeed", "MPHType"),
    ("VortexDamage", "i32"), ("VortexChance", "fixed"),
    ("ExplosionSpread", "fixed"), ("SupressRadius", "u16"),
    ("ParaInfantryTechLevel", "i32"), ("SpyPlaneTechLevel", "i32"),
    ("ParaBombTechLevel", "i32"), ("MaxIQ", "i32"),
    ("IQSuperWeapons", "i32"), ("IQProduction", "i32"),
    ("IQGuardArea", "i32"), ("IQRepairSell", "i32"), ("IQCrush", "i32"),
    ("IQScatter", "i32"), ("IQContentScan", "i32"), ("IQAircraft", "i32"),
    ("IQHarvester", "i32"), ("IQSellBack", "i32"),
    ("SilverCrate", "CrateType"), ("WoodCrate", "CrateType"),
    ("WaterCrate", "CrateType"), ("CrateMinimum", "i32"),
    ("CrateMaximum", "i32"), ("LZScanRadius", "u16"),
    ("MPDefaultMoney", "i32"), ("MPMaxMoney", "i32"),
    ("IsMPShadowGrow", "u32"), ("IsMPBasesOn", "u32"),
    ("IsMPTiberiumGrow", "u32"), ("IsMPCrates", "u32"),
    ("IsMPAIPlayers", "u32"), ("IsMPCaptureTheFlag", "u32"),
    ("DropZoneRadius", "u16"), ("MessageDelay", "fixed"),
    ("SavourDelay", "fixed"), ("AVMineDamage", "i32"),
    ("APMineDamage", "i32"), ("MaxPlayers", "i32"),
    ("BaseDefenseDelay", "fixed"), ("SuspendPriority", "i32"),
    ("SuspendDelay", "fixed"), ("SurvivorFraction", "fixed"),
    ("ReloadRate", "fixed"), ("AutocreateTime", "fixed"),
    ("BuildupTime", "fixed"), ("OreDumpRate", "i32"),
    ("AtomDamage", "i32"), ("Diff", "[DifficultyClass; 3]"),
    ("IsComputerParanoid", "bool"), ("IsCurleyShuffle", "bool"),
    ("IsFlashLowPower", "bool"), ("IsCompEasyBonus", "bool"),
    ("IsFineDifficulty", "bool"), ("IsExplosiveHarvester", "u32"),
    ("IsMCVDeploy", "u32"), ("IsAllyReveal", "u32"),
    ("IsSeparate", "u32"), ("IsTreeTarget", "u32"),
    ("IsMineAware", "u32"), ("IsTGrowth", "u32"), ("IsTSpread", "u32"),
    ("IsNamed", "u32"), ("IsAutoCrush", "u32"),
    ("IsSmartDefense", "u32"), ("IsScatter", "u32"),
    ("IsChronoKill", "u32"), ("ProneDamageBias", "fixed"),
    ("QuakeDamagePercent", "fixed"), ("QuakeChance", "fixed"),
    ("GrowthRate", "fixed"), ("ShroudRate", "fixed"),
    ("CrateTime", "fixed"), ("TimerWarning", "fixed"),
    ("SonarTime", "fixed"), ("ChronoTime", "fixed"),
    ("ParaBombTime", "fixed"), ("ParaInfantryTime", "fixed"),
    ("ParaSaboteurTime", "fixed"), ("SpyTime", "fixed"),
    ("IronCurtainTime", "fixed"), ("GPSTime", "fixed"),
    ("NukeTime", "fixed"), ("SpeakDelay", "fixed"),
    ("DamageDelay", "fixed"), ("Gravity", "i32"),
    ("GapShroudRadius", "i32"), ("GapRegenInterval", "fixed"),
    ("RadarJamRadius", "u16"), ("Incoming", "MPHType"),
    ("MinDamage", "i32"), ("MaxDamage", "i32"), ("RepairStep", "i32"),
    ("RepairPercent", "fixed"), ("URepairStep", "i32"),
    ("URepairPercent", "fixed"), ("RepairRate", "fixed"),
    ("ConditionGreen", "fixed"), ("ConditionYellow", "fixed"),
    ("ConditionRed", "fixed"), ("RandomAnimateTime", "fixed"),
    ("BailCount", "i32"), ("GoldValue", "i32"), ("GemValue", "i32"),
    ("AircraftMax", "i32"), ("AnimMax", "i32"), ("BuildingMax", "i32"),
    ("BulletMax", "i32"), ("FactoryMax", "i32"), ("InfantryMax", "i32"),
    ("OverlayMax", "i32"), ("SmudgeMax", "i32"), ("TeamMax", "i32"),
    ("TeamTypeMax", "i32"), ("TemplateMax", "i32"), ("TerrainMax", "i32"),
    ("TriggerMax", "i32"), ("UnitMax", "i32"), ("VesselMax", "i32"),
    ("ProjectileMax", "i32"), ("WeaponMax", "i32"), ("WarheadMax", "i32"),
    ("TrigTypeMax", "i32"), ("CloseEnoughDistance", "u16"),
    ("StrayDistance", "u16"), ("CrushDistance", "u16"),
    ("CrateRadius", "u16"), ("HomingScatter", "u16"),
    ("BallisticScatter", "u16"), ("RefundPercent", "fixed"),
    ("IronCurtainDuration", "fixed"), ("BridgeStrength", "i32"),
    ("BuildSpeedBias", "fixed"), ("C4Delay", "fixed"),
    ("RepairThreshhold", "i32"), ("PathDelay", "fixed"),
    ("MovieTime", "fixed"), ("ChronoTechLevel", "i32"),
    ("TiberiumShortScan", "u16"), ("TiberiumLongScan", "u16"),
    ("HealthBarDisplayMode", "RulesClass_eHealthBarDisplayMode"),
    ("ResourceBarDisplayMode", "RulesClass_eResourceBarDisplayMode"),
)

# The shipped initialiser list, as the translator's member writes
# (`RULES.CPP:93-291`). `fixed` values are either the ASCII constructor
# (`c".12"`), the integer constructor, or one of `FIXED.CPP:49-53`'s static
# constants.
ASCII_VALUES = (
    ("TurboBoost", "1.5"), ("AirstripRatio", ".12"),
    ("HelipadRatio", ".12"), ("TeslaRatio", ".16"), ("AARatio", ".14"),
    ("DefenseRatio", ".5"), ("WarRatio", ".1"), ("BarracksRatio", ".16"),
    ("RefineryRatio", ".16"), ("WaterCrateChance", ".2"),
    ("PatrolTime", ".016"), ("TeamDelay", ".6"), ("VortexChance", ".2"),
    ("MessageDelay", ".6"), ("SavourDelay", ".03"), ("ReloadRate", ".05"),
    ("BuildupTime", ".05"), ("QuakeDamagePercent", ".33"),
    ("QuakeChance", ".2"), ("GapRegenInterval", ".1"),
    ("RepairRate", ".016"), ("RandomAnimateTime", ".083"),
    ("C4Delay", ".03"), ("PathDelay", ".016"),
)

INT_FIXED_VALUES = (
    ("AttackInterval", 3), ("AttackDelay", 5), ("ChronoDuration", 3),
    ("CloakDelay", 0), ("GameSpeedBias", 1), ("NervousBias", 1),
    ("SuspendDelay", 2), ("AutocreateTime", 5), ("GrowthRate", 2),
    ("ShroudRate", 4), ("CrateTime", 10), ("TimerWarning", 2),
    ("SonarTime", 14), ("ChronoTime", 3), ("ParaBombTime", 14),
    ("ParaInfantryTime", 2), ("ParaSaboteurTime", 14), ("SpyTime", 2),
    ("IronCurtainTime", 14), ("GPSTime", 1), ("NukeTime", 14),
    ("SpeakDelay", 2), ("DamageDelay", 1), ("ConditionGreen", 1),
    ("BuildSpeedBias", 1),
)

STATIC_FIXED_VALUES = (
    ("PowerEmergencyFraction", "_3_4_26"),
    ("ExplosionSpread", "_1_2_23"),
    ("BaseDefenseDelay", "_1_4_25"),
    ("SurvivorFraction", "_1_2_23"),
    ("ProneDamageBias", "_1_2_23"),
    ("RepairPercent", "_1_4_25"),
    ("URepairPercent", "_1_4_25"),
    ("ConditionYellow", "_1_2_23"),
    ("ConditionRed", "_1_4_25"),
    ("RefundPercent", "_1_2_23"),
    ("IronCurtainDuration", "_1_2_23"),
    ("MovieTime", "_1_4_25"),
)

INT_VALUES = (
    ("BadgerBombCount", "1"), ("AirstripLimit", "5"), ("HelipadLimit", "5"),
    ("TeslaLimit", "10"), ("AALimit", "10"), ("DefenseLimit", "40"),
    ("WarLimit", "2"), ("BarracksLimit", "2"), ("RefineryLimit", "4"),
    ("BaseSizeAdd", "3"), ("PowerSurplus", "50"), ("InfantryReserve", "2000"),
    ("InfantryBaseMult", "2"), ("SoloCrateMoney", "2000"),
    ("GPSTechLevel", "0"), ("VortexRange", "(((10) * (256)) as u16)"),
    ("VortexSpeed", "((10) as MPHType)"), ("VortexDamage", "200"),
    ("SupressRadius", "256_u16"), ("ParaInfantryTechLevel", "10"),
    ("SpyPlaneTechLevel", "10"), ("ParaBombTechLevel", "10"),
    ("MaxIQ", "5"), ("IQSuperWeapons", "4"), ("IQProduction", "5"),
    ("IQGuardArea", "4"), ("IQRepairSell", "3"), ("IQCrush", "2"),
    ("IQScatter", "3"), ("IQContentScan", "4"), ("IQAircraft", "4"),
    ("IQHarvester", "3"), ("IQSellBack", "2"),
    ("CrateMinimum", "1"), ("CrateMaximum", "255"),
    ("LZScanRadius", "(((16) * (256)) as u16)"),
    ("MPDefaultMoney", "3000"), ("MPMaxMoney", "10000"),
    ("DropZoneRadius", "(((4) * (256)) as u16)"),
    ("AVMineDamage", "1200"), ("APMineDamage", "1000"),
    ("MaxPlayers", "8"), ("SuspendPriority", "20"),
    ("OreDumpRate", "2"), ("AtomDamage", "1000"),
    ("Gravity", "3"), ("GapShroudRadius", "10"),
    ("RadarJamRadius", "(((10) * (256)) as u16)"),
    ("Incoming", "MPHType_MPH_IMMOBILE"), ("MinDamage", "1"),
    ("MaxDamage", "1000"), ("RepairStep", "5"), ("URepairStep", "5"),
    ("BailCount", "28"), ("GoldValue", "35"), ("GemValue", "110"),
    ("AircraftMax", "100"), ("AnimMax", "100"), ("BuildingMax", "500"),
    ("BulletMax", "40"), ("FactoryMax", "20"), ("InfantryMax", "500"),
    ("OverlayMax", "1"), ("SmudgeMax", "1"), ("TeamMax", "60"),
    ("TeamTypeMax", "60"), ("TemplateMax", "1"), ("TerrainMax", "500"),
    ("TriggerMax", "60"), ("UnitMax", "500"), ("VesselMax", "100"),
    ("ProjectileMax", "20"), ("WeaponMax", "20"), ("WarheadMax", "20"),
    ("TrigTypeMax", "80"), ("CloseEnoughDistance", "640_u16"),
    ("StrayDistance", "512_u16"), ("CrushDistance", "384_u16"),
    ("CrateRadius", "640_u16"), ("HomingScatter", "512_u16"),
    ("BallisticScatter", "256_u16"), ("BridgeStrength", "1000"),
    ("RepairThreshhold", "1000"), ("ChronoTechLevel", "1"),
    ("TiberiumShortScan", "1536_u16"), ("TiberiumLongScan", "8192_u16"),
)

U32_FLAG_VALUES = (
    ("IsMPShadowGrow", "true"), ("IsMPBasesOn", "true"),
    ("IsMPTiberiumGrow", "true"), ("IsMPCrates", "true"),
    ("IsMPAIPlayers", "false"), ("IsMPCaptureTheFlag", "false"),
    ("IsExplosiveHarvester", "false"), ("IsMCVDeploy", "false"),
    ("IsAllyReveal", "true"), ("IsSeparate", "false"),
    ("IsTreeTarget", "false"), ("IsMineAware", "true"),
    ("IsTGrowth", "true"), ("IsTSpread", "true"), ("IsNamed", "false"),
    ("IsAutoCrush", "false"), ("IsSmartDefense", "false"),
    ("IsScatter", "false"), ("IsChronoKill", "true"),
)

BOOL_VALUES = (
    ("IsComputerParanoid", "true"), ("IsCurleyShuffle", "false"),
    ("IsFlashLowPower", "true"), ("IsCompEasyBonus", "true"),
    ("IsFineDifficulty", "false"),
)

ENUM_VALUES = (
    ("UnitCrateType", "UnitType_UNIT_NONE"),
    ("SilverCrate", "CrateType_CRATE_HEAL_BASE"),
    ("WoodCrate", "CrateType_CRATE_MONEY"),
    ("WaterCrate", "CrateType_CRATE_MONEY"),
    ("HealthBarDisplayMode", "RulesClass_eHealthBarDisplayMode_HB_SELECTED"),
    ("ResourceBarDisplayMode", "RulesClass_eResourceBarDisplayMode_RB_SELECTED"),
)

CONSTANTS = (
    ("pub type DiffType = u8;", "DiffType is not the shipped u8"),
    ("pub const DiffType_DIFF_COUNT: DiffType = 3;",
     "DIFF_COUNT is not the shipped 3"),
    ("pub const CrateType_CRATE_COUNT: CrateType = 18;",
     "CRATE_COUNT is not the shipped 18"),
    ("pub const UnitType_UNIT_NONE: UnitType = -1;",
     "UNIT_NONE is not the shipped -1"),
    ("pub const MPHType_MPH_IMMOBILE: MPHType = 0;",
     "MPH_IMMOBILE is not the shipped 0"),
    ("pub const LandType_LAND_COUNT: LandType = 9;",
     "LAND_COUNT is not the shipped 9"),
    ("pub const SpeedType_SPEED_COUNT: SpeedType = 5;",
     "SPEED_COUNT is not the shipped 5"),
    ("pub const ThemeType_THEME_COUNT: ThemeType = 31;",
     "THEME_COUNT is not the shipped 31"),
    ("pub const MissionType_MISSION_COUNT: MissionType = 23;",
     "MISSION_COUNT is not the shipped 23"),
    ("pub const HousesType_HOUSE_COUNT: HousesType = 20;",
     "HOUSE_COUNT is not the shipped 20"),
    ("pub const AnimType_ANIM_NONE: AnimType = -1;",
     "ANIM_NONE is not the shipped -1"),
)

MEMBERS = (
    "pub unsafe fn Process(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn General(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn MPlayer(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn Recharge(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn Heap_Maximums(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn AI(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn Powerups(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn Land_Types(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn Themes(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn IQ(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn Objects(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn Difficulty(this: *mut Self, ini: *mut CCINIClass) -> bool",
    "pub unsafe fn _Scale_To_256_",
    "pub unsafe fn Difficulty_Get_",
    "pub unsafe fn Is_MCV_Deploy_",
)

DIFF_ARRAY_NEEDLE = (
    "(&raw mut (*this).Diff).write(std::array::from_fn::<_, 3, _>")


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_rules_output: the %s struct is missing" % name)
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
                "patch_rules_output: %s::%s is %s, the shipped width is %s"
                % (name, field, seen, width))
    count = len(re.findall(r"\n\s*pub\s+\w+:", body))
    if count != len(fields):
        raise SystemExit(
            "patch_rules_output: %s has %d fields, the shipped header has %d"
            % (name, count, len(fields)))


def assert_shape(text: str) -> None:
    for needle, why in CONSTANTS:
        if needle not in text:
            raise SystemExit("patch_rules_output: " + why)
    for needle in MEMBERS:
        if needle not in text:
            raise SystemExit(
                "patch_rules_output: the shipped member `%s` is missing"
                % needle.split()[-1])

    assert_struct(text, "DifficultyClass", DIFFICULTY_FIELDS)
    assert_struct(text, "RulesClass", RULES_FIELDS)

    # --- packed RULES.H bitfield word guards -------------------------------
    # The normalize --bitfields pass (manifest from prepare_rules.py)
    # lowered RULES.H:54-56's three `unsigned Is...:1` members
    # (IsBuildSlowdown, IsWallDestroyer, IsContentScan) into one
    # `pub Bits: u32` word with get_/set_ accessors on DifficultyClass.
    # Assert the accessors so a manifest or pass regression fails here.
    for acc in ("get_IsBuildSlowdown", "set_IsBuildSlowdown",
                "get_IsWallDestroyer", "set_IsWallDestroyer",
                "get_IsContentScan", "set_IsContentScan"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            raise SystemExit(
                "patch_rules_output: the bitfield accessor %s is missing" % acc)
    if re.search(r"\.(?:IsBuildSlowdown|IsWallDestroyer|IsContentScan)\b", text):
        raise SystemExit(
            "patch_rules_output: an unpacked RULES.H bitfield access survived")

    if text.count("#[derive(Default)]\npub struct RulesClass {") != 1:
        raise SystemExit(
            "patch_rules_output: RulesClass's derived Default is not exactly one")
    if "impl Default for RulesClass {" in text:
        raise SystemExit(
            "patch_rules_output: RulesClass already carries a Default impl")
    if "construct(" in text:
        raise SystemExit(
            "patch_rules_output: a construct method already exists; the "
            "translation was not freshly normalised")
    if "__cpp2rust_init_globals" not in text:
        raise SystemExit(
            "patch_rules_output: the global initialiser is missing")


def raw_body(raw: str, name: str) -> str:
    match = re.search(
        r"impl DefaultConstructibleUnsafe for %s \{\n"
        r"    unsafe fn default_constructor\(this: \*mut Self\) \{\n"
        r"(.*?)\n    \}\n\}"
        % re.escape(name), raw, re.S)
    if not match:
        raise SystemExit(
            "patch_rules_output: the raw %s constructor body is missing" % name)
    return match.group(1)


def assert_raw(raw: str) -> None:
    rules = raw_body(raw, "RulesClass")

    for field, value in ASCII_VALUES:
        needle = 'fixed::construct_4(&raw mut (*this).%s, c"%s".as_ptr());' % (
            field, value)
        if needle not in rules:
            raise SystemExit(
                "patch_rules_output: RulesClass::%s is not the shipped \"%s\""
                % (field, value))
    for field, value in INT_FIXED_VALUES:
        needle = "fixed::construct_1(&raw mut (*this).%s, %d);" % (field, value)
        if needle not in rules:
            raise SystemExit(
                "patch_rules_output: RulesClass::%s is not the shipped %d"
                % (field, value))
    for field, static in STATIC_FIXED_VALUES:
        pattern = (r"&raw mut \(\*this\)\.%s,\n\s*&\(\*std::cell::LazyCell::"
                   r"force_mut\(&mut \*&raw mut %s\)\)" %
                   (re.escape(field), re.escape(static)))
        if not re.search(pattern, rules):
            raise SystemExit(
                "patch_rules_output: RulesClass::%s is not the shipped %s"
                % (field, static))
    for field, value in INT_VALUES:
        needle = "(&raw mut (*this).%s).write(%s);" % (field, value)
        if needle not in rules:
            raise SystemExit(
                "patch_rules_output: RulesClass::%s is not the shipped %s"
                % (field, value))
    for field, value in U32_FLAG_VALUES:
        needle = "(&raw mut (*this).%s).write((%s as u32));" % (field, value)
        if needle not in rules:
            raise SystemExit(
                "patch_rules_output: RulesClass::%s is not the shipped %s"
                % (field, value))
    for field, value in BOOL_VALUES:
        needle = "(&raw mut (*this).%s).write(%s);" % (field, value)
        if needle not in rules:
            raise SystemExit(
                "patch_rules_output: RulesClass::%s is not the shipped %s"
                % (field, value))
    for field, value in ENUM_VALUES:
        pattern = r"\(&raw mut \(\*this\)\.%s\)\s*\.write\(%s\);" % (
            re.escape(field), re.escape(value))
        if not re.search(pattern, rules):
            raise SystemExit(
                "patch_rules_output: RulesClass::%s is not the shipped %s"
                % (field, value))

    if DIFF_ARRAY_NEEDLE not in rules:
        raise SystemExit(
            "patch_rules_output: RulesClass does not initialise the Diff array")
    writes = rules.count("(&raw mut (*this).")
    if writes != 166:
        raise SystemExit(
            "patch_rules_output: RulesClass initialises %d members, the shipped "
            "constructor has 166 writes" % writes)


def constructor(body: str) -> str:
    """The raw constructor body, restored as an inherent `construct`."""
    # `ConstructFromUnsafe` is cpp2rust's copy construction from a static
    # `fixed`; with `fixed: Copy` the read is the same bytes.
    body = re.sub(
        r"ConstructFromUnsafe::construct_from\(\n"
        r"\s*&raw mut \(\*this\)\.(\w+),\n"
        r"\s*&\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut (\w+)\)\),\n"
        r"\s*\);",
        r"std::ptr::write(&raw mut (*this).\1, std::ptr::read(&raw const *\2_get()));",
        body)
    # The `Diff` array: `Rule` is a global, so the records are statically
    # zeroed before the constructor runs.
    body = re.sub(
        r"\(&raw mut \(\*this\)\.Diff\)\.write\(std::array::from_fn::<_, 3, _>"
        r"\(\|_\| \{\n"
        r"\s*let mut __v: DifficultyClass = <DifficultyClass>::zero_init\(\);\n"
        r"\s*DefaultConstructibleUnsafe::default_constructor\(&raw mut __v\);\n"
        r"\s*__v\n"
        r"\s*\}\)\);",
        "(&raw mut (*this).Diff).write(std::array::from_fn::<_, 3, _>"
        "(|_| std::mem::zeroed::<DifficultyClass>()));",
        body)
    if "DefaultConstructibleUnsafe" in body or "zero_init" in body:
        raise SystemExit(
            "patch_rules_output: the RulesClass constructor still names the "
            "removed trait")
    if "ConstructFromUnsafe" in body:
        raise SystemExit(
            "patch_rules_output: a copy construction survived the rewrite")
    return (
        "impl RulesClass {\n"
        "    /// `RULES.CPP`'s default constructor, body verbatim.\n"
        "    pub unsafe fn construct(this: *mut Self) {\n"
        "%s\n"
        "    }\n"
        "}\n" % body
    )


def default_block() -> str:
    return (
        "impl Default for RulesClass {\n"
        "    fn default() -> Self {\n"
        "        unsafe {\n"
        "            let mut __v: RulesClass = std::mem::zeroed();\n"
        "            RulesClass::construct(&raw mut __v);\n"
        "            __v\n"
        "        }\n"
        "    }\n"
        "}\n"
    )


def replace_default(text: str, addition: str) -> str:
    marker = "#[derive(Default)]\npub struct RulesClass {"
    if text.count(marker) != 1:
        raise SystemExit(
            "patch_rules_output: RulesClass's derived Default cannot be rewritten")
    text = text.replace(marker, "pub struct RulesClass {", 1)
    if "impl RulesClass {" not in text:
        raise SystemExit(
            "patch_rules_output: the RulesClass methods impl is missing")
    return text.replace(
        "impl RulesClass {", addition + default_block() + "impl RulesClass {", 1)


def fix_translator_shapes(text: str) -> str:
    # `Get_Fixed(section, entry, field)` takes the fixed default by value in
    # the translated getter; cpp2rust passes the member by address.
    pattern = re.compile(
        r"std::ptr::write\(&raw mut _defvalue, &\(\*this\)\.(\w+)\);;")
    text, count = pattern.subn(
        r"std::ptr::write(&raw mut _defvalue, (*this).\1);", text)
    if count == 0:
        raise SystemExit(
            "patch_rules_output: the fixed-valued Get_Fixed defaults are missing")

    # The global initialiser forces every lazy static; dereferencing a
    # non-`Copy` static would move it out of the reference.
    pattern = re.compile(r"^    \*(\w+)_get\(\);$", re.M)
    text, count = pattern.subn(r"    \1_get();", text)
    if count == 0:
        raise SystemExit(
            "patch_rules_output: the global initialiser body is missing")

    # `strtrim` uses `memmove`; cpp2rust lowers it to `copy_nonoverlapping`,
    # which is undefined for the overlapping ranges `strtrim` passes when the
    # buffer has leading whitespace.
    needle = "::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)"
    if text.count(needle) != 1:
        raise SystemExit(
            "patch_rules_output: the memmove lowering is not exactly one")
    text = text.replace(
        needle, "::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)")

    text = text.replace("libc::strcasecmp", "cnc_strcasecmp")
    text = text.replace("libc::strpbrk", "cnc_strpbrk")
    if "libc::" in text:
        raise SystemExit(
            "patch_rules_output: a libc-qualified name survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if not RAW.is_file():
        raise SystemExit(
            "patch_rules_output: the raw translation %s is missing" % RAW)
    raw = RAW.read_text()

    assert_shape(text)
    assert_raw(raw)

    text = replace_default(text, constructor(raw_body(raw, "RulesClass")))
    text = fix_translator_shapes(text)

    if text.count("pub unsafe fn construct(this: *mut Self)") != 1:
        raise SystemExit(
            "patch_rules_output: the constructor was not published")
    if "impl Default for RulesClass {" not in text:
        raise SystemExit(
            "patch_rules_output: RulesClass's Default impl was dropped")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_rules_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_rules_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
