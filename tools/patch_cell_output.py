#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``CellClass`` needs.

`REDALERT/CELL.CPP` is the RA map grid cell: occupier/overlapper lists,
tiberium and wall reduction, concrete/wall imagery, crate goodies,
house-flag placement, movement-zone checks, tiberium growth/spread and
per-player mapped/visible/jamming masks. It includes the whole object
model through `function.h`; the live bodies reach the foreign surface
flattened in `cpp/extracted/cell/cellstub.h`.

This pass asserts the shipped RA shape **before** it rewrites anything:

1. **The enumerations**: `HOUSE_NONE` -1 / `HOUSE_COUNT` 20,
   `OVERLAY_NONE` -1, `TEMPLATE_NONE` 65535, `RTTI_BUILDING` 5,
   `RTTI_VESSEL` 30.
2. **The class layout**: `CellClass` carries `ID`, `OccupierPtr`, the
   `Flag` union, `Zones`, `Jammed` and the `Trigger` CCPtr.
3. **The shipped body markers**: `Occupy_Down`, `Goodie_Check`,
   `Cell_Vessel`, `Is_Clear_To_Build`.

Then it:

  * restores the base-class field prefixes the translator dropped from
    every derived recorder struct (Object/Stage/Mission/Cargo/Flasher/
    Door/Radio/Techno/Foot/Drive/Unit and Vessel, Infantry, Building,
    Anim, Bullet, Team, Terrain, Overlay, the type hierarchy and
    `MapClass : RadarClass : SidebarClass`);
  * defines the object-model state the translation reaches (map,
    houses, type tables, ground, session, scenario, crate tables) as
    the suffixed `LazyCell` statics the generated bodies spell;
  * makes the shipped `CellClass` private fields public (the harness
    fixtures set them) and the countdown timer / `fixed` `Copy`;
  * repairs the normalizer-mangled `Is_Clear_To_Build` ground-cost
    comparison (see the fixup in `main`);
  * spells the `Flag.Occupy` bitfield writes/reads as `Flag.Composite`
    bit operations (Vehicle = bit 5, Monolith = bit 6, Building = bit 7),
    so setting one occupation bit does not clobber the others;
  * leaves no `libc`/`libcc2rs` route and asserts the braces balance.

Usage: patch_cell_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

RAFT = r'''
pub static mut Frame_69: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| 0);
pub static mut LastTheater_3: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| TheaterType_THEATER_TEMPERATE);
pub static mut Debug_Map_60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Icon_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Threat_62: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut TimeQuake_63: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut FontXSpacing_64: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut IsTheaterShape_65: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CellCount_66: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LogicPage_84: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut WindowList_85: std::cell::LazyCell<[[i32; 8]; 8]> =
    std::cell::LazyCell::new(|| [[0; 8]; 8]);
pub static mut UnitShadow_96: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut TransIconset_97: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut Layer_98: std::cell::LazyCell<[DisplayClass_LayerRecorder; 8]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ColorRemaps_100: std::cell::LazyCell<[RemapControlType; 11]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GreyScheme_101: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut StoppingCoordAbs_114: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| [0x00800080, 0x00400040, 0x004000C0, 0x00C00040, 0x00C000C0]);
pub static mut Ground_134: std::cell::LazyCell<GroundTypeRecorder> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MPSuperWeaponDisable_137: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CrateShares_142: std::cell::LazyCell<[i32; 18]> =
    std::cell::LazyCell::new(|| [0; 18]);
pub static mut CrateData_143: std::cell::LazyCell<[i32; 18]> =
    std::cell::LazyCell::new(|| [0; 18]);
pub static mut CrateAnims_144: std::cell::LazyCell<[AnimType; 18]> =
    std::cell::LazyCell::new(|| [AnimType_ANIM_NONE; 18]);
pub static mut ChronalVortex_146: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GroundColor_147: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| [0; 9]);
pub static mut SnowColor_148: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| [0; 9]);
pub static mut Score_153: std::cell::LazyCell<ScoreClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_156: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Houses_157: std::cell::LazyCell<DynamicVectorClass_HouseClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_158: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_160: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_161: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_162: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Logic_192: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Anims_207: std::cell::LazyCell<DynamicVectorClass_AnimClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_209: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_210: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_211: std::cell::LazyCell<TFixedIHeapClass_UnitTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_212: std::cell::LazyCell<TFixedIHeapClass_InfantryTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_213: std::cell::LazyCell<[AircraftTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_215: std::cell::LazyCell<[OverlayTypeClass; 25]> =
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
    "InfantryClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "AnimClass": "ObjectClass",
    "BulletClass": "ObjectClass",
    "TeamClass": "AbstractClass",
    "TerrainClass": "ObjectClass",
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
    "TemplateTypeClass": "ObjectTypeClass",
    "RadarClass": "SidebarClass",
    "MapClass": "RadarClass",
}


def fail(msg):
    raise SystemExit("patch_cell_output: " + msg)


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

def fix_flag_occupy(text):
    # `Flag` is a union: the `Occupy` bitfield struct (Center/NW/NE/SW/SE
    # = bits 0-4, Vehicle = 5, Monolith = 6, Building = 7, per cell.h)
    # overlays the `Composite` byte. The translator spells bitfield
    # writes as whole-field assignments (`Flag.Occupy.Building =
    # (true as u32)`), which would clobber the other seven bits stored
    # in the same byte; spell them as Composite bit operations instead.
    # Each raw shape occurs exactly once in the shipped translation.
    for field, bit in (("Building", 7), ("Vehicle", 5), ("Monolith", 6)):
        raw = "(*this).Flag.Occupy.%s = (true as u32);" % field
        if text.count(raw) != 1:
            fail("Flag.Occupy.%s set shape count %d" % (field, text.count(raw)))
        text = text.replace(raw, "(*this).Flag.Composite |= (1 << %d);" % bit)
        raw = "(*this).Flag.Occupy.%s = (false as u32);" % field
        if text.count(raw) != 1:
            fail("Flag.Occupy.%s clear shape count %d" % (field, text.count(raw)))
        text = text.replace(raw, "(*this).Flag.Composite &= !((1) << %d);" % bit)
    raw = "(((*this).Flag.Occupy.Vehicle != 0) || ((*this).Flag.Occupy.Monolith != 0))"
    if text.count(raw) != 1:
        fail("Flag.Occupy read shape count %d" % text.count(raw))
    text = text.replace(
        raw,
        "((((*this).Flag.Composite & ((1) << 5)) != 0) || "
        "(((*this).Flag.Composite & ((1) << 6)) != 0))")
    if "Flag.Occupy." in text:
        fail("stray Flag.Occupy. route remains")
    return text


def main():
    if len(sys.argv) != 3:
        fail("usage: patch_cell_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct CellClass {", "CellClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("OverlayType_OVERLAY_NONE: OverlayType = -1", "OVERLAY_NONE is not -1"),
            ("OverlayType_OVERLAY_GOLD1: OverlayType = 5", "OVERLAY_GOLD1 is not 5"),
            ("TemplateType_TEMPLATE_NONE: TemplateType = 65535", "TEMPLATE_NONE is not 65535"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 5", "RTTI_BUILDING is not 5"),
            ("RTTIType_RTTI_VESSEL: RTTIType = 30", "RTTI_VESSEL is not 30"),
            ("LandType_LAND_TIBERIUM: LandType = 5", "LAND_TIBERIUM is not 5"),
            ("pub ID:", "CellClass.ID missing"),
            ("OccupierPtr:", "CellClass.OccupierPtr missing"),
            ("pub Trigger:", "CellClass.Trigger missing"),
            ("pub Jammed:", "CellClass.Jammed missing"),
            ("fn Occupy_Down(this: *mut Self", "CellClass::Occupy_Down missing"),
            ("fn Goodie_Check(", "CellClass::Goodie_Check missing"),
            ("fn Cell_Vessel(this: *const Self)", "CellClass::Cell_Vessel missing"),
            ("fn Is_Clear_To_Build(", "CellClass::Is_Clear_To_Build missing")):
        if needle not in text:
            fail(why)

    text = fix_flag_occupy(text)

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
    for fname in ("OccupierPtr", "Land", "OverrideLand", "CTFFlag", "SaveLoadPadding"):
        block, n = re.subn(r"^    " + fname + ":", "    pub " + fname + ":", block, flags=re.M)
        if n != 1:
            fail("CellClass.%s not found" % fname)
    text = text[:m.start(1)] + block + text[m.end(1):]

    # The countdown timer is Copy in the shipped layout (two longs).
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="timer derive", required=False)
    sub(r"pub struct fixed \{", "#[derive(Copy, Clone)]\npub struct fixed {", why="fixed Copy", required=False)

    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route", required=False)

    # InfantryTypeClass's manual Default listed only its own fields.
    sub(r"^impl Default for InfantryTypeClass \{.*?^}\n",
        "impl Default for InfantryTypeClass {\n    fn default() -> Self {\n        unsafe { std::mem::zeroed() }\n    }\n}\n",
        flags=re.S | re.M, why="InfantryTypeClass Default", required=False)
    # Derived-to-base casts the flattened structs need (house pattern).
    for base, meth in (
            ("AbstractClass", "What_Am_I"),
            ("TechnoClass", "Is_Weapon_Equipped"),
            ("ObjectClass", "Center_Coord"),
            ("ObjectClass", "Is_Techno")):
        def cast_repl(m, b=base, mm=meth):
            return (b + "::" + mm + "(&raw const (*(" + m.group(1) +
                    " as *const " + b + "))" + m.group(2))
        sub(r"%s::%s\(&raw const \(\*([A-Za-z_]\w*)\)([,)])" % (base, meth),
            cast_repl, why="%s::%s cast" % (base, meth), required=False)
    sub(r"&raw const \(\*\(\*this\)\.Overlapper\[\(index\) as usize\]\)",
        "&raw const (*((*this).Overlapper[(index) as usize] as *const AbstractClass))",
        why="What_Am_I Overlapper cast")
    sub(r"&raw const \(\*\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_156,\s*\)\)\s*\.PendingObjectPtr\)",
        "&raw const (*((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_156)).PendingObjectPtr as *const AbstractClass))",
        why="What_Am_I PendingObjectPtr cast")
    sub(r"AbstractTypeClass::Name\(this\)",
        "AbstractTypeClass::Name(this as *const AbstractTypeClass)",
        why="Name cast")
    sub(r"ptr = \(unsafe \{ CellClass::Cell_Techno\(this, x, y\) \}\);",
        "ptr = (unsafe { CellClass::Cell_Techno(this, x, y) }) as *mut ObjectClass;",
        why="Cell_Techno assignment cast")
    sub(r"ptr = \(unsafe \{ CellClass::Cell_Terrain\(this\) \}\);",
        "ptr = (unsafe { CellClass::Cell_Terrain(this) }) as *mut ObjectClass;",
        why="Cell_Terrain assignment cast")
    n = sub(r"(ChronalVortexClass::Set_Target\(.*?ChronalVortex_146,\s*\)\),)\s*object,",
            r"\1object as *mut ObjectClass,", flags=re.S,
            why="Set_Target cast")
    if n != 1:
        fail("Set_Target cast count %d" % n)
    n = sub(r"FootClass::Unlimbo\(\s*&raw mut \(\*goodie_unit\)",
            "FootClass::Unlimbo(&raw mut (*(goodie_unit as *mut FootClass))",
            why="Unlimbo goodie cast")
    if n != 2:
        fail("Unlimbo goodie cast count %d" % n)

    # Is_Clear_To_Build: the normalizer's comparison rewrite mangled
    # `WeaklyEqualityComparableWithUnsafe::equal(&raw const
    # Ground[...].Cost[loco], &mut _rvalue)` into
    # `.Cost[(loco) as usize)) == ((*(mut _rvalue)))` -- the `]` became
    # `))` and `&mut` lost its `&`, leaving `mut` as an expression. The
    # C++ compares `::Ground[Land_Type()].Cost[loco] == fixed(0)` and
    # `_rvalue` is that `fixed(0)`, so spell the equality directly.
    broken = ".Cost[(loco) as usize)) == ((*(mut _rvalue)))"
    if text.count(broken) != 1:
        fail("Is_Clear_To_Build Cost comparison shape missing")
    text = text.replace(broken, ".Cost[(loco) as usize] == _rvalue)")

    # Closest_Free_Spot returns COORDINATE(0) when occupied; the
    # translator spelled it `Default::default() as u32`, uninferable.
    sub(r"return \(\(Default::default\(\)\) as u32\);",
        "return (0_u32);", why="Closest_Free_Spot zero coord")

    # `goto crate_money` (CRATE_UNIT / CRATE_SQUAD fallbacks): the
    # translator dropped the label on the CRATE_MONEY arm, leaving a
    # bare `crate::goto!('crate_money)` with no loop label in scope.
    # Inline the money arm body at both sites (it reads the unchanged
    # `powerup`, exactly as the C++ jump does) followed by the same
    # `break 'switch` the arm ends with.
    marker = "__v if __v == (CrateType_CRATE_MONEY as i32) => {"
    idx = text.rfind(marker)
    if idx < 0:
        fail("CRATE_MONEY arm not found")
    body_start = idx + len(marker)
    body_end = text.index("break 'switch;", body_start)
    body = text[body_start:body_end]
    if "Refund_Money" not in body or "CrateData_143" not in body:
        fail("CRATE_MONEY arm body shape unexpected")
    goto = "crate::goto!('crate_money);"
    if text.count(goto) != 2:
        fail("crate_money goto count %d" % text.count(goto))
    text = text.replace(goto, body + "break 'switch;")

    # --- raft globals after the first line ---
    first_nl = text.index("\n")
    text = text[:first_nl + 1] + RAFT + text[first_nl + 1:]

    for bad in ("libc::", "libcc2rs"):
        if bad in text:
            fail("stray %s route remains" % bad)
    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    Path(sys.argv[2]).write_text(text)
    print("patch_cell_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
