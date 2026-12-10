#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Red Alert reinforcements translation.

Asserts the generated shape, then:
1. restores the flattened base fields the translator drops from derived
   structs (Object/Techno/Foot fields in Foot/Unit/Aircraft/Building/
   Infantry; TechnoType fields in Unit/Aircraft type classes), in shipped
   declaration order;
2. casts flattened base pointers at Object/Techno call sites and the
   Next/return assignments the translator leaves ill-typed;
3. routes `delete` sites (lowered to Box drops) to the recorder deletes
   matching `reinfstub.cpp`'s member operator deletes, by variable;
4. routes globals (Map, Scen, PlayerPtr, ScenarioInit inc/dec, IsTanyaDead,
   Aircraft list) and stub methods (Create_One_Of, As_Reference,
   Get_Quantity, As_Pointer, TeamClass, Techno methods, Map/Cell/Aircraft
   helpers, Random_Pick, Speak) onto `crate::rec_*` impls added here;
5. restores the shipped TeamTypeClass default construction in
   Create_Special_Reinforcement (Origin=-1, IsReinforcable=true).

Usage: patch_reinf_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

OBJ_FIELDS = "    pub Next: *mut ObjectClass,\n    pub Strength: i32,\n    pub RTTI: RTTIType,\n    pub Coord: u32,\n"
TECHNO_FIELDS = "    pub IsALoaner: u32,\n    pub IsLocked: u32,\n    pub House: *mut HouseClass,\n    pub TypePtr: *const TechnoTypeClass,\n"
TYPE_FIELDS = "    pub MaxPassengersValue: i32,\n    pub Speed: SpeedType,\n    pub IsTransporter: u32,\n    pub TypeRTTI: RTTIType,\n"

STRUCT_INSERTS = (
    ("pub struct UnitTypeClass {\n    pub Type: UnitType,\n}",
     "pub struct UnitTypeClass {\n" + TYPE_FIELDS + "    pub Type: UnitType,\n}"),
    ("pub struct AircraftTypeClass {\n    pub Type: AircraftType,",
     "pub struct AircraftTypeClass {\n" + TYPE_FIELDS + "    pub Type: AircraftType,"),
    ("pub struct TechnoClass {\n    pub IsALoaner: u32,",
     "pub struct TechnoClass {\n" + OBJ_FIELDS + "    pub IsALoaner: u32,"),
    ("pub struct FootClass {\n    pub IsInitiated: u32,\n}",
     "pub struct FootClass {\n" + OBJ_FIELDS + TECHNO_FIELDS + "    pub IsInitiated: u32,\n}"),
    ("pub struct UnitClass {\n    pub Class: *const UnitTypeClass,\n}",
     "pub struct UnitClass {\n" + OBJ_FIELDS + TECHNO_FIELDS +
     "    pub IsInitiated: u32,\n    pub Class: *const UnitTypeClass,\n}"),
    ("pub struct AircraftClass {\n    pub Class: *const AircraftTypeClass,",
     "pub struct AircraftClass {\n" + OBJ_FIELDS + TECHNO_FIELDS +
     "    pub IsInitiated: u32,\n    pub Class: *const AircraftTypeClass,"),
    ("pub struct BuildingClass {}",
     "pub struct BuildingClass {\n" + OBJ_FIELDS + TECHNO_FIELDS + "}"),
    ("pub struct InfantryClass {}",
     "pub struct InfantryClass {\n" + OBJ_FIELDS + TECHNO_FIELDS +
     "    pub IsInitiated: u32,\n}"),
)

IMPLS = """
impl TechnoTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, house: *mut HouseClass) -> *mut FootClass {
        crate::rec_create_one_of(house)
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(type_: AircraftType) -> *mut AircraftTypeClass {
        crate::rec_aircraft_type_ptr(type_)
    }
}
impl HouseClass {
    pub unsafe fn Get_Quantity(this: *const Self, type_: StructType) -> i32 {
        crate::rec_get_quantity(type_)
    }
    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        crate::rec_house_as_pointer(house)
    }
}
impl TeamClass {
    pub unsafe fn construct(this: *mut Self, teamtype: *const TeamTypeClass, house: *mut HouseClass) {
        crate::rec_team_construct(teamtype, house)
    }
    pub unsafe fn Force_Active(this: *mut Self) {
        crate::rec_team_force_active()
    }
    pub unsafe fn Add(this: *mut Self, foot: *mut FootClass) -> bool {
        crate::rec_team_add(foot)
    }
}
impl TechnoClass {
    pub unsafe fn Exit_Object(this: *mut Self, techno: *mut TechnoClass) -> i32 {
        crate::rec_exit_object(techno)
    }
    pub unsafe fn Attach(this: *mut Self, foot: *mut FootClass) {
        crate::rec_attach(this, foot)
    }
    pub unsafe fn Assign_Mission(this: *mut Self, mission: MissionType) {
        crate::rec_assign_mission(mission)
    }
    pub unsafe fn Assign_Destination(this: *mut Self, target: u32) {
        crate::rec_assign_destination(target)
    }
    pub unsafe fn Assign_Target(this: *mut Self, target: u32) {
        crate::rec_assign_target(target)
    }
    pub unsafe fn Commence(this: *mut Self) {
        crate::rec_commence()
    }
    pub unsafe fn Unlimbo(this: *mut Self, coord: u32, dir: DirType) -> bool {
        crate::rec_unlimbo(coord, dir)
    }
    pub unsafe fn Can_Enter_Cell(this: *mut Self, cell: i16, facing: FacingType) -> MoveType {
        crate::rec_can_enter_cell(cell)
    }
}
impl CellClass {
    pub unsafe fn Adjacent_Cell(this: *const Self, facing: FacingType) -> *mut CellClass {
        crate::rec_cell_adjacent(this.cast_mut(), facing)
    }
    pub unsafe fn Is_Generally_Clear(this: *mut Self) -> bool {
        crate::rec_cell_generally_clear()
    }
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, cell: i16) -> *mut CellClass {
        crate::rec_map_cell(cell)
    }
    pub unsafe fn Calculated_Cell(this: *mut Self, source: SourceType, house: HousesType) -> i16 {
        crate::rec_map_calculated_cell(source, house as i32, -99, -99)
    }
    pub unsafe fn In_Radar(this: *const Self, cell: i16) -> bool {
        crate::rec_map_in_radar(cell)
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(type_: UnitType) -> *const TechnoTypeClass {
        crate::rec_unit_type_as_reference(type_) as *const TechnoTypeClass
    }
}
impl AircraftClass {
    pub unsafe fn Find_Docking_Bay(this: *const Self, type_: StructType, keeponly: bool) -> *const BuildingClass {
        crate::rec_find_docking_bay(type_, keeponly)
    }
    pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        crate::rec_something_attached()
    }
    pub unsafe fn Greatest_Threat(this: *mut Self, threat: i32) -> u32 {
        crate::rec_greatest_threat(threat)
    }
    pub unsafe fn Set_Reinforcement_Delay(this: *mut Self, delay: i64) {
        crate::rec_set_reinforcement_delay(delay)
    }
}
impl BuildingClass {
    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        crate::rec_docking_coord()
    }
    pub unsafe fn As_Target(this: *const Self) -> u32 {
        crate::rec_building_as_target()
    }
}
impl AircraftList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        crate::rec_aircraft_count()
    }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut AircraftClass {
        crate::rec_aircraft_ptr(index)
    }
}
impl TeamTypeClass {
    pub unsafe fn construct(this: *mut Self) {
        // Shipped defaults (TEAMTYPE.CPP:162-179) for the reached fields.
        (&raw mut (*this).IniName).write([0; 16]);
        (&raw mut (*this).IsReinforcable).write(1_u32);
        (&raw mut (*this).IsTransient).write(0_u32);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Origin).write(-1_i32);
        (&raw mut (*this).MissionCount).write(0_i32);
        (&raw mut (*this).ClassCount).write(0_i32);
    }
}
"""


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for needle in ("pub const TeamMissionType_TMISSION_UNLOAD:",
                   "pub const MissionType_MISSION_UNLOAD:",
                   "pub const AircraftType_AIRCRAFT_CARGO:",
                   "pub unsafe fn Do_Reinforcements_23(",
                   "pub unsafe fn Create_Air_Reinforcement_28("):
        if needle not in text:
            raise SystemExit("patch_reinf_td: pin missing: %s" % needle)

    # 1. Flattened base fields.
    for old, new in STRUCT_INSERTS:
        if old not in text:
            raise SystemExit("patch_reinf_td: struct shape changed: %s" % old[:50])
        text = text.replace(old, new, 1)

    # 2. Pointer casts.
    text, n = re.subn(r"ObjectClass::What_Am_I\(&raw const \(\*(\w+)\)\)",
                      r"ObjectClass::What_Am_I((&raw const (*\1)) as *const ObjectClass)", text)
    if n == 0:
        raise SystemExit("patch_reinf_td: What_Am_I sites missing")
    text, n = re.subn(r"TechnoClass::(\w+)\(\s*&raw mut \(\*(transport|object|temp|obj|thisone)\)",
                      r"TechnoClass::\1((&raw mut (*\2)) as *mut TechnoClass", text)
    text, n2 = re.subn(r"TechnoClass::(\w+)\(\s*&raw const \(\*(object|temp|transport)\)\)",
                       r"TechnoClass::\1((&raw const (*\2)) as *const TechnoClass)", text)
    if n == 0 and n2 == 0:
        raise SystemExit("patch_reinf_td: TechnoClass cast sites missing")
    casts = (
        ("(*temp).Next = transport;", "(*temp).Next = transport as *mut ObjectClass;"),
        ("(*temp).Next = object;", "(*temp).Next = object as *mut ObjectClass;"),
        ("transport = temp;", "transport = temp as *mut TechnoClass;"),
        ("object = temp;", "object = temp as *mut TechnoClass;"),
        ("object = o;", "object = o as *mut TechnoClass;"),
    )
    for old, new in casts:
        if old not in text:
            raise SystemExit("patch_reinf_td: cast site missing: %s" % old)
        text = text.replace(old, new)

    # 3. Deletes by variable.
    del_routes = (
        ("old", "crate::rec_delete_foot(old)"),
        ("obj", "crate::rec_delete_foot(obj as *mut FootClass)"),
        ("object", "crate::rec_delete_techno(object)"),
        ("thisone", "crate::rec_delete_techno(thisone as *mut TechnoClass)"),
    )
    for var, repl in del_routes:
        pat = re.compile(
            r"\{\s*let mut __p = " + var + r";\s*if !__p\.is_null\(\) \{\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\}\s*\};",
            re.S)
        text, n = pat.subn("{ %s; }" % repl, text)
        if n == 0:
            raise SystemExit("patch_reinf_td: delete site missing for `%s`" % var)
    # team deletes: _Create_Group (TeamClass) first, Create_Special (TeamTypeClass) second.
    team_pat = re.compile(
        r"\{\s*let mut __p = team;\s*if !__p\.is_null\(\) \{\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\}\s*\};",
        re.S)
    matches = list(team_pat.finditer(text))
    if len(matches) != 6:
        raise SystemExit("patch_reinf_td: expected 6 team delete sites, got %d" % len(matches))
    for _ in range(5):
        text = team_pat.sub("{ crate::rec_delete_team(team); }", text, count=1)
    text = team_pat.sub("{ crate::rec_delete_teamtype(team); }", text, count=1)

    # TeamTypeClass construction in Create_Special.
    old_new = """        let mut team: *mut TeamTypeClass = {
            let mut __p: *mut TeamTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };"""
    if old_new not in text:
        raise SystemExit("patch_reinf_td: Create_Special new site changed")
    text = text.replace(old_new,
        """        let mut team: *mut TeamTypeClass = {
            let mut __p: *mut TeamTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            TeamTypeClass::construct(__p);
            __p
        };""", 1)

    # 4. Globals + hooks.
    def scenario_repl(m):
        return "crate::scenario_init_%s();" % m.group(1)
    text, n = re.subn(
        r"\(\*std::cell::LazyCell::force_mut\(\s*&mut\s*\*&raw\s+mut\s+ScenarioInit_18\s*,?\s*\)\)\s*\.postfix_(inc|dec)\(\);",
        scenario_repl, text)
    if n == 0:
        raise SystemExit("patch_reinf_td: ScenarioInit sites missing")
    globals_map = (
        ("Map_15", "(*crate::map_ptr())"),
        ("PlayerPtr_17", "crate::rec_player_ptr()"),
        ("Special_21", "(*crate::special_ptr())"),
    )
    for name, repl in globals_map:
        pat = r"\(\*std::cell::LazyCell::force_mut\(\s*&mut\s*\*&raw\s+mut\s+" + name + r"\s*,?\s*\)\)"
        text, n = re.subn(pat, repl.replace("\\", "\\\\"), text)
        if n == 0:
            raise SystemExit("patch_reinf_td: global `%s` missing" % name)
    text, n = re.subn(r"\(\*std::cell::LazyCell::force_mut\(\s*&mut\s*\*&raw\s+mut\s+GameToPlay_22\s*,?\s*\)\)",
                      "(crate::rec_game_to_play())", text)
    if n == 0:
        raise SystemExit("patch_reinf_td: GameToPlay missing")
    for old, new in (("Random_Pick_24", "crate::rec_random_pick"),
                     ("Speak_25", "crate::rec_speak")):
        if old not in text:
            raise SystemExit("patch_reinf_td: hook `%s` missing" % old)
        text = text.replace(old, new)

    casts2 = (
        ("(unsafe { AircraftTypeClass::As_Reference(air) }).cast_const()",
         "((unsafe { AircraftTypeClass::As_Reference(air) }) as *const TechnoTypeClass)"),
        ("(unsafe { TechnoTypeClass::Create_One_Of(&raw const (*type_), house) });",
         "(unsafe { TechnoTypeClass::Create_One_Of(&raw const (*type_), house) }) as *mut TechnoClass;"),
    )
    for old, new in casts2:
        if old not in text:
            raise SystemExit("patch_reinf_td: cast2 site missing: %s" % old)
        text = text.replace(old, new)

    # Impl blocks before init_globals.
    anchor = "pub unsafe fn __cpp2rust_init_globals() {"
    if anchor not in text:
        raise SystemExit("patch_reinf_td: init anchor missing")
    text = text.replace(anchor, IMPLS + "\n" + anchor, 1)

    dst.write_text(text)
    print("patch_reinf_td: ok")


if __name__ == "__main__":
    main()
