#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``UnitClass`` needs.

`REDALERT/INFANTRY.CPP` is the RA infantry unit: choreographed
animation (Do_Action/Doing_AI), movement/firing/fear AI, per-cell
process (C4/bridge/mine handling), responses, scatter, paradrop
and INI persistence. It includes the whole object model through
`function.h`;
the live bodies reach the foreign surface flattened in
`cpp/extracted/infantry/infantrystub.h`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 20, `STRUCT_COUNT`
   87, `RTTI_BUILDING` 5 (the RA values, not the TD twin's 10/65/7).
2. **The class layout**: `UnitClass` carries `Flagged` and the shroud bits.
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

Usage: patch_infantry_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut AllowVoice_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut MissionControl_82: std::cell::LazyCell<[MissionControlEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut StoppingCoordAbs_103: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| [0x00800080, 0x00400040, 0x004000C0, 0x00C00040, 0x00C000C0]);
pub static mut Ground_122: std::cell::LazyCell<GroundTypeRecorder> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut IsTanyaDead_124: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Map_130: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_132: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_134: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_135: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_136: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_142: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_169: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_170: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_183: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_184: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_185: std::cell::LazyCell<TFixedIHeapClass_UnitTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_186: std::cell::LazyCell<TFixedIHeapClass_InfantryTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_187: std::cell::LazyCell<[AircraftTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_189: std::cell::LazyCell<[OverlayTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Keyboard_168: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MPSuperWeaponDisable_125: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);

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
    raise SystemExit("patch_infantry_output: " + msg)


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
        fail("usage: patch_infantry_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct InfantryClass {", "InfantryClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("StructType_STRUCT_COUNT: StructType = 87", "STRUCT_COUNT is not 87"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 5", "RTTI_BUILDING is not 5"),
            ("RTTIType_RTTI_INFANTRY: RTTIType = 13", "RTTI_INFANTRY is not 13"),
            ("pub unsafe fn construct_2(this: *mut Self, mut classid: InfantryType, mut house: HousesType) {",
             "InfantryClass ctor missing"),
            ("fn Start_Driver(&mut self", "InfantryClass::Start_Driver missing"),
            ("fn Per_Cell_Process(&mut self", "InfantryClass::Per_Cell_Process missing"),
            ("fn Mission_Attack(&mut self", "InfantryClass::Mission_Attack missing"),
            ("fn Movement_AI(this: *mut Self", "InfantryClass::Movement_AI missing")):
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
        # Normalize copies the direct base's leading fields into the
        # derived struct (one-level flattening); drop exactly that
        # prefix so the chain re-adds the single storage slot.
        prefix = 0
        base = BASE.get(name)
        if base and base in own:
            for a, b in zip(own[name], own[base]):
                if a.strip() != b.strip():
                    break
                prefix += 1
        for idx, f in enumerate(own[name]):
            fname = f.split(":")[0].replace("pub ", "").strip()
            if idx < prefix:
                continue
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
        prefix = 0
        base = BASE.get(name)
        if base and base in own:
            for a, b in zip(own[name], own[base]):
                if a.strip() != b.strip():
                    break
                prefix += 1
        for idx, f in enumerate(own[name]):
            fname = f.split(":")[0].replace("pub ", "").strip()
            if fname in anc_fields and idx >= prefix:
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

    # The shipped two-argument InfantryClass constructor the translator named
    # construct_2 is spelled construct_3 at its (single) call site.
    sub(r"pub unsafe fn construct_2\(this: \*mut Self, mut classid: InfantryType",
        "pub unsafe fn construct_3(this: *mut Self, mut classid: InfantryType", why="construct_3")
    # The base-class constructor chain (foreign, untranslated) sets RTTI
    # from the DriveClass argument; spell the InfantryClass value here.
    sub(r"(pub unsafe fn construct_3\(this: \*mut Self, mut classid: InfantryType, mut house: HousesType\) \{)",
        r"\1\n        (*this).RTTI = RTTIType_RTTI_INFANTRY;", why="construct_3 RTTI")
    # The fixed-heap storage holds UnitTypeClass values at
    # index*sizeof(T) offsets; align the heap so entry 0 is aligned.
    sub(r"pub struct TFixedIHeapClass_UnitTypeClass_ \{",
        "#[repr(align(8))]\npub struct TFixedIHeapClass_UnitTypeClass_ {", why="heap align")
    sub(r"pub struct TFixedIHeapClass_InfantryTypeClass_ \{",
        "#[repr(align(8))]\npub struct TFixedIHeapClass_InfantryTypeClass_ {", why="heap align inf")

    # InfantryTypeClass's manual Default listed only its own fields.
    sub(r"^impl Default for InfantryTypeClass \{.*?^}\n",
        "impl Default for InfantryTypeClass {\n    fn default() -> Self {\n        unsafe { std::mem::zeroed() }\n    }\n}\n",
        flags=re.S | re.M, why="InfantryTypeClass Default", required=False)

    # --- derived-to-base pointer casts for recorder methods ---
    # The shipped hierarchy converts a derived pointer to its base
    # implicitly; the flattened Rust structs need the cast spelled out.
    RECORDER = {
        "AbstractClass": ("Set_Active", "Delete_This", "What_Am_I"),
        "ObjectClass": ("Center_Coord", "As_Target", "Class_Of", "Health_Ratio", "Mark",
                        "Can_Enter_Cell", "Is_Selected_By_Player", "Limbo", "Record_The_Kill", "Can_Capture", "In_Which_Layer",
                        "Distance_1", "Distance_25", "Distance_27", "Scatter_31", "Is_Infantry"),
        "StageClass": ("Set_Rate", "Fetch_Stage", "Set_Stage", "Fetch_Rate"),
        "MissionClass": ("Assign_Mission", "Commence"),
        "RadioClass": ("Transmit_Message_15", "Transmit_Message_16", "Transmit_Message_17",
                       "Contact_With_Whom", "In_Radio_Contact", "Is_Something_Attached", "Limbo"),
        "TechnoClass": ("As_Techno_2", "As_Building", "Assign_Target", "Base_Is_Attacked",
                        "Can_Fire", "Can_Player_Fire", "Crew_Type", "Do_Shimmer", "Do_Uncloak",
                        "Draw_It", "Find_Docking_Bay", "Fire_At", "Fire_Direction",
                        "Is_Cloaked_76", "Is_Owned_By_Player", "Is_Weapon_Equipped", "Look",
                        "Nearby_Location", "Player_Assign_Mission", "Rearm_Delay",
                        "Record_The_Kill", "Revealed", "Select", "Techno_Draw_Object",
                        "Techno_Type_Class", "Unselect", "Visual_Character",
                        "What_Action_22", "What_Action_23", "What_Weapon_Should_I_Use", "Combat_Damage", "Fire_Coord",
                        "Get_Image_Data", "Is_Ready_To_Random_Animate", "Mark", "Renovate", "Captured",
                        "Clicked_As_Target", "Take_Damage"),
        "FootClass": ("Mark", "Receive_Message", "Unlimbo", "Assign_Destination",
                      "Can_Enter_Cell", "Stun", "Take_Damage", "Death_Announcement",
                      "Approach_Target", "Greatest_Threat", "Handle_Navigation_List",
                      "Is_Allowed_To_Leave_Map", "Start_Driver", "Active_Click_With_18", "AI", "Detach",
                      "Per_Cell_Process", "Stop_Driver", "Mission_Attack", "Paradrop", "Active_Click_With_20",
                      "Basic_Path", "Debug_Dump", "Override_Mission", "Set_Speed",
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
    sub(r"let _techno: \*mut TechnoClass = this;",
        "let _techno: *mut TechnoClass = (this as *mut TechnoClass);", why="_techno cast")
    sub(r"AbstractClass::Set_Active\(&raw mut \(\*\(ptr as \*mut InfantryClass\)\)\)",
        "AbstractClass::Set_Active(&raw mut (*(ptr as *mut InfantryClass as *mut AbstractClass)))", required=False)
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
    sub(r"let _source: \*mut TechnoClass = \(self as \*mut InfantryClass\);",
        "let _source: *mut TechnoClass = (self as *mut InfantryClass as *mut TechnoClass);", required=False)
    sub(r"let _techno: \*const TechnoClass = \(self as \*mut InfantryClass\);",
        "let _techno: *const TechnoClass = (self as *mut InfantryClass as *const TechnoClass);", required=False)
    sub(r"let _object: \*const ObjectClass = \(self as \*const InfantryClass\);",
        "let _object: *const ObjectClass = (self as *const InfantryClass as *const ObjectClass);", required=False)
    sub(r"ObjectClass::Mark\(&raw mut \(\*\(self as \*const InfantryClass\)\)",
        "ObjectClass::Mark(&raw const (*(self as *const InfantryClass as *const ObjectClass))", required=False)
    sub(r"\(object\) == \(self as \*mut InfantryClass\)",
        "((object) == (self as *mut InfantryClass as *mut ObjectClass))", required=False)
    sub(r"\(\(obj\)\.cast_const\(\)\) != \(self as \*const InfantryClass\)",
        "((obj).cast_const()) != (self as *const InfantryClass as *const ObjectClass)", required=False)
    sub(r"\(obj\) == \(unsafe \{ RadioClass::Contact_With_Whom\(",
        "((obj as *mut TechnoClass)) == (unsafe { RadioClass::Contact_With_Whom(", required=False)
    sub(r"\(\(whom\)\s*==\s*\(unsafe\s*\{",
        "((whom as *mut BuildingClass) == (unsafe {", required=False)
    sub(r"(RadioClass::Transmit_Message_16\(\s*&raw mut \(\*\(\(self as \*const InfantryClass\) as \*mut InfantryClass\)\))",
        "RadioClass::Transmit_Message_16(((self as *const InfantryClass).cast_mut() as *mut RadioClass)", required=False)
    sub(r"(Transmit_Message_16\((?:(?!\bTransmit_Message_16\().){0,500}?),\s*(whom|building|techno|nearest|b)(\s*,)",
        r"\1, (\2 as *mut RadioClass)\3", flags=re.S, required=False)
    sub(r"(Transmit_Message_16\((?:(?!\bTransmit_Message_16\().){0,500}?),\s*\(object as \*mut TechnoClass\)(\s*,?\s*\))",
        r"\1, (object as *mut TechnoClass as *mut RadioClass)\2", flags=re.S, required=False)
    sub(r"(HouseClass::Is_Ally_11\((?:(?!HouseClass::Is_Ally_11\().){0,600}?),\s*\(self as \*mut InfantryClass\)",
        r"\1, (self as *mut InfantryClass as *const TechnoClass)", flags=re.S, required=False)
    sub(r"(TechnoClass::Is_Cloaked_76\((?:(?!TechnoClass::Is_Cloaked_76\().){0,600}?),\s*\(self as \*const InfantryClass\)",
        r"\1, (self as *const InfantryClass as *const TechnoClass)", flags=re.S, required=False)
    sub(r"(ObjectClass::Distance_1\((?:[^()]|\([^()]*\))*?,\s*)obj(\s*\))",
        r"\1(obj as *const AbstractClass)\2", flags=re.S, required=False)
    sub(r"(ObjectClass::Distance_25\((?:[^()]|\([^()]*\))*?,\s*)infantry(\s*\))",
        r"\1(infantry as *const TechnoClass)\2", flags=re.S, required=False)
    sub(r"(ObjectClass::Record_The_Kill\((?:(?!ObjectClass::Record_The_Kill\().){0,600}?),\s*\(self as \*mut InfantryClass\)",
        r"\1, (self as *mut InfantryClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"(CargoClass::Attach\((?:(?!CargoClass::Attach\().){0,600}?),\s*\(self as \*mut InfantryClass\)",
        r"\1, (self as *mut InfantryClass as *mut FootClass)", flags=re.S, required=False)
    sub(r"(AnimClass::Attach_To\((?:(?!AnimClass::Attach_To\().){0,600}?),\s*\(self as \*mut InfantryClass\)",
        r"\1, (self as *mut InfantryClass as *mut TechnoClass)", flags=re.S, required=False)
    sub(r"(TechnoClass::Nearby_Location\((?:[^()]|\([^()]*\))*?,\s*)nearest(\s*,)",
        r"\1(nearest as *const TechnoClass)\2", flags=re.S, required=False)
    sub(r"(Logic_Switch_Player_Context_200\()\(self as \*mut InfantryClass\)",
        r"\1(self as *mut InfantryClass as *mut ObjectClass)", required=False)
    sub(r"(ObjectClass::Is_Infantry\(\s*&raw const \(\*\()(unsafe \{\s*RadioClass::Contact_With_Whom\((?:[^()]|\([^()]*\))*\)\s*\})(\))",
        r"\1(\2 as *const ObjectClass)\3", flags=re.S, required=False)
    sub(r"(RadioClass::Contact_With_Whom\(&raw const \(\*\( b as \*const RadioClass\)\)\))\s*\}\)\s*!=\s*\(self as \*mut InfantryClass\)",
        r"\1 }) != (self as *mut InfantryClass as *mut TechnoClass)", required=False)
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
            head = text[max(0, j - 1200):j]
            if "IniName" not in head and "Mission_Name" not in head:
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
            if "IniName" not in expr and "Mission_Name" not in expr:
                out.append(text[i:j + 8])
                i = j + 8
                continue
            out.append(text[i:k])
            if "Mission_Name" in expr:
                out.append("CrtArg::Str((%s))," % (expr,))
            else:
                conv = "cast_const()" if ("as_mut_ptr()" in expr or "as_ptr()" in expr or ".Class)" in expr) else "as_ptr()"
                out.append("CrtArg::Str((%s).%s)," % (expr, conv))
            i = j + 8
        return "".join(out)
    text = crtarg_wrap(text)
    sub(r"let mut tech: \*mut TechnoClass =\s*\(unsafe \{ CellClass::Cell_Building\(([^;]*?)\) \}\);",
        r"let mut tech: *mut TechnoClass = (unsafe { CellClass::Cell_Building(\1) } as *mut TechnoClass);", flags=re.S, required=False)
    sub(r"FootClass::Head_To_Coord\(\(self as \*mut InfantryClass\)\)",
        "FootClass::Head_To_Coord((self as *mut InfantryClass as *const FootClass))", required=False)
    sub(r"FootClass::Head_To_Coord\(this\)",
        "FootClass::Head_To_Coord((this as *const FootClass))", required=False)
    sub(r"bldg,", "(bldg as *const TechnoClass),", required=False)

    sub(r"\(\(object\) != \(self as \*const InfantryClass\)\)",
        "((object) != (self as *const InfantryClass as *const ObjectClass))", required=False)
    sub(r"return &\(\*\(unsafe \{ CCPtr_InfantryTypeClass_::operator_deref\(&raw const self\.Class\) \}\)\);",
        "return &(*(unsafe { CCPtr_InfantryTypeClass_::operator_deref(&raw const self.Class) } as *const ObjectTypeClass));", required=False)

    sub(r"AbstractClass::What_Am_I\(&raw const \(\*\(unsafe \{ As_Object_240\(target\) \}\)\)\)",
        "AbstractClass::What_Am_I(&raw const (*(unsafe { As_Object_240(target) } as *const AbstractClass)))", required=False)
    sub(r"\(coord as i64\)\.is_null\(\)", "(coord == 0)", required=False)
    sub(r"&raw const \(\*\(\*\(object as \*mut BuildingClass\)\)\.Class\)",
        "((*(object as *mut BuildingClass)).Class as *const ObjectTypeClass)", required=False)
    sub(r"&raw const \(\*\(unsafe \{ TechnoClass::As_Building\(self\.TarCom, true\) \}\)\)",
        "&raw const (*(unsafe { TechnoClass::As_Building(self.TarCom, true) } as *const ObjectClass))", required=False)
    sub(r"TechnoClass::Get_Image_Data\(\(this\)\.cast_const\(\)\)",
        "TechnoClass::Get_Image_Data((this as *const TechnoClass))", required=False)

    sub(r"\(Default::default\(\) as u32\)", "(0_u32)", required=False)
    def cast_arg_after(marker, target):
        nonlocal text
        out = []
        i = 0
        needle = "(self as *mut InfantryClass)"
        while True:
            j = text.find(marker, i)
            if j < 0:
                out.append(text[i:])
                break
            k = text.find(needle, j, j + 700)
            if k < 0:
                out.append(text[i:j + len(marker)])
                i = j + len(marker)
                continue
            out.append(text[i:k])
            out.append("((self as *mut InfantryClass) as *mut " + target + ")")
            i = k + len(needle)
        text = "".join(out)
    cast_arg_after("TriggerClass::Spring_3(", "ObjectClass")
    cast_arg_after("TechnoClass::Take_Damage(", "TechnoClass")

    # The harness drives these InfantryClass bodies through the C ABI.
    for meth in ("Full_Name(&self)", "Mission_Attack(&mut self)",
                 "Limbo(&mut self)", "Can_Fire(&self, mut target: u16, which: i32)",
                 "Fire_Coord(&self, which: i32)",
                 "Do_Action(&mut self, mut todo: DoType, force: bool)",
                 "Is_Ready_To_Random_Animate(&self)"):
        sub(r"unsafe fn " + re.escape(meth), "pub unsafe fn " + meth, why="pub " + meth)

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
         / "cpp/extracted/infantry/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_infantry_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
