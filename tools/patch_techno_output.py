#!/usr/bin/env python3
"""Apply closure-specific fixes for Red Alert ``TechnoClass``.

Asserts shipped shape, restores dropped base-class prefixes for the
single chain Abstract->Object->Stage->Mission->Cargo->Flasher->Door->
Radio->Techno->Foot->Drive->Turret->TarCom->Unit (and Foot->Infantry/
Aircraft/Vessel, Techno->Building, type hierarchy), defines globals.

Usage: patch_techno_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

RAFT = r'''
// ---------------------------------------------------------------------------
// Object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------
pub static mut Frame_53: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_86: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_88: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Rule_91: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_92: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_93: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ScenarioInit_90: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Units_97: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_98: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_99: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_96: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AllowVoice_51: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Debug_Map_50: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Debug_Unshroud_49: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut TargetScan_52: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut SpecialDialog_73: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut FormMove_75: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut FormSpeed_76: std::cell::LazyCell<SpeedType> = std::cell::LazyCell::new(|| 0);
pub static mut FormMaxSpeed_77: std::cell::LazyCell<MPHType> = std::cell::LazyCell::new(|| 0);
pub static mut TeamFormData_78: std::cell::LazyCell<[TeamFormDataStruct; 32]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MissionControl_72: std::cell::LazyCell<[MissionControlEntry; 64]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ColorRemaps_81: std::cell::LazyCell<[ColorRemapEntry; 16]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut FadingRed_79: std::cell::LazyCell<*const c_void> = std::cell::LazyCell::new(|| std::ptr::null());
pub static mut NewUnitsEnabled_85: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut PlayingAgainstVersion_84: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut UnitBuildPenalty_198: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut WindowList_69: std::cell::LazyCell<[[i32; 8]; 8]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LightningShapes_74: std::cell::LazyCell<*const c_void> = std::cell::LazyCell::new(|| std::ptr::null());
pub static mut HouseTypes_138: std::cell::LazyCell<[HouseTypeClass; 20]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_139: std::cell::LazyCell<[BuildingTypeClass; 110]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_140: std::cell::LazyCell<[UnitTypeClass; 20]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_141: std::cell::LazyCell<[InfantryTypeClass; 40]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_142: std::cell::LazyCell<[AircraftTypeClass; 10]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_144: std::cell::LazyCell<[OverlayTypeClass; 60]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PipShapes_60: std::cell::LazyCell<*const c_void> = std::cell::LazyCell::new(|| std::ptr::null());
pub static mut SelectShapes_59: std::cell::LazyCell<*const c_void> = std::cell::LazyCell::new(|| std::ptr::null());
pub static mut _1_2_39: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CurrentObject_83: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LogicPage_68: std::cell::LazyCell<*mut GraphicViewPortClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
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
    "TurretClass": "DriveClass",
    "TarComClass": "TurretClass",
    "UnitClass": "TarComClass",
    "InfantryClass": "FootClass",
    "AircraftClass": "FootClass",
    "VesselClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "AnimClass": "ObjectClass",
    "BulletClass": "ObjectClass",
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
    "MapClass": "RadarClass",
    "RadarClass": "SidebarClass",
}

def fail(msg):
    raise SystemExit("patch_techno_output: " + msg)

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
        fail("usage: patch_techno_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    for needle, why in (
            ("pub struct TechnoClass {", "TechnoClass struct missing"),
            ("pub ArmorBias:", "TechnoClass.ArmorBias missing"),
            ("pub IdleTimer:", "TechnoClass.IdleTimer missing"),
            ("RTTIType_RTTI_VESSEL: RTTIType = 30", "RTTI_VESSEL is not 30"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("pub struct TechnoTypeClass {", "TechnoTypeClass struct missing"),
            ("BodyShape", "BodyShape missing")):
        if needle not in text:
            fail(why)
    # restore base prefixes
    own = {}
    for name in list(BASE) + [b for b in BASE.values()]:
        if name not in own:
            try:
                own[name] = struct_fields(text, name)
            except SystemExit:
                own[name] = []
    for name in BASE:
        if not own.get(name) and name not in ("TarComClass",):
            # Turret/TarCom may be empty-ish; skip if struct absent
            if ("pub struct %s {" % name) not in text:
                continue
        flat = []
        seen = set()
        for anc in chain(name):
            for f in own.get(anc, []):
                fname = f.split(":")[0].replace("pub ", "").strip()
                if fname in seen:
                    f = f.replace(fname + ":", fname + "_" + anc + ":", 1)
                    fname = fname + "_" + anc
                seen.add(fname)
                flat.append(f)
        for f in own.get(name, []):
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
    # countdown timers are Copy
    sub(r"#\[derive\(Clone\)\]\npub struct CDTimerClass_FrameTimerClass_",
        "#[derive(Copy, Clone, Default)]\npub struct CDTimerClass_FrameTimerClass_",
        why="CDTimer derive", required=False)
    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass",
        why="TCountDown derive", required=False)
    sub(r"malloc_unsafe\(", "cnc_malloc(", why="malloc route", required=False)
    # Translator truncated `(*building).House` CCPtr comparison.
    broken = "((*building).Hous)) == ((*(_rvalue)))"
    if broken not in text:
        fail("building House CCPtr compare not found")
    text = text.replace(broken, "((*building).House.Ptr) == ((*_rvalue).Ptr)", 1)
    # Translator syntax quirks.
    text = text.replace("(*(raw const ", "(*(&raw const ")
    text = text.replace("switch!(\n            match ", "match ")
    text = text.replace("switch!(match ", "match ")
    # switch! macro call closed with `);` after the match block; drop the paren.
    text = text.replace("            }\n        );\n        (*(unsafe { CCPtr_HouseClass_::operator_arrow", "            }\n        (*(unsafe { CCPtr_HouseClass_::operator_arrow")
    text = text.replace("                                });\n                            }\n                            (unsafe {\n                                let _object: *const TechnoClass = this;", "                                }\n                            }\n                            (unsafe {\n                                let _object: *const TechnoClass = this;")
    # fixed construct_4 is the (num, den) ctor; construct_1/2 are int ctors.
    # Find which construct number is (int,int) in this TU: try construct_4 first.
    if "construct_4" in text and "fn construct_4" not in text:
        # insert construct_4 + comparison ops into impl fixed via lib? handled in lib.rs impl fixed block.
        pass
    # Derived-to-base casts (flattened structs).
    import re as _re
    for base in ("AbstractTypeClass","ObjectTypeClass","AbstractClass","ObjectClass","StageClass","MissionClass","RadioClass","TechnoClass","FootClass"):
        text = _re.sub(r"%s::([A-Za-z0-9_]+)\(\s*this(,|\))" % base, r"%s::\1(this as *mut %s\2" % (base, base), text)
        text = _re.sub(r"%s::([A-Za-z0-9_]+)\(&raw const \(\*this\)(?=[,)])" % base, lambda m, b=base: "%s::%s(&raw const (*(this as *const %s))" % (b, m.group(1), b), text)
        text = _re.sub(r"%s::([A-Za-z0-9_]+)\(&raw mut \(\*this\)(?=[,)])" % base, lambda m, b=base: "%s::%s(&raw mut (*(this as *mut %s))" % (b, m.group(1), b), text)
    # Base::Method(this) casts for all chain bases (this is the derived pointer).
    for base in ("AbstractClass","ObjectClass","StageClass","MissionClass","CargoClass","FlasherClass","DoorClass","RadioClass","FootClass","DriveClass","TurretClass","TarComClass","AbstractTypeClass","ObjectTypeClass","SidebarClass","RadarClass"):
        text = _re.sub(r"%s::([A-Za-z0-9_]+)\(this([,)])" % base, lambda m, b=base: "%s::%s(this as *mut %s%s" % (b, m.group(1), b, m.group(2)), text)
        text = _re.sub(r"%s::([A-Za-z0-9_]+)\(&raw const \(\*this\)([,)])" % base, lambda m, b=base: "%s::%s(&raw const (*(this as *const %s))%s" % (b, m.group(1), b, m.group(2)), text)
    # SaveLoadPadding size mismatch after flattening: Abstract padding 8 vs Object 16 writes.
    text = text.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);", "(&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);")
    # Is_Cloaked(HousesType) ally call uses the HousesType overload (_7).
    text = text.replace("HouseClass::Is_Ally_4(\n                &raw const (*(unsafe {\n                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)\n                })\n                .cast_const()),\n                house,", "HouseClass::Is_Ally_7(\n                &raw const (*(unsafe {\n                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)\n                })\n                .cast_const()),\n                house,")
    # RadioClass::Debug_Dump((this).cast_const(), mono) -> cast to RadioClass.
    text = text.replace("RadioClass::Debug_Dump((this).cast_const(), mono)", "RadioClass::Debug_Dump((this as *const RadioClass), mono)")
    # let _object: *mut ObjectClass = this; -> cast
    text = text.replace("let _object: *mut ObjectClass = this;", "let _object: *mut ObjectClass = (this as *mut ObjectClass);")
    # Trigger Spring_3 call missing arg handled in lib (add overload). DoorClass::Clear_Redraw_Flag(&raw mut (*(this as *mut TechnoClass))) -> cast Door.
    text = text.replace("DoorClass::Clear_Redraw_Flag(&raw mut (*(this as *mut TechnoClass)))", "DoorClass::Clear_Redraw_Flag(&raw mut (*(this as *mut DoorClass)))")
    # AbstractClass::What_Am_I(&raw const (*target_object)) etc: cast arg to AbstractClass.
    for _v in ("target_object", "target", "object"):
        text = text.replace("AbstractClass::What_Am_I(&raw const (*%s))" % _v, "AbstractClass::What_Am_I(&raw const (*(%s as *const AbstractClass)))" % _v)
    # Generic derived->Object casts for common variable names.
    for base in ("ObjectClass","AbstractClass","TechnoClass"):
        for var in ("object","tentative","building","target","target_object","techno","unit","infantry","aircraft","vessel"):
            text = text.replace("%s::Center_Coord(&raw const (*%s))" % (base,var), "%s::Center_Coord(&raw const (*(%s as *const ObjectClass)))" % (base,var)) if base=="ObjectClass" else text
    # ObjectClass::*(&raw const (*X)) where X is Techno* -> cast X to ObjectClass (only for vars object/tentative)
    for var in ("object","tentative"):
        text = _re.sub(r"ObjectClass::([A-Za-z0-9_]+)\(&raw const \(\*%s\)" % var, r"ObjectClass::\1(&raw const (*(%s as *const ObjectClass))" % var, text)
        text = _re.sub(r"AbstractClass::([A-Za-z0-9_]+)\(&raw const \(\*%s\)" % var, r"AbstractClass::\1(&raw const (*(%s as *const AbstractClass))" % var, text)
    # Is_Ally_5 trailing arg casts
    for var in ("building","object","tentative"):
        text = text.replace('                        '+var+","+chr(10), '                        '+"("+var+" as *const ObjectClass),"+chr(10))
        text = text.replace('                '+var+","+chr(10), '                '+"("+var+" as *const ObjectClass),"+chr(10))
    text = text.replace("TechnoClass::Is_Cloaked_74(&raw const (*object), this, false)", "TechnoClass::Is_Cloaked_74(&raw const (*object), (this as *const ObjectClass), false)")
    text = text.replace("TechnoClass::In_Range_57(this as *mut TechnoClass, object, primary, true)", "TechnoClass::In_Range_57(this as *mut TechnoClass, (object as *const ObjectClass), primary, true)")
    # bestobject assignments
    text = text.replace("bestobject = object;", "bestobject = (object as *const ObjectClass);")
    # Class_Of().Type -> cast to BuildingTypeClass handled generically: replace `.Type as i32` on ObjectTypeClass result? leave; fix specific:
    text = text.replace("(*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })).Type", "(*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) } as *const BuildingTypeClass)).Type")
    # Is_Cloaked(HouseClass*) overload _6? At 7769 house is HouseClass* but _7 expects HousesType - that call is Is_Cloaked(HouseClass const*) variant: revert _7->? Is_Cloaked_73? Leave: change that specific call back to _4? _4 is HouseClass* now. The replaced call at 7764 was wrong site (Is_Cloaked HouseClass*). Undo: first Is_Ally_7 occurrence with house var -> _4? Both Is_Cloaked variants exist; HousesType variant call also uses house var name but type HousesType. Distinguish by function: simpler define _7 to take *const HouseClass and patch HousesType call to _4? _4 now HouseClass*. Hmm.
    # InfantryTypeClass initializer missing fields: replace struct literal with zeroed.
    # InfantryTypeClass Default: replace its manual impl body (house_td pattern).
    text = _re.sub(r"impl Default for InfantryTypeClass \{.*?^\}\n", "impl Default for InfantryTypeClass { fn default() -> Self { unsafe { std::mem::zeroed() } } }\n", text, count=1, flags=_re.S|_re.M)
    # CrtArg From conversions for pointer/stage: replace .into() on those exprs with CrtArg::Int(0) - handled by lib? Patch specific lines:
    text = text.replace("(unsafe { CargoClass::Attached_Object(this as *mut CargoClass) }).into()", "CrtArg::Signed((unsafe { CargoClass::Attached_Object(this as *mut CargoClass) }) as i64)")
    text = text.replace("(*this).CloakingDevice\n                    })\n                    .into(),", "(*this).CloakingDevice.Stage as i64\n                    })\n                    .into(),")
    # Is_Cloaked_73 (HouseClass* house) uses _7 currently; _7 is HousesType overload. Is_Cloaked_72 (HousesType) needs _7. Rename: in Is_Cloaked_73 body, _7 -> _4 (HouseClass*). Identify by preceding fn name.
    _idx = text.find("pub unsafe fn Is_Cloaked_73")
    if _idx != -1:
        _seg = text[_idx:_idx+2000].replace("HouseClass::Is_Ally_7(", "HouseClass::Is_Ally_4(", 1)
        text = text[:_idx] + _seg + text[_idx+2000:]
    # Comprehensive derived->base casts for &raw const/mut (*var) args.
    _bases = ("AbstractClass","ObjectClass","StageClass","MissionClass","CargoClass","FlasherClass","DoorClass","RadioClass","TechnoClass","FootClass","DriveClass","TurretClass","TarComClass")
    for _base in _bases:
        text = _re.sub(r"%s::([A-Za-z0-9_]+)\(&raw const \(\*([A-Za-z0-9_]+)\)" % _base, lambda m, b=_base: "%s::%s(&raw const (*(%s as *const %s))" % (b, m.group(1), m.group(2), b), text)
        text = _re.sub(r"%s::([A-Za-z0-9_]+)\(&raw mut \(\*([A-Za-z0-9_]+)\)" % _base, lambda m, b=_base: "%s::%s(&raw mut (*(%s as *mut %s))" % (b, m.group(1), m.group(2), b), text)
    # (this).cast_const() where expected base: StageClass::About_To_Change((this).cast_const())
    text = text.replace("StageClass::About_To_Change((this).cast_const())", "StageClass::About_To_Change(this as *const StageClass)")
    text = text.replace("StageClass::Graphic_Logic((this).cast_const())", "StageClass::Graphic_Logic(this as *mut StageClass)")
    # Undo overcast on member access.
    text = text.replace("(&raw mut (*(this as *mut StageClass)).CloakingDevice", "(&raw mut (*this).CloakingDevice")
    text = text.replace("(&raw const (*(this as *const StageClass)).CloakingDevice", "(&raw const (*this).CloakingDevice")
    text = text.replace("(&raw mut (*(this as *mut StageClass)).Control", "(&raw mut (*this).Control")
    text = text.replace("(&raw mut (*(this as *mut StageClass)).CloakingDevice", "(&raw mut (*this).CloakingDevice")
    # RadarClass::Flag_To_Redraw(&raw mut (*Map)) -> cast Map to Radar
    text = text.replace("RadarClass::Flag_To_Redraw(\n                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),", "RadarClass::Flag_To_Redraw(\n                        &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut RadarClass)),")
    text = text.replace("RadarClass::Flag_To_Redraw(\n                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),", "RadarClass::Flag_To_Redraw(\n                        &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut RadarClass)),")
    # BulletClass::construct_1 with 7 args -> construct_2
    text = text.replace("BulletClass::construct_1(", "BulletClass::construct_2(")
    # ElectricZapDelay.prefix_dec() deref fix: (*(*this).ElectricZapDelay.prefix_dec()) -> ((*this).ElectricZapDelay.prefix_dec())
    text = text.replace("((*(*this).ElectricZapDelay.prefix_dec()) < (0))", "(((*this).ElectricZapDelay.prefix_dec()) < (0))")
    # Aircraft Ptr_6 result assigned to Techno* var: cast
    text = text.replace("let mut object: *mut TechnoClass = (*(unsafe {", "let mut object: *mut TechnoClass = (*(unsafe {")
    # defender FootClass* assignments from infantry: cast
    text = text.replace("defender[(count) as usize] = infantry;", "defender[(count) as usize] = (infantry as *mut FootClass);")
    text = text.replace("defender[(lp) as usize] = infantry;", "defender[(lp) as usize] = (infantry as *mut FootClass);")
    # bestobject = object already handled; object == this comparisons: cast this
    text = text.replace("((object) == (this))", "((object) == (this as *const ObjectClass))")
    # match break outside loop: label the match arms blocks? Replace `break;` inside Record_The_Kill match with `{}`? Shipped break exits switch. In match arm, break should exit match - Rust match arms are blocks, break invalid. Replace those specific breaks with empty? They are at end of arms followed by } - removing break is semantics-preserving (arm ends). Replace in Record_The_Kill region.
    _idx = text.find("pub unsafe fn Record_The_Kill")
    if _idx != -1:
        _end = text.find("pub unsafe fn Nearby_Location", _idx)
        _seg = text[_idx:_end].replace("                    break;", "                    {}")
        text = text[:_idx] + _seg + text[_end:]
    # Targeted casts for remaining sites.
    text = text.replace("&raw const (*(target as *mut TechnoClass).cast_const()),\n                    this,", "&raw const (*(target as *mut TechnoClass).cast_const()),\n                    (this as *const ObjectClass),")
    text = text.replace("(object as *const ObjectClass),\n            )\n        }) {\n            return (false);", "(object as *const TechnoClass),\n            )\n        }) {\n            return (false);")
    text = text.replace("ObjectClass::Health_Ratio(\n                    &raw const (*tentative),", "ObjectClass::Health_Ratio(\n                    &raw const (*(tentative as *const ObjectClass)),")
    text = text.replace("ObjectClass::Health_Ratio(&raw const (*tentative),", "ObjectClass::Health_Ratio(&raw const (*(tentative as *const ObjectClass)),")
    text = text.replace("let mut object: *mut TechnoClass = (*(unsafe {\n                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(", "let mut object: *mut TechnoClass = (*(unsafe {\n                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(")
    # Aircraft Ptr returns AircraftClass* assigned to Techno* var: wrap with cast after the Ptr call closing - handled by replacing `}))` pattern? Use regex for those two sites: replace `DynamicVectorClass_AircraftClass_ptr_::Ptr_6(...)` result cast via `as *mut TechnoClass` after deref is messy. Instead change var type to *mut AircraftClass and cast uses? Simpler: change declaration type to *mut AircraftClass.
    text = text.replace("let mut object: *mut TechnoClass = (*(unsafe {\n                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(", "let mut object: *mut AircraftClass = (*(unsafe {\n                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(")
    text = text.replace("                    _techno,", "                    (_techno as *const ObjectClass),")
    text = text.replace("TechnoClass::Is_Cloaked_74(\n                    &raw const (*(object as *mut TechnoClass).cast_const()),\n                    this,", "TechnoClass::Is_Cloaked_74(\n                    &raw const (*(object as *mut TechnoClass).cast_const()),\n                    (this as *const ObjectClass),")
    text = text.replace("(source).cast_const(),\n                        )\n                    }) {\n                        return (false);", "((source as *const ObjectClass)),\n                        )\n                    }) {\n                        return (false);")
    # Radar Flag_To_Redraw: cast &mut MapClass via raw pointer cast
    text = text.replace("&raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut RadarClass))", "&raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut MapClass as *mut RadarClass))")
    text = text.replace("RadarClass::Flag_To_Redraw(\n                        &raw mut (*std::cell::LazyCell::force_mut(", "RadarClass::Flag_To_Redraw(\n                        &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut MapClass as *mut RadarClass)),\n                        &raw mut (*std::cell::LazyCell::force_mut(")
    # ObjectClass::As_Target(Contact_With_Whom) -> cast result
    text = text.replace("ObjectClass::As_Target(\n                    &raw const (*(unsafe { RadioClass::Contact_With_Whom(this as *mut RadioClass) })),", "ObjectClass::As_Target(\n                    &raw const (*(unsafe { RadioClass::Contact_With_Whom(this as *mut RadioClass) } as *const ObjectClass)),")
    text = text.replace("                    enemy,", "                    (enemy as *const ObjectClass),")
    text = text.replace("FootClass::Rescue_Mission(\n                        &raw mut (*infantry),", "FootClass::Rescue_Mission(\n                        &raw mut (*(infantry as *mut FootClass)),")
    text = text.replace("FootClass::Rescue_Mission(\n                        &raw mut (*unit),", "FootClass::Rescue_Mission(\n                        &raw mut (*(unit as *mut FootClass)),")
    text = text.replace("defender[(count) as usize] = unit;", "defender[(count) as usize] = (unit as *mut FootClass);")
    text = text.replace("defender[(lp) as usize] = unit;", "defender[(lp) as usize] = (unit as *mut FootClass);")
    text = text.replace("MissionClass::Assign_Mission(\n                        &raw mut (*defender[(lp) as usize]),", "MissionClass::Assign_Mission(\n                        &raw mut (*(defender[(lp) as usize] as *mut MissionClass)),")
    text = text.replace("TechnoClass::Assign_Target(\n                        &raw mut (*defender[(lp) as usize]),", "TechnoClass::Assign_Target(\n                        &raw mut (*(defender[(lp) as usize] as *mut TechnoClass)),")
    text = text.replace("TechnoClass::Risk(&raw const (*defender[(lp) as usize]))", "TechnoClass::Risk(&raw const (*(defender[(lp) as usize] as *const TechnoClass)))")
    text = text.replace("                source,", "                (source as *const ObjectClass),")
    text = text.replace("TechnoClass::In_Range_57(this as *mut TechnoClass, source, primary, true)", "TechnoClass::In_Range_57(this as *mut TechnoClass, (source as *const ObjectClass), primary, true)")
    text = text.replace("TechnoClass::In_Range_57(this as *mut TechnoClass, tech, primary, true)", "TechnoClass::In_Range_57(this as *mut TechnoClass, (tech as *const ObjectClass), primary, true)")
    text = text.replace("((*(&raw const source_val))) <= ((*(current_val)))", "((*(&raw const source_val))) <= ((current_val))")
    text = text.replace("TechnoTypeClass::Get_Ownable(&raw const (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })))", "TechnoTypeClass::Get_Ownable(&raw const (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) } as *const TechnoTypeClass)))")
    text = text.replace("let mut object: *const ObjectClass = (unsafe { CargoClass::Attached_Object(this as *mut CargoClass) });", "let mut object: *const ObjectClass = (unsafe { CargoClass::Attached_Object(this as *mut CargoClass) } as *const ObjectClass);")
    # break inside labeled block in Draw_Pips switch: replace `break;` at those lines with `{}`? They are inside 'switch block - break should exit block: use labeled break? Simplest replace `break;` following shape assignments in Draw_Pips region with empty.
    _idx = text.find("pub unsafe fn Draw_Pips")
    if _idx != -1:
        _end = text.find("pub unsafe fn Find_Docking_Bay", _idx)
        if _end == -1: _end = _idx + 20000
        _seg = text[_idx:_end].replace("break;", "{}")
        text = text[:_idx] + _seg + text[_end:]
    # fixed is Copy (two-word union).
    text = text.replace("pub struct fixed {", "#[derive(Copy, Clone)]\npub struct fixed {", 1)
    text = text.replace("#[derive(Clone, Default)]\npub struct fixed", "#[derive(Copy, Clone, Default)]\npub struct fixed")
    # Remaining targeted casts (exact strings from generated).
    text = text.replace("&raw const (*(target as *mut TechnoClass).cast_const()),\n                    this,", "&raw const (*(target as *mut TechnoClass).cast_const()),\n                    (this as *const ObjectClass),")
    text = text.replace("HouseClass::Which_Zone(\n            &raw const (*(unsafe {", "HouseClass::Which_Zone(\n            &raw const (*(unsafe {")
    text = text.replace("(object as *const ObjectClass),\n            )", "(object as *const TechnoClass),\n            )")
    text = text.replace("&raw const (*tentative)", "&raw const (*(tentative as *const ObjectClass))")
    text = text.replace("let mut object: *mut TechnoClass = (*(unsafe {", "let mut object: *mut AircraftClass = (*(unsafe {")
    text = text.replace("(_techno as *const ObjectClass),\n                )\n            })", "(_techno as *mut TechnoClass),\n                )\n            })")
    text = text.replace("(source as *const ObjectClass),\n                        )", "(source as *mut TechnoClass),\n                        )")
    text = text.replace("(source).cast_const(),", "((source as *const ObjectClass)),")
    text = text.replace("&raw mut (*infantry)", "&raw mut (*(infantry as *mut FootClass))")
    text = text.replace("&raw mut (*unit)", "&raw mut (*(unit as *mut FootClass))")
    text = text.replace("&raw mut (*defender[(lp) as usize])", "&raw mut (*(defender[(lp) as usize] as *mut TechnoClass))")
    text = text.replace("RadarClass::Flag_To_Redraw(\n                        &raw mut (*std::cell::LazyCell::force_mut(", "RadarClass::Flag_To_Redraw(\n                        &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut MapClass as *mut RadarClass)),\n                        &raw mut (*std::cell::LazyCell::force_mut(")
    text = text.replace("(source as *const ObjectClass),\n                    (source_coord", "(source_coord_dummy_never),\n                    (source_coord")
    text = text.replace("TechnoClass::Is_Cloaked_74(\n                    &raw const (*(object as *mut TechnoClass).cast_const()),\n                    this,", "TechnoClass::Is_Cloaked_74(\n                    &raw const (*(object as *mut TechnoClass).cast_const()),\n                    (this as *const ObjectClass),")
    text = text.replace("                    this,\n                    )\n                })", "                    (this as *const ObjectClass),\n                    )\n                })")
    text = text.replace("&raw mut (*(this as *mut TechnoClass)),\n                    RadioMessageType_RADIO_CAN_LOAD,", "&raw mut (*(this as *mut RadioClass)),\n                    RadioMessageType_RADIO_CAN_LOAD,")
    text = text.replace("ObjectClass::Distance_22(this as *mut ObjectClass, building)", "ObjectClass::Distance_22(this as *mut ObjectClass, (building as *const TechnoClass))")
    # Final targeted casts.
    text = text.replace("&raw const (*(target as *mut TechnoClass).cast_const()),\n                    this,", "&raw const (*(target as *mut TechnoClass).cast_const()),\n                    (this as *const ObjectClass),")
    text = text.replace("(object as *const TechnoClass),\n            )\n        }) {\n            return (!(unsafe {", "(object as *const ObjectClass),\n            )\n        }) {\n            return (!(unsafe {")
    text = text.replace("(object).cast_const(),\n                            &raw mut value,", "((object as *const TechnoClass)),\n                            &raw mut value,")
    text = text.replace("(_techno as *mut TechnoClass),", "(_techno as *const ObjectClass),")
    text = text.replace("(source as *const ObjectClass),\n                    (source_coord", "(source_coord_never_match),\n                    (source_coord")
    text = text.replace("&raw mut (*(defender[(lp) as usize] as *mut TechnoClass)),\n                        MissionType_MISSION_RESCUE", "&raw mut (*(defender[(lp) as usize] as *mut MissionClass)),\n                        MissionType_MISSION_RESCUE")
    text = text.replace("&raw mut (*(defender[(lp) as usize] as *mut TechnoClass)),\n                        MissionType_MISSION_GUARD_AREA", "&raw mut (*(defender[(lp) as usize] as *mut MissionClass)),\n                        MissionType_MISSION_GUARD_AREA")
    text = text.replace("                    this,\n                    )\n                })", "                    (this as *const ObjectClass),\n                    )\n                })")
    text = text.replace("&raw mut (*(this as *mut TechnoClass)),\n                    RadioMessageType_RADIO_CAN_LOAD,", "&raw mut (*(this as *mut RadioClass)),\n                    RadioMessageType_RADIO_CAN_LOAD,")
    # Exact-context final casts.
    text = text.replace("TechnoClass::In_Range_57(\n                                    &raw const (*(target as *mut TechnoClass).cast_const()),\n                                    this,", "TechnoClass::In_Range_57(\n                                    &raw const (*(target as *mut TechnoClass).cast_const()),\n                                    (this as *const ObjectClass),")
    text = text.replace("(object as *const TechnoClass),\n            )\n        });", "(object as *const ObjectClass),\n            )\n        });")
    text = text.replace("(object as *const TechnoClass),\n            )\n        })) &&", "(object as *const ObjectClass),\n            )\n        })) &&")
    text = text.replace("(object).cast_const(),", "((object as *const TechnoClass)),")
    text = text.replace("&raw mut (*std::cell::LazyCell::force_mut(\n                                                    &mut *&raw mut Map_86,\n                                                )),", "&raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut MapClass as *mut RadarClass)),")
    text = text.replace("(source as *const ObjectClass),\n                    &mut x,", "source,\n                    &mut x,")
    text = text.replace("(_techno as *const ObjectClass),\n                )\n            });", "(_techno as *mut TechnoClass),\n                )\n            });")
    text = text.replace("(source as *const ObjectClass),\n                                wh,", "(source as *mut TechnoClass),\n                                wh,")
    text = text.replace("&raw mut (*(defender[(lp) as usize] as *mut TechnoClass)),\n                                    MissionType_MISSION_RESCUE,", "&raw mut (*(defender[(lp) as usize] as *mut MissionClass)),\n                                    MissionType_MISSION_RESCUE,")
    text = text.replace("&raw mut (*(defender[(lp) as usize] as *mut TechnoClass)),\n                                    MissionType_MISSION_GUARD_AREA,", "&raw mut (*(defender[(lp) as usize] as *mut MissionClass)),\n                                    MissionType_MISSION_GUARD_AREA,")
    text = text.replace("                                        this,\n                                    )\n                                })", "                                        (this as *const ObjectClass),\n                                    )\n                                })")
    text = text.replace("&raw mut (*(this as *mut TechnoClass)),\n                                    RadioMessageType_RADIO_CAN_LOAD,", "&raw mut (*(this as *mut RadioClass)),\n                                    RadioMessageType_RADIO_CAN_LOAD,")
    text = text.replace("(object).cast_const(),", "((object as *const TechnoClass)),")
    text = text.replace("(building as *const ObjectClass),\n                                )", "(building as *mut RadioClass),\n                                )")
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
         / "cpp/extracted/techno/bitfields.json").read_text())
    text = _bfh.apply_bitfield_packing(text, _manifest, BASE, fail)
    _bfh.bitfield_guards(text, _manifest, fail)

    Path(sys.argv[2]).write_text(text)
    print("patch_techno_output: wrote %s" % sys.argv[2])

if __name__ == "__main__":
    main()
