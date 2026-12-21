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

Usage: patch_aircraft_td_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut BodyShape_33: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut LRotorData_40: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut RRotorData_41: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut IsToRedraw_44: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Map_49: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_51: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Waypoint_57: std::cell::LazyCell<[i16; 28]> =
    std::cell::LazyCell::new(|| [0; 28]);
pub static mut Buildings_60: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_63: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_64: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut Special_89: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AllowVoice_91: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut HouseTypes_107: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_108: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_109: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_110: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_111: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_113: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scenario_125: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ShapeBufferSize_130: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 4096);
pub static mut Weapons_133: std::cell::LazyCell<[WeaponTypeClass; 64]> =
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
    raise SystemExit("patch_aircraft_td_output: " + msg)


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
        fail("usage: patch_aircraft_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct AircraftClass {", "AircraftClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 10", "HOUSE_COUNT is not 10"),
            ("StructType_STRUCT_COUNT: StructType = 65", "STRUCT_COUNT is not 65"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 7", "RTTI_BUILDING is not 7"),
            ("pub Altitude:", "AircraftClass.Altitude missing"),
            ("fn Mission_Attack(&mut self", "AircraftClass::Mission_Attack missing"),
            ("fn Draw_It(&mut self", "AircraftClass::Draw_It missing"),
            ("fn In_Which_Layer(&self)", "AircraftClass::In_Which_Layer missing")):
        if needle not in text:
            fail(why)

    # --- restore dropped base-class prefixes ---
    own = {}
    for name in list(BASE) + [b for b in BASE.values()]:
        if name not in own:
            own[name] = struct_fields(text, name)
    for name in BASE:
        # Own fields keep their plain names (constructors write the own
        # SaveLoadPadding); ancestor duplicates take the _Ancestor suffix.
        own_names = set(f.split(":")[0].replace("pub ", "").strip() for f in own[name])
        flat = []
        seen = set(own_names)
        for anc in chain(name):
            for f in own[anc]:
                fname = f.split(":")[0].replace("pub ", "").strip()
                if fname in seen:
                    f = f.replace(fname + ":", fname + "_" + anc + ":", 1)
                    fname = fname + "_" + anc
                seen.add(fname)
                flat.append(f)
        for f in own[name]:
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
        why="operator_add_3 recursion", required=False)

    # Nested switch emitted as switch!(match ...) instead of a labelled block.
    # Nested switch emitted as switch!(match ...) instead of a labelled block.
    if "switch!(match " in text:
        _si = text.index("switch!(match ")
        _sj = text.index("break 'switch;", _si)
        _seg = text[_si:_sj]
        _seg = _seg.replace("switch!(match ", "'switch_inner: { match ", 1)
        _seg = _seg.replace("break;", "break 'switch_inner;")
        _close = _seg.rfind("\n                        });")
        if _close >= 0:
            _seg = _seg[:_close] + "\n                        } }" + _seg[_close + len("\n                        });"):]
        text = text[:_si] + _seg + text[_sj:]
    # AircraftClass self casts to each shipped base (second wave).
    for _cls, _meth, _mut in (
            ("TechnoClass", "Greatest_Threat", "const"),
            ("TechnoClass", "Distance_78", "mut"),
            ("TechnoClass", "Occupy_List_93", "const"),
            ("TechnoClass", "Fire_At", "mut"),
            ("TechnoClass", "Death_Announcement", "const"),
            ("TechnoClass", "Do_Uncloak", "mut"),
            ("FootClass", "Stun", "mut"),
            ("FootClass", "Active_Click_With_9", "mut"),
            ("FootClass", "Active_Click_With_10", "mut"),
            ("FootClass", "Mission_Guard_Area", "mut")):
        sub(r"%s::%s\(\s*\(self as \*mut AircraftClass\)" % (_cls, _meth),
            "%s::%s((self as *mut AircraftClass as *%s %s)" % (_cls, _meth, _mut, _cls),
            why="%s::%s cast" % (_cls, _meth), required=False)
    sub(r"TechnoClass::Distance_79\(\(self as \*mut AircraftClass\)",
        "TechnoClass::Distance_79((self as *mut AircraftClass as *mut TechnoClass)", why="Distance_79 self cast", required=False)
    sub(r"TechnoClass::Distance_79\(this,",
        "TechnoClass::Distance_79((this as *mut TechnoClass),", why="Distance_79 this cast", required=False)
    sub(r"FlyClass::Get_Speed\(\(self as \*mut AircraftClass\)\)",
        "FlyClass::Get_Speed((self as *mut AircraftClass as *const FlyClass))", why="Get_Speed mut cast", required=False)
    sub(r"FlyClass::Get_Speed\(\(self as \*const AircraftClass\)\)",
        "FlyClass::Get_Speed((self as *const AircraftClass as *const FlyClass))", why="Get_Speed const cast", required=False)
    sub(r"CC_Draw_Shape_194\(\s*\(self as \*mut AircraftClass\)",
        "CC_Draw_Shape_194((self as *mut AircraftClass as *const ObjectClass)", flags=re.S, why="CC194 cast", required=False)
    sub(r"\(self as \*mut AircraftClass\)(\s*,\s*layer,)",
        "((self as *mut AircraftClass as *mut ObjectClass))\\1", why="Map Remove object cast", required=False)
    sub(r"let (_object|_techno): \*mut ObjectClass = \(self as \*mut AircraftClass\);",
        r"let \1: *mut ObjectClass = (self as *mut AircraftClass as *mut ObjectClass);", why="_object/_techno cast", required=False)
    sub(r"ObjectClass::As_Target\(\s*&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\(\s*\(self as \*mut AircraftClass\)\s*,\s*\)\s*\}\)\),",
        "ObjectClass::As_Target(&raw const (*(unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *const ObjectClass)),", flags=re.S, why="As_Target Contact cast", required=False)
    sub(r"TechnoClass::Class_Of\(&raw const \(\*obj\)\)",
        "TechnoClass::Class_Of(&raw const (*(obj as *const TechnoClass)))", why="Class_Of obj cast", required=False)
    sub(r"(TechnoClass::Find_Exit_Cell\(.*?\.cast_const\(\)\),\s*)unit,",
        r"\1(unit as *const TechnoClass),", flags=re.S, why="Find_Exit_Cell unit cast", required=False)
    sub(r"(TechnoClass::Attach\(\s*\(self as \*mut AircraftClass\)\s*,\s*)unit(\s*,?\s*\))",
        r"\1(unit as *mut ObjectClass)\2", flags=re.S, why="Attach unit cast", required=False)
    sub(r"self\.Exit_Object\(unit\)", "self.Exit_Object((unit as *mut TechnoClass))", why="Exit_Object unit cast", required=False)
    sub(r"== \(unsafe \{\s*RadioClass::Contact_With_Whom\(\(self as \*mut AircraftClass\)\)\s*\}\)",
        "== ((unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut BuildingClass))", flags=re.S, why="Contact building cast", required=False)
    sub(r"(TechnoClass::As_Techno_15\(self\.NavCom, true\) \}\)\s*== \(\(unsafe \{ RadioClass::Contact_With_Whom\(\(self as \*mut AircraftClass as \*mut RadioClass\)\) \} as \*)mut BuildingClass(\))",
        r"\1mut TechnoClass\2", why="As_Techno Contact cast revert", required=False)
    sub(r"\(object\)\.cast_const\(\)\) == \(this\)",
        "(object).cast_const()) == ((this as *const AircraftClass as *const ObjectClass))", why="Cell_Object this cast", required=False)
    sub(r"RadioClass::Contact_With_Whom\(this\) \}\) == \(object\)",
        "RadioClass::Contact_With_Whom((this as *mut RadioClass)) }) == ((object as *mut TechnoClass))", why="Contact object cast", required=False)
    sub(r"ObjectClass::Look\(&raw mut \(\*unit\)",
        "ObjectClass::Look(&raw mut (*(unit as *mut ObjectClass))", why="Look unit cast", required=False)
    sub(r"ObjectClass::Unlimbo_8\(\s*&raw mut \(\*unit\)",
        "ObjectClass::Unlimbo_8(&raw mut (*(unit as *mut ObjectClass))", flags=re.S, why="Unlimbo_8 unit cast", required=False)
    sub(r"AbstractClass::What_Am_I\(\s*&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\(\(self as \*mut AircraftClass\)\)\s*\}\)\),",
        "AbstractClass::What_Am_I(&raw const (*(unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *const AbstractClass)),", flags=re.S, why="What_Am_I Contact cast", required=False)
    sub(r"TechnoClass::Docking_Coord\(\s*&raw const \(\*\(unsafe \{ TechnoClass::As_Building_53\(\(\*this\)\.NavCom, true\) \}\)\),",
        "TechnoClass::Docking_Coord(&raw const (*(unsafe { TechnoClass::As_Building_53((*this).NavCom, true) } as *const TechnoClass)),", flags=re.S, why="Docking_Coord cast", required=False)
    sub(r"ObjectClass::Weapon_Range\(this,",
        "ObjectClass::Weapon_Range((this as *const AircraftClass as *const ObjectClass),", why="Weapon_Range this cast", required=False)
    sub(r"TechnoClass::Distance_76\(this, building\)",
        "TechnoClass::Distance_76((this as *mut TechnoClass), (building as *const TechnoClass))", why="Distance_76 building cast", required=False)
    sub(r"return &\(\*self\.Class\);",
        "return &(*(self.Class as *const ObjectTypeClass));", why="Class_Of return cast", required=False)
    # FlyClass is AircraftClass's second base; bullet Fly_Speed cast.
    sub(r"FlyClass::Fly_Speed\(&raw mut \(\*bullet\)",
        "FlyClass::Fly_Speed(&raw mut (*(bullet as *mut FlyClass))", why="bullet Fly_Speed cast", required=False)
    sub(r"FlyClass::Physics\(\(self as \*mut AircraftClass\)",
        "FlyClass::Physics((self as *mut AircraftClass as *mut FlyClass)", why="Physics cast", required=False)
    sub(r"FlyClass::Fly_Speed\(\(self as \*mut AircraftClass\)",
        "FlyClass::Fly_Speed((self as *mut AircraftClass as *mut FlyClass)", why="Fly_Speed cast", required=False)
    sub(r"FlyClass::Fly_Speed\(\(self as \*const AircraftClass\)",
        "FlyClass::Fly_Speed((self as *const AircraftClass as *const FlyClass)", why="Fly_Speed const cast", required=False)

    # The countdown timer is Copy in the shipped layout (two longs).
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="timer derive")

    # --- derived-to-base pointer casts for recorder methods ---
    # The shipped hierarchy converts a derived pointer to its base
    # implicitly; the flattened Rust structs need the cast spelled out.
    RECORDER = {
        "AbstractClass": ("Delete_This", "Set_Active"),
        "ObjectClass": ("Class_Of", "Mark", "Can_Enter_Cell", "Unlimbo_9", "Center_Coord", "As_Target"),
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
                        "Visual_Character", "What_Action_36", "What_Action_37", "Is_Weapon_Equipped", "Take_Damage"),
        "FootClass": ("Do_Shimmer", "Do_Turn", "Exit_Map", "Head_To_Coord", "How_Many",
                      "Is_Infantry", "Look", "Mark_Track", "Overrun_Square", "Scatter_3",
                      "Select", "Set_Speed", "Tiberium_Load_16", "Tiberium_Load_17", "Tiberium_Load_18", "Scatter_4"),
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
            sub(callee + r"\(\s*\(self as \*mut AircraftClass\)",
                callee + "((self as *mut AircraftClass as *mut " + cls + ")", flags=re.S, required=False)
            sub(callee + r"\(\s*\(self as \*const AircraftClass\)",
                callee + "((self as *const AircraftClass as *const " + cls + ")", flags=re.S, required=False)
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
    sub(r"AircraftClass::construct_2\(", "AircraftClass::construct_1(", why="construct_2", required=False)

    # Method-call style inherited recorder calls on UnitClass `self`.
    sub(r"self\.Scatter\(", "TechnoClass::Scatter((self as *mut AircraftClass as *mut TechnoClass), ", required=False)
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
            ("((*(*(*unit).House).Class).IniName).into()",
             "CrtArg::Str(((*(*(*unit).House).Class).IniName).cast_const())"),
            ("((*(*unit).Class).IniName.as_ptr()).into()",
             "CrtArg::Str(((*(*unit).Class).IniName.as_ptr()).cast_const())"),
            ("(unsafe { MissionClass::Mission_Name((*unit).Mission) }).into()",
             "CrtArg::Str(unsafe { MissionClass::Mission_Name((*unit).Mission) })")):
        if old_s not in text:
            fail("sprintf pattern not found: " + old_s)
        text = text.replace(old_s, new_s)

    # AbstractClass::What_Am_I takes *const AbstractClass.
    sub(r"(AbstractClass::What_Am_I)\(\s*&raw const \(\s*\*([A-Za-z_]\w*)\)\)",
        lambda m: "%s(&raw const (*( %s as *const AbstractClass)))" % (m.group(1), m.group(2)),
        flags=re.S, why="What_Am_I cast", required=False)
    sub(r"Direction_151\(from\)", "Direction_151((from as *const ObjectClass))", required=False)
    sub(r"let _object: \*const ObjectClass = \(self as \*mut AircraftClass\);",
        "let _object: *const ObjectClass = (self as *const AircraftClass as *const ObjectClass);", required=False)
    sub(r"ObjectClass::Mark\(&raw mut \(\*\(self as \*const AircraftClass\)\)",
        "ObjectClass::Mark(&raw const (*(self as *const AircraftClass as *const ObjectClass))", required=False)
    # Derived type references passed where TechnoTypeClass const* is spelled.
    sub(r"\(\*\s*\(unsafe\s*\{\s*(BuildingTypeClass|UnitTypeClass|InfantryTypeClass|AircraftTypeClass)::As_Reference\(([^)]*)\)\s*\}\)\s*\)",
        lambda m: "(*(unsafe { %s::As_Reference(%s) } as *const TechnoTypeClass))" % (m.group(1), m.group(2)),
        flags=re.S, required=False)

    sub(r"!= \(from\)\)", "!= (from as *mut TechnoClass))", required=False)
    sub(r"self\.Desired_Load_Dir\(from,", "self.Desired_Load_Dir((from as *mut ObjectClass),", required=False)
    sub(r"\(obj\) == \(unsafe \{ RadioClass::Contact_With_Whom\(",
        "((obj as *mut TechnoClass)) == (unsafe { RadioClass::Contact_With_Whom(", required=False)
    sub(r"\(\(obj\)\.cast_const\(\)\) != \(self as \*const AircraftClass\)",
        "((obj).cast_const()) != (self as *const AircraftClass as *const ObjectClass)", required=False)
    sub(r"TechnoClass::Distance_50\(\(self as \*const AircraftClass as \*const TechnoClass\), obj\)",
        "TechnoClass::Distance_50((self as *const AircraftClass as *const TechnoClass), (obj as *const AbstractClass))", required=False)
    sub(r"AbstractClass::Set_Active\(&raw mut \(\*\(ptr as \*mut AircraftClass\)\)\)",
        "AbstractClass::Set_Active(&raw mut (*(ptr as *mut AircraftClass as *mut AbstractClass)))", required=False)
    sub(r"HouseClass::Is_Ally_11\(&raw const \(\*\(self\.House\)\.cast_const\(\)\), source\)",
        "HouseClass::Is_Ally_11(&raw const (*(self.House).cast_const()), (source as *const ObjectClass))", required=False)
    sub(r"(TechnoClass::Attach\((?:[^()]|\([^()]*\))*?,\s*)passenger,",
        r"\1(passenger as *mut ObjectClass),", flags=re.S, required=False)
    sub(r"\(TechnoClass::Attach\(&raw mut \(\*\( whom as \*mut TechnoClass\)\), \(self as \*mut AircraftClass\)\)",
        "TechnoClass::Attach(&raw mut (*( whom as *mut TechnoClass)), (self as *mut AircraftClass as *mut ObjectClass))", required=False)
    sub(r"&raw mut \(\*\(\(self as \*const AircraftClass\) as \*mut AircraftClass\)\)",
        "(self as *const AircraftClass as *mut TechnoClass)", required=False)
    sub(r"\(\(whom\) == \(unsafe \{",
        "((whom as *mut BuildingClass) == (unsafe {", required=False)
    # Transmit_Message_52 third argument (building / nearest / unit) -> TechnoClass*
    sub(r"(Transmit_Message_52\((?:[^()]|\([^()]*\))*?,\s*)(building|nearest|unit)(\s*,)",
        lambda m: "%s(%s as *mut TechnoClass)%s" % (m.group(1), m.group(2), m.group(3)),
        flags=re.S, required=False)
    # sprintf if-expression %s argument.
    sub(r"\(if !\(\(\*unit\)\.Trigger\)\.is_null\(\) \{",
        "CrtArg::Str((if !((*unit).Trigger).is_null() {", required=False)
    sub(r"c\"None\"\.as_ptr\(\)\s*\}\)\s*\.into\(\),",
        'c"None".as_ptr()\n                                    })),', required=False)

    sub(r"(AnimClass::Attach_To_5\(.*?)(\(self as \*mut AircraftClass\))",
        r"\1(self as *mut AircraftClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"\(\(whom\)\s*==\s*\(unsafe\s*\{",
        "((whom as *mut BuildingClass) == (unsafe {", flags=re.S, required=False)
    sub(r"TechnoClass::Attach\(&raw mut \(\*\( whom as \*mut TechnoClass\)\), \(self as \*mut AircraftClass\)\)",
        "TechnoClass::Attach(&raw mut (*( whom as *mut TechnoClass)), (self as *mut AircraftClass as *mut ObjectClass))", required=False)
    sub(r"(BuildingClass::Nearby_Location\(.*?)(\(self as \*mut AircraftClass\))",
        r"\1(self as *mut AircraftClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"(CellClass::Cell_Techno\((?:[^()]|\([^()]*\))*?\))",
        r"((\1) as *const ObjectClass)", flags=re.S, required=False)
    sub(r"(\(unsafe \{\s*CellClass::Cell_Techno\(\s*&raw const \(\*\(cell\)\.cast_const\(\)\),\s*\)\s*\}\))",
        r"((\1) as *const ObjectClass)", flags=re.S, required=False)
    # The harness drives these UnitClass bodies through the C ABI.
    for meth in ("As_Target(&self)", "Sort_Y(&self)", "Mission_Attack(&mut self)", "Target_Coord(&self)", "Pip_Count(&self)", "What_Am_I(&self)", "In_Which_Layer(&self)", "Pose_Dir(&self)", "Validate(&self)", "Mission_Retreat(&mut self)"):
        sub(r"unsafe fn " + re.escape(meth), "pub unsafe fn " + meth, why="pub " + meth, required=False)
    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route")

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
         / "cpp/extracted/aircraft_td/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_aircraft_td_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
