#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``AircraftClass`` needs.

`REDALERT/AIRCRAFT.CPP` is the RA aircraft flight model: takeoff/landing,
homing, LZ detection, attack/unload/hunt/retreat/move/enter/guard missions,
rotor drawing and the AI sub-steps (landing/takeoff, edge-of-world,
movement, rotation). It includes the whole object model through
`function.h`; the live bodies reach the foreign surface flattened in
`cpp/extracted/aircraft/aircraftstub.h`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 20, `STRUCT_COUNT`
   87, `RTTI_BUILDING` 5 (the RA values).
2. **The class layout**: `AircraftClass` carries `Passenger` and `Height`
   arrives through the flattened ObjectClass prefix.
3. **The shipped body markers**: `Shape_Number`, `Mission_Attack`,
   `In_Which_Layer`, the arithmetic `operator_add_121` the translator
   emitted for `DirType + DirType`.

Then it:

  * restores the base-class field prefixes the translator dropped from
    every derived recorder struct (Object/Stage/Mission/Cargo/Flasher/
    Door/Radio/Techno/Foot/Aircraft, Drive/Unit/Vessel, Infantry,
    Building, Anim, Bullet, Team, Overlay, the type hierarchy and
    `MapClass : RadarClass : SidebarClass`);
  * defines the object-model state the translation reaches (map, type
    tables, aircraft heap, mission control, session, scenario) as the
    suffixed `LazyCell` statics the generated bodies spell;
  * leaves no `libc`/`libcc2rs` route and asserts the braces balance.

Usage: patch_aircraft_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut BodyShape_79: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut LRotorData_70: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut RRotorData_71: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut IsToRedraw_75: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut FadingShade_76: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut UnitShadow_77: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut MissionControl_84: std::cell::LazyCell<[MissionControlEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_129: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_131: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_133: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_134: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_135: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_136: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_139: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AllowVoice_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut HouseTypes_180: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_181: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_182: std::cell::LazyCell<TFixedIHeapClass_UnitTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_183: std::cell::LazyCell<[InfantryTypeClass; 26]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_184: std::cell::LazyCell<TFixedIHeapClass_AircraftTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_185: std::cell::LazyCell<TFixedIHeapClass_AircraftClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_188: std::cell::LazyCell<[OverlayTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });

'''

BASE = {
    "ObjectClass": "AbstractClass",
    "StageClass": "ObjectClass",
    "MissionClass": "StageClass",
    "CargoClass": "MissionClass",
    "FlasherClass": "CargoClass",
    "DoorClass": "FlasherClass",
    "RadioClass": "DoorClass",
    "TechnoClass": "RadioClass",
    "FootClass": "TechnoClass",
    "DriveClass": "FootClass",
    "UnitClass": "DriveClass",
    "VesselClass": "DriveClass",
    "AircraftClass": "FootClass",
    "InfantryClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "AnimClass": "ObjectClass",
    "BulletClass": "ObjectClass",
    "TeamClass": "AbstractClass",
    "OverlayClass": "ObjectClass",
    "ObjectTypeClass": "AbstractTypeClass",
    "TechnoTypeClass": "ObjectTypeClass",
    "BuildingTypeClass": "TechnoTypeClass",
    "UnitTypeClass": "TechnoTypeClass",
    "InfantryTypeClass": "TechnoTypeClass",
    "AircraftTypeClass": "TechnoTypeClass",
    "AnimTypeClass": "ObjectTypeClass",
    "BulletTypeClass": "ObjectTypeClass",
    "OverlayTypeClass": "ObjectTypeClass",
    "RadarClass": "SidebarClass",
    "MapClass": "RadarClass",
}


def fail(msg):
    raise SystemExit("patch_aircraft_output: " + msg)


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
        fail("usage: patch_aircraft_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct AircraftClass {", "AircraftClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("StructType_STRUCT_COUNT: StructType = 87", "STRUCT_COUNT is not 87"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 5", "RTTI_BUILDING is not 5"),
            ("pub Passenger:", "AircraftClass.Passenger missing"),
            ("fn Shape_Number(this: *const Self)", "AircraftClass::Shape_Number missing"),
            ("fn Mission_Attack(&mut self", "AircraftClass::Mission_Attack missing"),
            ("fn In_Which_Layer(&self)", "AircraftClass::In_Which_Layer missing"),
            ("pub unsafe fn operator_add_121(mut a: DirType, mut b: DirType) -> DirType {",
             "operator_add_121 pattern missing")):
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

    # Field-name collisions: the translator emits the plain name for a
    # derived class's own (hiding) member; after flattening that member
    # carries the `_Class` suffix, so rewrite plain references inside
    # each class's own impl blocks (C++ lookup would find the derived
    # member first).
    def impl_spans(text, name):
        spans = []
        for m in re.finditer(r"impl " + re.escape(name) + r" \{", text):
            depth = 0
            i = text.index("{", m.start())
            j = i
            while j < len(text):
                if text[j] == "{":
                    depth += 1
                elif text[j] == "}":
                    depth -= 1
                    if depth == 0:
                        break
                j += 1
            spans.append((m.start(), j + 1))
        return spans

    for name in BASE:
        anc_fields = set()
        for anc in chain(name):
            for f in own[anc]:
                anc_fields.add(f.split(":")[0].replace("pub ", "").strip())
        colliding = []
        for f in own[name]:
            fname = f.split(":")[0].replace("pub ", "").strip()
            if fname in anc_fields:
                colliding.append(fname)
        if not colliding:
            continue
        for (s, e) in reversed(impl_spans(text, name)):
            seg = text[s:e]
            for fname in colliding:
                seg = seg.replace("(*this)." + fname + ")", "(*this)." + fname + "_" + name + ")")
                seg = seg.replace("(*this)." + fname + ",", "(*this)." + fname + "_" + name + ",")
            text = text[:s] + seg + text[e:]

    def sub(pat, repl, flags=0, why="", required=True):
        nonlocal text
        text, n = re.subn(pat, repl, text, flags=flags)
        if n == 0 and required:
            fail("pattern not found: " + (why or pat[:60]))
        return n

    # The countdown timer is Copy in the shipped layout (two longs).
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="timer derive")

    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route", required=False)

    # cpp2rust emitted truncated field accesses for CCPtr comparisons
    # (`bldng->House != House` and friends) in Per_Cell_Process and
    # Mission_Harvest; spell them via the CCPtr equality.
    sub(r"let mut _rvalue: \*const CCPtr_HouseClass_ = &self\.House;\s*\(\(\*(\w+)\)\.Hous\)\) != \(\(\*\(_rvalue\)\)\)",
        r"!CCPtr_HouseClass_::operator_eq_10(&raw const (*\1).House, CCPtr_HouseClass_::operator_arrow(&raw const self.House))",
        why="broken CCPtr !=", required=False)
    sub(r"let mut _rvalue: \*const CCPtr_HouseClass_ = &self\.House;\s*\(\(\*(\w+)\)\.Hous\)\) == \(\(\*\(_rvalue\)\)\)",
        r"CCPtr_HouseClass_::operator_eq_10(&raw const (*\1).House, CCPtr_HouseClass_::operator_arrow(&raw const self.House))",
        why="broken CCPtr ==", required=False)
    # fixed is Copy (two-word union) in the shipped layout.
    sub(r"pub struct fixed \{", "#[derive(Copy, Clone)]\npub struct fixed {", why="fixed Copy")
    # cpp2rust emitted a truncated field access for the CCPtr House
    # comparison in Cell_Seems_Ok (`building->House == House`); spell it
    # via the CCPtr arrow accessors on both sides.
    sub(r"\(unsafe \{\s*let mut _rvalue: \*const CCPtr_HouseClass_ = &\(\*this\)\.House;\s*\(\(\*(\w+)\)\.Hous\)\) == \(\(\*\(_rvalue\)\)\)\s*\}\)",
        r"(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*\1).House) == CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })",
        why="broken CCPtr House ==", required=False)
    sub(r"\(unsafe \{\s*let mut _rvalue: \*const CCPtr_HouseClass_ = &\(\*this\)\.House;\s*\(\(\*(\w+)\)\.Hous\)\) != \(\(\*\(_rvalue\)\)\)\s*\}\)",
        r"(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*\1).House) != CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })",
        why="broken CCPtr House !=", required=False)

    # The shipped two-argument AircraftClass constructor the translator
    # named construct_2 is spelled construct_3 at its (single) call site.
    sub(r"pub unsafe fn construct_2\(this: \*mut Self, mut classid: AircraftType",
        "pub unsafe fn construct_3(this: *mut Self, mut classid: AircraftType", why="construct_3")
    # The base-class constructor chain (foreign, untranslated) sets RTTI
    # from the FootClass argument; spell the AircraftClass value here.
    sub(r"(pub unsafe fn construct_3\(this: \*mut Self, mut classid: AircraftType, mut house: HousesType\) \{)",
        r"\1\n        (*this).RTTI = RTTIType_RTTI_AIRCRAFT;", why="construct_3 RTTI")
    # The fixed-heap storage holds type values at index*sizeof(T)
    # offsets; align the heaps so entry 0 is aligned.
    sub(r"pub struct TFixedIHeapClass_AircraftTypeClass_ \{",
        "#[repr(align(8))]\npub struct TFixedIHeapClass_AircraftTypeClass_ {", why="heap align", required=False)
    sub(r"pub struct TFixedIHeapClass_UnitTypeClass_ \{",
        "#[repr(align(8))]\npub struct TFixedIHeapClass_UnitTypeClass_ {", why="heap align unit", required=False)
    sub(r"pub struct TFixedIHeapClass_AircraftClass_ \{",
        "#[repr(align(8))]\npub struct TFixedIHeapClass_AircraftClass_ {", why="heap align aircraft", required=False)

    # InfantryTypeClass's manual Default listed only its own fields.
    sub(r"^impl Default for InfantryTypeClass \{.*?^}\n",
        "impl Default for InfantryTypeClass {\n    fn default() -> Self {\n        unsafe { std::mem::zeroed() }\n    }\n}\n",
        flags=re.S | re.M, why="InfantryTypeClass Default")

    # --- derived-to-base pointer casts for recorder methods ---
    # The shipped hierarchy converts a derived pointer to its base
    # implicitly; the flattened Rust structs need the cast spelled out.
    RECORDER = {
        "AbstractClass": ("Set_Active", "Delete_This", "What_Am_I"),
        "ObjectClass": ("Center_Coord", "As_Target", "Class_Of", "Health_Ratio", "Mark",
                        "Can_Enter_Cell", "Is_Selected_By_Player", "Limbo", "Record_The_Kill",
                        "Distance_1", "Distance_25", "Distance_27", "Scatter_31", "Is_Infantry"),
        "StageClass": ("Set_Rate", "Fetch_Stage", "Set_Stage", "Fetch_Rate"),
        "MissionClass": ("Assign_Mission", "Commence"),
        "RadioClass": ("Transmit_Message_15", "Transmit_Message_16", "Transmit_Message_17",
                       "Contact_With_Whom", "In_Radio_Contact", "Is_Something_Attached"),
        "TechnoClass": ("As_Techno_2", "As_Building", "Assign_Target", "Base_Is_Attacked",
                        "Can_Fire", "Can_Player_Fire", "Crew_Type", "Do_Shimmer", "Do_Uncloak",
                        "Draw_It", "Find_Docking_Bay", "Fire_At", "Fire_Direction",
                        "Is_Cloaked_76", "Is_Owned_By_Player", "Is_Weapon_Equipped", "Look",
                        "Nearby_Location", "Player_Assign_Mission", "Rearm_Delay",
                        "Record_The_Kill", "Revealed", "Select", "Techno_Draw_Object",
                        "Techno_Type_Class", "Unselect", "Visual_Character",
                        "What_Action_22", "What_Action_23", "What_Weapon_Should_I_Use"),
        "FootClass": ("Mark", "Receive_Message", "Unlimbo", "Assign_Destination",
                      "Can_Enter_Cell", "Stun", "Take_Damage", "Death_Announcement",
                      "Approach_Target", "Greatest_Threat", "Handle_Navigation_List",
                      "Is_Allowed_To_Leave_Map", "Start_Driver", "Active_Click_With_18",
                      "Active_Click_With_19", "Mission_Enter", "Mission_Guard",
                      "Mission_Guard_Area", "Mission_Hunt", "Mission_Move"),
        "DriveClass": ("AI", "Assign_Destination", "Debug_Dump", "Do_Turn", "Limbo",
                       "Mark_Track", "Per_Cell_Process", "Scatter"),
        "CargoClass": ("Attach", "Detach_Object", "How_Many", "Is_Something_Attached"),
        "DoorClass": ("Open_Door", "Close_Door", "Door_Stage", "Is_Door_Closed",
                      "Is_Door_Open", "Is_Door_Opening"),
        "AnimClass": ("Attach_To",),
        "BuildingClass": ("Unlimbo",),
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
    sub(r"let _techno: \*mut TechnoClass = this;",
        "let _techno: *mut TechnoClass = (this as *mut TechnoClass);", why="_techno cast")
    sub(r"AbstractClass::Set_Active\(&raw mut \(\*\(ptr as \*mut AircraftClass\)\)\)",
        "AbstractClass::Set_Active(&raw mut (*(ptr as *mut AircraftClass as *mut AbstractClass)))", required=False)
    sub(r"AbstractTypeClass::Name\(this\)",
        "AbstractTypeClass::Name((this as *const AbstractTypeClass))", required=False)
    sub(r"return &\(\*\(unsafe \{ CCPtr_UnitTypeClass_::operator_deref\(&raw const self\.Class\) \}\)\);",
        "return &(*(unsafe { CCPtr_UnitTypeClass_::operator_deref(&raw const self.Class) } as *const ObjectTypeClass));", required=False)
    # Derived type references passed where TechnoTypeClass const* is spelled.
    sub(r"(TechnoTypeClass::(?:Legal_Placement|Max_Passengers|Is_Two_Shooter)\(\s*&raw const \(\*\()unsafe \{([^\{\}]*?)\}\)(\))",
        r"\1(unsafe {\2} as *const TechnoTypeClass))\3", flags=re.S, required=False)
    sub(r"!= \(from\)\)", "!= (from as *mut TechnoClass))", required=False)
    sub(r"(TechnoTypeClass::Legal_Placement\(.+?)( != 0\))", r"\1)", flags=re.S, required=False)
    sub(r"self\.Desired_Load_Dir\(from,", "self.Desired_Load_Dir((from as *mut ObjectClass),", required=False)
    sub(r"let _source: \*mut TechnoClass = \(self as \*mut AircraftClass\);",
        "let _source: *mut TechnoClass = (self as *mut AircraftClass as *mut TechnoClass);", required=False)
    sub(r"let _techno: \*const TechnoClass = \(self as \*mut AircraftClass\);",
        "let _techno: *const TechnoClass = (self as *mut AircraftClass as *const TechnoClass);", required=False)
    sub(r"let _object: \*const ObjectClass = \(self as \*const AircraftClass\);",
        "let _object: *const ObjectClass = (self as *const AircraftClass as *const ObjectClass);", required=False)
    sub(r"ObjectClass::Mark\(&raw mut \(\*\(self as \*const AircraftClass\)\)",
        "ObjectClass::Mark(&raw const (*(self as *const AircraftClass as *const ObjectClass))", required=False)
    sub(r"\(object\) == \(self as \*mut AircraftClass\)",
        "((object) == (self as *mut AircraftClass as *mut ObjectClass))", required=False)
    sub(r"\(\(obj\)\.cast_const\(\)\) != \(self as \*const AircraftClass\)",
        "((obj).cast_const()) != (self as *const AircraftClass as *const ObjectClass)", required=False)
    sub(r"\(obj\) == \(unsafe \{ RadioClass::Contact_With_Whom\(",
        "((obj as *mut TechnoClass)) == (unsafe { RadioClass::Contact_With_Whom(", required=False)
    sub(r"\(\(whom\)\s*==\s*\(unsafe\s*\{",
        "((whom as *mut BuildingClass) == (unsafe {", required=False)
    sub(r"(RadioClass::Transmit_Message_16\(\s*&raw mut \(\*\(\(self as \*const AircraftClass\) as \*mut AircraftClass\)\))",
        "RadioClass::Transmit_Message_16(((self as *const AircraftClass).cast_mut() as *mut RadioClass)", required=False)
    sub(r"(Transmit_Message_16\((?:(?!\bTransmit_Message_16\().){0,500}?),\s*(whom|building|techno|nearest|b|tech|unit)(\s*,)",
        r"\1, (\2 as *mut RadioClass)\3", flags=re.S, required=False)
    sub(r"(Transmit_Message_16\((?:(?!\bTransmit_Message_16\().){0,500}?),\s*\(object as \*mut TechnoClass\)(\s*,?\s*\))",
        r"\1, (object as *mut TechnoClass as *mut RadioClass)\2", flags=re.S, required=False)
    sub(r"(HouseClass::Is_Ally_11\((?:(?!HouseClass::Is_Ally_11\().){0,600}?),\s*\(self as \*mut AircraftClass\)",
        r"\1, (self as *mut AircraftClass as *const TechnoClass)", flags=re.S, required=False)
    sub(r"(TechnoClass::Is_Cloaked_76\((?:(?!TechnoClass::Is_Cloaked_76\().){0,600}?),\s*\(self as \*const AircraftClass\)",
        r"\1, (self as *const AircraftClass as *const TechnoClass)", flags=re.S, required=False)
    sub(r"(ObjectClass::Distance_1\((?:[^()]|\([^()]*\))*?,\s*)obj(\s*\))",
        r"\1(obj as *const AbstractClass)\2", flags=re.S, required=False)
    sub(r"(ObjectClass::Distance_25\((?:[^()]|\([^()]*\))*?,\s*)infantry(\s*\))",
        r"\1(infantry as *const TechnoClass)\2", flags=re.S, required=False)
    sub(r"(ObjectClass::Record_The_Kill\((?:(?!ObjectClass::Record_The_Kill\().){0,600}?),\s*\(self as \*mut AircraftClass\)",
        r"\1, (self as *mut AircraftClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"(CargoClass::Attach\((?:(?!CargoClass::Attach\().){0,600}?),\s*\(self as \*mut AircraftClass\)",
        r"\1, (self as *mut AircraftClass as *mut FootClass)", flags=re.S, required=False)
    sub(r"(AnimClass::Attach_To\((?:(?!AnimClass::Attach_To\().){0,600}?),\s*\(self as \*mut AircraftClass\)",
        r"\1, (self as *mut AircraftClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"(TechnoClass::Nearby_Location\((?:[^()]|\([^()]*\))*?,\s*)nearest(\s*,)",
        r"\1(nearest as *const TechnoClass)\2", flags=re.S, required=False)
    sub(r"(Logic_Switch_Player_Context_200\()\(self as \*mut AircraftClass\)",
        r"\1(self as *mut AircraftClass as *mut ObjectClass)", required=False)
    sub(r"(ObjectClass::Is_Infantry\(\s*&raw const \(\*\()(unsafe \{\s*RadioClass::Contact_With_Whom\((?:[^()]|\([^()]*\))*\)\s*\})(\))",
        r"\1(\2 as *const ObjectClass)\3", flags=re.S, required=False)
    sub(r"(RadioClass::Contact_With_Whom\(&raw const \(\*\( b as \*const RadioClass\)\)\))\s*\}\)\s*!=\s*\(self as \*mut AircraftClass\)",
        r"\1 }) != (self as *mut AircraftClass as *mut TechnoClass)", required=False)
    sub(r"\(unsafe \{ MissionClass::Mission_Name\(\(\*unit\)\.Mission\) \}\)\s*\.into\(\),",
        "CrtArg::Str(unsafe { MissionClass::Mission_Name((*unit).Mission) }),", flags=re.S, required=False)
    # sprintf %s arguments are CrtArg::Str (walk back to the matching
    # open paren of the `.IniName... .into()` expression).
    def crtarg_wrap(text):
        out = []
        i = 0
        while True:
            j = text.find(".into(),", i)
            if j < 0:
                out.append(text[i:])
                break
            head = text[max(0, j - 600):j]
            if "IniName" not in head:
                out.append(text[i:j + 8])
                i = j + 8
                continue
            close = j - 1
            while text[close] in " \t\r\n":
                close -= 1
            depth = 0
            k = close
            while k >= 0:
                if text[k] == ")":
                    depth += 1
                elif text[k] == "(":
                    depth -= 1
                    if depth == 0:
                        break
                k -= 1
            expr = text[k + 1:close]
            if "IniName" not in expr:
                out.append(text[i:j + 8])
                i = j + 8
                continue
            conv = "cast_const()" if ("as_mut_ptr()" in expr or "as_ptr()" in expr or ".Class)" in expr) else "as_ptr()"
            out.append(text[i:k])
            out.append("CrtArg::Str((%s).%s)," % (expr, conv))
            i = j + 8
        return "".join(out)
    text = crtarg_wrap(text)
    # The harness drives these AircraftClass bodies through the C ABI.
    for meth in ("Sort_Y(&self)", "Mission_Retreat(&mut self)", "Mission_Attack(&mut self)",
                 "Pip_Count(&self)", "In_Which_Layer(&self)", "Pose_Dir(&self)",
                 "Spied_By(&self)", "Can_Fire(&self, target: u16, which: i32)"):
        sub(r"unsafe fn " + re.escape(meth), "pub unsafe fn " + meth, why="pub " + meth, required=False)
    # FlyClass is AircraftClass's second base; bullet/self Fly casts.
    sub(r"FlyClass::Fly_Speed\(&raw mut \(\*bullet\)",
        "FlyClass::Fly_Speed(&raw mut (*(bullet as *mut FlyClass))", why="bullet Fly_Speed cast", required=False)
    sub(r"FlyClass::Physics\(\(self as \*mut AircraftClass\)",
        "FlyClass::Physics((self as *mut AircraftClass as *mut FlyClass)", why="Physics cast", required=False)
    sub(r"FlyClass::Fly_Speed\(\(self as \*mut AircraftClass\)",
        "FlyClass::Fly_Speed((self as *mut AircraftClass as *mut FlyClass)", why="Fly_Speed cast", required=False)
    sub(r"FlyClass::Fly_Speed\(\(self as \*const AircraftClass\)",
        "FlyClass::Fly_Speed((self as *const AircraftClass as *const FlyClass)", why="Fly_Speed const cast", required=False)
    sub(r"return &\(\*\(unsafe \{ CCPtr_AircraftTypeClass_::operator_deref\(&raw const self\.Class\) \}\)\);",
        "return &(*(unsafe { CCPtr_AircraftTypeClass_::operator_deref(&raw const self.Class) } as *const ObjectTypeClass));", required=False)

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
    # Case-arm `int distance;` declarations the translator dropped.
    sub(r"(?m)^(\s*)distance = \(unsafe \{", r"\1let mut distance = (unsafe {", why="distance decl", required=False)
    # FlyClass second-base casts.
    sub(r"FlyClass::Get_Speed\(\(self as \*const AircraftClass\)\)",
        "FlyClass::Get_Speed((self as *const AircraftClass as *const FlyClass))", why="Get_Speed cast", required=False)
    sub(r"FlyClass::Physics\(this,", "FlyClass::Physics((this as *mut FlyClass),", why="Physics this cast", required=False)
    # ObjectClass pointer lets from the aircraft self/this.
    sub(r"let _object: \*const ObjectClass = this;",
        "let _object: *const ObjectClass = (this as *const ObjectClass);", why="_object const this", required=False)
    sub(r"let _object: \*mut ObjectClass = \(self as \*mut AircraftClass\);",
        "let _object: *mut ObjectClass = (self as *mut AircraftClass as *mut ObjectClass);", why="_object mut self", required=False)
    sub(r"let _object: \*mut ObjectClass = this;",
        "let _object: *mut ObjectClass = (this as *mut ObjectClass);", why="_object mut this", required=False)
    sub(r"self\.Exit_Object\(unit\)", "self.Exit_Object((unit as *mut TechnoClass))", why="Exit_Object unit cast", required=False)
    # Contact_With_Whom (TechnoClass*) compared against a BuildingClass*.
    sub(r"== \(unsafe \{ RadioClass::Contact_With_Whom\(\(self as \*mut AircraftClass as \*mut RadioClass\)\) \}\)",
        "== ((unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut BuildingClass))", why="Contact building mut", required=False)
    sub(r"== \(unsafe \{ RadioClass::Contact_With_Whom\(\(self as \*const AircraftClass as \*const RadioClass\)\) \}\)",
        "== ((unsafe { RadioClass::Contact_With_Whom((self as *const AircraftClass as *const RadioClass)) } as *mut BuildingClass))", why="Contact building const", required=False)
    sub(r"AbstractClass::What_Am_I\(\s*&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\(\(self as \*mut AircraftClass as \*mut RadioClass\)\)\s*\}\)\),",
        "AbstractClass::What_Am_I(&raw const (*(unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *const AbstractClass)),", flags=re.S, why="What_Am_I Contact cast", required=False)
    sub(r"ObjectClass::As_Target\(\s*&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\(\(this as \*mut RadioClass\)\)\s*\}\)\),",
        "ObjectClass::As_Target(&raw const (*(unsafe { RadioClass::Contact_With_Whom((this as *mut RadioClass)) } as *const ObjectClass)),", flags=re.S, why="As_Target Contact cast", required=False)
    sub(r"_Counts_As_Civ_Evac_254\((\w+)\)", r"_Counts_As_Civ_Evac_254((\1 as *const ObjectClass))", why="Counts_As_Civ_Evac cast", required=False)
    # Transmit_Message_16 third argument -> RadioClass*.
    sub(r"(Transmit_Message_16\(.{0,500}?,\s*)\(target as \*mut TechnoClass\)(\s*,?\s*\))",
        r"\1(target as *mut TechnoClass as *mut RadioClass)\2", flags=re.S, why="Transmit target cast", required=False)
    sub(r"(Transmit_Message_16\(.{0,500}?,\s*)\(unsafe \{ TechnoClass::As_Techno_2\(\(\(\*param\) as u16\), true\) \}\)(\s*,?\s*\))",
        r"\1((unsafe { TechnoClass::As_Techno_2(((*param) as u16), true) }) as *mut RadioClass)\2", flags=re.S, why="Transmit As_Techno cast", required=False)
    # FootClass Active_Click_With overload numbering differs in this TU.
    sub(r"FootClass::Active_Click_With_19\(\(self as \*mut AircraftClass as \*mut FootClass\), action, object\)",
        "FootClass::Active_Click_With_18((self as *mut AircraftClass as *mut FootClass), action, object)", why="Active_Click object rename", required=False)
    sub(r"FootClass::Active_Click_With_20\(\(self as \*mut AircraftClass\), action, cell\)",
        "FootClass::Active_Click_With_19((self as *mut AircraftClass as *mut FootClass), action, cell)", why="Active_Click cell rename", required=False)
    sub(r"ObjectClass::Distance_25\(\(this as \*mut ObjectClass\), building\)",
        "ObjectClass::Distance_25((this as *mut ObjectClass), (building as *const TechnoClass))", why="Distance_25 building cast", required=False)
    sub(r"TechnoClass::In_Range_59\(\s*\(self as \*mut AircraftClass\),",
        "TechnoClass::In_Range_59((self as *mut AircraftClass as *mut TechnoClass),", why="In_Range self cast", required=False)
    sub(r"CC_Draw_Shape_244\(\s*\(self as \*const AircraftClass\),",
        "CC_Draw_Shape_244((self as *const AircraftClass as *const ObjectClass),", flags=re.S, why="CC244 self cast", required=False)
    sub(r"TechnoClass::Weapon_Range\(\(self as \*mut AircraftClass\),",
        "TechnoClass::Weapon_Range((self as *mut AircraftClass as *const TechnoClass),", why="Weapon_Range self cast", required=False)
    sub(r"TechnoClass::Spied_By\(\(self as \*const AircraftClass\)\)",
        "TechnoClass::Spied_By((self as *const AircraftClass as *const TechnoClass))", why="Spied_By self cast", required=False)
    sub(r"TechnoClass::Fire_Coord\(\(self as \*mut AircraftClass\),",
        "TechnoClass::Fire_Coord((self as *mut AircraftClass as *const TechnoClass),", why="Fire_Coord self cast", required=False)
    sub(r"TechnoClass::Kill_Cargo\(\(self as \*mut AircraftClass\),",
        "TechnoClass::Kill_Cargo((self as *mut AircraftClass as *mut TechnoClass),", why="Kill_Cargo self cast", required=False)
    sub(r"TechnoClass::Unlimbo\(\s*&raw mut \(\*unit\),",
        "TechnoClass::Unlimbo(&raw mut (*(unit as *mut TechnoClass)),", flags=re.S, why="Unlimbo unit cast", required=False)
    sub(r"TechnoClass::Assign_Destination\(\s*&raw mut \(\*unit\),",
        "TechnoClass::Assign_Destination(&raw mut (*(unit as *mut TechnoClass)),", flags=re.S, why="Assign_Destination unit cast", required=False)
    sub(r"(MapClass::(?:Remove|Submit)\(.*?&raw mut Map_129\)\)\s*,\s*)this(\s*,)",
        r"\1(this as *mut ObjectClass)\2", flags=re.S, why="Map Remove/Submit this cast", required=False)

    # Second-wave derived-to-base casts (multiline call forms).
    sub(r"CC_Draw_Shape_258\(\s*this,", "CC_Draw_Shape_258((this as *const ObjectClass),", flags=re.S, why="CC258 this cast", required=False)
    sub(r"TechnoClass::Weapon_Range\(\s*\(self as \*mut AircraftClass\),",
        "TechnoClass::Weapon_Range((self as *mut AircraftClass as *const TechnoClass),", flags=re.S, why="Weapon_Range self cast2", required=False)
    sub(r"TechnoClass::Weapon_Range\(this,", "TechnoClass::Weapon_Range((this as *const TechnoClass),", why="Weapon_Range this cast", required=False)
    sub(r"TechnoClass::Fire_Coord\(this,", "TechnoClass::Fire_Coord((this as *const TechnoClass),", why="Fire_Coord this cast", required=False)
    sub(r"TechnoClass::Fire_Coord\(\s*\(self as \*mut AircraftClass\),",
        "TechnoClass::Fire_Coord((self as *mut AircraftClass as *const TechnoClass),", flags=re.S, why="Fire_Coord self cast2", required=False)
    sub(r"FootClass::AI\(\(self as \*mut AircraftClass\)\)",
        "FootClass::AI((self as *mut AircraftClass as *mut FootClass))", why="AI self cast", required=False)
    sub(r"FootClass::Set_Speed\(\(self as \*mut AircraftClass\),",
        "FootClass::Set_Speed((self as *mut AircraftClass as *mut FootClass),", why="Set_Speed self cast", required=False)
    sub(r"FootClass::Per_Cell_Process\(\(self as \*mut AircraftClass\),",
        "FootClass::Per_Cell_Process((self as *mut AircraftClass as *mut FootClass),", why="Per_Cell self cast", required=False)
    sub(r"FootClass::Debug_Dump\(\(self as \*const AircraftClass\)\.cast_const\(\),",
        "FootClass::Debug_Dump((self as *const AircraftClass as *const FootClass),", why="Debug_Dump self cast", required=False)
    sub(r"let _object: \*mut FootClass = \(self as \*mut AircraftClass\);",
        "let _object: *mut FootClass = (self as *mut AircraftClass as *mut FootClass);", why="_object Foot cast", required=False)
    sub(r"FootClass::Paradrop\(\s*&raw mut \(\*infantry\),",
        "FootClass::Paradrop(&raw mut (*(infantry as *mut FootClass)),", flags=re.S, why="Paradrop infantry cast", required=False)
    sub(r"CargoClass::Attached_Object\(\(self as \*mut AircraftClass\)\)",
        "CargoClass::Attached_Object((self as *mut AircraftClass as *mut CargoClass))", why="Attached_Object self cast", required=False)
    sub(r"CargoClass::Attach\(\s*&raw mut \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\(\(self as \*mut AircraftClass as \*mut RadioClass\)\s*,?\s*\)\s*\}\)\),",
        "CargoClass::Attach(&raw mut (*(unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut CargoClass)),", flags=re.S, why="Attach Contact cast", required=False)
    sub(r"== \(unsafe \{\s*RadioClass::Contact_With_Whom\(\(self as \*mut AircraftClass as \*mut RadioClass\)\)\s*\}\)",
        "== ((unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut BuildingClass))", flags=re.S, why="Contact building mut2", required=False)
    sub(r"ObjectClass::Docking_Coord\(\s*&raw const \(\*\(unsafe \{ TechnoClass::As_Building\(dest, true\) \}\)\),",
        "ObjectClass::Docking_Coord(&raw const (*(unsafe { TechnoClass::As_Building(dest, true) } as *const ObjectClass)),", flags=re.S, why="Docking_Coord cast", required=False)
    sub(r"ObjectTypeClass::Overlap_List\(\s*&raw const \(\*\(unsafe \{\s*CCPtr_AircraftTypeClass_::operator_arrow\(&raw const self\.Class\)\s*\}\)\),",
        "ObjectTypeClass::Overlap_List(&raw const (*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) } as *const ObjectTypeClass)),", flags=re.S, why="Overlap_List cast", required=False)
    sub(r"ObjectClass::In_Which_Layer\(\(self as \*const AircraftClass\)\)",
        "ObjectClass::In_Which_Layer((self as *const AircraftClass as *const ObjectClass))", why="In_Which_Layer self cast", required=False)
    sub(r"TechnoClass::Spied_By\(&raw const \(\*building\)\)",
        "TechnoClass::Spied_By(&raw const (*(building as *const TechnoClass)))", why="Spied_By building cast", required=False)
    sub(r"RadioClass::Limbo\(\(self as \*mut AircraftClass\)\)",
        "RadioClass::Limbo((self as *mut AircraftClass as *mut RadioClass))", why="Limbo self cast", required=False)

    sub(r"\(object\)\.cast_const\(\)\) == \(this\)",
        "(object).cast_const()) == ((this as *const AircraftClass as *const ObjectClass))", why="Cell_Object this cast", required=False)
    sub(r"RadioClass::Contact_With_Whom\(\(this as \*mut RadioClass\)\) \}\) == \(object\)",
        "RadioClass::Contact_With_Whom((this as *mut RadioClass)) }) == ((object as *mut TechnoClass))", why="Contact object cast", required=False)
    sub(r"ObjectClass::Target_Coord\(\(self as \*mut AircraftClass\)\)",
        "ObjectClass::Target_Coord((self as *mut AircraftClass as *const ObjectClass))", why="Target_Coord self cast", required=False)

    sub(r"ObjectTypeClass::Max_Pips\(\s*&raw const \(\*\(unsafe \{\s*CCPtr_AircraftTypeClass_::operator_arrow\(&raw const self\.Class\)\s*\}\)\),",
        "ObjectTypeClass::Max_Pips(&raw const (*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) } as *const ObjectTypeClass)),", flags=re.S, why="Max_Pips cast", required=False)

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
         / "cpp/extracted/aircraft/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_aircraft_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
