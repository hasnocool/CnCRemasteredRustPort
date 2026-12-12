#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``CellClass`` needs.

`TIBERIANDAWN/CELL.CPP` is the TD map grid cell: occupier/overlapper
lists, tiberium and wall reduction, concrete/wall imagery, crate
goodies, house-flag placement and per-player mapped/visible masks. It
includes the whole object model through `function.h`; the live bodies
reach the foreign surface flattened in `cpp/extracted/cell_td/cellstub.h`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 10,
   `OVERLAY_NONE` -1, `TEMPLATE_NONE` 255, `RTTI_BUILDING` 7.
2. **The class layout**: `CellClass` carries `OccupierPtr`, the
   `Flag` union and the private `Land`/`OverrideLand`.
3. **The shipped body markers**: `Occupy_Down`, `Goodie_Check`,
   `Cell_Occupier`.

Then it:

  * restores the base-class field prefixes the translator dropped from
    every derived recorder struct (Object/Techno/Foot/Drive/Turret/
    TarCom/Unit, Infantry, Building, Anim, Bullet, Team, Terrain, the
    type hierarchy and `MapClass : SidebarClass`);
  * defines the object-model state the translation reaches (map,
    houses, type tables, ground, triggers, adjacent-cell table) as the
    suffixed `LazyCell` statics the generated bodies spell;
  * makes the shipped `CellClass` private fields public (the harness
    fixtures set them) and the countdown timer `Copy`;
  * leaves no `libc`/`libcc2rs` route and asserts the braces balance.

Usage: patch_cell_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

RAFT = r'''
pub static mut Frame_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Map_47: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_49: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut BuildLevel_50: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_52: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_62: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerHouses_72: std::cell::LazyCell<[HousesType; 6]> =
    std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerCount_76: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MPlayerBases_77: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Logic_85: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_88: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut StoppingCoordAbs_91: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| [0x00800080, 0x00400040, 0x004000C0, 0x00C00040, 0x00C000C0]);
pub static mut Ground_92: std::cell::LazyCell<GroundTypeRecorder> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LogicPage_96: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Anims_105: std::cell::LazyCell<DynamicVectorClass_AnimClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_107: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_108: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_109: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_110: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_113: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_111: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut TemplateTypes_114: std::cell::LazyCell<[TemplateTypeClass; 216]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SmudgeTypes_115: std::cell::LazyCell<[SmudgeTypeClass; 15]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CellTriggers_116: std::cell::LazyCell<[*mut TriggerClass; 4096]> =
    std::cell::LazyCell::new(|| [std::ptr::null_mut(); 4096]);
pub static mut AdjacentCell_117: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| [-64, -63, 1, 65, 64, 63, -1, -65]);
pub static mut CrateCount_118: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CrateMaker_119: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CrateTimer_120: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Debug_Icon_121: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Threat_122: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut FontXSpacing_123: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut IsTheaterShape_134: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);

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
    "TemplateTypeClass": "ObjectTypeClass",
    "SmudgeTypeClass": "ObjectTypeClass",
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


def fail(msg):
    raise SystemExit("patch_cell_td_output: " + msg)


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
        fail("usage: patch_cell_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct CellClass {", "CellClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 10", "HOUSE_COUNT is not 10"),
            ("OverlayType_OVERLAY_NONE: OverlayType = -1", "OVERLAY_NONE is not -1"),
            ("TemplateType_TEMPLATE_NONE: TemplateType = 255", "TEMPLATE_NONE is not 255"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 7", "RTTI_BUILDING is not 7"),
            ("pub OccupierPtr:", "CellClass.OccupierPtr missing"),
            ("fn Occupy_Down(this: *mut Self", "CellClass::Occupy_Down missing"),
            ("fn Goodie_Check(", "CellClass::Goodie_Check missing"),
            ("fn Cell_Occupier(this: *const Self)", "CellClass::Cell_Occupier missing")):
        if needle not in text:
            fail(why)

    # --- restore dropped base-class prefixes ---
    own = {}
    for name in list(BASE) + [b for b in BASE.values()]:
        if name not in own:
            own[name] = struct_fields(text, name)
    for name in BASE:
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

    # The shipped CellClass private fields are harness fixtures.
    m = re.search(r"pub struct CellClass \{([^}]*)\}", text, re.S)
    assert m
    block = m.group(1)
    for fname in ("Land", "OverrideLand", "CTFFlag", "SaveLoadPadding"):
        block, n = re.subn(r"^    " + fname + ":", "    pub " + fname + ":", block, flags=re.M)
        if n != 1:
            fail("CellClass.%s not found" % fname)
    text = text[:m.start(1)] + block + text[m.end(1):]

    # The countdown timer is Copy in the shipped layout (two longs).
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="timer derive", required=False)

    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route", required=False)


    # --- derived-to-base pointer casts the flattened structs need ---
    sub(r"(AbstractClass::What_Am_I)\(\s*&raw const \(\s*\*([A-Za-z_]\w*)\)\)",
        lambda m: "%s(&raw const (*( %s as *const AbstractClass)))" % (m.group(1), m.group(2)),
        flags=re.S, why="What_Am_I cast", required=False)
    sub(r"AbstractClass::What_Am_I\(\s*&raw const \(\*\(\*this\)\.Overlapper\[\(index\) as usize\]\)",
        "AbstractClass::What_Am_I(&raw const (*((*this).Overlapper[(index) as usize] as *const AbstractClass))",
        why="What_Am_I Overlapper cast", required=False)
    sub(r"ptr = \(unsafe \{ CellClass::Cell_Techno\(this, x, y\) \}\);",
        "ptr = ((unsafe { CellClass::Cell_Techno(this, x, y) }) as *mut ObjectClass);",
        why="Cell_Object techno cast", required=False)
    sub(r"ptr = \(unsafe \{ CellClass::Cell_Terrain\(this\) \}\);",
        "ptr = ((unsafe { CellClass::Cell_Terrain(this) }) as *mut ObjectClass);",
        why="Cell_Object terrain cast", required=False)
    sub(r"(ObjectClass::Unlimbo_8)\(\s*&raw mut \(\s*\*([A-Za-z_]\w*)\)",
        lambda m: "%s(&raw mut (*( %s as *mut ObjectClass))" % (m.group(1), m.group(2)),
        flags=re.S, why="Unlimbo_8 cast", required=False)
    sub(r"TechnoClass::Take_Damage\(\s*&raw mut \(\*object\)",
        "TechnoClass::Take_Damage(&raw mut (*(object as *mut TechnoClass))",
        why="Take_Damage object cast", required=False)
    sub(r"ObjectClass::Center_Coord\(&raw const \(\*object\)\)",
        "ObjectClass::Center_Coord(&raw const (*(object as *const ObjectClass)))",
        why="Center_Coord object cast", required=False)
    sub(r"TechnoClass::Is_Techno\(&raw const \(\*object\)\)",
        "TechnoClass::Is_Techno(&raw const (*(object as *const TechnoClass)))",
        why="Is_Techno object cast", required=False)
    sub(r"AnimClass::to_AnimType\(", "AnimClass::to_AnimType_3(", why="to_AnimType rename", required=False)
    sub(r"AbstractClass::Delete_This\(&raw mut \(\*anim\)\)",
        "AbstractClass::Delete_This(&raw mut (*(anim as *mut AbstractClass)))",
        why="Delete_This anim cast", required=False)
    sub(r"return \(&mut \(\*\(unsafe \{\s*MapClass::operator_index_3\((.*?)\)\s*\}\)\) as \*mut CellClass\)\s*\.cast_const\(\);",
        lambda m: "return (((unsafe { MapClass::operator_index_3(%s) }) as *mut CellClass).cast_const());" % m.group(1),
        flags=re.S, why="Adjacent_Cell_12 const return", required=False)
    sub(r"\(&mut \(\*\(unsafe \{\s*MapClass::operator_index_3\((.*?)\)\s*\}\)\)\s*as \*mut CellClass\)",
        lambda m: "((unsafe { MapClass::operator_index_3(%s) }) as *mut CellClass)" % m.group(1),
        flags=re.S, why="operator_index_3 mut cast", required=False)
    sub(r"return \(\(Default::default\(\)\) as u32\);",
        "return (0 as u32);",
        why="Closest_Free_Spot null return", required=False)
    sub(r"(TechnoClass::Take_Damage\(.*?&raw mut \(\*\(object as \*mut TechnoClass\)\),\s*)&mut damage,",
        r"\1(&mut damage as *mut u32 as *mut i32),",
        flags=re.S, why="Take_Damage damage cast", required=False)
    # The Flag union's Occupy bitfields alias Composite in the shipped
    # layout (Center=bit0 .. Building=bit7). The shared normalize pass
    # (--bitfields, manifest from prepare_cell_td.py) lowers them to
    # one Bits word with get_/set_ accessors; assert that shape and
    # that no direct bitfield-field access survived.
    if text.count("    pub Bits: u32,") != 1:
        fail("Flag.Occupy Bits word count %d, expected 1"
             % text.count("    pub Bits: u32,"))
    for _field in ("Center", "NW", "NE", "SW", "SE",
                   "Vehicle", "Monolith", "Building"):
        for _prefix, _recv in (("get_", "&self"), ("set_", "&mut self")):
            _needle = "pub fn %s%s(%s" % (_prefix, _field, _recv)
            if _needle not in text:
                fail("Flag.Occupy %s accessor missing" % _needle)
    for _needle, _count in (
            ("(*this).Flag.Occupy.set_Building(", 2),
            ("(*this).Flag.Occupy.set_Vehicle(", 2),
            ("(*this).Flag.Occupy.set_Monolith(", 2),
            ("(*this).Flag.Occupy.get_Vehicle()", 1),
            ("(*this).Flag.Occupy.get_Monolith()", 1)):
        if text.count(_needle) != _count:
            fail("`%s` occurs %d times, expected %d"
                 % (_needle, text.count(_needle), _count))
    if re.search(r"\.Occupy\.(?:Center|NW|NE|SW|SE|Vehicle|Monolith|Building)\b",
                 text):
        fail("direct Flag.Occupy bitfield access remains")
    # InfantryTypeClass's manual Default listed only its own fields.
    sub(r"^impl Default for InfantryTypeClass \{.*?^}\n",
        "impl Default for InfantryTypeClass {\n    fn default() -> Self {\n        unsafe { std::mem::zeroed() }\n    }\n}\n",
        flags=re.S | re.M, why="InfantryTypeClass Default", required=False)

    # --- raft globals after the first line ---
    first_nl = text.index("\n")
    text = text[:first_nl + 1] + RAFT + text[first_nl + 1:]

    for bad in ("libc::", "libcc2rs"):
        if bad in text:
            fail("stray %s route remains" % bad)
    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    Path(sys.argv[2]).write_text(text)
    print("patch_cell_td_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
