#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``BuildingClass`` needs.

Usage: patch_building_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut _1_2_38: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BodyShape_48: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut SelectShapes_50: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut Map_56: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_58: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_61: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_62: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_63: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_66: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_67: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_94: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_95: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Base_104: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_108: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_109: std::cell::LazyCell<DynamicVectorClass_BuildingTypeClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_110: std::cell::LazyCell<[UnitTypeClass; 14]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_111: std::cell::LazyCell<[InfantryTypeClass; 24]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_112: std::cell::LazyCell<[AircraftTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_114: std::cell::LazyCell<[OverlayTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Debug_Map_133: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut IsTheaterShape_134: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Vessels_135: std::cell::LazyCell<DynamicVectorClass_VesselClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OutList_136: std::cell::LazyCell<DynamicVectorClass_EventClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MissionControl_137: std::cell::LazyCell<[MissionControlClass; 22]> =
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
    "VesselClass": "FootClass",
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
    raise SystemExit("patch_building_output: " + msg)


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
        fail("usage: patch_building_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct BuildingClass {", "BuildingClass struct missing"),
            ("HousesType_HOUSE_NONE: HousesType = -1", "HOUSE_NONE is not -1"),
            ("StructType_STRUCT_NONE: StructType = -1", "STRUCT_NONE is not -1"),
            ("RTTIType_RTTI_BUILDING: RTTIType = 5", "RTTI_BUILDING is not 5"),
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

    # The countdown timer is Copy in the shipped layout.
    if "#[derive(Clone)]\npub struct TCountDownTimerClass" in text:
        text = text.replace("#[derive(Clone)]\npub struct TCountDownTimerClass",
                            "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass")
    # malloc route (house pattern).
    if "malloc_unsafe(" in text:
        text = text.replace("malloc_unsafe(", "cnc_malloc(")
    # fixed is Copy (two-word union), like cnc_techno.
    text = text.replace("#[repr(C)]\n\npub struct fixed {",
                        "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct fixed {", 1)
    # --- make harness-driven BuildingClass methods pub ---
    # Ported from tools/patch_building_td_output.py:504-507 (TD pub-ify step
    # RA lacked). RA list = methods hand-pubbed in ae46a18, called from
    # rust/cnc_building/src/lib.rs / tests/parity.rs via `(*b).raw.M(...)`.
    # TD pattern `\nunsafe fn` misses RA's indented methods, so match indent.
    for _m in ("Center_Coord", "Can_Demolish", "Can_Capture", "Pip_Count",
               "Fire_Direction", "Target_Coord"):
        text, n = re.subn(r"(?m)^([ \t]*)(?:pub )?unsafe fn %s\(" % _m,
                          r"\1pub unsafe fn %s(" % _m, text)
        if n == 0:
            fail("pub-ify pattern not found: %s" % _m)
    # anon_44 is fixed::Data::Composite. Shipped cpp/extracted/building/
    # buildingstub.h:1982-1989: `#ifdef BIG_ENDIAN Whole/Fraction #else
    # Fraction/Whole` -- shipped little-endian order is Fraction below
    # Whole. cpp2rust emits Whole first; swap to shipped order.
    text, n = re.subn(r"(pub struct anon_44 \{\n)([ \t]*)pub Whole: u16,\n[ \t]*pub Fraction: u16,",
                      r"\1\2pub Fraction: u16,\n\2pub Whole: u16,", text, count=1)
    if n == 0 and not re.search(r"pub struct anon_44 \{\n[ \t]*pub Fraction: u16,\n[ \t]*pub Whole: u16,", text):
        fail("anon_44 Composite order pattern not found")
    # BuildingClass own SaveLoadPadding is private in raw, dropped by flattening.
    if "pub SaveLoadPadding_BuildingClass" not in text:
        text, n = re.subn(r"(pub struct BuildingClass \{[^}]*?pub PlacementDelay:[^\n]*\n)",
                          r"\1    pub SaveLoadPadding_BuildingClass: [u8; 32],\n",
                          text, count=1, flags=re.S)
        if n != 1:
            fail("SaveLoadPadding_BuildingClass field insert")
    # Retarget ctor padding writes to each class's own flattened padding.
    pad_map = {("ObjectClass", 16): "SaveLoadPadding_ObjectClass",
               ("AnimClass", 24): "SaveLoadPadding_AnimClass",
               ("BulletClass", 32): "SaveLoadPadding_BulletClass",
               ("BuildingClass", 32): "SaveLoadPadding_BuildingClass"}
    impl_starts = [(m.start(), m.group(1)) for m in re.finditer(r"\bimpl (\w+) \{", text)]
    out = []
    prev = 0
    for idx, (pos, name) in enumerate(impl_starts):
        out.append(text[prev:pos])
        end = impl_starts[idx + 1][0] if idx + 1 < len(impl_starts) else len(text)
        seg = text[pos:end]
        for (cls, size), _field in pad_map.items():
            if cls == name:
                seg = seg.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; %d]);" % size,
                                  "(&raw mut (*this).SaveLoadPadding_%s).write([0_u8; %d]);" % (name, size))
        out.append(seg)
        prev = end
    out.append(text[prev:])
    text = "".join(out)
    # Flattened InfantryTypeClass Default lists only its own fields.
    text, n = re.subn(r"impl Default for InfantryTypeClass \{.*?\n\}\n",
                      "impl Default for InfantryTypeClass {\n    fn default() -> Self {\n        unsafe { std::mem::zeroed() }\n    }\n}\n",
                      text, count=1, flags=re.S)
    if n != 1:
        fail("InfantryTypeClass Default")
    text = text.replace("(*(raw const pfrac))", "(pfrac)")
    text = text.replace("(*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).IsToRedraw = true;",
                        "(*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).IsToRedraw = 1;")
    text = text.replace("return &(*(unsafe { CCPtr_BuildingTypeClass_::operator_deref(&raw const self.Class) }));",
                        "return (&(*(unsafe { CCPtr_BuildingTypeClass_::operator_deref(&raw const self.Class) })) as *const BuildingTypeClass) as *const ObjectTypeClass;")
    text = text.replace("RadarClass::Flag_To_Redraw(\n                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),\n                true,\n            )",
                        "RadarClass::Flag_To_Redraw(\n                &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_56) as *mut MapClass as *mut RadarClass)),\n                true,\n            )")
    # Targeted derived-to-base casts for complex arg expressions.
    text = text.replace("TechnoTypeClass::Is_Two_Shooter(\n                &raw const (*(unsafe {\n                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)\n                })),",
                        "TechnoTypeClass::Is_Two_Shooter(\n                &raw const (*(unsafe {\n                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)\n                } as *const TechnoTypeClass)),")
    text = text.replace("TechnoTypeClass::Raw_Cost(\n                &raw const (*(unsafe {\n                    InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E1)\n                })),",
                        "TechnoTypeClass::Raw_Cost(\n                &raw const (*(unsafe {\n                    InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E1)\n                } as *const TechnoTypeClass)),")
    text = text.replace("TechnoTypeClass::Cost_Of(\n                                    &raw const (*(unsafe {\n                                        UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER)\n                                    })),",
                        "TechnoTypeClass::Cost_Of(\n                                    &raw const (*(unsafe {\n                                        UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER)\n                                    } as *const TechnoTypeClass)),")
    text = text.replace("TechnoTypeClass::Cost_Of(&raw const (*(*unit).Class))",
                        "TechnoTypeClass::Cost_Of(((*unit).Class as *const TechnoTypeClass))")
    text = text.replace("BuildingTypeClass::Flush_For_Placement(\n                    &raw const (*(unsafe {\n                        TechnoClass::Class_Of(&raw const (*(techno).cast_const()))\n                    })),",
                        "BuildingTypeClass::Flush_For_Placement(\n                    &raw const (*(unsafe {\n                        TechnoClass::Class_Of(&raw const (*(techno).cast_const()))\n                    } as *const BuildingTypeClass)),")
    text = text.replace("AbstractClass::What_Am_I(\n                        &raw const (*(unsafe {\n                            RadioClass::Contact_With_Whom((self as *const BuildingClass))\n                        })),",
                        "AbstractClass::What_Am_I(\n                        &raw const (*(unsafe {\n                            RadioClass::Contact_With_Whom((self as *const BuildingClass))\n                        } as *const AbstractClass)),")
    text = text.replace("let mut _object: *const AbstractClass =\n                    (unsafe { RadioClass::Contact_With_Whom((self as *const BuildingClass)) });",
                        "let mut _object: *const AbstractClass =\n                    (unsafe { RadioClass::Contact_With_Whom((self as *const BuildingClass)) } as *const AbstractClass);")
    text = text.replace("let mut tech: *mut TechnoClass =\n                (unsafe { TechnoClass::Attached_Object((self as *mut BuildingClass)) });",
                        "let mut tech: *mut TechnoClass =\n                (unsafe { TechnoClass::Attached_Object((self as *mut BuildingClass)) } as *mut TechnoClass);")
    text = text.replace("}) != (from))", "}) != (from as *mut TechnoClass))")
    text = text.replace("((self as *mut BuildingClass) != (source))",
                        "((self as *mut BuildingClass) != (source as *mut BuildingClass))")
    text = text.replace("let _techno: *mut TechnoClass = this;",
                        "let _techno: *mut TechnoClass = (this as *mut TechnoClass);")
    text = text.replace("let _techno: *mut TechnoClass = (self as *mut BuildingClass);",
                        "let _techno: *mut TechnoClass = ((self as *mut BuildingClass) as *mut TechnoClass);")
    text = re.sub(r"(TechnoClass::Distance_65\([^,]+,\s*)(from|obj|_object)(\s*\))",
                  r"\1(\2 as *const TechnoClass)\3", text)
    text = text.replace("TechnoClass::Set_Active(&raw mut (*(ptr as *mut BuildingClass)))",
                        "TechnoClass::Set_Active(&raw mut (*(ptr as *mut TechnoClass)))")
    text = re.sub(r"(let mut _object: \*const AbstractClass = \(unsafe \{\s*RadioClass::Contact_With_Whom\([^\n]*\n\s*)\}\);",
                  r"\1} as *const AbstractClass);", text)
    text = re.sub(r"(RadioMessageType_RADIO_(?:HELLO|ON_DEPOT),\s*)(air|base|from)(\s*[,\)])",
                  r"\1(\2 as *mut RadioClass)\3", text)
    text = text.replace("HouseClass::Is_Ally_14(&raw const (*(self.House).cast_const()), from)",
                        "HouseClass::Is_Ally_14(&raw const (*(self.House).cast_const()), (from as *const ObjectClass))")
    text = re.sub(r"(RadioMessageType_RADIO_HELLO,\s*)\(self as \*mut BuildingClass\)",
                  r"\1((self as *mut BuildingClass) as *mut RadioClass)", text)
    text = text.replace("(Default::default() as u32)", "(0_u32)")
    # cpp2rust dropped the loop-variable declarations in Update_Buildables.
    text = text.replace("        if (!(self.IsInLimbo != 0))\n            && (unsafe { TechnoClass::Is_Discovered_By_Player_26((self as *mut BuildingClass)) })\n        {\n            'switch: {",
                        "        let mut v: i32 = 0;\n        let mut i: i32 = 0;\n        let mut u: i32 = 0;\n        let mut f: i32 = 0;\n        let mut a: i32 = 0;\n        if (!(self.IsInLimbo != 0))\n            && (unsafe { TechnoClass::Is_Discovered_By_Player_26((self as *mut BuildingClass)) })\n        {\n            'switch: {")
    # Plain `break;` at arm end inside switch!(...) is a no-op in Rust match.
    def _strip_switch_breaks(text):
        out = []
        i = 0
        while True:
            j = text.find("switch!(match", i)
            if j < 0:
                out.append(text[i:])
                break
            k = text.find("(", j + len("switch!"))
            depth = 0
            e = k
            while e < len(text):
                if text[e] == "(":
                    depth += 1
                elif text[e] == ")":
                    depth -= 1
                    if depth == 0:
                        break
                e += 1
            seg = text[k:e + 1]
            seg = re.sub(r"(?m)^[ \t]*break;[ \t]*$", "", seg)
            out.append(text[i:k])
            out.append(seg)
            i = e + 1
        return "".join(out)
    text = _strip_switch_breaks(text)
    # Generic derived-to-base casts (flattened structs; house pattern).
    classes = sorted(set(BASE) | set(BASE.values()))
    def _self_cast(m):
        base, meth, qc, der = m.group(1), m.group(2), m.group(3), m.group(4)
        if base not in classes or der == base:
            return m.group(0)
        return "%s::%s(((self as *%s %s) as *%s %s)" % (base, meth, qc, der, qc, base)
    text = re.sub(r"(\w+)::(\w+)\(\s*\(self as \*(mut|const) (\w+)\)", _self_cast, text)
    for base in classes:
        def _raw_repl(m, b=base):
            return "%s::%s(%s&raw %s (*(%s as *%s %s))" % (b, m.group(1), m.group(2), m.group(3), m.group(4), m.group(3), b)
        text = re.sub(r"%s::(\w+)\((\s*)&raw (const|mut) \(\*([A-Za-z_]\w*)\)(?=[,)])" % base, _raw_repl, text)
        def _this_repl(m, b=base):
            return "%s::%s(%s(this as *mut %s)%s" % (b, m.group(1), m.group(2), b, m.group(3))
        text = re.sub(r"%s::(\w+)\((\s*)this([,)])" % base, _this_repl, text)
        def _cc_repl(m, b=base):
            return "%s::%s(%s(this as *mut %s).cast_const()" % (b, m.group(1), m.group(2), b)
        text = re.sub(r"%s::(\w+)\((\s*)\(this\)\.cast_const\(\)" % base, _cc_repl, text)
    # Wrap a specific arg inside a callee: the enclosing (unsafe {..}) if
    # present, else the needle expression itself.
    def wrap_arg(text, callee, needle, cast):
        out = []
        i = 0
        while True:
            j = text.find(callee, i)
            if j < 0:
                out.append(text[i:])
                break
            k = text.find("(", j + len(callee))
            depth = 0
            e = k
            while e < len(text):
                if text[e] == "(":
                    depth += 1
                elif text[e] == ")":
                    depth -= 1
                    if depth == 0:
                        break
                e += 1
            call = text[k:e + 1]
            npos = call.find(needle)
            if npos < 0 or (" as " + cast) in call:
                out.append(text[i:e + 1])
                i = e + 1
                continue
            ustart = call.rfind("(unsafe", 0, npos)
            uend = -1
            if ustart >= 0:
                depth = 0
                uend = ustart
                while uend < len(call):
                    if call[uend] == "(":
                        depth += 1
                    elif call[uend] == ")":
                        depth -= 1
                        if depth == 0:
                            break
                    uend += 1
            if ustart >= 0 and npos <= uend:
                newcall = call[:ustart] + "((" + call[ustart:uend + 1] + ") as " + cast + ")" + call[uend + 1:]
            else:
                newcall = call[:npos] + "((" + needle + ") as " + cast + ")" + call[npos + len(needle):]
            out.append(text[i:k])
            out.append(newcall)
            i = e + 1
        return "".join(out)
    text = wrap_arg(text, "HouseClass::Can_Build", "As_Reference", "*const TechnoTypeClass")
    text = wrap_arg(text, "BulletClass::construct_2", "(self as *mut BuildingClass)", "*mut TechnoClass")
    text = wrap_arg(text, "TechnoTypeClass::", "CCPtr_BuildingTypeClass_::operator_arrow", "*const TechnoTypeClass")
    text = wrap_arg(text, "MissionClass::Assign_Mission", "Contact_With_Whom", "*mut MissionClass")
    text = wrap_arg(text, "MapClass::Pick_Up", "(self as *mut BuildingClass)", "*mut TechnoClass")
    text = wrap_arg(text, "MapClass::Place_Down", "(self as *mut BuildingClass)", "*mut TechnoClass")
    text = wrap_arg(text, "BaseClass::Get_Node", "(self as *mut BuildingClass)", "*mut TechnoClass")
    text = wrap_arg(text, "AnimClass::Attach_To", "(self as *mut BuildingClass)", "*mut TechnoClass")
    text = wrap_arg(text, "TargetClass::construct_2", "(self as *mut BuildingClass)", "*mut TechnoClass")
    text = wrap_arg(text, "AircraftClass::Nearby_Location", "(self as *mut BuildingClass)", "*mut TechnoClass")
    text = wrap_arg(text, "UnitClass::Nearby_Location", "(self as *mut BuildingClass)", "*mut TechnoClass")
    text = wrap_arg(text, "HouseClass::Where_To_Go", "unit", "*mut FootClass")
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
            out.append(text[i:k])
            out.append("CrtArg::Str((%s) as *const c_char)," % expr)
            i = j + 8
        return "".join(out)
    text = crtarg_wrap(text)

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
         / "cpp/extracted/building/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_building_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
