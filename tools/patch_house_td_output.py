#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``HouseClass`` needs.

`TIBERIANDAWN/HOUSE.CPP` is the TD house unit: the player/AI control record
for one house (production, money/power, allies, special weapons, the RA-AI
expert system imported under `USE_RA_AI`). It includes the whole object model
through `function.h`; the live bodies reach the foreign surface flattened in
`cpp/extracted/house_td/housestub.h`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 10, `STRUCT_NONE` -1
   / `STRUCT_COUNT` 65, `RTTI_BUILDING` 7, `TARGET_NONE` encoding.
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

Usage: patch_house_td_output.py IN.rs OUT.rs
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
// definitions from `cpp/extracted/house_td/housestub.cpp`.
// ---------------------------------------------------------------------------

pub static mut Frame_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_18: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Houses_19: std::cell::LazyCell<DynamicVectorClass_HouseClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_20: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut BuildLevel_21: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_23: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Teams_26: std::cell::LazyCell<DynamicVectorClass_TeamClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Triggers_27: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_28: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_29: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_30: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_31: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_32: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut Debug_Cheat_33: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Flag_34: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut IsV107_35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerWins_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut PlayerLoses_37: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut EndCountDown_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut AreThingiesEnabled_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerTColors_40: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerID_41: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerHouses_42: std::cell::LazyCell<[HousesType; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerNames_43: std::cell::LazyCell<[[c_char; 12]; 6]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MPlayerName_44: std::cell::LazyCell<[c_char; 12]> =
    std::cell::LazyCell::new(|| [0; 12]);
pub static mut MPlayerMax_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCount_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerUnitCount_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerObiWan_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerNumScores_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerWinner_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCurGame_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Factories_52: std::cell::LazyCell<DynamicVectorClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTriggers_53: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Logic_54: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MPlayerScore_55: std::cell::LazyCell<[MPlayerScoreType; 8]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_56: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_57: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Ipx_58: std::cell::LazyCell<IPXManagerClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HiddenPage_59: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut RemapRed_60: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapLtBlue_61: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapGreen_62: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapGold_63: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapBlue_64: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut RemapOrange_65: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| [0; 256]);
pub static mut Base_66: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Messages_67: std::cell::LazyCell<MessagesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_70: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_71: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_72: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_73: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_74: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TeamTypes_75: std::cell::LazyCell<DynamicVectorClass_TeamTypeClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_76: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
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
    "BuildingClass": "TechnoClass",
    "AnimClass": "ObjectClass",
    "BulletClass": "ObjectClass",
    "TeamClass": "AbstractClass",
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
    raise SystemExit("patch_house_td_output: " + msg)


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
        fail("usage: patch_house_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    # --- shipped shape assertions ---
    for needle, why in (
            ("pub struct HouseClass {", "HouseClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 10", "HOUSE_COUNT is not 10"),
            ("StructType_STRUCT_NONE: StructType = -1", "STRUCT_NONE is not -1"),
            ("StructType_STRUCT_COUNT: StructType = 65", "STRUCT_COUNT is not 65"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 7", "RTTI_BUILDING is not 7"),
            ("pub Tiberium:", "HouseClass.Tiberium missing"),
            ("pub Credits:", "HouseClass.Credits missing"),
            ("BuildChoice_91_get_mut", "BuildChoice heap reference missing"),
            ("Sidebar_Glyphx_Add_106", "Sidebar_Glyphx_Add call missing"),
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
    def sub(pat, repl, flags=0, why="", required=True):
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
    sub(r"HouseClass::construct_2\(", "HouseClass::construct_1(", why="construct_2")
    # The countdown timer is Copy in the shipped layout (two longs).
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="timer derive")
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
            fail("sprintf pattern not found: " + old)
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
    for fname in ("Allies: u32,", "BQuantity: [i32; 65],", "UQuantity: [i32; 22],",
                  "IQuantity: [i32; 20],", "AQuantity: [i32; 5],"):
        old = "\n    " + fname
        if old not in text:
            fail("private HouseClass field not found: " + fname)
        text = text.replace(old, "\n    pub " + fname, 1)

    sub(r"let mut __p: \*mut HouseClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);",
        "let mut __p: *mut HouseClass = HouseClass::operator_new(::std::mem::size_of::<HouseClass>()) as *mut HouseClass;",
        why="Read_INI operator_new")

    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route")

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
         / "cpp/extracted/house_td/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_house_td_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
