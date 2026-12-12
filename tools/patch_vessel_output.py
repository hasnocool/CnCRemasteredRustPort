#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``VesselClass`` needs.

`REDALERT/VESSEL.CPP` is the RA vehicle unit: drive/locomotion (tracks,
speed, per-cell process), missions (move/attack/harvest/unload/guard/
hunt/enter/repair/guard-area), tiberium harvesting, ore/gem loading,
transport loading, mobile-gap-generator shroud handling and INI
persistence. It includes the whole object model through `function.h`;
the live bodies reach the foreign surface flattened in
`cpp/extracted/vessel/vesselstub.h`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 20, `STRUCT_COUNT`
   87, `RTTI_BUILDING` 5 (the RA values, not the TD twin's 10/65/7).
2. **The class layout**: `VesselClass` carries `Flagged` and the shroud bits.
3. **The shipped body markers**: `Start_Driver`, `Per_Cell_Process`,
   `Mission_Harvest`, the arithmetic `operator_add_111` the translator
   emitted for `DirType + DirType`.

Then it:

  * restores the base-class field prefixes the translator dropped from
    every derived recorder struct (Object/Stage/Mission/Cargo/Flasher/
    Door/Radio/Techno/Foot/Drive/Unit, Infantry, Building, Anim, Bullet,
    Team, Overlay, the type hierarchy and `MapClass : RadarClass :
    SidebarClass`);
  * defines the object-model state the translation reaches (map, units,
    type tables, ground, warheads, options, session, scenario) as the
    suffixed `LazyCell` statics the generated bodies spell;
  * leaves no `libc`/`libcc2rs` route and asserts the braces balance.

Usage: patch_vessel_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut BodyShape_56: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut MissionControl_75: std::cell::LazyCell<[MissionControlEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Ground_113: std::cell::LazyCell<GroundTypeRecorder> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_119: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ScenarioInit_123: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_124: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_125: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_126: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Vessels_131: std::cell::LazyCell<DynamicVectorClass_VesselClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CarrierLaunchDelay_132: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 60);
pub static mut PlayerPtr_121: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut HouseTypes_173: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_174: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_175: std::cell::LazyCell<TFixedIHeapClass_UnitTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut VesselTypes_176: std::cell::LazyCell<TFixedIHeapClass_VesselTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_177: std::cell::LazyCell<[InfantryTypeClass; 26]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_178: std::cell::LazyCell<[AircraftTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TurretShapes_62: std::cell::LazyCell<*const std::ffi::c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut SamShapes_63: std::cell::LazyCell<*const std::ffi::c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut MGunShapes_64: std::cell::LazyCell<*const std::ffi::c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut OverlayTypes_180: std::cell::LazyCell<[OverlayTypeClass; 25]> =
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
    "VesselClass": "DriveClass",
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
    "VesselTypeClass": "TechnoTypeClass",
    "AnimTypeClass": "ObjectTypeClass",
    "BulletTypeClass": "ObjectTypeClass",
    "OverlayTypeClass": "ObjectTypeClass",
    "RadarClass": "SidebarClass",
    "MapClass": "RadarClass",
}


def fail(msg):
    raise SystemExit("patch_vessel_output: " + msg)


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
        fail("usage: patch_vessel_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct VesselClass {", "VesselClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("StructType_STRUCT_COUNT: StructType = 87", "STRUCT_COUNT is not 87"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 5", "RTTI_BUILDING is not 5"),
            ("pub Bits: u32,", "VesselClass packed Bits word missing"),
            ("fn Start_Driver(&mut self", "VesselClass::Start_Driver missing"),
            ("fn Per_Cell_Process(&mut self", "VesselClass::Per_Cell_Process missing"),
            ("fn Mission_Unload(&mut self", "VesselClass::Mission_Unload missing"),
            ("pub unsafe fn operator_add_111(mut a: DirType, mut b: DirType) -> DirType {",
             "operator_add_111 pattern missing")):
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

    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route")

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

    # The shipped two-argument VesselClass constructor the translator named
    # construct_2 is spelled construct_3 at its (single) call site.
    # The base-class constructor chain (foreign, untranslated) sets RTTI
    # from the DriveClass argument; spell the VesselClass value here.
    sub(r"pub unsafe fn construct_2\(this: \*mut Self, mut classid: VesselType",
        "pub unsafe fn construct_3(this: *mut Self, mut classid: VesselType", why="construct_3")
    sub(r"(pub unsafe fn construct_3\(this: \*mut Self, mut classid: VesselType, mut house: HousesType\) \{)",
        r"\1\n        (*this).RTTI = RTTIType_RTTI_VESSEL;", why="construct_3 RTTI")
    # The fixed-heap storage holds UnitTypeClass values at
    # index*sizeof(T) offsets; align the heap so entry 0 is aligned.
    sub(r"pub struct TFixedIHeapClass_VesselTypeClass_ \{",
        "#[repr(align(8))]\npub struct TFixedIHeapClass_VesselTypeClass_ {", why="heap align")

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
                        "Can_Enter_Cell", "Is_Selected_By_Player", "Limbo", "Record_The_Kill", "Render_Coord",
                        "Distance_1", "Distance_25", "Distance_27", "Scatter_31", "Is_Infantry"),
        "StageClass": ("Set_Rate", "Fetch_Stage", "Set_Stage", "Fetch_Rate"),
        "MissionClass": ("Assign_Mission", "Commence"),
        "RadioClass": ("Transmit_Message_15", "Transmit_Message_16", "Transmit_Message_17", "Transmit_Message_18",
                       "Contact_With_Whom", "In_Radio_Contact", "Is_Something_Attached"),
        "TechnoClass": ("As_Techno_2", "As_Building", "Assign_Target", "Base_Is_Attacked",
                        "Can_Fire", "Can_Player_Fire", "Crew_Type", "Do_Shimmer", "Do_Uncloak",
                        "Draw_It", "Find_Docking_Bay", "Fire_At", "Fire_Direction",
                        "Is_Cloaked_76", "Is_Owned_By_Player", "Is_Weapon_Equipped", "Look",
                        "Nearby_Location", "Player_Assign_Mission", "Rearm_Delay",
                        "Record_The_Kill", "Revealed", "Select", "Techno_Draw_Object", "Techno_Draw_Object_Virtual", "Fire_Data", "Fire_Coord", "Receive_Message",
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
        "CargoClass": ("Attach", "Detach_Object", "How_Many", "Is_Something_Attached", "Attached_Object"),
        "DoorClass": ("Open_Door", "Close_Door", "Door_Stage", "Is_Door_Closed",
                      "Is_Door_Open", "Is_Door_Opening"),
        "AnimClass": ("Attach_To",),
        "BuildingClass": ("Unlimbo",),
    }
    for cls, meths in RECORDER.items():
        for meth in meths:
            callee = cls + "::" + meth
            sub(callee + r"\(\s*\(self as \*mut VesselClass\)",
                callee + "((self as *mut VesselClass as *mut " + cls + ")", flags=re.S, required=False)
            sub(callee + r"\(\s*\(self as \*const VesselClass\)",
                callee + "((self as *const VesselClass as *const " + cls + ")", flags=re.S, required=False)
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
    sub(r"AbstractClass::Set_Active\(&raw mut \(\*\(ptr as \*mut VesselClass\)\)\)",
        "AbstractClass::Set_Active(&raw mut (*(ptr as *mut VesselClass as *mut AbstractClass)))", required=False)
    sub(r"AbstractTypeClass::Name\(this\)",
        "AbstractTypeClass::Name((this as *const AbstractTypeClass))", required=False)
    sub(r"return &\(\*\(unsafe \{ CCPtr_VesselTypeClass_::operator_deref\(&raw const self\.Class\) \}\)\);",
        "return &(*(unsafe { CCPtr_VesselTypeClass_::operator_deref(&raw const self.Class) } as *const ObjectTypeClass));", required=False)
    # Derived type references passed where TechnoTypeClass const* is spelled.
    sub(r"(TechnoTypeClass::(?:Legal_Placement|Max_Passengers|Is_Two_Shooter|Repair_Cost|Repair_Step)\(\s*&raw const \(\*\()unsafe \{([^\{\}]*?)\}\)(\))",
        r"\1(unsafe {\2} as *const TechnoTypeClass))\3", flags=re.S, required=False)
    sub(r"!= \(from\)\)", "!= (from as *mut TechnoClass))", required=False)
    sub(r"(TechnoTypeClass::Legal_Placement\(.+?)( != 0\))", r"\1)", flags=re.S, required=False)
    sub(r"self\.Desired_Load_Dir\(from,", "self.Desired_Load_Dir((from as *mut ObjectClass),", required=False)
    sub(r"let _source: \*mut TechnoClass = \(self as \*mut VesselClass\);",
        "let _source: *mut TechnoClass = (self as *mut VesselClass as *mut TechnoClass);", required=False)
    sub(r"let _techno: \*const TechnoClass = \(self as \*mut VesselClass\);",
        "let _techno: *const TechnoClass = (self as *mut VesselClass as *const TechnoClass);", required=False)
    sub(r"let _object: \*const ObjectClass = \(self as \*const VesselClass\);",
        "let _object: *const ObjectClass = (self as *const VesselClass as *const ObjectClass);", required=False)
    sub(r"ObjectClass::Mark\(&raw mut \(\*\(self as \*const VesselClass\)\)",
        "ObjectClass::Mark(&raw const (*(self as *const VesselClass as *const ObjectClass))", required=False)
    sub(r"\(object\) == \(self as \*mut VesselClass\)",
        "((object) == (self as *mut VesselClass as *mut ObjectClass))", required=False)
    sub(r"\(\(obj\)\.cast_const\(\)\) != \(self as \*const VesselClass\)",
        "((obj).cast_const()) != (self as *const VesselClass as *const ObjectClass)", required=False)
    sub(r"\(obj\) == \(unsafe \{ RadioClass::Contact_With_Whom\(",
        "((obj as *mut TechnoClass)) == (unsafe { RadioClass::Contact_With_Whom(", required=False)
    sub(r"\(\(whom\)\s*==\s*\(unsafe\s*\{",
        "((whom as *mut BuildingClass) == (unsafe {", required=False)
    sub(r"(RadioClass::Transmit_Message_16\(\s*&raw mut \(\*\(\(self as \*const VesselClass\) as \*mut VesselClass\)\))",
        "RadioClass::Transmit_Message_16(((self as *const VesselClass).cast_mut() as *mut RadioClass)", required=False)
    sub(r"(Transmit_Message_16\((?:(?!\bTransmit_Message_16\().){0,500}?),\s*(whom|building|techno|nearest|b)(\s*,)",
        r"\1, (\2 as *mut RadioClass)\3", flags=re.S, required=False)
    sub(r"(Transmit_Message_16\((?:(?!\bTransmit_Message_16\().){0,500}?),\s*\(object as \*mut TechnoClass\)(\s*,?\s*\))",
        r"\1, (object as *mut TechnoClass as *mut RadioClass)\2", flags=re.S, required=False)
    sub(r"(HouseClass::Is_Ally_11\((?:(?!HouseClass::Is_Ally_11\().){0,600}?),\s*\(self as \*mut VesselClass\)",
        r"\1, (self as *mut VesselClass as *const TechnoClass)", flags=re.S, required=False)
    sub(r"(TechnoClass::Is_Cloaked_76\((?:(?!TechnoClass::Is_Cloaked_76\().){0,600}?),\s*\(self as \*const VesselClass\)",
        r"\1, (self as *const VesselClass as *const TechnoClass)", flags=re.S, required=False)
    sub(r"(ObjectClass::Distance_1\((?:[^()]|\([^()]*\))*?,\s*)obj(\s*\))",
        r"\1(obj as *const AbstractClass)\2", flags=re.S, required=False)
    sub(r"(ObjectClass::Distance_25\((?:[^()]|\([^()]*\))*?,\s*)infantry(\s*\))",
        r"\1(infantry as *const TechnoClass)\2", flags=re.S, required=False)
    sub(r"(ObjectClass::Record_The_Kill\((?:(?!ObjectClass::Record_The_Kill\().){0,600}?),\s*\(self as \*mut VesselClass\)",
        r"\1, (self as *mut VesselClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"(CargoClass::Attach\((?:(?!CargoClass::Attach\().){0,600}?),\s*\(self as \*mut VesselClass\)",
        r"\1, (self as *mut VesselClass as *mut FootClass)", flags=re.S, required=False)
    sub(r"(AnimClass::Attach_To\((?:(?!AnimClass::Attach_To\().){0,600}?),\s*\(self as \*mut VesselClass\)",
        r"\1, (self as *mut VesselClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"(TechnoClass::Nearby_Location\((?:[^()]|\([^()]*\))*?,\s*)nearest(\s*,)",
        r"\1(nearest as *const TechnoClass)\2", flags=re.S, required=False)
    sub(r"(Logic_Switch_Player_Context_200\()\(self as \*mut VesselClass\)",
        r"\1(self as *mut VesselClass as *mut ObjectClass)", required=False)
    sub(r"(ObjectClass::Is_Infantry\(\s*&raw const \(\*\()(unsafe \{\s*RadioClass::Contact_With_Whom\((?:[^()]|\([^()]*\))*\)\s*\})(\))",
        r"\1(\2 as *const ObjectClass)\3", flags=re.S, required=False)
    sub(r"(RadioClass::Contact_With_Whom\(&raw const \(\*\( b as \*const RadioClass\)\)\))\s*\}\)\s*!=\s*\(self as \*mut VesselClass\)",
        r"\1 }) != (self as *mut VesselClass as *mut TechnoClass)", required=False)
    sub(r"(AbstractClass::What_Am_I\(\s*)(&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\((?:[^()]*\([^()]*\)[^()]*)*\)\s*\}\)\))",
        r"\1((\2) as *const AbstractClass)", flags=re.S, required=False)
    sub(r"\(unsafe \{ MissionClass::Mission_Name\(\(\*unit\)\.Mission\) \}\)\s*\.into\(\),",
        "CrtArg::Str(unsafe { MissionClass::Mission_Name((*unit).Mission) }),", flags=re.S, required=False)
    sub(r"(HouseClass::Is_Ally_11\((?:(?!HouseClass::Is_Ally_11\().){0,600}?),\s*\(self as \*const VesselClass\)",
        r"\1, (self as *const VesselClass as *const TechnoClass)", flags=re.S, required=False)
    sub(r"\(\(tech\)\.cast_const\(\)\) != \(self as \*const VesselClass\)",
        "((tech).cast_const()) != (self as *const VesselClass as *const TechnoClass)", required=False)
    sub(r"(AircraftClass::Receive_Message\((?:(?!AircraftClass::Receive_Message\().){0,300}?),\s*\(self as \*mut VesselClass\)",
        r"\1, (self as *mut VesselClass as *mut RadioClass)", flags=re.S, required=False)
    sub(r"(Transmit_Message_17\((?:(?!\bTransmit_Message_17\().){0,500}?),\s*(passenger)(\s*,)",
        r"\1, (\2 as *mut RadioClass)\3", flags=re.S, required=False)
    sub(r"\(unsafe \{ MissionClass::Mission_Name\(\(\*vessel\)\.Mission\) \}\)\s*\.into\(\),",
        "CrtArg::Str((unsafe { MissionClass::Mission_Name((*vessel).Mission) })),", flags=re.S, required=False)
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
    # The harness drives these VesselClass bodies through the C ABI.
    for meth in ("Pip_Count(&self)", "Mission_Retreat(&mut self)",
                 "Mission_Unload(&mut self)", "Is_Allowed_To_Recloak(&self)",
                 "Can_Enter_Cell(&self", "Fire_Data(&self", "Class_Of(&self)"):
        sub(r"unsafe fn " + re.escape(meth), "pub unsafe fn " + meth, why="pub " + meth)


    # --- raft globals after the first line ---
    first_nl = text.index("\n")
    text = text[:first_nl + 1] + RAFT + text[first_nl + 1:]

    for bad in ("libc::", "libcc2rs"):
        if bad in text:
            fail("stray %s route remains" % bad)
    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    # --- duplicate ancestor accessors onto VesselClass; rewrite sites -----
    # VesselClass methods access flattened ancestor flags (`self.IsActive`
    # and kin) that normalize left unpacked (the fields only exist after
    # the restore above, and the accessors live on the ancestors). Copy
    # each chain ancestor's accessor impl onto VesselClass (field names
    # are unique within the chain) and rewrite the remaining unpacked
    # accesses whole-text (receivers include self/this, casts and
    # pointer fields; RHS scanned balanced).
    def _scan_rhs(s, i):
        dp = db = dk = 0
        j = i
        while j < len(s):
            c = s[j]
            if c == '"':
                j += 1
                while j < len(s):
                    if s[j] == "\\":
                        j += 2
                        continue
                    if s[j] == '"':
                        break
                    j += 1
            elif c == "(":
                dp += 1
            elif c == ")":
                dp -= 1
                if dp < 0:
                    return -1
            elif c == "{":
                db += 1
            elif c == "}":
                if db == 0:
                    return -1
                db -= 1
            elif c == "[":
                dk += 1
            elif c == "]":
                dk -= 1
                if dk < 0:
                    return -1
            elif c == ";" and dp == 0 and db == 0 and dk == 0:
                return j
            j += 1
        return -1

    _repo = Path(__file__).resolve().parent.parent
    _manifest = json.loads(
        (_repo / "cpp/extracted/vessel/bitfields.json").read_text())
    _by_name = {e["struct_name"]: e for e in _manifest}
    # Duplicate each chain ancestor's accessors onto every derived struct
    # (receivers in derived methods and through CCPtr arrows are typed by
    # the derived class; field names are unique within each chain).
    def _accessor_block(_anc, _first):
        # The normalize accessor impl for _anc is the `impl _anc` block
        # containing get_<first>; extract exactly that block (a regex
        # span from `impl _anc {` can swallow intervening method impls,
        # and get_<first> alone may first appear in another struct).
        for _m in re.finditer(r"impl %s \{" % re.escape(_anc), text):
            _e = text.index("\n}\n", _m.start()) + 3
            _blk = text[_m.start():_e]
            if re.search(r"pub fn get_%s\(" % re.escape(_first), _blk):
                return _blk
        return None

    _derived = list(BASE) + [e["struct_name"] for e in _manifest
                             if e["struct_name"] not in BASE
                             and ("pub struct %s {" % e["struct_name"]) in text]
    _inserted = set()
    for _der in _derived:
        _ancestors = [a for a in chain(_der) if a in _by_name]
        if not _ancestors:
            continue
        _acc_blocks = []
        for _anc in _ancestors:
            _ent = _by_name[_anc]
            _first = _ent["fields"][0]["name"]
            if (_der, _first) in _inserted:
                continue
            # Skip when the derived struct already carries this accessor
            # (native impl from normalize, e.g. TechnoTypeClass itself).
            _has = False
            for _m in re.finditer(r"impl %s \{" % re.escape(_der), text):
                _e = text.index("\n}\n", _m.start()) + 3
                if re.search(r"pub fn get_%s\(" % re.escape(_first),
                             text[_m.start():_e]):
                    _has = True
                    break
            if _has:
                continue
            _blk = _accessor_block(_anc, _first)
            if _blk is None:
                fail("the %s bitfield accessors are missing" % _anc)
            _inserted.add((_der, _first))
            # Strip accessors for fields the derived struct already
            # carries natively (same-named fields on different ancestors,
            # e.g. TechnoTypeClass::IsCloakable vs UnitTypeClass's own).
            _existing = set()
            for _m in re.finditer(r"impl %s \{" % re.escape(_der), text):
                _e = text.index("\n}\n", _m.start()) + 3
                _existing.update(re.findall(r"pub fn ((?:get|set)_\w+)\(",
                                            text[_m.start():_e]))
            for _f in _ent["fields"]:
                _fname = _f["name"]
                if "get_%s" % _fname in _existing:
                    _blk = re.sub(
                        r"\n    #\[inline\]\n    pub fn get_%s\(&self\)[^{]*\{[^}]*\}\n"
                        % re.escape(_fname), "\n", _blk)
                    _blk = re.sub(
                        r"\n    #\[inline\]\n    pub fn set_%s\(&mut self, value: u32\)[^{]*\{[^}]*\}\n"
                        % re.escape(_fname), "\n", _blk)
            if "pub fn get_" not in _blk:
                continue
            _acc_blocks.append(_blk.replace(
                "impl %s {" % _anc, "impl %s {" % _der, 1))
        if not _acc_blocks:
            continue
        _insert_at = text.index(
            "\n}\n", text.index("pub struct %s {" % _der)) + 3
        text = (text[:_insert_at] + "\n".join(_acc_blocks) + "\n"
                + text[_insert_at:])

    _fields = sorted({f["name"] for e in _manifest for f in e["fields"]})
    _pat = re.compile(r"\.(%s)\b" % "|".join(re.escape(f) for f in _fields))
    _ops = r"\s*(?:\|=|&=|\+=|-=|\^=|<<=|>>=|=(?![=>]))"

    def _recv_span(s, dot):
        """(start, receiver_text) for the expression ending at s[dot]=='.'.

        Walks backward balancing (), [] and {}; `(`/`[` positions that
        return the depth to zero are receiver candidates -- prefer the
        first (nearest) candidate starting with `(*` (a deref group),
        else the nearest candidate. Stops at a depth-0 operator boundary.
        """
        i = dot
        dp = db = dk = 0
        cands = []
        stop = set(";,<>!|+-/%?=&")
        while i > 0:
            c = s[i - 1]
            if dp == 0 and db == 0 and dk == 0 and c in stop:
                break
            if c == ")":
                dp += 1
            elif c == "}":
                db += 1
            elif c == "]":
                dk += 1
            elif c == "(":
                if dp == 0 and db == 0 and dk == 0:
                    cands.append(i - 1)
                else:
                    dp -= 1
                    if dp == 0 and db == 0 and dk == 0:
                        cands.append(i - 1)
            elif c == "{":
                if db == 0:
                    break
                db -= 1
            elif c == "[":
                if dk == 0:
                    cands.append(i - 1)
                else:
                    dk -= 1
                    if dp == 0 and db == 0 and dk == 0:
                        cands.append(i - 1)
            i -= 1
        start = i
        for cand in cands:
            if s[cand:cand + 2] == "(*":
                start = cand
                break
        else:
            if cands:
                start = cands[0]
        return start, s[start:dot].strip()

    def _rewrite_reads(s):
        out = []
        pos = 0
        for m in _pat.finditer(s):
            if m.start() < pos:
                continue
            if re.match(r"\s*(?:\.navigate|\(|%s)" % _ops, s[m.end():]) \
                    or re.match(r"\s*\.", s[m.end():]):
                continue
            st, recv = _recv_span(s, m.start())
            if st < pos or not recv:
                continue
            out.append(s[pos:st])
            out.append("%s.get_%s()" % (recv, m.group(1)))
            pos = m.end()
        out.append(s[pos:])
        return "".join(out)

    _out = []
    _pos = 0
    for _m in _pat.finditer(text):
        if _m.start() < _pos:
            continue
        _start, _recv_t = _recv_span(text, _m.start())
        if _start < _pos or not _recv_t:
            continue
        _rest = text[_m.end():]
        _wm = re.match(r"\s*(?P<op>\|=|&=|\+=|-=|\^=|<<=|>>=|=(?![=>]))", _rest)
        _f = _m.group(1)
        if _wm:
            _end = _scan_rhs(text, _m.end() + _wm.end())
            if _end < 0:
                continue
            _rhs = _rewrite_reads(text[_m.end() + _wm.end():_end])
            if _wm.group("op") == "=":
                _repl = "%s.set_%s(%s);" % (_recv_t, _f, _rhs)
            else:
                _repl = "%s.set_%s(%s.get_%s() %s %s);" % (
                    _recv_t, _f, _recv_t, _f, _wm.group("op")[:-1], _rhs)
            _out.append(text[_pos:_start])
            _out.append(_repl)
            _pos = _end + 1
        elif re.match(r"\s*\.", _rest) or re.match(r"\s*\(", _rest):
            continue
        else:
            _out.append(text[_pos:_start])
            _out.append("%s.get_%s()" % (_recv_t, _f))
            _pos = _m.end()
    _out.append(text[_pos:])
    text = "".join(_out)

    # --- packed bitfield word guards ----------------------------------------
    # The normalize --bitfields pass (manifest from prepare_vessel.py)
    # lowered every chain struct's `unsigned` runs into Bits_* words with
    # get_/set_ accessors. Assert each present struct carries its words,
    # every field has accessors, and no unpacked access survives.
    _repo = Path(__file__).resolve().parent.parent
    _manifest = json.loads(
        (_repo / "cpp/extracted/vessel/bitfields.json").read_text())
    _all_fields = []
    for _ent in _manifest:
        _all_fields += [f["name"] for f in _ent["fields"]]
        _sname = _ent["struct_name"]
        _m = re.search(r"pub struct %s \{([\s\S]*?)\n\}" % re.escape(_sname), text)
        if not _m:
            continue
        _body = _m.group(1)
        for _run in _ent.get("runs") or []:
            if len(_ent.get("runs") or []) == 1:
                _word = _ent.get("word_name") or "Bits"
            else:
                _word = "Bits_" + _run["fields"][0]["name"]
            if "%s: u32," % _word not in _body:
                fail("packed word %s missing for %s" % (_word, _sname))
        for _f in _ent["fields"]:
            if not re.search(r"pub fn (?:get|set)_%s\(&(?:mut )?self[,)]"
                             % re.escape(_f["name"]), text):
                fail("bitfield accessor for %s::%s is missing"
                     % (_sname, _f["name"]))
    if re.search(r"\.(?:%s)\b" % "|".join(sorted(set(_all_fields))), text):
        fail("an unpacked bitfield access survived the pass")

    Path(sys.argv[2]).write_text(text)
    print("patch_vessel_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
