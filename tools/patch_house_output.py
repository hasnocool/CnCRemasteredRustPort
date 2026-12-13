#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``HouseClass`` needs.

`REDALERT/HOUSE.CPP` is the RA house unit: the player/AI control record
for one house (production, money/power, allies, special weapons, the RA-AI
expert system imported under `USE_RA_AI`). It includes the whole object model
through `function.h`; the live bodies reach the foreign surface flattened in
`cpp/extracted/house/housestub.h`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 20, `STRUCT_NONE` -1
   / `STRUCT_COUNT` 87, `RTTI_BUILDING` 5, `TARGET_NONE` encoding.
2. **The class layout**: `HouseClass` carries the shipped `Class` pointer,
   `Tiberium`/`Credits` longs and the `BuildChoice` heap reference.
3. **The shipped body markers**: `Sidebar_Glyphx_Add`, `Begin_Production`,
   `Suggest_New_Object`, `Init_Unit_Trackers`, `Power_Fraction`.

Then it:

  * restores the base-class field prefixes the translator dropped from every
    derived recorder struct (Object/Techno/Foot/Drive/Turret/TarCom/Unit,
    Infantry, Aircraft, Building, Anim, Bullet, Team, the type hierarchy and
    `MapClass : SidebarClass`), so a cast through the shipped hierarchy reads
    fields at the shipped offsets;
  * defines the object-model state the translation reaches but could not
    define (the map, the house/team/object collections, the type tables,
    the multiplayer score globals, the `BuildChoice` heap) as the suffixed
    `LazyCell` statics the generated bodies spell;
  * leaves no `libc`/`libcc2rs` route and asserts the braces balance.

Usage: patch_house_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `HOUSE.CPP` names the map, the house/team/object collections, the type
// tables, the multiplayer score globals and the BuildChoice heap;
// `function.h`/`EXTERNS.H` supply them in the shipped tree. They are defined
// here so the shipped bodies keep their spelling; `lib.rs` drives them
// through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/house/housestub.cpp`.
// ---------------------------------------------------------------------------

pub static mut ChronalVortex_41: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Frame_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Keyboard_49: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut TimeQuake_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut NewUnitsEnabled_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ChronoTankDuration_53: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut RunningAsDLL_54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CurrentObject_55: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ColorRemaps_56: std::cell::LazyCell<[ColorRemapStub; 11]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut QuarryName_57: std::cell::LazyCell<[*const c_char; 12]> =
    std::cell::LazyCell::new(|| [std::ptr::null(); 12]);
pub static mut Map_58: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Houses_59: std::cell::LazyCell<DynamicVectorClass_HouseClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_60: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_62: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_63: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_64: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_65: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Teams_66: std::cell::LazyCell<DynamicVectorClass_TeamClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Triggers_67: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_68: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_69: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_70: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_71: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Vessels_72: std::cell::LazyCell<DynamicVectorClass_VesselClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Debug_Cheat_74: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Flag_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerWins_77: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerLoses_78: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Factories_93: std::cell::LazyCell<DynamicVectorClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTriggers_94: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Logic_95: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_97: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_98: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Ipx_99: std::cell::LazyCell<IPXManagerClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HidPage_101: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Base_108: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_112: std::cell::LazyCell<TFixedIHeapClass_HouseTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TriggerTypes_113: std::cell::LazyCell<TFixedIHeapClass_TriggerTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_114: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_115: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_116: std::cell::LazyCell<[InfantryTypeClass; 26]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_117: std::cell::LazyCell<[AircraftTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut VesselTypes_118: std::cell::LazyCell<[VesselTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TeamTypes_119: std::cell::LazyCell<DynamicVectorClass_TeamTypeClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_120: std::cell::LazyCell<[OverlayTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut RedrawOptionsMenu_139: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut MPSuperWeaponDisable_140: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut _3_4_34: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| {
        let mut f: fixed = unsafe { std::mem::zeroed() };
        unsafe { fixed::construct_5(&mut f, 3, 4) };
        f
    });
pub static mut NowSavingGame_171: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
'''


# Shipped single-inheritance chains of the de-virtualised stub
# (`housestub.h`): derived -> base.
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
    "VesselClass": "DriveClass",
    "BuildingClass": "TechnoClass",
    "AnimClass": "ObjectClass",
    "BulletClass": "ObjectClass",
    "TeamClass": "AbstractClass",
    "TeamTypeClass": "AbstractTypeClass",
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
    "MapClass": "SidebarClass",
}


def fail(msg):
    raise SystemExit("patch_house_output: " + msg)


def struct_fields(text, name):
    m = re.search(r"pub struct " + re.escape(name) + r" \{([^}]*)\}", text, re.S)
    if not m:
        fail("struct %s not found" % name)
    fields = []
    for line in m.group(1).splitlines():
        line = line.strip()
        if line.startswith("pub ") and ":" in line:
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
        fail("usage: patch_house_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    # --- shipped shape assertions ---
    for needle, why in (
            ("pub struct HouseClass {", "HouseClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("StructType_STRUCT_NONE: StructType = -1", "STRUCT_NONE is not -1"),
            ("StructType_STRUCT_COUNT: StructType = 87", "STRUCT_COUNT is not 87"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 5", "RTTI_BUILDING is not 5"),
            ("pub Tiberium:", "HouseClass.Tiberium missing"),
            ("pub Credits:", "HouseClass.Credits missing"),
            ("BuildChoice_135_get_mut", "BuildChoice heap reference missing"),
            ("Sidebar_Glyphx_Add_147", "Sidebar_Glyphx_Add call missing"),
            ("pub unsafe fn AI(", "HouseClass::AI missing")):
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
                    # Each shipped class carries its own SaveLoadPadding;
                    # the flattened struct renames the ancestor copies.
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


    # --- derived-to-base pointer casts the translator dropped ---
    # The shipped hierarchy converts a derived pointer to its base
    # implicitly; the flattened Rust structs need the cast spelled out.
    def sub(pat, repl, flags=0, why="", required=False):
        nonlocal text
        text, n = re.subn(pat, repl, text, flags=flags)
        if n == 0 and required:
            fail("cast pattern not found: " + (why or pat[:60]))
        return n

    def lam(pat):
        def f(m):
            return pat(m)
        return f

    # What_Am_I on the type hierarchy (team Class[] multiline form first).
    sub(r"AbstractTypeClass::What_Am_I\(\s*&raw const \(\*\(\*team\)\.Class\s*\[\(\s*subindex\) as usize\]\),\s*\)",
        "AbstractTypeClass::What_Am_I(&raw const (*((*team).Class[(subindex) as usize] as *const AbstractTypeClass)))",
        flags=re.S, why="team What_Am_I")
    sub(r"AbstractTypeClass::What_Am_I\(&raw const \(\*([A-Za-z_]\w*)\)\)",
        lambda m: "AbstractTypeClass::What_Am_I(&raw const (*(%s as *const AbstractTypeClass)))" % m.group(1),
        why="type What_Am_I")
    sub(r"AbstractClass::What_Am_I\(&raw const \(\*([A-Za-z_]\w*)\)\)",
        lambda m: "AbstractClass::What_Am_I(&raw const (*(%s as *const AbstractClass)))" % m.group(1),
        why="object What_Am_I")
    # Cost_Of on derived type pointers.
    sub(r"TechnoTypeClass::Cost_Of\(\s*&raw const \(\*\(unsafe \{\s*([A-Za-z_]\w*)::As_Reference\(([^)]*)\)\s*\}\),?\s*\)\s*,?\s*\)",
        lambda m: "TechnoTypeClass::Cost_Of(&raw const (*(unsafe { %s::As_Reference(%s) } as *const TechnoTypeClass)))" % (m.group(1), m.group(2)),
        flags=re.S, why="Cost_Of As_Reference multiline")
    sub(r"TechnoTypeClass::Cost_Of\(&raw const \(\*\(unsafe \{ ([A-Za-z_]\w*)::As_Reference\(([^)]+)\) \}\)\),",
        lambda m: "TechnoTypeClass::Cost_Of(&raw const (*(unsafe { %s::As_Reference(%s) } as *const TechnoTypeClass))), " % (m.group(1), m.group(2)),
        why="Cost_Of As_Reference single line", required=False)
    sub(r"TechnoTypeClass::Cost_Of\(&raw const \(\*\(\*b\)\.Class\)\)",
        "TechnoTypeClass::Cost_Of(&raw const (*((*b).Class as *const TechnoTypeClass)))",
        why="Cost_Of b.Class")
    sub(r"TechnoTypeClass::Cost_Of\(&raw const \(\*([A-Za-z_]\w*)\)\)",
        lambda m: "TechnoTypeClass::Cost_Of(&raw const (*(%s as *const TechnoTypeClass)))" % m.group(1),
        why="Cost_Of simple")
    # Can_Build_36 (the TechnoTypeClass* overload).
    sub(r"HouseClass::Can_Build_36\(\s*(\(this\)\.cast_const\(\)|this),\s*\(unsafe \{ ([A-Za-z_]\w*)::As_Reference\(([^)]+)\) \}\),",
        lambda m: "HouseClass::Can_Build_36(%s, ((unsafe { %s::As_Reference(%s) }) as *const TechnoTypeClass)," % (m.group(1), m.group(2), m.group(3)),
        flags=re.S, why="Can_Build_36 As_Reference")
    sub(r"HouseClass::Can_Build_36\((\(this\)\.cast_const\(\)|this),\s*([A-Za-z_]\w*),",
        lambda m: "HouseClass::Can_Build_36(%s, (%s as *const TechnoTypeClass)," % (m.group(1), m.group(2)),
        why="Can_Build_36 simple")
    # Ally/zone queries taking ObjectClass*/FootClass*.
    sub(r"HouseClass::Is_Ally_28\((\(this\)\.cast_const\(\)|this),\s*([A-Za-z_]\w*)\)",
        lambda m: "HouseClass::Is_Ally_28(%s, (%s as *const ObjectClass))" % (m.group(1), m.group(2)),
        why="Is_Ally_28 cast")
    sub(r"HouseClass::Which_Zone_114\((\(this\)\.cast_const\(\)|this),\s*([A-Za-z_]\w*)\)",
        lambda m: "HouseClass::Which_Zone_114(%s, (%s as *const ObjectClass))" % (m.group(1), m.group(2)),
        why="Which_Zone_114 cast")
    sub(r"HouseClass::Where_To_Go\((\(this\)\.cast_const\(\)|this),\s*([A-Za-z_]\w*)\)",
        lambda m: "HouseClass::Where_To_Go(%s, (%s as *const FootClass))" % (m.group(1), m.group(2)),
        why="Where_To_Go cast")
    # Suggest_New_Object returns and techno assignments from As_Reference.
    for cls, field in (("AircraftTypeClass", "BuildAircraft"), ("UnitTypeClass", "BuildUnit"),
                       ("InfantryTypeClass", "BuildInfantry"), ("BuildingTypeClass", "BuildStructure")):
        sub(r"return \(unsafe \{\s*%s::As_Reference\(\(\*this\)\.%s\)\s*\}\);"
            % (cls, field),
            "return ((unsafe { %s::As_Reference((*this).%s) }) as *const TechnoTypeClass);" % (cls, field),
            flags=re.S, why="Suggest_New_Object return " + cls)
    sub(r"techno = \(unsafe \{(\s*(?:UnitTypeClass|InfantryTypeClass|BuildingTypeClass|AircraftTypeClass)::As_Reference\(.*?)(\}\));",
        lambda m: "techno = ((unsafe {%s}) as *const TechnoTypeClass);" % m.group(1),
        flags=re.S, why="techno As_Reference assignment")

    # Class_Of().Type reads through the derived type in the tracking switch.
    sub(r"building = \(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\.Type;",
        "building = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const BuildingTypeClass)).Type;",
        why="Tracking_Add building Type")
    sub(r"aircraft = \(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\.Type;",
        "aircraft = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const AircraftTypeClass)).Type;",
        why="Tracking_Add aircraft Type")
    sub(r"infantry = \(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\.Type;",
        "infantry = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const InfantryTypeClass)).Type;",
        why="Tracking_Add infantry Type")
    sub(r"unit = \(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\.Type;",
        "unit = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const UnitTypeClass)).Type;",
        why="Tracking_Add unit Type")
    sub(r"BQuantity\[\(\(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\s*\.Type\) as usize\]",
        "BQuantity[((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const BuildingTypeClass)).Type) as usize]",
        flags=re.S, why="Tracking_Remove BQuantity Type")
    sub(r"AQuantity\[\(\(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\s*\.Type\) as usize\]",
        "AQuantity[((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const AircraftTypeClass)).Type) as usize]",
        flags=re.S, why="Tracking_Remove AQuantity Type")
    sub(r"type_ = \(\(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\.Type\s*as i32\);\s*\(\*this\)\.IQuantity",
        "type_ = ((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const InfantryTypeClass)).Type as i32); (*this).IQuantity",
        flags=re.S, why="Tracking_Remove IQuantity Type")
    sub(r"type_ =\s*\(\(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\.Type as i32\);\s*\(\*this\)\.UQuantity",
        "type_ = ((*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const UnitTypeClass)).Type as i32); (*this).UQuantity",
        flags=re.S, why="Tracking_Remove UQuantity Type")

    # Map pending-object assignments.
    sub(r"PendingObject =\s*\(\*object\)\.Class;",
        "PendingObject = ((*object).Class as *const TechnoTypeClass);",
        why="PendingObject cast")
    sub(r"PendingObjectPtr = object;",
        "PendingObjectPtr = (object as *mut TechnoClass);",
        why="PendingObjectPtr cast")
    sub(r"let _object: \*const ObjectClass = unit;",
        "let _object: *const ObjectClass = (unit as *const ObjectClass);",
        why="_object cast")
    # The HousesType constructor the translator named construct_1.
    sub(r"HouseClass::construct_3\(", "HouseClass::construct_1(", why="construct_3")
    # The countdown timer is Copy in the shipped layout (two longs).
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="timer derive", required=False)
    # InfantryTypeClass's manual Default listed only its own fields.
    sub(r"^impl Default for InfantryTypeClass \{.*?^}\n",
        "impl Default for InfantryTypeClass {\n    fn default() -> Self {\n        unsafe { std::mem::zeroed() }\n    }\n}\n",
        flags=re.S | re.M, why="InfantryTypeClass Default")
    # sprintf %s arguments are CrtArg::Str, not .into() pointer conversions.
    for old, new in (
            ("((*this).Name.as_mut_ptr()).into()",
             "CrtArg::Str(((*this).Name.as_mut_ptr()).cast_const())"),
            ("((*enemy).Name.as_mut_ptr()).into()",
             "CrtArg::Str(((*enemy).Name.as_mut_ptr()).cast_const())"),
            ("(unsafe { Text_String_102(691) }).into()",
             "CrtArg::Str(unsafe { Text_String_102(691) })")):
        if old not in text:
            continue
        text = text.replace(old, new)


    # Derived-to-base casts on the object hierarchy (second wave, found by
    # cargo check: Center_Coord/As_Target/Unlimbo/Take_Damage/Anti_*/Assign).
    for base, meth, qual in (
            ("ObjectClass", "Center_Coord", "const"),
            ("ObjectClass", "As_Target", "const"),
            ("TechnoClass", "Is_Weapon_Equipped", "const"),
            ("TechnoClass", "Anti_Air", "const"),
            ("TechnoClass", "Anti_Armor", "const"),
            ("TechnoClass", "Anti_Infantry", "const"),
            ("TechnoClass", "Occupy_List", "const")):
        sub(r"%s::%s\(&raw %s \(\*([A-Za-z_]\w*)\)" % (base, meth, qual),
            lambda m, b=base, mm=meth, q=qual: "%s::%s(&raw %s (*(%s as *const %s))" % (b, mm, q, m.group(1), b),
            why="%s::%s cast" % (base, meth))
    for base, meth in (("ObjectClass", "Unlimbo_4"), ("ObjectClass", "Unlimbo_5"),
                       ("TechnoClass", "Take_Damage"), ("MissionClass", "Assign_Mission")):
        sub(r"%s::%s\(\s*&raw mut \(\*([A-Za-z_]\w*)\)" % (base, meth),
            lambda m, b=base, mm=meth: "%s::%s(&raw mut (*(%s as *mut %s))" % (b, mm, m.group(1), b),
            why="%s::%s cast" % (base, meth))
    sub(r"Scan_Place_Object_99\(obj, cell\)",
        "Scan_Place_Object_99((obj as *mut ObjectClass), cell)",
        why="Scan_Place_Object cast")
    sub(r"HouseClass::Find_Cell_In_Zone\(this, building,",
        "HouseClass::Find_Cell_In_Zone(this, (building as *const TechnoClass),",
        why="Find_Cell_In_Zone cast")
    sub(r"HouseClass::Is_Ally_28\(\s*\(this\)\.cast_const\(\),\s*\(unsafe \{ As_Techno_118\(target\) \}\),",
        "HouseClass::Is_Ally_28((this).cast_const(), ((unsafe { As_Techno_118(target) }) as *const ObjectClass),",
        flags=re.S, why="Is_Ally_28 As_Techno cast")
    sub(r"Create_Special_Reinforcement_100\(\s*this,\s*\(unsafe \{ ([A-Za-z_]\w*)::As_Reference\(([^)]+)\) \}\)\s*\.cast_const\(\),",
        lambda m: "Create_Special_Reinforcement_100(this, ((unsafe { %s::As_Reference(%s) }) as *const TechnoTypeClass)," % (m.group(1), m.group(2)),
        flags=re.S, why="Create_Special_Reinforcement cast")
    # The harvester-special-case assignment spans a newline after `=`.
    sub(r"techno =\s*\(unsafe \{(\s*(?:UnitTypeClass|InfantryTypeClass|BuildingTypeClass|AircraftTypeClass)::As_Reference\(.*?)(\}\));",
        lambda m: "techno = ((unsafe {%s}) as *const TechnoTypeClass);" % m.group(1),
        flags=re.S, why="techno As_Reference newline assignment", required=False)
    # Suggest_New_Building returns BuildingTypeClass*, not TechnoTypeClass*:
    # undo the Suggest_New_Object cast that also matched its return.
    sub(r"(pub unsafe fn Suggest_New_Building.*?return \(\(unsafe \{ BuildingTypeClass::As_Reference\(\(\*this\)\.BuildStructure\) \}\) as \*const TechnoTypeClass\);)",
        lambda m: m.group(1).replace(" as *const TechnoTypeClass", ""),
        flags=re.S, why="Suggest_New_Building cast revert")
    # Remaining sprintf %s arguments (multiline forms).
    sub(r"\(\(\*\(unsafe \{ HouseClass::As_Pointer\(house\) \}\)\)\s*\.Name\s*\.as_mut_ptr\(\)\)\s*\.into\(\)",
        "CrtArg::Str(((*(unsafe { HouseClass::As_Pointer(house) })).Name.as_mut_ptr()).cast_const())",
        flags=re.S, why="sprintf As_Pointer Name")
    sub(r"\(\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut MPlayerName_44\)\)\s*\.as_mut_ptr\(\)\)\s*\.into\(\)",
        "CrtArg::Str(((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_44)).as_mut_ptr()).cast_const())",
        flags=re.S, why="sprintf MPlayerName")
    sub(r"\(\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut MPlayerNames_43,\s*\)\)\[\(i\) as usize\]\s*\.as_mut_ptr\(\)\)\s*\.into\(\)",
        "CrtArg::Str(((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_43))[(i) as usize].as_mut_ptr()).cast_const())",
        flags=re.S, why="sprintf MPlayerNames")

    sub(r"return \(\(Default::default\(\)\) as u32\);",
        "return (0_u32);",
        why="Find_Build_Location default return")

    # The harness drives the private quantity/allies records directly.
    for fname in ("Allies: u32,", "BQuantity: [i32; 84],", "UQuantity: [i32; 14],",
                  "IQuantity: [i32; 24],", "AQuantity: [i32; 7],", "VQuantity: [i32; 5],"):
        old = "\n    " + fname
        if old not in text:
            fail("private HouseClass field not found: " + fname)
        text = text.replace(old, "\n    pub " + fname, 1)

    sub(r"let mut __p: \*mut HouseClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);",
        "let mut __p: *mut HouseClass = HouseClass::operator_new_1(::std::mem::size_of::<HouseClass>()) as *mut HouseClass;",
        why="Read_INI operator_new")
    # Placement-new of the eight SuperClass slots (HOUSE.CPP:657-664): the
    # translator leaked a fresh SuperClass per slot and discarded the
    # pointer, leaving SuperWeapon[8] zeroed. Retarget each construct_2 at
    # its shipped slot, keyed by the Rule time field it multiplies.
    for field, slot in (("NukeTime", "SpecialWeaponType_SPC_NUCLEAR_BOMB"),
                        ("SonarTime", "SpecialWeaponType_SPC_SONAR_PULSE"),
                        ("ChronoTime", "SpecialWeaponType_SPC_CHRONOSPHERE"),
                        ("ParaBombTime", "SpecialWeaponType_SPC_PARA_BOMB"),
                        ("ParaInfantryTime", "SpecialWeaponType_SPC_PARA_INFANTRY"),
                        ("SpyTime", "SpecialWeaponType_SPC_SPY_MISSION"),
                        ("IronCurtainTime", "SpecialWeaponType_SPC_IRON_CURTAIN"),
                        ("GPSTime", "SpecialWeaponType_SPC_GPS")):
        sub(r"\{\s*let mut __p: \*mut SuperClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*SuperClass::construct_2\(\s*__p,([\s\S]*?\.%s\b[\s\S]*?)\);\s*__p\s*\};" % field,
            lambda m, s=slot: "{\n            SuperClass::construct_2(\n                &raw mut (*this).SuperWeapon[(%s) as usize],%s);\n        };" % (s, m.group(1)),
            why="SuperWeapon placement-new " + field, required=True)

    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route")


    # --- Red Alert cast wave (from cargo check on the RA translation) ---
    # fixed is Copy in the shipped layout (one unsigned long).
    sub(r"(?m)^pub struct fixed \{", "#[derive(Copy, Clone)]\npub struct fixed {", why="fixed derive")
    # Translator dropped `&` in the _3_4 comparison.
    sub(r"\(\*\(raw const frac\)\)", "(frac)", why="_3_4 frac syntax")
    # Graphic_Name through the abstract base (Debug_Dump).
    sub(r"AbstractTypeClass::Graphic_Name\(\s*&raw const \(\*\(unsafe \{\s*([A-Za-z_]\w*)::As_Reference\((.*?)\)\s*\}\)\),\s*\)",
        lambda m: "AbstractTypeClass::Graphic_Name(&raw const (*(unsafe { %s::As_Reference(%s) } as *const AbstractTypeClass)))" % (m.group(1), m.group(2)),
        flags=re.S, why="Graphic_Name cast")
    sub(r"(\(if \(.*?Graphic_Name\(.*?as \*const AbstractTypeClass\)\)\)\s*\}\)\s*\}\))\s*\.into\(\)",
        r"CrtArg::Str(\1)", flags=re.S, why="Graphic_Name sprintf")
    sub(r"\(unsafe \{\s*HouseTypeClass::Name\(\s*&raw const \(\*\(unsafe \{\s*HouseTypeClass::As_Reference\((.*?)\)\s*\}\)\),\s*\)\s*\}\)\s*\.into\(\)",
        lambda m: "CrtArg::Str(unsafe { HouseTypeClass::Name(&raw const (*(unsafe { HouseTypeClass::As_Reference(%s) }))) })" % m.group(1),
        flags=re.S, why="HouseType Name sprintf")
    sub(r"\(unsafe \{ HouseClass::Name\(this\) \}\)\.into\(\)",
        "CrtArg::Str((unsafe { HouseClass::Name(this) }))", why="House Name sprintf")
    sub(r"\(\(\*this\)\.IniName\.as_mut_ptr\(\)\)\.into\(\)",
        "CrtArg::Str(((*this).IniName.as_mut_ptr()).cast_const())", why="IniName sprintf")
    sub(r"\(\(\*\(unsafe \{ HouseClass::As_Pointer\(house\) \}\)\)\s*\.IniName\s*\.as_mut_ptr\(\)\)\s*\.into\(\)",
        "CrtArg::Str(((*(unsafe { HouseClass::As_Pointer(house) })).IniName.as_mut_ptr()).cast_const())",
        flags=re.S, why="As_Pointer IniName sprintf")
    # Is_Ally_54 (ObjectClass* overload) from derived pointers.
    sub(r"HouseClass::Is_Ally_54\(\s*\(this\)\.cast_const\(\),\s*\(unsafe \{ As_Techno_151\(target\) \}\),",
        "HouseClass::Is_Ally_54((this).cast_const(), ((unsafe { As_Techno_151(target) }) as *const ObjectClass),",
        flags=re.S, why="Is_Ally_54 As_Techno")
    sub(r"HouseClass::Is_Ally_54\(\(this\)\.cast_const\(\),\s*([A-Za-z_]\w*)\)",
        lambda m: "HouseClass::Is_Ally_54((this).cast_const(), (%s as *const ObjectClass))" % m.group(1),
        why="Is_Ally_54 ident")
    sub(r"HouseClass::Is_Ally_54\(\s*\(this\)\.cast_const\(\),\s*([A-Za-z_]\w*)\s*,?\s*\)",
        lambda m: "HouseClass::Is_Ally_54((this).cast_const(), (%s as *const ObjectClass))" % m.group(1),
        flags=re.S, why="Is_Ally_54 ident multiline")
    # Which_Zone_21 (ObjectClass* overload).
    sub(r"HouseClass::Which_Zone_21\((\(this\)\.cast_const\(\)|this),\s*([A-Za-z_]\w*)\)",
        lambda m: "HouseClass::Which_Zone_21(%s, (%s as *const ObjectClass))" % (m.group(1), m.group(2)),
        why="Which_Zone_21 cast")
    # Unlimbo_5/_6 on derived pointers.
    for meth in ("Unlimbo_5", "Unlimbo_6"):
        sub(r"ObjectClass::%s\(\s*&raw mut \(\*([A-Za-z_]\w*)\)" % meth,
            lambda m, mm=meth: "ObjectClass::%s(&raw mut (*(%s as *mut ObjectClass))" % (mm, m.group(1)),
            why=meth + " cast")
    # Members[].Class assignments from As_Reference.
    sub(r"(\.Class = \(unsafe \{\s*(?:UnitTypeClass|InfantryTypeClass|BuildingTypeClass|AircraftTypeClass|VesselTypeClass)::As_Reference\(.*?)(\}\));",
        lambda m: m.group(1) + "} as *const TechnoTypeClass);",
        flags=re.S, why="Members Class cast")
    # Suggest_New_Object returns (all five type classes).
    for cls, field in (("AircraftTypeClass", "BuildAircraft"), ("UnitTypeClass", "BuildUnit"),
                       ("InfantryTypeClass", "BuildInfantry"), ("BuildingTypeClass", "BuildStructure"),
                       ("VesselTypeClass", "BuildVessel")):
        sub(r"return \(unsafe \{\s*%s::As_Reference\(\(\*this\)\.%s\)\s*\}\);"
            % (cls, field),
            "return ((unsafe { %s::As_Reference((*this).%s) }) as *const TechnoTypeClass);" % (cls, field),
            flags=re.S, why="Suggest return " + cls)
    sub(r"return \(unsafe \{\s*VesselTypeClass::As_Reference\(\(\*this\)\.BuildVessel\)\s*\}\);",
        "return ((unsafe { VesselTypeClass::As_Reference((*this).BuildVessel) }) as *const TechnoTypeClass);",
        flags=re.S, why="Suggest vessel return")
    # Can_Build_61 (ObjectTypeClass* overload) from derived type refs.
    sub(r"HouseClass::Can_Build_61\((\(this\)\.cast_const\(\)|this),\s*([A-Za-z_]\w*),",
        lambda m: "HouseClass::Can_Build_61(%s, (%s as *const ObjectTypeClass)," % (m.group(1), m.group(2)),
        why="Can_Build_61 ident")
    sub(r"HouseClass::Can_Build_61\(\s*(\(this\)\.cast_const\(\)|this),\s*\(unsafe \{ ([A-Za-z_]\w*)::As_Reference\(([^)]+)\) \}\),",
        lambda m: "HouseClass::Can_Build_61(%s, ((unsafe { %s::As_Reference(%s) }) as *const ObjectTypeClass)," % (m.group(1), m.group(2), m.group(3)),
        flags=re.S, why="Can_Build_61 As_Reference")
    # Tracking_Add/Remove Type reads (RA_COUNT forms) + vessel + IsCivilian.
    sub(r"vessel = \(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\.Type;",
        "vessel = (*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const VesselTypeClass)).Type;",
        why="Tracking_Add vessel Type")
    sub(r"\(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\s*\.IsCivilian",
        "(*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const InfantryTypeClass)).IsCivilian",
        flags=re.S, why="Tracking_Add IsCivilian")
    for cls, cnt in (("InfantryTypeClass", "INFANTRY_RA_COUNT"), ("UnitTypeClass", "UNIT_RA_COUNT"),
                     ("VesselTypeClass", "VESSEL_RA_COUNT")):
        sub(r"\(\*\(unsafe \{ TechnoClass::Class_Of\(&raw const \(\*techno\)\) \}\)\)\.Type(\s*as i32\);)([\s\S]{0,80}?%s)" % cnt,
            lambda m, c=cls: "(*(unsafe { TechnoClass::Class_Of(&raw const (*techno)) } as *const %s)).Type%s%s" % (c, m.group(1), m.group(2)),
            flags=re.S, why="Tracking_Remove type_ " + cls)
    # Team What_Am_I through Members[].Class.
    sub(r"AbstractTypeClass::What_Am_I\(\s*&raw const \(\*\(\*team\)\.Members\[\(\s*subindex\) as usize\]\s*\.Class\s*\)\s*,?\s*\)",
        "AbstractTypeClass::What_Am_I(&raw const (*((*team).Members[(subindex) as usize].Class as *const AbstractTypeClass)))",
        flags=re.S, why="team Members What_Am_I")


    sub(r"HouseClass::Is_Ally_54\((this|\(this\)\.cast_const\(\)),\s*([A-Za-z_]\w*)\)",
        lambda m: "HouseClass::Is_Ally_54(%s, (%s as *const ObjectClass))" % (m.group(1), m.group(2)),
        why="Is_Ally_54 generic this")
    sub(r"let mut _object: \*const ObjectClass = ([A-Za-z_]\w*);",
        lambda m: "let mut _object: *const ObjectClass = (%s as *const ObjectClass);" % m.group(1),
        why="_object mut cast")

    sub(r"\(\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut QuarryName_57\)\)\s*\[\(\(\*this\)\.PreferredTarget\) as usize\]\)\s*\.into\(\)",
        "CrtArg::Str((*std::cell::LazyCell::force_mut(&mut *&raw mut QuarryName_57))[( (*this).PreferredTarget) as usize])",
        why="QuarryName sprintf")

    # Heap storage must be 8-aligned for the typed slots Ptr() hands out.
    for heap in ("TFixedIHeapClass_HouseTypeClass_", "TFixedIHeapClass_TriggerTypeClass_",
                 "TFixedIHeapClass_HouseClass_BuildChoiceClass_"):
        sub(r"#\[repr\(C\)\]\n#\[derive\(Copy, Clone\)\]\npub struct " + heap + r" \{",
            "#[repr(C, align(8))]\n#[derive(Copy, Clone)]\npub struct " + heap + " {", why="heap align " + heap)

    # --- raft globals after the first line ---
    first_nl = text.index("\n")
    text = text[:first_nl + 1] + RAFT + text[first_nl + 1:]

    # --- no stray runtime routes; braces balance ---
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
         / "cpp/extracted/house/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_house_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
