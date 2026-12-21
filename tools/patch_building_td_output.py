#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``BuildingClass`` needs.

Usage: patch_building_td_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BodyShape_18: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut SelectShapes_19: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut OutList_25: std::cell::LazyCell<DynamicVectorClass_EventClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_26: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_28: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Buildings_36: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_40: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut IsV107_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Factories_60: std::cell::LazyCell<DynamicVectorClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_64: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_65: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Base_74: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_78: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_79: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_80: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_81: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_82: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_84: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut IsTheaterShape_95: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Scenario_96: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut SabotagedType_97: std::cell::LazyCell<StructType> =
    std::cell::LazyCell::new(|| 0);
pub static mut TempleIoned_98: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Map_100: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ShapeBufferSize_101: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 4096);
pub static mut WarFactoryOverlay_103: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut Weapons_104: std::cell::LazyCell<[WeaponTypeClass; 64]> =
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
    "SmudgeClass": "ObjectClass",
    "OverlayClass": "ObjectClass",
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
    raise SystemExit("patch_building_td_output: " + msg)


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
        fail("usage: patch_building_td_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct BuildingClass {", "BuildingClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("StructType_STRUCT_NONE: StructType = -1", "STRUCT_NONE is not -1"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 7", "RTTI_BUILDING is not 7"),
            ("pub unsafe fn Power_Output(", "Power_Output missing")):
        if needle not in text:
            fail(why)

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

    def sub(pat, repl, flags=0, why="", required=True):
        nonlocal text
        text, n = re.subn(pat, repl, text, flags=flags)
        if n == 0 and required:
            fail("cast pattern not found: " + (why or pat[:60]))
        return n

    # Derived-to-base casts generic sweep (house pattern).
    for base, meth, qual in (
            ("ObjectClass", "Center_Coord", "const"),
            ("ObjectClass", "As_Target", "const"),
            ("TechnoClass", "Is_Weapon_Equipped", "const"),
            ("TechnoClass", "Anti_Air", "const"),
            ("TechnoClass", "Anti_Armor", "const"),
            ("TechnoClass", "Anti_Infantry", "const"),
            ("TechnoClass", "Occupy_List", "const"),
            ("TechnoClass", "Health_Ratio", "const")):
        sub(r"%s::%s\(&raw %s \(\*([A-Za-z_]\w*)\)" % (base, meth, qual),
            lambda m, b=base, mm=meth, q=qual: "%s::%s(&raw %s (*(%s as *const %s))" % (b, mm, q, m.group(1), b),
            why="%s::%s cast" % (base, meth), required=False)


    # --- derived-to-base pointer casts (flattened structs) ---
    # Generic sweep: Base::Method((self as *mut BuildingClass) ...) and
    # Base::Method(&raw const (*x)) where x is a derived pointer variable.
    import re as _re
    # 1) (self as *mut BuildingClass) / (self as *const BuildingClass) passed to Base::...
    def _cast_self(m):
        base, meth, qual, expr = m.group(1), m.group(2), m.group(3), m.group(4)
        return f"{base}::{meth}(({expr} as *{'const' if qual=='const' else 'mut'} {base})"
    # handled below with explicit patterns to avoid touching BuildingClass:: calls
    bases = ["AbstractClass","ObjectClass","MissionClass","RadioClass","TechnoClass","FootClass","DriveClass","TurretClass","TarComClass"]
    for base in bases:
        # (self as *mut BuildingClass) -> (self as *mut Base) when callee is Base::
        text = _re.sub(r'(\b'+base+r'::\w+\((?:[^()]|\([^()]*\))*)(\(self as \*mut BuildingClass\))',
                       lambda m,b=base: m.group(1)+f"((self as *mut BuildingClass) as *mut {b})", text)
        text = _re.sub(r'(\b'+base+r'::\w+\((?:[^()]|\([^()]*\))*)(\(self as \*const BuildingClass\))',
                       lambda m,b=base: m.group(1)+f"((self as *const BuildingClass) as *const {b})", text)
        text = _re.sub(r'(\b'+base+r'::\w+\((?:[^()]|\([^()]*\))*)(\(self as \*mut BuildingClass\)\.cast_const\(\))',
                       lambda m,b=base: m.group(1)+f"((self as *mut BuildingClass) as *mut {b}).cast_const()", text)
    # 2) &raw const (*x) / &raw mut (*x) passed to Base:: where x is not Base-typed: cast via as
    for base in bases+["AbstractTypeClass","ObjectTypeClass","TechnoTypeClass"]:
        text = _re.sub(r'(\b'+base+r'::\w+\(&raw const \(\*)([A-Za-z_]\w*)(\))',
                       lambda m,b=base: f"{m.group(1)}({m.group(2)} as *const {b}))", text)
        text = _re.sub(r'(\b'+base+r'::\w+\(&raw mut \(\*)([A-Za-z_]\w*)(\))',
                       lambda m,b=base: f"{m.group(1)}({m.group(2)} as *mut {b}))", text)
    # 3) let _techno: *mut TechnoClass = this;  (BuildingClass::construct_2 body)
    text = text.replace("let _techno: *mut TechnoClass = this;", "let _techno: *mut TechnoClass = (this as *mut TechnoClass);")
    # 4) SaveLoadPadding size: flattened BuildingClass has multiple paddings; the ctor writes [0_u8;32] to the first (8-byte) one.
    #    Patch the specific write to target the BuildingClass-own padding field if present.
    if "SaveLoadPadding_BuildingClass" in text:
        text = text.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);",
                            "(&raw mut (*this).SaveLoadPadding_BuildingClass).write([0_u8; 32]);")
    # 5) InfantryTypeClass partial Default -> zeroed (house pattern)
    text, n = _re.subn(r"^impl Default for InfantryTypeClass \{.*?^}\n",
        "impl Default for InfantryTypeClass {\n    fn default() -> Self {\n        unsafe { std::mem::zeroed() }\n    }\n}\n",
        text, flags=_re.S|_re.M)
    # 6) switch! macro sites: expand to labeled block match so `break` works.
    #    switch!(match (EXPR) { ARMS })  ->  'switch: { match (EXPR) { ARMS } }
    #    Simple textual wrap: replace "switch!(match" with "'switch: { match" and rely on existing closing? Arms end with "});" - need matching close.
    #    Instead define handling in lib.rs macro (see lib.rs). No-op here.
    # 7) Map IsToRedraw bool field written as bool in generated (PowerClass field is bool in stub? generated u32) - handled by cast in generated? leave.
    # 8) sprintf %s CrtArg::Str for IniName/Name pointer .into() patterns
    text = _re.sub(r'\(\(\*this\)\.Class\)\.IniName\.as_mut_ptr\(\)\)\.into\(\)',
                   r'CrtArg::Str(((*this).Class).IniName.as_mut_ptr().cast_const())', text)
    text = _re.sub(r'\(\(\*\(unsafe \{ HouseClass::As_Pointer\([^)]*\) \}\)\)\.Class\)\.IniName\.as_mut_ptr\(\)\)\.into\(\)',
                   r'CrtArg::Str(((*(unsafe { HouseClass::As_Pointer(house) })).Class).IniName.as_mut_ptr().cast_const())', text)


    # --- switch/for-loop declaration fixes ---
    # cpp2rust drops `let` on switch-arm loop variables (i/u/f/a/cell assignments).
    text = _re.sub(r'\n(\s*)(i = StructType_STRUCT_FIRST;)', r'\n\1let mut \2', text)
    text = _re.sub(r'\n(\s*)(u = UnitType_UNIT_FIRST;)', r'\n\1let mut \2', text)
    text = _re.sub(r'\n(\s*)(f = InfantryType_INFANTRY_FIRST;)', r'\n\1let mut \2', text)
    text = _re.sub(r'\n(\s*)(a = AircraftType_AIRCRAFT_FIRST;)', r'\n\1let mut \2', text)
    # cell assignments in Exit_Object aircraft branch: first assignment declares.
    text = text.replace("cell = (unsafe {", "let mut cell = (unsafe {", 1)
    # `break;` inside switch! match arms (Crew_Type) -> break out of enclosing labeled block is invalid after macro expansion to plain match;
    # replace bare break; in Crew_Type switch with () arms handling: the generated code uses `break;` as statement in arm - change to empty via labeled block wrap is complex.
    # Instead: in Crew_Type, replace "                break;\n" inside switch arms with "                {}\n" is unsafe (fallthrough semantics differ but Crew_Type then falls to default return below? check generated: after switch, return TechnoClass::Crew_Type). Breaking switch in C++ exits switch then executes following code. Replacing break with {} continues match arm end then following code - equivalent.
    # Apply only within Crew_Type function span.
    m = _re.search(r'unsafe fn Crew_Type\(.*?^    \}\n', text, flags=_re.S|_re.M)
    if m:
        span = text[m.start():m.end()]
        span2 = span.replace("break;", "{}")
        text = text[:m.start()] + span2 + text[m.end():]
    # BuildingClass construct_2 missing: generated calls BuildingClass::construct_2(this, type, house) from operator_new? Provide via lib.rs (see lib.rs). No-op here.


    # --- remaining fixes (batch) ---
    # cell declarations: both assignments in Exit_Object need let mut on first only per-branch; make both let mut (shadowing ok? second is in else branch, separate scope)
    text = _re.sub(r'(?<!let mut )(?<!let )cell = \(unsafe \{', 'let mut cell = (unsafe {', text)
    # Hoist: the two branch-local `let mut cell` in Exit_Object must share one binding used after the if/else.
    # Replace the if/else cell assignments with a single pre-declared mutable.
    text = text.replace("let mut cell = (unsafe {", "cell = (unsafe {")
    # Insert declaration before the if: find the MapCellX comparison if-block start
    text = text.replace("                        if (((unsafe {\n                            Cell_X_87((unsafe { Coord_Cell_92((unsafe { self.Center_Coord() })) }))",
                        "                        let mut cell: i16 = 0;\n                        if (((unsafe {\n                            Cell_X_87((unsafe { Coord_Cell_92((unsafe { self.Center_Coord() })) }))", 1)
    # SaveLoadPadding: BuildingClass own padding field name after flattening
    if "SaveLoadPadding_BuildingClass" in text:
        text = text.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);",
                            "(&raw mut (*this).SaveLoadPadding_BuildingClass).write([0_u8; 32]);")
    # Contact_With_Whom comparisons: cast from to TechnoClass in comparisons (from is *mut RadioClass)
    text = _re.sub(r'(\}\) != \(from\))', r'\1', text)  # noop placeholder
    text = text.replace("!= (from))", "!= ((from as *mut TechnoClass)))")
    text = text.replace("== (from))", "== ((from as *mut TechnoClass)))")
    # MissionClass::Assign_Mission(&raw mut (*from), ...) -> cast from
    text = _re.sub(r'(MissionClass::Assign_Mission\(\s*&raw mut \(\*)(from)(\))', r'\1(\2 as *mut MissionClass))', text)
    # Map Pick_Up/Place_Down object arg (self as *mut BuildingClass) -> ObjectClass cast: handled by generic? do explicit
    text = text.replace("(self as *mut BuildingClass),\n                            )", "(self as *mut BuildingClass),\n                            )")  # noop
    # Anim Attach_To object arg
    text = _re.sub(r'(AnimClass::Attach_To_5\([^,]*,\s*)\(self as \*mut BuildingClass\)(\))', r'\1((self as *mut BuildingClass) as *mut ObjectClass)\2', text)
    # sprintf IniName .into() -> CrtArg::Str(...)
    text = _re.sub(r'\(\(\(\*\(\*self\.House\)\)\.Class\)\.IniName\)\.into\(\)', r'CrtArg::Str(((*(*self.House).Class).IniName.as_ptr()).cast_const())', text)
    text = _re.sub(r'\(\(\(\*self\.Class\)\.IniName\.as_ptr\(\)\)\.into\(\)', r'CrtArg::Str(((*self.Class).IniName.as_ptr()).cast_const())', text)
    # Generic IniName .into() leftovers


    # --- cast sweep v2: &raw mut/const (*x) to Base::Method, and (self as *mut BuildingClass) args ---
    _bases2 = ["AbstractClass","ObjectClass","MissionClass","RadioClass","TechnoClass","FootClass","DriveClass","TurretClass","TarComClass","TechnoTypeClass","ObjectTypeClass","AbstractTypeClass"]
    for _base in _bases2:
        # &raw mut (*VAR) as first arg to Base::Method -> &raw mut (*(VAR as *mut Base))
        text = _re.sub(r'(\b'+_base+r'::\w+\(\s*&raw mut \(\*)([A-Za-z_]\w*)(\))',
                       lambda m,b=_base: f"{m.group(1)}({m.group(2)} as *mut {b}))", text)
        text = _re.sub(r'(\b'+_base+r'::\w+\(\s*&raw const \(\*)([A-Za-z_]\w*)(\))',
                       lambda m,b=_base: f"{m.group(1)}({m.group(2)} as *const {b}))", text)
        # &raw mut (*VAR) on continuation lines (already covered by \s*)
    # (self as *mut BuildingClass) passed as non-first arg to Base methods expecting Base* : cast whole expr
    for _base in ["ObjectClass","TechnoClass","MissionClass"]:
        text = _re.sub(r'(\b'+_base+r'::\w+\((?:[^()]|\([^()]*\))*,?\s*)\(self as \*mut BuildingClass\)',
                       lambda m,b=_base: f"{m.group(1)}((self as *mut BuildingClass) as *mut {b})", text)
    # Map Pick_Up/Place_Down third arg
    text = _re.sub(r'(MapClass::(?:Pick_Up|Place_Down)\((?:[^()]|\([^()]*\))*,?\s*)\(self as \*mut BuildingClass\)',
                   r'\1((self as *mut BuildingClass) as *mut ObjectClass)', text)
    # Anim Attach_To multiline second arg
    text = _re.sub(r'(AnimClass::Attach_To_5\(\s*&raw mut \(\*anim\),\s*)\(self as \*mut BuildingClass\)',
                   r'\1((self as *mut BuildingClass) as *mut ObjectClass)', text)
    # let _techno: *mut TechnoClass = (self as *mut BuildingClass);
    text = text.replace("let _techno: *mut TechnoClass = (self as *mut BuildingClass);",
                        "let _techno: *mut TechnoClass = ((self as *mut BuildingClass) as *mut TechnoClass);")
    # self != source comparison in Take_Damage
    text = text.replace("if ((self as *mut BuildingClass) != (source))",
                        "if (((self as *mut BuildingClass) as *mut TechnoClass) != (source))")
    # TechnoTypeClass::Cost_Of(&raw const (*self.Class)) -> cast Class ptr
    text = text.replace("TechnoTypeClass::Cost_Of(&raw const (*self.Class))",
                        "TechnoTypeClass::Cost_Of(&raw const (*(self.Class as *const TechnoTypeClass)))")
    # AbstractClass::Set_Active(&raw mut (*(ptr as *mut BuildingClass)))
    text = _re.sub(r'(AbstractClass::Set_Active\(&raw mut \(\*)\(ptr as \*mut BuildingClass\)(\))',
                   r'\1((ptr as *mut BuildingClass) as *mut AbstractClass))', text)
    # Occupy_List_77(this) where this is *mut BuildingClass
    text = text.replace("TechnoClass::Occupy_List_77(this)", "TechnoClass::Occupy_List_77((this as *const TechnoClass))")
    # Default::default() as u32 in Scatter call -> 0_u32
    text = text.replace("(Default::default() as u32)", "(0_u32)")
    # IniName .into() remaining (array field without as_ptr)
    text = _re.sub(r'\(\(\*\(\*self\.House\)\)\.Class\)\.IniName\)\.into\(\)',
                   r'CrtArg::Str(((*(*self.House).Class).IniName.as_ptr()).cast_const())', text)
    text = _re.sub(r'\(\(\(\*self\.Class\)\.IniName\.as_ptr\(\)\)\.into\(\)',
                   r'CrtArg::Str(((*self.Class).IniName.as_ptr()).cast_const())', text)
    # Map IsToRedraw assignment bool -> u32
    text = text.replace(".IsToRedraw = true;", ".IsToRedraw = 1;")
    # break; outside loop in switch arms (Take_Damage switch): replace bare break; with {} in Take_Damage span
    _m = _re.search(r'unsafe fn Take_Damage\(.*?^    \}\n', text, flags=_re.S|_re.M)
    if _m:
        _span = text[_m.start():_m.end()]
        _span2 = _span.replace("break;", "{}")
        text = text[:_m.start()] + _span2 + text[_m.end():]
    # Normalize_Delay return: generated expects i32 return used as value? Make lib return i32 (see lib.rs)
    # SaveLoadPadding write
    if "SaveLoadPadding_BuildingClass" in text:
        text = text.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);",
                            "(&raw mut (*this).SaveLoadPadding_BuildingClass).write([0_u8; 32]);")


    # --- final mismatch batch ---
    # SaveLoadPadding in BuildingClass ctor: field is SaveLoadPadding (8) from AbstractClass; own is SaveLoadPadding_BuildingClass (32). Generated writes 32 to first.
    text = text.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);",
                        "(&raw mut (*this).SaveLoadPadding_BuildingClass).write([0_u8; 32]);")
    # IniName .into() variants (Debug_Dump + Write_INI)
    text = _re.sub(r'\(\(\*\(\*self\.House\)\)\.Class\)\.IniName\)\.into\(\)',
                   r'CrtArg::Str(((*(*self.House).Class).IniName.as_ptr()).cast_const())', text)
    text = _re.sub(r'\(\(\*self\.Class\)\.IniName\.as_ptr\(\)\)\.into\(\)',
                   r'CrtArg::Str(((*self.Class).IniName.as_ptr()).cast_const())', text)
    text = _re.sub(r'\(\(\*\(\*\(\*building\)\.House\)\)\.Class\)\.IniName\)\.into\(\)',
                   r'CrtArg::Str(((*(*(*building).House).Class).IniName.as_ptr()).cast_const())', text)
    text = _re.sub(r'\(\(\*\(\*building\)\.Class\)\.IniName\.as_ptr\(\)\)\.into\(\)',
                   r'CrtArg::Str(((*(*building).Class).IniName.as_ptr()).cast_const())', text)

    # Line-based IniName sprintf fix (Debug_Dump + Write_INI)
    _out=[]
    for _l in text.splitlines(True):
        if ".IniName" in _l and ").into()" in _l:
            _indent=_l[:len(_l)-len(_l.lstrip())]
            if "self.House" in _l and "Class" in _l and "as_ptr" not in _l:
                _out.append(_indent+"CrtArg::Str(((*(*self.House).Class).IniName.as_ptr()).cast_const()),\n")
            elif "self.Class" in _l:
                _out.append(_indent+"CrtArg::Str(((*self.Class).IniName.as_ptr()).cast_const()),\n")
            elif "building" in _l and "House" in _l:
                _out.append(_indent+"CrtArg::Str(((*(*(*building).House).Class).IniName.as_ptr()).cast_const()),\n")
            elif "building" in _l:
                _out.append(_indent+"CrtArg::Str(((*(*building).Class).IniName.as_ptr()).cast_const()),\n")
            else:
                _out.append(_l)
        else:
            _out.append(_l)
    text="".join(_out)
    # Map Pick_Up/Place_Down multiline: third arg on its own line "(self as *mut BuildingClass),"
    text = _re.sub(r'(MapClass::(?:Pick_Up|Place_Down)\((?:[^()]|\([^()]*\))*\n\s*)\(self as \*mut BuildingClass\)',
                   r'\1((self as *mut BuildingClass) as *mut ObjectClass)', text, flags=_re.S)
    # Is_Ally_11 source arg Techno* -> ObjectClass*
    text = text.replace("HouseClass::Is_Ally_11(&raw const (*(self.House).cast_const()), source)",
                        "HouseClass::Is_Ally_11(&raw const (*(self.House).cast_const()), (source as *const ObjectClass))")
    # Transmit_Message_19 air/unit args
    text = _re.sub(r'(TechnoClass::Transmit_Message_19\([^,]*,\s*[^,]*,\s*)(air|unit)(\))',
                   r'\1(\2 as *mut TechnoClass)\3', text)
    # Nearby_Location_123(air|unit)
    text = _re.sub(r'Nearby_Location_123\((air|unit)\)', r'Nearby_Location_123((\1 as *mut TechnoClass))', text)
    # Create_Special_Reinforcement As_Reference arg cast to TechnoTypeClass*
    text = _re.sub(r'(Create_Special_Reinforcement_126\([^)]*?)(AircraftTypeClass::As_Reference\([^)]*\))',
                   lambda m: m.group(1)+f"(({m.group(2)}) as *const TechnoTypeClass)", text, flags=_re.S)
    # TechnoTypeClass::Cost_Of(&raw const (*X.Class)) and As_Reference forms
    text = _re.sub(r'TechnoTypeClass::Cost_Of\(&raw const \(\*\(\*(\w+)\)\.Class\)\)',
                   r'TechnoTypeClass::Cost_Of(&raw const (*((*(*\1).Class) as *const TechnoTypeClass)))', text)
    text = _re.sub(r'TechnoTypeClass::Cost_Of\(\s*&raw const \(\*\(unsafe \{\s*UnitTypeClass::As_Reference\(UnitType_UNIT_HARVESTER\)\s*\}\)\)',
                   r'TechnoTypeClass::Cost_Of(&raw const (*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) } as *const TechnoTypeClass))', text, flags=_re.S)
    # TechnoClass::Set_Rate/Set_Stage(this, ...) in Begin_Mode
    text = text.replace("TechnoClass::Set_Rate(this, rate)", "TechnoClass::Set_Rate((this as *mut TechnoClass), rate)")
    text = text.replace("TechnoClass::Set_Stage(this, (*ctrl).Start)", "TechnoClass::Set_Stage((this as *mut TechnoClass), (*ctrl).Start)")
    # Attached_Object return assigned to TechnoClass*: cast
    text = text.replace("let mut tech: *mut TechnoClass =\n                            (unsafe { TechnoClass::Attached_Object(((self as *mut BuildingClass) as *mut TechnoClass)) });",
                        "let mut tech: *mut TechnoClass =\n                            (unsafe { TechnoClass::Attached_Object(((self as *mut BuildingClass) as *mut TechnoClass)) } as *mut TechnoClass);")
    # Legal_Placement self.Class cast
    text = text.replace("TechnoTypeClass::Legal_Placement(&raw const (*self.Class), cell)",
                        "TechnoTypeClass::Legal_Placement(&raw const (*(self.Class as *const TechnoTypeClass)), cell)")


    # Line-based Pick_Up/Place_Down + Transmit air/unit casts
    _ls = text.splitlines(True)
    for _i,_l in enumerate(_ls):
        _ctx = "".join(_ls[max(0,_i-8):_i+1])
        if "(self as *mut BuildingClass)," in _l and ("Pick_Up" in _ctx or "Place_Down" in _ctx):
            _ls[_i] = _l.replace("(self as *mut BuildingClass)", "((self as *mut BuildingClass) as *mut ObjectClass)")
        if _l.strip() in ("air,", "unit,") and "Transmit_Message_19" in _ctx:
            _ls[_i] = _l.replace("air,", "(air as *mut TechnoClass),").replace("unit,", "(unit as *mut TechnoClass),")
    text = "".join(_ls)
    # Cost_Of unit Class cast: (*unit).Class is *const UnitTypeClass; cast pointer not pointee
    text = text.replace("TechnoTypeClass::Cost_Of(&raw const (*((*(*unit).Class) as *const TechnoTypeClass)))",
                        "TechnoTypeClass::Cost_Of(&raw const (*(((*unit).Class) as *const TechnoTypeClass)))")
    # SaveLoadPadding write: target own padding field (last in BuildingClass) - find its generated name
    if "SaveLoadPadding_BuildingClass" in text:
        pass
    elif "pub SaveLoadPadding_BuildingClass" in text:
        text = text.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);",
                            "(&raw mut (*this).SaveLoadPadding_BuildingClass).write([0_u8; 32]);")
    else:
        # own padding kept plain name if no collision? BuildingClass ancestors have SaveLoadPadding too, so own must be suffixed. If not present, write via byte ptr cast:
        text = text.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);",
                            "((&raw mut (*this).SaveLoadPadding) as *mut u8).cast::<[u8; 32]>().write([0_u8; 32]);")


    # --- final batch 2 ---
    # BuildingClass own SaveLoadPadding was dropped by flattening (no collision suffix generated because own list taken from generated struct which lacks it?).
    # Add the field to BuildingClass struct and target it.
    if "pub SaveLoadPadding_BuildingClass" not in text:
        text = text.replace("    pub PlacementDelay: TCountDownTimerClass,\n}",
                            "    pub PlacementDelay: TCountDownTimerClass,\n    pub SaveLoadPadding_BuildingClass: [u8; 32],\n}", 1)
    # HouseType IniName is *const c_char (not array): drop .as_ptr()
    text = text.replace("((*(*self.House).Class).IniName.as_ptr()).cast_const()", "((*(*self.House).Class).IniName).cast_const()")
    text = text.replace("((*(*(*building).House).Class).IniName.as_ptr()).cast_const()", "((*(*(*building).House).Class).IniName).cast_const()")
    # Attached_Object / Detach_Object assignments to TechnoClass*: cast Foot* to Techno*
    text = _re.sub(r'(let mut tech: \*mut TechnoClass =\s*\(unsafe \{ TechnoClass::Attached_Object\([^)]*\) \})',
                   r'\1 as *mut TechnoClass', text)
    text = _re.sub(r'(let _base: \*mut TechnoClass = \(unsafe \{\s*TechnoClass::Detach_Object\([^)]*\)\s*\})',
                   r'\1 as *mut TechnoClass', text, flags=_re.S)
    # MissionClass::Assign_Mission(&raw mut (*(unsafe { RadioClass::Contact_With_Whom(...) })), ...) -> cast inner ptr
    # Simpler: replace "&raw mut (*(unsafe {" following Assign_Mission with cast form via string replace of the Contact_With_Whom result
    text = text.replace("&raw mut (*(unsafe {\n                            RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))\n                        })),",
                        "&raw mut (*(unsafe {\n                            RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))\n                        } as *mut MissionClass)),")
    text = text.replace("&raw mut (*(unsafe {\n                            RadioClass::Contact_With_Whom(\n                                ((self as *mut BuildingClass) as *mut RadioClass),\n                            )\n                        })),",
                        "&raw mut (*(unsafe {\n                            RadioClass::Contact_With_Whom(\n                                ((self as *mut BuildingClass) as *mut RadioClass),\n                            )\n                        } as *mut MissionClass)),")
    # bullet Payback assignment
    text = text.replace("(*bullet).Payback = (self as *mut BuildingClass);",
                        "(*bullet).Payback = ((self as *mut BuildingClass) as *mut TechnoClass);")
    # Trigger Get_Name .into() in Write_INI: wrap in CrtArg::Str
    text = text.replace("                                })\n                                .into(),",
                        "                                })\n                                ,")
    # The above leaves a bare *const c_char in Box<[CrtArg]>; wrap the whole if-expr: handled by replacing ".into()," after Get_Name block - instead do targeted:


    # --- final batch 3 ---
    # Trigger if-expr in Box<[CrtArg]>: wrap whole if-expr result in CrtArg::Str(...)
    text = text.replace("(if !((*building).Trigger).is_null() {",
                        "CrtArg::Str(if !((*building).Trigger).is_null() {")
    text = text.replace('c"None".as_ptr()\n                                })\n                                ,',
                        'c"None".as_ptr()\n                                })')
    # Attached_Object assignment (multiline let)
    text = _re.sub(r'(let mut tech: \*mut TechnoClass =\s*\(unsafe \{ TechnoClass::Attached_Object\(.*?\) \})',
                   r'\1 as *mut TechnoClass', text, flags=_re.S)
    text = _re.sub(r'(let _base: \*mut TechnoClass = \(unsafe \{\s*TechnoClass::Detach_Object\(.*?\)\s*\})',
                   r'\1 as *mut TechnoClass', text, flags=_re.S)
    # Assign_Mission Contact_With_Whom results: cast the unsafe block result
    text = text.replace("RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))\n                        })),",
                        "RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))\n                        } as *mut MissionClass)),")
    text = text.replace("RadioClass::Contact_With_Whom(\n                                ((self as *mut BuildingClass) as *mut RadioClass),\n                            )\n                        })),",
                        "RadioClass::Contact_With_Whom(\n                                ((self as *mut BuildingClass) as *mut RadioClass),\n                            )\n                        } as *mut MissionClass)),")
    # Is_Ally_11(this) in Flush_For_Placement
    text = text.replace("&raw const (*((*occupier).House).cast_const()),\n                            this,",
                        "&raw const (*((*occupier).House).cast_const()),\n                            (this as *const ObjectClass),")
    # Occupy_List_78(this, true)
    text = text.replace("TechnoClass::Occupy_List_78(this, true)", "TechnoClass::Occupy_List_78((this as *const TechnoClass), true)")
    # BuildingClass::Class_Of return &(*self.Class) -> cast
    text = text.replace("unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return &(*self.Class);",
                        "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {\n        return &(*(self.Class as *const ObjectTypeClass));")


    # --- final batch 4 (exact whitespace) ---
    text = text.replace("RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))\n                                    })),",
                        "RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))\n                                    } as *mut MissionClass)),")
    text = text.replace("RadioClass::Contact_With_Whom(\n                                        ((self as *mut BuildingClass) as *mut RadioClass),\n                                    )\n                                })),",
                        "RadioClass::Contact_With_Whom(\n                                        ((self as *mut BuildingClass) as *mut RadioClass),\n                                    )\n                                } as *mut MissionClass)),")
    text = text.replace("RadioClass::Contact_With_Whom(\n                                ((self as *mut BuildingClass) as *mut RadioClass),\n                            )\n                        })),",
                        "RadioClass::Contact_With_Whom(\n                                ((self as *mut BuildingClass) as *mut RadioClass),\n                            )\n                        } as *mut MissionClass)),")
    # Is_Ally this arg (exact indent from generated)
    text = text.replace("&raw const (*((*occupier).House).cast_const()),\n                                this,",
                        "&raw const (*((*occupier).House).cast_const()),\n                                (this as *const ObjectClass),")


    text = text.replace("RadioClass::Contact_With_Whom(\n                                                ((self as *mut BuildingClass) as *mut RadioClass),\n                                            )\n                                        })),",
                        "RadioClass::Contact_With_Whom(\n                                                ((self as *mut BuildingClass) as *mut RadioClass),\n                                            )\n                                        } as *mut MissionClass)),")


    # --- make harness-driven BuildingClass methods pub ---
    for _m in ("As_Target","Center_Coord","Target_Coord","Refund_Amount","Pip_Count","Can_Demolish","Can_Demolish_Unit","Can_Capture","Fire_Direction","Can_Fire","Greatest_Threat","Take_Damage","Mission_Guard","Mission_Construction","Mission_Deconstruction","Mission_Attack","Mission_Harvest","Mission_Repair","Mission_Missile","Mission_Unload","Crew_Type","Sort_Y","Docking_Coord","Fire_Coord","Begin_Mode"):
        text = text.replace(f"\nunsafe fn {_m}(", f"\npub unsafe fn {_m}(")
        text = text.replace(f"\nunsafe fn {_m}(&self", f"\npub unsafe fn {_m}(&self")
    text = text.replace("pub pub unsafe fn", "pub unsafe fn")

    # The countdown timer is Copy in the shipped layout.
    if "#[derive(Clone)]\npub struct TCountDownTimerClass" in text:
        text = text.replace("#[derive(Clone)]\npub struct TCountDownTimerClass",
                            "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass")
    # malloc route (house pattern).
    if "malloc_unsafe(" in text:
        text = text.replace("malloc_unsafe(", "cnc_malloc(")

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
         / "cpp/extracted/building_td/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_building_td_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
