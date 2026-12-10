#!/usr/bin/env python3
"""Apply the closure-specific fixes the ini_td translation needs.

`TIBERIANDAWN/INI.CPP` is the scenario loader/saver. `tools/prepare_ini_td.py`
gets it compiling by routing the umbrella at `inistub.h` -- which pins the
shipped build macros, spells the TD types at shipped widths, carries the
shipped inline helpers and the de-virtualised scenario surface.

What the translation still needs:

1. **Inheritance flattening, completed.** cpp2rust drops the base fields
   from derived structs (UnitClass keeps only CNC_Type/CNC_House) while
   derived methods still name them (`(*this).CNC_WhatAmI` in the
   constructors). The ObjectClass/TechnoClass fields are restored at the
   head of TechnoClass/UnitClass/InfantryClass/BuildingClass, in shipped
   base-first order, so base pointers stay offset-identical.
2. **Pointer casts the flattening requires.** `new UnitClass` blocks
   assigned to the TechnoClass* `obj`, Unlimbo calls through that `obj`,
   Scan_Place_Object calls, and What_Am_I on a Cell_Techno() result get
   explicit base casts (the C++ implicit derived-to-base conversions).
3. **The stub globals, defined.** Every extern in `inistub.h` (96 names)
   is defined under cpp2rust's suffixed name for this TU order, field for
   field identical to `inistub.cpp`, plus `CNC_Ini_InitStatics`, which
   restores the house-type table and map dimensions the C++ static
   initializer sets (the wrapper's reset calls it).
4. **The overlapping tail shift is a ``memmove``.**
   ``WWWritePrivateProfileString`` shifts the tail with
   ``memmove(vend + newlen, vend, strlen(vend) + 1)`` (``inistub.h:603``),
   which overlaps whenever ``newlen`` is shorter than the tail; cpp2rust
   lowers it to ``copy_nonoverlapping``, whose debug UB precondition
   check aborts. It is rebound to ``ptr::copy``. The following
   ``memcpy(vstart, value, newlen)`` keeps the non-overlapping form.

Usage: patch_ini_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GLOBALS = r'''
// -- Stub state, defined here (the C++ side is cpp/extracted/ini_td/
// -- inistub.cpp, which is not a translation unit). Field for field
// -- identical to the shipped-body stub. Names carry cpp2rust's numeric
// -- suffixes for this TU order; main() asserts each one is referenced.
pub static mut CNC_Ini_ShapeStorage: [c_char; 16384] = [0; 16384];
pub static mut CNC_Ini_RandomState_19: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 1);
pub static mut CNC_Ini_RandomCalls_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_UnlimboResult_24: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_ForceCDResult_25: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_MapReadBinaryResult_26: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_MapReadBinaryFileResult_27: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_InRadarResult_28: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut CNC_Ini_ThemeFromName_29: std::cell::LazyCell<ThemeType> = std::cell::LazyCell::new(|| -1);
pub static mut CNC_Ini_HouseFromNameResult_30: std::cell::LazyCell<HousesType> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ClearScenarioCalls_31: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_FixupScenarioCalls_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ForceCDCalls_33: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ForceCDLastArg_34: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ProgEndCalls_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ProgEndLast_36: std::cell::LazyCell<[c_char; 128]> = std::cell::LazyCell::new(|| [0; 128]);
pub static mut CNC_Ini_DebugPrintCalls_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_DebugPrintLast_38: std::cell::LazyCell<[c_char; 128]> = std::cell::LazyCell::new(|| [0; 128]);
pub static mut CNC_Ini_GlyphXAssignCalls_39: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_CallBackCalls_40: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ThemeFromNameCalls_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ThemeFromNameLast_42: std::cell::LazyCell<[c_char; 64]> = std::cell::LazyCell::new(|| [0; 64]);
pub static mut CNC_Ini_ThemeBaseName_43: std::cell::LazyCell<[c_char; 64]> = std::cell::LazyCell::new(|| [0; 64]);
pub static mut CNC_Ini_HouseFromNameCalls_44: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_HouseFromNameLast_45: std::cell::LazyCell<[c_char; 64]> = std::cell::LazyCell::new(|| [0; 64]);
pub static mut CNC_Ini_ReadINIMask_46: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ReadINITotal_47: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_WriteINIMask_48: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_WriteINITotal_49: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapReadBinaryCalls_50: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapReadBinaryFileCalls_51: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapWriteBinaryCalls_52: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapOverpassCalls_53: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_MapPlaceCrateCalls_54: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_ObjectsCreated_55: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_Files_75: std::cell::LazyCell<[CNCIniFileEntry; 16]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Ini_FilesCount_76: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_CreatedUnitTypes_78: std::cell::LazyCell<[i32; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut CNC_Ini_CreatedUnitHouses_79: std::cell::LazyCell<[i32; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut CNC_Ini_CreatedUnitCount_80: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_CreatedInfantryTypes_81: std::cell::LazyCell<[i32; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut CNC_Ini_CreatedInfantryHouses_82: std::cell::LazyCell<[i32; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut CNC_Ini_CreatedInfantryCount_83: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CNC_Ini_Triggers_86: std::cell::LazyCell<[CNCIniTriggerEntry; 16]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Ini_TriggersCount_87: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut _ShapeBuffer_88: std::cell::LazyCell<*mut c_char> = std::cell::LazyCell::new(|| std::ptr::addr_of_mut!(CNC_Ini_ShapeStorage) as *mut c_char);
pub static mut _ShapeBufferSize_89: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| 16384);
pub static mut ScenarioInit_90: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Scenario_91: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut ScenarioCRC_92: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| 0);
pub static mut RequiredCD_93: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut GameToPlay_94: std::cell::LazyCell<GameType> = std::cell::LazyCell::new(|| 0);
pub static mut ScenPlayer_95: std::cell::LazyCell<ScenarioPlayerType> = std::cell::LazyCell::new(|| -1);
pub static mut BuildLevel_96: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut ScenarioName_97: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut BriefingText_98: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut IntroMovie_99: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut BriefMovie_100: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut WinMovie_101: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut WinMovie2_102: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut WinMovie3_103: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut WinMovie4_104: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut LoseMovie_105: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut ActionMovie_106: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut MovieThemeName_107: std::cell::LazyCell<[c_char; 18]> = std::cell::LazyCell::new(|| [0; 18]);
pub static mut PlayerPtr_108: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Whom_109: std::cell::LazyCell<HousesType> = std::cell::LazyCell::new(|| -1);
pub static mut CarryOverMoney_110: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CarryOverCap_111: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CarryOverPercent_112: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut TransitTheme_113: std::cell::LazyCell<ThemeType> = std::cell::LazyCell::new(|| -1);
pub static mut AreThingiesEnabled_114: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut RunningAsDLL_115: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Debug_Map_116: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut MPlayerCount_117: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerMax_118: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerLocalID_119: std::cell::LazyCell<u8> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerBases_120: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCredits_121: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerGoodies_122: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerGhosts_123: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerUnitCount_124: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerID_125: std::cell::LazyCell<[u8; 6]> = std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerHouses_126: std::cell::LazyCell<[HousesType; 6]> = std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerNames_127: std::cell::LazyCell<[[c_char; 12]; 6]> = std::cell::LazyCell::new(|| [[0; 12]; 6]);
pub static mut MPlayerBlitz_128: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Waypoint_129: std::cell::LazyCell<[i16; 28]> = std::cell::LazyCell::new(|| [-1; 28]);
pub static mut CellTriggers_130: std::cell::LazyCell<[*mut TriggerClass; 4096]> = std::cell::LazyCell::new(|| [std::ptr::null_mut(); 4096]);
pub static mut Map_131: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Base_132: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Theme_133: std::cell::LazyCell<ThemeControlClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_134: std::cell::LazyCell<SpecialClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_135: std::cell::LazyCell<CNCIniBuildingHeap> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_136: std::cell::LazyCell<CNCIniUnitHeap> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_137: std::cell::LazyCell<CNCIniInfantryHeap> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Ini_Houses_138: std::cell::LazyCell<[HouseClass; 10]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Ini_HouseTypes_139: std::cell::LazyCell<[HouseTypeClass; 10]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });

/// Restore the static-initializer state `inistub.cpp` sets (house-type
/// prefixes/names, HouseClass back-pointers and defaults, map dimensions).
/// Idempotent; the wrapper's reset calls it before harness setup.
pub unsafe fn CNC_Ini_InitStatics() {
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_Houses_138);
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Ini_HouseTypes_139);
    // Indexed by HousesType value: HOUSE_GOOD=0, HOUSE_BAD=1,
    // HOUSE_NEUTRAL=2, HOUSE_JP=3, HOUSE_MULTI1..6=4..9.
    let prefixes: [c_char; 10] = [b'G' as c_char, b'B' as c_char, b'N' as c_char, b'J' as c_char, b'M' as c_char, b'M' as c_char, b'M' as c_char, b'M' as c_char, b'M' as c_char, b'M' as c_char];
    let names: [&str; 10] = ["GoodGuy", "BadGuy", "Neutral", "JP", "Multi1", "Multi2", "Multi3", "Multi4", "Multi5", "Multi6"];
    for i in 0..10usize {
        types[i].Prefix = prefixes[i];
        let nb = names[i].as_bytes();
        let mut j = 0usize;
        while j < nb.len() && j < 31 {
            types[i].IniName[j] = nb[j] as c_char;
            j += 1;
        }
        types[i].IniName[j] = 0;
        houses[i].ActLike = -1;
        houses[i].Class = &mut types[i];
    }
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_131);
    map.MapCellX = 0;
    map.MapCellY = 0;
    map.MapCellWidth = 64;
    map.MapCellHeight = 64;
}

/// `exit()` lowering (the shipped unit exits when the CD is missing and
/// the game is not running as a DLL).
pub unsafe fn cpp2rust_exit(code: i32) {
    std::process::exit(code);
}

/// `strcat` has no libcshim spelling; the unbounded strncat is it.
pub unsafe fn cnc_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    cnc_strncat(dest, src, usize::MAX)
}
'''

OBJECT_FIELDS = """    pub CNC_WhatAmI: RTTIType,
    pub CNC_UnlimboCalls: i32,
    pub CNC_LastUnlimboCoord: u32,
    pub CNC_LastUnlimboDir: DirType,
"""
TECHNO_FIELDS = """    pub CNC_Mission: MissionType,
    pub CNC_SetMissionCalls: i32,
"""

FLATTEN = (
    ("""pub struct TechnoClass {
    pub CNC_Mission: MissionType,
    pub CNC_SetMissionCalls: i32,
}""",
     """pub struct TechnoClass {
""" + OBJECT_FIELDS + TECHNO_FIELDS + """}"""),
    ("""pub struct UnitClass {
    pub CNC_Type: UnitType,
    pub CNC_House: HousesType,
}""",
     """pub struct UnitClass {
""" + OBJECT_FIELDS + TECHNO_FIELDS + """    pub CNC_Type: UnitType,
    pub CNC_House: HousesType,
}"""),
    ("""pub struct InfantryClass {
    pub CNC_Type: InfantryType,
    pub CNC_House: HousesType,
}""",
     """pub struct InfantryClass {
""" + OBJECT_FIELDS + TECHNO_FIELDS + """    pub CNC_Type: InfantryType,
    pub CNC_House: HousesType,
}"""),
    ("""pub struct BuildingClass {
    pub CNC_Owner: HousesType,
    pub CNC_Type: StructType,
    pub Trigger: *mut TriggerClass,
}""",
     """pub struct BuildingClass {
""" + OBJECT_FIELDS + TECHNO_FIELDS + """    pub CNC_Owner: HousesType,
    pub CNC_Type: StructType,
    pub Trigger: *mut TriggerClass,
}"""),
)


def main(argv):
    if len(argv) != 3:
        raise SystemExit("usage: patch_ini_td_output.py IN.rs OUT.rs")
    text = Path(argv[1]).read_text()
    for marker in ("Set_Scenario_Name", "Read_Scenario_Ini", "Scan_Place_Object",
                   "Create_Units", "Write_Scenario_Ini", "CNC_Ini_RandomState_19",
                   "_ShapeBuffer_88", "CNC_Ini_Houses_138", "Map_131"):
        if marker not in text:
            raise SystemExit("patch_ini_td_output: `%s` is missing" % marker)

    for old, new in FLATTEN:
        if text.count(old) != 1:
            raise SystemExit("patch_ini_td_output: struct block changed: %r" % old[:40])
        text = text.replace(old, new)

    def sub(pattern, repl, count, what):
        nonlocal text
        found = len(re.findall(pattern, text))
        if found != count:
            raise SystemExit("patch_ini_td_output: %s sites %d != %d" % (what, found, count))
        text = re.sub(pattern, repl, text)

    sub(r"(UnitClass::construct_1\([\s\S]*?\);\n\s*)__p\n",
        r"\1__p as *mut TechnoClass\n", 4, "unit construct assignment")
    sub(r"(InfantryClass::construct_1\([\s\S]*?\);\n\s*)__p\n",
        r"\1__p as *mut TechnoClass\n", 2, "infantry construct assignment")
    sub(r"ObjectClass::Unlimbo\(\s*&raw mut \(\*obj\)",
        "ObjectClass::Unlimbo(obj as *mut ObjectClass", 4, "unlimbo obj")
    sub(r"Scan_Place_Object_160\(obj,",
        "Scan_Place_Object_160(obj as *mut ObjectClass,", 5, "scan place obj")
    sub(r"ObjectClass::What_Am_I\(&raw const \(\*techno\)\)",
        "ObjectClass::What_Am_I(techno as *const ObjectClass)", 2, "what am i techno")

    # sprintf %s arguments are CrtArg::Str (libcshim has no From for
    # string pointers); exit() lowers to cpp2rust_exit and strcat has no
    # libcshim spelling -- both are defined in GLOBALS below.
    crt_sites = (
        ("Box::new([(section).into()])", "Box::new([CrtArg::Str(section)])", 1),
        ("Box::new([(key).into(), (value).into()])",
         "Box::new([CrtArg::Str(key), CrtArg::Str(value)])", 1),
        ("Box::new([(root).into()])", "Box::new([CrtArg::Str(root)])", 3),
        ("""((*(unsafe { HouseTypeClass::As_Reference(house) }))
                        .IniName
                        .as_mut_ptr())
                    .into(),""",
         "CrtArg::Str((*(unsafe { HouseTypeClass::As_Reference(house) })).IniName.as_mut_ptr()),", 1),
    )
    for old, new, count in crt_sites:
        if text.count(old) != count:
            raise SystemExit("patch_ini_td_output: CrtArg site %d != %d: %r" % (text.count(old), count, old[:40]))
        text = text.replace(old, new)
    # The tail shift in WWWritePrivateProfileString is a memmove
    # (inistub.h:603); ptr::copy is the overlapping copy.
    memmove_old = "::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)"
    if text.count(memmove_old) != 1:
        raise SystemExit("patch_ini_td_output: WWWrite memmove site %d != 1" % text.count(memmove_old))
    text = text.replace(memmove_old, "::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)")

    text += GLOBALS
    Path(argv[2]).write_text(text)


if __name__ == "__main__":
    main(sys.argv)
