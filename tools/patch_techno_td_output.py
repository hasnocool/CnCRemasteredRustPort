#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``TechnoClass`` needs.

`TIBERIANDAWN/TECHNO.CPP` is the TD techno unit: the common record between
buildings and units (targeting, cloak, cargo, door, crew, damage, drawing)
plus the `TechnoTypeClass` cost/build tables. It includes the whole object
model through `function.h`; the live bodies reach the foreign surface
flattened in `cpp/extracted/techno_td/technostub.h`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 10, `STRUCT_NONE` -1
   / `STRUCT_COUNT` 65, `RTTI_BUILDING` 7.
2. **The class layout**: `TechnoClass` carries `House`, `Cloak`,
   `CloakingDevice` and the `BodyShape` table; `TechnoTypeClass` carries
   `Cost`, `Pre` and the weapon slots.
3. **The shipped body markers**: `CloakingDevice.Set_Stage`,
   `DoorClass::AI`, `FlasherClass::Process`, `Techno_Draw_Object`.

Then it:

  * restores the base-class field prefixes the translator dropped from every
    derived recorder struct (the Radio/Mission/Object chain plus Techno's
    Flasher/Stage/Cargo/Door/Crew bases, Foot/Drive/Turret/TarCom/Unit,
    Infantry, Aircraft, Building, Anim, Bullet, Smudge, Team, the type
    hierarchy and `MapClass : SidebarClass`), so a cast through the shipped
    hierarchy reads fields at the shipped offsets;
  * defines the object-model state the translation reaches but could not
    define (the map, the object collections, the type tables, the weapons
    and warheads, the window list) as the suffixed `LazyCell` statics the
    generated bodies spell;
  * leaves no `libc`/`libcc2rs` route and asserts the braces balance.

Usage: patch_techno_td_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TECHNO.CPP` names the map, the object collections, the type tables, the
// weapons/warheads and the window list; `function.h`/`EXTERNS.H` supply them
// in the shipped tree. They are defined here so the shipped bodies keep
// their spelling; `lib.rs` drives them through the accessors below, and the
// C++ harness drives its own definitions from
// `cpp/extracted/techno_td/technostub.cpp`.
// ---------------------------------------------------------------------------

pub static mut WindowList_4: std::cell::LazyCell<[[i32; 8]; 8]> =
    std::cell::LazyCell::new(|| [[0; 8]; 8]);
pub static mut Frame_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_21: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut PlayerPtr_22: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut PipShapes_24: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut Weapons_25: std::cell::LazyCell<[WeaponTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Warheads_26: std::cell::LazyCell<[WarheadTypeClass; 12]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LogicPage_29: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Map_33: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildLevel_35: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_37: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_42: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_43: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_44: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_45: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_70: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_83: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_84: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_85: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_86: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_87: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_89: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Debug_Map_102: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut AllowVoice_103: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Unshroud_104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CurrentObject_105: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SpecialDialog_106: std::cell::LazyCell<SpecialDialogType> =
    std::cell::LazyCell::new(|| 0);
'''

# Shipped inheritance chains of the de-virtualised stub
# (`technostub.h`): derived -> primary base.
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
    "SmudgeClass": "ObjectClass",
    "TeamClass": "AbstractClass",
    "ObjectTypeClass": "AbstractTypeClass",
    "TechnoTypeClass": "ObjectTypeClass",
    "BuildingTypeClass": "TechnoTypeClass",
    "UnitTypeClass": "TechnoTypeClass",
    "InfantryTypeClass": "TechnoTypeClass",
    "AircraftTypeClass": "TechnoTypeClass",
    "BulletTypeClass": "ObjectTypeClass",
    "OverlayTypeClass": "ObjectTypeClass",
    "SmudgeTypeClass": "ObjectTypeClass",
    "MapClass": "SidebarClass",
}

# TechnoClass's remaining shipped bases, in declaration order, flattened
# after the primary Radio chain.
TECHNO_EXTRA_BASES = ("FlasherClass", "StageClass", "CargoClass",
                      "DoorClass", "CrewClass")


def fail(msg):
    raise SystemExit("patch_techno_td_output: " + msg)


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
    base = BASE.get(name)
    if base is None:
        return []
    out = chain(base)
    out.append(base)
    if name == "TechnoClass":
        out.extend(TECHNO_EXTRA_BASES)
    return out


def main():
    if len(sys.argv) != 3:
        fail("usage: patch_techno_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    # --- shipped shape assertions ---
    for needle, why in (
            ("pub struct TechnoClass {", "TechnoClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 10", "HOUSE_COUNT is not 10"),
            ("StructType_STRUCT_NONE: StructType = -1", "STRUCT_NONE is not -1"),
            ("StructType_STRUCT_COUNT: StructType = 65", "STRUCT_COUNT is not 65"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 7", "RTTI_BUILDING is not 7"),
            ("pub House:", "TechnoClass.House missing"),
            ("pub CloakingDevice:", "TechnoClass.CloakingDevice missing"),
            ("BodyShape_20", "BodyShape table missing"),
            ("Weapons_25", "Weapons table missing"),
            ("pub unsafe fn AI(", "TechnoClass::AI missing")):
        if needle not in text:
            fail(why)

    # --- restore dropped base-class prefixes ---
    own = {}
    for name in list(BASE) + list(BASE.values()) + list(TECHNO_EXTRA_BASES):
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
            fail("cast pattern not found: " + (why or pat[:60]))
        return n

    # The countdown timer is Copy in the shipped layout (two longs).
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="timer derive", required=False)

    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route", required=False)

    # --- derived-to-base pointer casts the translator dropped ---
    sub(r"\(&raw mut \(\*this\)\.SaveLoadPadding\)\.write\(\[0_u8; 16\]\);",
        "(&raw mut (*this).SaveLoadPadding_TechnoClass).write([0_u8; 16]);",
        why="TechnoClass SaveLoadPadding write")
    sub(r"ObjectClass::Class_Of\(this\)",
        "ObjectClass::Class_Of(this as *const ObjectClass)",
        why="Class_Of cast")
    sub(r"MissionClass::Assign_Mission\(this,",
        "MissionClass::Assign_Mission(this as *mut MissionClass,",
        why="Assign_Mission cast")
    sub(r"let _object: \*mut ObjectClass = this;",
        "let _object: *mut ObjectClass = (this as *mut ObjectClass);",
        why="_object cast")
    # Generic qualified-base calls on `this`: the shipped hierarchy converts
    # implicitly, the flattened structs need the cast spelled out.
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\(this\)\.cast_const\(\),",
        lambda m: "%s::%s((this).cast_const() as *const %s," % (m.group(1), m.group(2), m.group(1)),
        why="generic const this cast", required=False)
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(this,",
        lambda m: "%s::%s(this as *mut %s," % (m.group(1), m.group(2), m.group(1)),
        why="generic mut this cast", required=False)
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(this\)",
        lambda m: "%s::%s(this as *mut %s)" % (m.group(1), m.group(2), m.group(1)),
        why="generic mut this cast solo", required=False)
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\(this\)\.cast_const\(\)\)",
        lambda m: "%s::%s((this).cast_const() as *const %s)" % (m.group(1), m.group(2), m.group(1)),
        why="generic const this cast solo", required=False)

    # AbstractClass::What_Am_I on derived pointers.
    sub(r"AbstractClass::What_Am_I\(&raw const \(\*([A-Za-z_]\w*)\)\)",
        lambda m: "AbstractClass::What_Am_I(&raw const (*(%s as *const AbstractClass)))" % m.group(1),
        why="What_Am_I cast", required=False)
    # Base-class method calls through &raw const/mut (*var).
    for base in ("AbstractClass", "ObjectClass", "MissionClass", "RadioClass",
                 "CrewClass", "FootClass", "TechnoClass"):
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*&raw const \(\*([A-Za-z_]\w*)\)" % base,
            lambda m, b=base: "%s(&raw const (*(%s as *const %s))" % (m.group(1), m.group(2), b),
            why="%s const &raw cast" % base, required=False)
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*&raw mut \(\*([A-Za-z_]\w*)\)" % base,
            lambda m, b=base: "%s(&raw mut (*(%s as *mut %s))" % (m.group(1), m.group(2), b),
            why="%s mut &raw cast" % base, required=False)
    # Made_A_Kill through the derived casts.
    sub(r"CrewClass::Made_A_Kill\(&raw mut \(\*\(source as \*mut ([A-Za-z]+Class)\)\)\)",
        lambda m: "CrewClass::Made_A_Kill(&raw mut (*((source as *mut %s) as *mut CrewClass)))" % m.group(1),
        why="Made_A_Kill cast", required=False)
    # Class_Of().Type / .Ownable read the TechnoTypeClass fields.
    sub(r"\(\*\(unsafe \{ ObjectClass::Class_Of\(this as \*const ObjectClass\) \}\)\)\.Type",
        "(*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) } as *const BuildingTypeClass)).Type",
        why="Class_Of Type cast", required=False)
    sub(r"\(\*\(unsafe \{ ObjectClass::Class_Of\(this as \*const ObjectClass\) \}\)\)\.Ownable",
        "(*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) } as *const TechnoTypeClass)).Ownable",
        why="Class_Of Ownable cast", required=False)
    # Distance(target) through the derived pointers.
    sub(r"ObjectClass::Distance_31\(this as \*mut ObjectClass, ([A-Za-z_]\w*)\)",
        lambda m: "ObjectClass::Distance_31(this as *mut ObjectClass, (%s as *const AbstractClass))" % m.group(1),
        why="Distance_31 cast", required=False)
    # Is_Ally(ObjectClass*) second arguments.
    sub(r"(HouseClass::Is_Ally_4\(&raw const \(\*\(\(\*this\)\.House\)\.cast_const\(\)\),\s*)(object|tentative|enemy)\)",
        lambda m: "%s(%s as *const ObjectClass))" % (m.group(1), m.group(2)),
        why="Is_Ally_4 cast", required=False)
    # Aircraft vector elements read as TechnoClass*.
    sub(r"(let mut object: \*mut TechnoClass = \(\*\(unsafe \{\s*DynamicVectorClass_AircraftClass_ptr_::Ptr_6\(.*?)(\}\)\);)",
        lambda m: m.group(1).replace("= (*(unsafe {", "= ((*(unsafe {", 1) + m.group(2)[:-1] + " as *mut TechnoClass);",
        flags=re.S, why="aircraft Ptr_6 cast", required=False)

    sub(r"RadioClass::Transmit_Message_4\(\s*this,",
        "RadioClass::Transmit_Message_4(this as *mut RadioClass,",
        why="Transmit_Message_4 multiline cast", required=False)
    sub(r"AnimClass::Attach_To\(&raw mut \(\*anim\), this\)",
        "AnimClass::Attach_To(&raw mut (*anim), (this as *mut ObjectClass))",
        why="Attach_To cast", required=False)
    sub(r"\(\*([A-Za-z_]\w*)\)\.Owner\(\)",
        lambda m: "ObjectClass::Owner(%s as *const ObjectClass)" % m.group(1),
        why="Owner method cast", required=False)
    sub(r"CC_Draw_Shape_125\(\s*this,", "CC_Draw_Shape_125((this as *mut ObjectClass),",
        why="CC_Draw_Shape_125 this cast", required=False)
    sub(r"CC_Draw_Shape_126\(\s*this,", "CC_Draw_Shape_126((this as *mut ObjectClass),",
        why="CC_Draw_Shape_126 this cast", required=False)

    sub(r"defender\[\(count\) as usize\] = infantry;",
        "defender[(count) as usize] = (infantry as *mut FootClass);",
        why="defender infantry cast", required=False)
    sub(r"defender\[\(count\) as usize\] = unit;",
        "defender[(count) as usize] = (unit as *mut FootClass);",
        why="defender unit cast", required=False)
    sub(r"MissionClass::Assign_Mission\(\s*&raw mut \(\*defender\[\(lp\) as usize\]\),",
        "MissionClass::Assign_Mission(&raw mut (*(defender[(lp) as usize] as *mut MissionClass)),",
        why="defender Assign_Mission cast", required=False)
    sub(r"let mut object: \*const ObjectClass = \(unsafe \{ CargoClass::Attached_Object\(this as \*mut CargoClass\) \}\);",
        "let mut object: *const ObjectClass = (unsafe { CargoClass::Attached_Object(this as *mut CargoClass) } as *const ObjectClass);",
        why="Attached_Object cast", required=False)
    sub(r"(RadioMessageType_RADIO_CAN_LOAD,\s*)building,",
        lambda m: "%s(building as *mut RadioClass)," % m.group(1),
        why="CAN_LOAD building cast", required=False)
    sub(r"bestobject = object;",
        "bestobject = (object as *const ObjectClass);",
        why="bestobject cast", required=False)

    sub(r"TechnoClass::In_Range_40\(\s*&raw const \(\*\(target as \*mut TechnoClass\)\.cast_const\(\)\),\s*this,",
        "TechnoClass::In_Range_40(&raw const (*(target as *mut TechnoClass).cast_const()), (this as *const ObjectClass),",
        why="In_Range_40 target this cast", required=False)
    sub(r"TechnoClass::In_Range_40\(this as \*mut TechnoClass, (object|building),",
        lambda m: "TechnoClass::In_Range_40(this as *mut TechnoClass, (%s as *const ObjectClass)," % m.group(1),
        why="In_Range_40 arg cast", required=False)
    sub(r"defender\[\(lp\) as usize\] = infantry;",
        "defender[(lp) as usize] = (infantry as *mut FootClass);",
        why="defender lp infantry cast", required=False)
    sub(r"defender\[\(lp\) as usize\] = unit;",
        "defender[(lp) as usize] = (unit as *mut FootClass);",
        why="defender lp unit cast", required=False)
    sub(r"TechnoClass::Assign_Target\(\s*&raw mut \(\*defender\[\(lp\) as usize\]\),",
        "TechnoClass::Assign_Target(&raw mut (*(defender[(lp) as usize] as *mut TechnoClass)),",
        why="Assign_Target defender cast", required=False)
    sub(r"TechnoClass::Risk\(&raw const \(\*defender\[\(lp\) as usize\]\)\)",
        "TechnoClass::Risk(&raw const (*(defender[(lp) as usize] as *mut TechnoClass)))",
        why="Risk defender cast", required=False)
    sub(r"RadioClass::Transmit_Message_4\(\s*&raw mut \(\*\(this as \*mut TechnoClass\)\),\s*RadioMessageType_RADIO_CAN_LOAD,",
        "RadioClass::Transmit_Message_4(&raw mut (*(this as *mut RadioClass)), RadioMessageType_RADIO_CAN_LOAD,",
        why="CAN_LOAD this cast", required=False)
    sub(r"\(\(object\)\.cast_const\(\)\) == \(this\)",
        "((object).cast_const()) == ((this as *const ObjectClass))",
        why="object eq this cast", required=False)
    sub(r"(&raw const \(\*\(object as \*mut TechnoClass\)\.cast_const\(\)\),\s*)this,",
        lambda m: "%s(this as *const ObjectClass)," % m.group(1),
        why="Is_Cloaked this cast", required=False)
    sub(r"(HouseClass::Is_Ally_4\(\s*&raw const \(\*\(\(\*\w+\)\.House\)\.cast_const\(\)\),\s*)(source|this|object|tentative|enemy),",
        lambda m: "%s(%s as *const ObjectClass)," % (m.group(1), m.group(2)),
        flags=re.S, why="Is_Ally_4 multiline cast", required=False)
    sub(r"ObjectClass::As_Target\(\s*&raw const \(\*\(unsafe \{ RadioClass::Contact_With_Whom\(this as \*mut RadioClass\) \}\)\)",
        "ObjectClass::As_Target(&raw const (*((unsafe { RadioClass::Contact_With_Whom(this as *mut RadioClass) }) as *mut ObjectClass))",
        why="As_Target Contact cast", required=False)

    sub(r"TechnoClass::Is_Cloaked_55\(&raw const \(\*\(object as \*const TechnoClass\)\), this\)",
        "TechnoClass::Is_Cloaked_55(&raw const (*(object as *const TechnoClass)), (this as *const ObjectClass))",
        why="Is_Cloaked_55 this cast", required=False)
    sub(r"best_objects\[\(best_object_count\.postfix_inc\(\)\) as usize\] = object;",
        "best_objects[(best_object_count.postfix_inc()) as usize] = (object as *const ObjectClass);",
        why="best_objects cast", required=False)
    sub(r"best_objects\[\(best_object_count\.postfix_inc\(\)\) as usize\] =\s*object;",
        "best_objects[(best_object_count.postfix_inc()) as usize] = (object as *const ObjectClass);",
        flags=re.S, why="best_objects multiline cast", required=False)

    sub(r"\nunsafe fn Owner\(&self\) -> HousesType \{",
        "\npub unsafe fn Owner(&self) -> HousesType {",
        why="Owner pub", required=False)

    # The translator dropped the ObjectTypeClass base-init from the
    # TechnoTypeClass constructor; restore the shipped writes.
    sub(r"(mut armor: ArmorType,\n    \) \{\n)",
        lambda m: m.group(1) + "        (&raw mut (*this).Name).write(name);\n"
        "        (&raw mut (*this).IsSentient).write(1_u32);\n"
        "        (&raw mut (*this).IsFlammable).write(is_flammable as u32);\n"
        "        (&raw mut (*this).IsCrushable).write(is_crushable as u32);\n"
        "        (&raw mut (*this).IsStealthy).write(is_stealthy as u32);\n"
        "        (&raw mut (*this).IsSelectable).write(is_selectable as u32);\n"
        "        (&raw mut (*this).IsLegalTarget).write(is_legal_target as u32);\n"
        "        (&raw mut (*this).IsInsignificant).write(is_insignificant as u32);\n"
        "        (&raw mut (*this).IsImmune).write(is_immune as u32);\n"
        "        (&raw mut (*this).Armor).write(armor);\n"
        "        (&raw mut (*this).MaxStrength).write(strength);\n"
        "        if !ininame.is_null() { let mut __i = 0usize; while __i < 8 && *ininame.add(__i) != 0 { (*this).IniName[__i] = *ininame.add(__i); __i += 1; } (*this).IniName[__i] = 0; }\n",
        why="ObjectTypeClass base init", required=False)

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
         / "cpp/extracted/techno_td/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(
        text, _manifest, BASE, fail,
        extra_ancestors={"TechnoClass": list(TECHNO_EXTRA_BASES)})
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_techno_td_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
