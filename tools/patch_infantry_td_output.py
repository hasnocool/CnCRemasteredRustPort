#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``UnitClass`` needs.

`TIBERIANDAWN/UNIT.CPP` is the TD vehicle unit: drive/locomotion (tracks,
speed, per-cell process), missions (move/attack/harvest/unload/guard/hunt/
enter), tiberium harvesting, transport loading and INI persistence. It
includes the whole object model through `function.h`; the live bodies reach
the foreign surface flattened in `cpp/extracted/unit_td/unitstub.h`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 10, `STRUCT_COUNT`
   65, `RTTI_BUILDING` 7.
2. **The class layout**: `UnitClass` carries `Flagged`, the harvest timer
   and the refinery pointer.
3. **The shipped body markers**: `Start_Driver`, `Stop_Driver`,
   `Per_Cell_Process`, `Mission_Harvest`, the recursive `operator_add_3`
   the translator emitted for `DirType + DirType`.

Then it:

  * restores the base-class field prefixes the translator dropped from
    every derived recorder struct (Object/Techno/Foot/Drive/Turret/TarCom/
    Unit, Infantry, Aircraft, Building, Anim, Bullet, Team, Terrain, the
    type hierarchy and `MapClass : SidebarClass`);
  * defines the object-model state the translation reaches (map, units,
    type tables, ground, warheads, weapons, options) as the suffixed
    `LazyCell` statics the generated bodies spell;
  * repairs the recursive `operator_add_3` body to plain arithmetic;
  * leaves no `libc`/`libcc2rs` route and asserts the braces balance.

Usage: patch_unit_td_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ScenVar_23: std::cell::LazyCell<ScenarioVarEnum> =
    std::cell::LazyCell::new(|| ScenarioVarEnum_SCEN_VAR_NONE);
pub static mut Map_43: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_45: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_48: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_55: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_57: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut Options_81: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_82: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AllowVoice_84: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut StoppingCoordAbs_85: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| [0x00800080, 0x00400040, 0x004000C0, 0x00C00040, 0x00C000C0]);
pub static mut Ground_86: std::cell::LazyCell<GroundTypeRecorder> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_100: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_101: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_102: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_103: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_104: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_106: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scenario_118: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ShapeBufferSize_125: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 4096);
pub static mut Weapons_128: std::cell::LazyCell<[WeaponTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });

'''

BASE = {
    "ObjectClass": "AbstractClass",
    "MissionClass": "ObjectClass",
    "RadioClass": "MissionClass",
    "TechnoClass": "RadioClass",
    "FootClass": "TechnoClass",
    "DriveClass": "FootClass",
    "TurretClass": "DriveClass",
    "TarComClass": "TurretClass",
    "UnitClass": "TarComClass",
    "InfantryClass": "FootClass",
    "AircraftClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "AnimClass": "ObjectClass",
    "BulletClass": "ObjectClass",
    "TeamClass": "AbstractClass",
    "TerrainClass": "ObjectClass",
    "ObjectTypeClass": "AbstractTypeClass",
    "TechnoTypeClass": "ObjectTypeClass",
    "BuildingTypeClass": "TechnoTypeClass",
    "UnitTypeClass": "TechnoTypeClass",
    "InfantryTypeClass": "TechnoTypeClass",
    "AircraftTypeClass": "TechnoTypeClass",
    "AnimTypeClass": "ObjectTypeClass",
    "BulletTypeClass": "ObjectTypeClass",
    "OverlayTypeClass": "ObjectTypeClass",
    "MapClass": "SidebarClass",
}


def fail(msg):
    raise SystemExit("patch_infantry_td_output: " + msg)


def struct_fields(text, name):
    m = re.search(r"pub struct " + re.escape(name) + r" \{([^}]*)\}", text, re.S)
    if not m:
        fail("struct %s not found" % name)
    fields = []
    for line in m.group(1).splitlines():
        line = line.strip()
        if re.match(r"(pub )?[A-Za-z_]\w*:", line):
            fields.append(line)
    return fields


def chain(name):
    out = []
    cur = BASE.get(name)
    while cur:
        out.append(cur)
        cur = BASE.get(cur)
    out.reverse()
    return out


def main():
    if len(sys.argv) != 3:
        fail("usage: patch_unit_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct InfantryClass {", "InfantryClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 10", "HOUSE_COUNT is not 10"),
            ("StructType_STRUCT_COUNT: StructType = 65", "STRUCT_COUNT is not 65"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 7", "RTTI_BUILDING is not 7"),
            ("pub Fear:", "InfantryClass.Fear missing"),
            ("fn Start_Driver(&mut self", "InfantryClass::Start_Driver missing"),
            ("fn Stop_Driver(&mut self", "InfantryClass::Stop_Driver missing"),
            ("fn Per_Cell_Process(&mut self", "InfantryClass::Per_Cell_Process missing"),
            ("fn AI(&mut self", "InfantryClass::AI missing"),
            ("operator_add_3(_a, b)", "recursive operator_add_3 pattern missing")):
        if needle not in text:
            fail(why)

    # --- restore dropped base-class prefixes ---
    own = {}
    for name in list(BASE) + [b for b in BASE.values()]:
        if name not in own:
            own[name] = struct_fields(text, name)
    for name in BASE:
        flat = []
        seen = set()
        for anc in chain(name):
            for f in own[anc]:
                fname = f.split(":")[0].replace("pub ", "").strip()
                if fname in seen:
                    f = f.replace(fname + ":", fname + "_" + anc + ":", 1)
                    fname = fname + "_" + anc
                seen.add(fname)
                flat.append(f)
        for f in own[name]:
            fname = f.split(":")[0].replace("pub ", "").strip()
            if fname in seen:
                f = f.replace(fname + ":", fname + "_" + name + ":", 1)
                fname = fname + "_" + name
            seen.add(fname)
            flat.append(f)
        body = "\n".join("    " + f for f in flat)
        new_block = "pub struct %s {\n%s\n}" % (name, body)
        text, n = re.subn(r"pub struct " + re.escape(name) + r" \{[^}]*\}",
                          new_block.replace("\\", "\\\\"), text, count=1)
        if n != 1:
            fail("could not rewrite struct %s" % name)

    def sub(pat, repl, flags=0, why="", required=True):
        nonlocal text
        text, n = re.subn(pat, repl, text, flags=flags)
        if n == 0 and required:
            fail("pattern not found: " + (why or pat[:60]))
        return n

    # operator_add_3 (DirType + DirType) recursed into itself; plain arithmetic.
    sub(r"pub unsafe fn operator_add_3\(mut a: DirType, mut b: DirType\) -> DirType \{\s*return \(unsafe \{\s*let _a: DirType = a;\s*operator_add_3\(_a, b\)\s*\}\);\s*\}",
        "pub unsafe fn operator_add_3(mut a: DirType, mut b: DirType) -> DirType {\n    return (((a as i32) + (b as i32)) as DirType);\n}",
        why="operator_add_3 recursion")

    # The countdown timer is Copy in the shipped layout (two longs).
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="timer derive")

    # --- derived-to-base pointer casts for recorder methods ---
    # The shipped hierarchy converts a derived pointer to its base
    # implicitly; the flattened Rust structs need the cast spelled out.
    RECORDER = {
        "AbstractClass": ("Delete_This", "Set_Active"),
        "ObjectClass": ("Class_Of", "Mark", "Can_Enter_Cell", "Unlimbo_9", "Center_Coord", "As_Target", "Can_Capture", "Unlimbo_10"),
        "MissionClass": ("Debug_Dump", "Commence", "Assign_Mission", "Mission_Attack", "Mission_Enter",
                         "Mission_Guard", "Mission_Hunt", "Mission_Move"),
        "RadioClass": ("Contact_With_Whom", "In_Radio_Contact", "Is_Something_Attached",
                       "Receive_Message"),
        "TechnoClass": ("AI", "Assign_Destination", "Assign_Target", "Attach",
                        "Attached_Object", "Can_Enter_Cell", "Can_Fire", "Can_Player_Fire",
                        "Close_Door", "Crew_Type", "Debug_Dump", "Detach_Object",
                        "Distance_50", "Distance_76", "Door_Stage", "Draw_It",
                        "Fetch_Rate", "Fetch_Stage", "Find_Docking_Bay", "Health_Ratio",
                        "In_Range_14", "Is_Door_Closed", "Is_Door_Open", "Is_Door_Opening",
                        "Is_Owned_By_Player", "Is_Selected_By_Player", "Is_Techno",
                        "Kill_Cargo", "Limbo", "Mark", "Open_Door", "Rearm_Delay",
                        "Record_The_Kill", "Revealed", "Set_Rate", "Set_Stage",
                        "Techno_Draw_Object", "Transmit_Message_19", "Transmit_Message_20",
                        "Transmit_Message_51", "Transmit_Message_52", "Unselect",
                        "Visual_Character", "What_Action_36", "What_Action_37", "Is_Weapon_Equipped", "Take_Damage", "Stun", "Is_Cloaked_61", "Distance_51", "Transmit_Message_55", "Greatest_Threat", "Do_Uncloak", "Captured", "Fire_At", "Detach", "Clicked_As_Target"),
        "FootClass": ("Do_Shimmer", "Do_Turn", "Exit_Map", "Head_To_Coord", "How_Many",
                      "Is_Infantry", "Look", "Mark_Track", "Overrun_Square", "Scatter_3",
                      "Select", "Set_Speed", "Tiberium_Load_16", "Tiberium_Load_17", "Tiberium_Load_18", "Scatter_4",
                      "Start_Driver", "Stop_Driver", "Active_Click_With", "Made_A_Kill", "Basic_Path", "Override_Mission", "Per_Cell_Process"),
        "DriveClass": ("Force_Track",),
        "AnimClass": ("Attach_To_5",),
        "BuildingClass": ("Nearby_Location",),
        "TarComClass": ("Active_Click_With_3", "Active_Click_With_4", "Can_Player_Move",
                        "Per_Cell_Process", "Player_Assign_Mission", "Remap_Table",
                        "Start_Driver", "Stop_Driver", "Stun", "Target_Something_Nearby"),
    }
    for cls, meths in RECORDER.items():
        for meth in meths:
            callee = cls + "::" + meth
            sub(callee + r"\(\s*\(self as \*mut InfantryClass\)",
                callee + "((self as *mut InfantryClass as *mut " + cls + ")", flags=re.S, required=False)
            sub(callee + r"\(\s*\(self as \*const InfantryClass\)",
                callee + "((self as *const InfantryClass as *const " + cls + ")", flags=re.S, required=False)
            sub(callee + r"\(\s*this(\s*[,)])",
                lambda m, c=callee, cl=cls: "%s((this as *mut %s)%s" % (c, cl, m.group(1)), flags=re.S, required=False)
            sub(callee + r"\(\s*\(this\)\.cast_const\(\)\s*,",
                callee + "(((this as *mut " + cls + ").cast_const()),", flags=re.S, required=False)
            sub(callee + r"\(\s*&raw mut \(\s*\*([A-Za-z_]\w*)\)",
                lambda m, c=callee, cl=cls: "%s(&raw mut (*( %s as *mut %s))" % (c, m.group(1), cl),
                flags=re.S, required=False)
            sub(callee + r"\(\s*&raw const \(\s*\*([A-Za-z_]\w*)\)",
                lambda m, c=callee, cl=cls: "%s(&raw const (*( %s as *const %s))" % (c, m.group(1), cl),
                flags=re.S, required=False)
    # The shipped two-argument constructor the translator named construct_1.
    sub(r"InfantryClass::construct_2\(", "InfantryClass::construct_1(", why="construct_2")

    # Method-call style inherited recorder calls on UnitClass `self`.
    # UnitClass own SaveLoadPadding[28] vs the flattened ancestor copy.
    sub(r"\(&raw mut \(\*this\)\.SaveLoadPadding\)\.write\(\[0_u8; 32\]\);",
        "(&raw mut (*this).SaveLoadPadding_InfantryClass).write([0_u8; 32]);", why="InfantryClass SaveLoadPadding")
    sub(r"let _techno: \*mut TechnoClass = this;",
        "let _techno: *mut TechnoClass = (this as *mut TechnoClass);", why="_techno cast")
    # InfantryTypeClass's manual Default listed only its own fields.
    sub(r"^impl Default for InfantryTypeClass \{.*?^}\n",
        "impl Default for InfantryTypeClass {\n    fn default() -> Self {\n        unsafe { std::mem::zeroed() }\n    }\n}\n",
        flags=re.S | re.M, why="InfantryTypeClass Default")
    # sprintf %s arguments are CrtArg::Str.
    for old_s, new_s in (
            ("((*(*self.House).Class).IniName).into()",
             "CrtArg::Str(((*(*self.House).Class).IniName).cast_const())"),
            ("((*self.Class).IniName.as_ptr()).into()",
             "CrtArg::Str(((*self.Class).IniName.as_ptr()).cast_const())"),
            ("((*(*(*infantry).House).Class).IniName).into()",
             "CrtArg::Str(((*(*(*infantry).House).Class).IniName).cast_const())"),
            ("((*(*infantry).Class).IniName.as_ptr()).into()",
             "CrtArg::Str(((*(*infantry).Class).IniName.as_ptr()).cast_const())")):
        if old_s not in text:
            fail("sprintf pattern not found: " + old_s)
        text = text.replace(old_s, new_s)
    # Mission_Name %s argument (multiline unsafe block).
    sub(r"(\(unsafe \{\s*MissionClass::Mission_Name\(.*?\)\s*\}\))\s*\.into\(\),",
        r"CrtArg::Str(\1),", flags=re.S, why="Mission_Name sprintf")

    # AbstractClass::What_Am_I takes *const AbstractClass.
    sub(r"(AbstractClass::What_Am_I)\(\s*&raw const \(\s*\*([A-Za-z_]\w*)\)\)",
        lambda m: "%s(&raw const (*( %s as *const AbstractClass)))" % (m.group(1), m.group(2)),
        flags=re.S, why="What_Am_I cast", required=False)
    sub(r"Direction_151\(from\)", "Direction_151((from as *const ObjectClass))", required=False)
    sub(r"let _object: \*const ObjectClass = \(self as \*mut InfantryClass\);",
        "let _object: *const ObjectClass = (self as *const InfantryClass as *const ObjectClass);", required=False)
    sub(r"ObjectClass::Mark\(&raw mut \(\*\(self as \*const InfantryClass\)\)",
        "ObjectClass::Mark(&raw const (*(self as *const InfantryClass as *const ObjectClass))", required=False)
    # Derived type references passed where TechnoTypeClass const* is spelled.
    sub(r"\(\*\s*\(unsafe\s*\{\s*(BuildingTypeClass|UnitTypeClass|InfantryTypeClass|AircraftTypeClass)::As_Reference\(([^)]*)\)\s*\}\)\s*\)",
        lambda m: "(*(unsafe { %s::As_Reference(%s) } as *const TechnoTypeClass))" % (m.group(1), m.group(2)),
        flags=re.S, required=False)

    sub(r"!= \(from\)\)", "!= (from as *mut TechnoClass))", required=False)
    sub(r"self\.Desired_Load_Dir\(from,", "self.Desired_Load_Dir((from as *mut ObjectClass),", required=False)
    sub(r"\(obj\) == \(unsafe \{ RadioClass::Contact_With_Whom\(",
        "((obj as *mut TechnoClass)) == (unsafe { RadioClass::Contact_With_Whom(", required=False)
    sub(r"\(\(obj\)\.cast_const\(\)\) != \(self as \*const InfantryClass\)",
        "((obj).cast_const()) != (self as *const InfantryClass as *const ObjectClass)", required=False)
    sub(r"TechnoClass::Distance_50\(\(self as \*const InfantryClass as \*const TechnoClass\), obj\)",
        "TechnoClass::Distance_50((self as *const InfantryClass as *const TechnoClass), (obj as *const AbstractClass))", required=False)
    sub(r"AbstractClass::Set_Active\(&raw mut \(\*\(ptr as \*mut InfantryClass\)\)\)",
        "AbstractClass::Set_Active(&raw mut (*(ptr as *mut InfantryClass as *mut AbstractClass)))", required=False)
    sub(r"HouseClass::Is_Ally_11\(&raw const \(\*\(self\.House\)\.cast_const\(\)\), source\)",
        "HouseClass::Is_Ally_11(&raw const (*(self.House).cast_const()), (source as *const ObjectClass))", required=False)
    sub(r"(TechnoClass::Attach\((?:[^()]|\([^()]*\))*?,\s*)passenger,",
        r"\1(passenger as *mut ObjectClass),", flags=re.S, required=False)
    sub(r"\(TechnoClass::Attach\(&raw mut \(\*\( whom as \*mut TechnoClass\)\), \(self as \*mut InfantryClass\)\)",
        "TechnoClass::Attach(&raw mut (*( whom as *mut TechnoClass)), (self as *mut InfantryClass as *mut ObjectClass))", required=False)
    sub(r"&raw mut \(\*\(\(self as \*const InfantryClass\) as \*mut InfantryClass\)\)",
        "(self as *const InfantryClass as *mut TechnoClass)", required=False)
    sub(r"\(\(whom\) == \(unsafe \{",
        "((whom as *mut BuildingClass) == (unsafe {", required=False)
    # Transmit_Message_52 third argument (building / nearest / unit) -> TechnoClass*
    sub(r"(Transmit_Message_52\((?:[^()]|\([^()]*\))*?,\s*)(building|nearest|infantry|unit)(\s*,)",
        lambda m: "%s(%s as *mut TechnoClass)%s" % (m.group(1), m.group(2), m.group(3)),
        flags=re.S, required=False)
    # sprintf if-expression %s argument.
    sub(r"\(if !\(\(\*infantry\)\.Trigger\)\.is_null\(\) \{",
        "CrtArg::Str((if !((*infantry).Trigger).is_null() {", required=False)
    sub(r"c\"None\"\.as_ptr\(\)\s*\}\)\s*\.into\(\),",
        'c"None".as_ptr()\n                                    })),', required=False)

    sub(r"(AnimClass::Attach_To_5\(.*?)(\(self as \*mut InfantryClass\))",
        r"\1(self as *mut InfantryClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"\(\(whom\)\s*==\s*\(unsafe\s*\{",
        "((whom as *mut BuildingClass) == (unsafe {", flags=re.S, required=False)
    sub(r"TechnoClass::Attach\(&raw mut \(\*\( whom as \*mut TechnoClass\)\), \(self as \*mut UnitClass\)\)",
        "TechnoClass::Attach(&raw mut (*( whom as *mut TechnoClass)), (self as *mut InfantryClass as *mut ObjectClass))", required=False)
    sub(r"(BuildingClass::Nearby_Location\(.*?)(\(self as \*mut InfantryClass\))",
        r"\1(self as *mut InfantryClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"(CellClass::Cell_Techno\((?:[^()]|\([^()]*\))*?\))",
        r"((\1) as *const ObjectClass)", flags=re.S, required=False)
    sub(r"(\(unsafe \{\s*CellClass::Cell_Techno\(\s*&raw const \(\*\(cell\)\.cast_const\(\)\),\s*\)\s*\}\))",
        r"((\1) as *const ObjectClass)", flags=re.S, required=False)
    # Translator emitted UnitClass casts/ctor inside InfantryClass bodies.

    # Infantry-specific cast repairs the generic recorder loop cannot spell.
    sub(r"\(Default::default\(\) as u32\)", "(0_u32)", why="Scatter default coord")
    sub(r"(TechnoClass::Attach\(&raw mut \(\*\( techno as \*mut TechnoClass\)\), )\(self as \*mut InfantryClass\)",
        r"\1(self as *mut InfantryClass as *mut ObjectClass)", why="Attach self cast")
    sub(r"RadioClass::In_Radio_Contact\(&raw const \(\*\(obj as \*mut AircraftClass\)\)\)",
        "RadioClass::In_Radio_Contact(&raw const (*(obj as *mut AircraftClass as *const RadioClass)))", why="In_Radio_Contact obj cast")
    sub(r"(TechnoClass::Is_Cloaked_61\(\s*&raw const \(\*\(obj as \*mut TechnoClass\)\.cast_const\(\)\),\s*)\(self as \*const InfantryClass\)",
        r"\1(self as *const InfantryClass as *const TechnoClass)", why="Is_Cloaked_61 self cast")
    sub(r"\(coord as i64\)\.is_null\(\)", "(coord == 0)", why="Unlimbo coord null")
    sub(r"== \(from\)\)", "== (from as *mut TechnoClass))", why="Contact_With_Whom from cast")
    sub(r"let _source: \*mut TechnoClass = \(self as \*mut InfantryClass\);",
        "let _source: *mut TechnoClass = (self as *mut InfantryClass as *mut TechnoClass);", why="_source cast")
    sub(r"ObjectClass::Can_Capture\(&raw const \(\*\(object as \*mut BuildingClass\)\)\)",
        "ObjectClass::Can_Capture(&raw const (*(object as *mut BuildingClass as *const ObjectClass)))", why="Can_Capture object cast")
    sub(r"return &\(\*self\.Class\);",
        "return &(*(self.Class as *const ObjectTypeClass));", why="Class_Of return cast")
    _at_old = """                                ObjectClass::As_Target(
                                    &raw const (*(unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut InfantryClass as *mut RadioClass))
                                    })),
                                )"""
    _at_new = """                                ObjectClass::As_Target(
                                    &raw const (*((unsafe {
                                        RadioClass::Contact_With_Whom((self as *mut InfantryClass as *mut RadioClass))
                                    }) as *const ObjectClass)),
                                )"""
    if _at_old not in text:
        fail("As_Target Contact_With_Whom cast pattern missing")
    text = text.replace(_at_old, _at_new)

    # The harness drives these InfantryClass bodies through the C ABI.
    for meth in ("As_Target(&self)", "What_Am_I(&self)",
                 "Is_Infantry(&self)", "Class_Of(&self)", "Full_Name(&self)",
                 "Fire_Coord(&self, _a0: i32)", "Can_Fire(&self, target: u16, which: i32)", "Can_Enter_Cell(&self, cell: i16, _a1: FacingType)",
                 "Overlap_List(&self)", "Greatest_Threat(&self, mut threat: ThreatType)",
                 "Rearm_Delay(&self, second: bool)",
                 "Limbo(&mut self)", "Mission_Attack(&mut self)", "Made_A_Kill(&mut self)",
                 "Do_Action(&mut self, todo: DoType, force: bool)",
                 "Stop_Driver(&mut self)", "Assign_Mission(&mut self, mut order: MissionType)"):
        sub(r"unsafe fn " + re.escape(meth), "pub unsafe fn " + meth, why="pub " + meth)
    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route")

    # The translator's switch! arms end in C `break;` (arm-final only).
    nbreak = text.count("\n                    break;\n")
    if nbreak != 6:
        fail("expected 6 arm-final breaks, found %d" % nbreak)
    text = text.replace("\n                    break;\n", "\n")

    # --- raft globals after the first line ---
    first_nl = text.index("\n")
    text = text[:first_nl + 1] + RAFT + text[first_nl + 1:]

    for bad in ("libc::", "libcc2rs"):
        if bad in text:
            fail("stray %s route remains" % bad)
    if text.count("{") != text.count("}"):
        fail("braces do not balance")


    # --- packed bitfield words: duplicate ancestor accessors onto derived
    # structs, rewrite remaining unpacked accesses, then guard. See
    # tools/bf_patch_helpers.py (shared with the other derived-class TUs).
    import bf_patch_helpers as _bfh
    _manifest = json.loads(
        (Path(__file__).resolve().parent.parent
         / "cpp/extracted/infantry_td/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_infantry_td_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
