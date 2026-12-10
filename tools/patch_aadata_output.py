#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/AADATA.CPP (AircraftTypeClass).

Asserts shipped shape, then:
1. hoists base fields (Abstract->Object/Techno/Aircraft, Object->Techno/Aircraft,
   Techno->Aircraft) since cpp2rust drops base data and its ctor calls;
2. restores base-ctor assignments inside ObjectTypeClass::construct_2,
   TechnoTypeClass::construct_2 and AircraftTypeClass::construct_2 (shipped
   ABSTRACT.CPP:131-138 over OBJECT.CPP:2173-2204, TECHNO.CPP:6332-6400 and
   AADATA.CPP:233-285 bodies, flattened in cpp/extracted/aadata/aadata.h);
3. restores the heap Alloc in Init_Heap (cpp2rust replaced the shipped
   `new AircraftTypeClass(X)` copies with Box::leak, losing the Alloc that
   As_Reference's heap Ptr reads back);
4. renames AircraftTypes_6 -> AircraftTypes_7, the numbering the crate's
   lib.rs addresses;
5. fixes the base-pointer casts cpp2rust emitted (Graphic_Name / Name /
   Max_Passengers called on derived pointers), the CrtArg::Str conversion,
   HouseClass::Class to *const (the lib builds it from a shared reference),
   and Create_One_Of to the by-value AircraftClass the lib returns.
Usage: patch_aadata_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path

def fail(msg):
    print(f"patch_aadata: {msg}", file=sys.stderr); raise SystemExit(1)

def struct_fields(text, name):
    m = re.search(rf"pub struct {name} \{{", text)
    if not m: fail(f"struct {name} not found")
    brace = m.end()-1; depth=0
    for i in range(brace, len(text)):
        if text[i]=='{': depth+=1
        elif text[i]=='}':
            depth-=1
            if depth==0: return text[brace+1:i], m.end()
    fail(f"struct {name} unterminated")

def field_lines(body):
    out=[]
    for line in body.splitlines():
        mm=re.match(r"\s*(pub\s+)?(\w+)\s*:", line)
        if mm: out.append((mm.group(2), line.strip().rstrip(",")))
    return out

def insert_after_sig(text, impl_name, sig_frag, insertion):
    im = re.search(rf"impl {impl_name} \{{", text)
    if not im: fail(f"impl {impl_name} missing")
    sm = re.search(re.escape(sig_frag), text[im.end():])
    if not sm: fail(f"{sig_frag} in {impl_name} missing")
    start = im.end()+sm.start()
    brace = text.index("{", start)
    return text[:brace+1] + insertion + text[brace+1:]

def main():
    src, dst = sys.argv[1], sys.argv[2]
    text = Path(src).read_text()
    for needle in ["AircraftType_AIRCRAFT_COUNT: AircraftType = 7",
                   "pub struct AircraftTypeClass", "pub struct TechnoTypeClass",
                   "pub struct ObjectTypeClass", "pub struct AbstractTypeClass",
                   "AircraftTypes_6", "TransportHeli_14", "BadgerPlane_10"]:
        if needle not in text: fail(f"missing shipped marker: {needle}")
    # 4 (early). rename the heap global to the numbering lib.rs addresses
    text = text.replace("AircraftTypes_6", "AircraftTypes_7")
    # 1. hoist fields, base-first order
    hoists = {
        "ObjectTypeClass": ["AbstractTypeClass"],
        "TechnoTypeClass": ["AbstractTypeClass","ObjectTypeClass"],
        "AircraftTypeClass": ["AbstractTypeClass","ObjectTypeClass","TechnoTypeClass"],
    }
    bodies = {n: struct_fields(text,n)[0] for n in ["AbstractTypeClass","ObjectTypeClass","TechnoTypeClass","AircraftTypeClass"]}
    fl = {n: field_lines(b) for n,b in bodies.items()}
    for derived, bases in hoists.items():
        have = {n for n,_ in fl[derived]}
        additions=[]
        for base in bases:
            for fname, fline in fl[base]:
                if fname not in have:
                    additions.append(fline); have.add(fname)
        marker = f"pub struct {derived} {{"
        at = text.index(marker)+len(marker)
        text = text[:at] + "\n    " + ",\n    ".join(additions) + ",\n" + text[at:]
    # 2. base-ctor assignments
    def abstract_assign(rtti, id_, fullname, ini):
        return f"""
        (*this).RTTI = {rtti};
        (*this).ID = {id_};
        (*this).FullName = {fullname};
        (unsafe {{ let ___dest: *mut c_char = (*this).IniName.as_mut_ptr(); let ___n: usize = ::std::mem::size_of::<[c_char; 24]>(); cnc_strncpy(___dest, {ini}, ___n) }});
        ((*this).IniName[((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) = ('\\0' as c_char);
"""
    def object_assign(sentient, crushable, stealthy, selectable, legal, insig, immune, footprint):
        return f"""
        (*this).GraphicName = [(0 as c_char); 256];
        (*this).IsSentient = ({sentient} as u32);
        (*this).IsCrushable = ({crushable} as u32);
        (*this).IsStealthy = ({stealthy} as u32);
        (*this).IsSelectable = ({selectable} as u32);
        (*this).IsLegalTarget = ({legal} as u32);
        (*this).IsInsignificant = ({insig} as u32);
        (*this).IsImmune = ({immune} as u32);
        (*this).IsFootprint = ({footprint} as u32);
        (*this).Armor = ArmorType_ARMOR_NONE;
        (*this).MaxStrength = 0;
        (*this).ImageData = 0;
        (*this).DimensionData = 0;
        (*this).RadarIcon = 0;
"""
    # Object construct_2: AbstractTypeClass(rtti, id, fullname, name)
    text = insert_after_sig(text, "ObjectTypeClass", "mut is_sentient: bool",
                            abstract_assign("rtti", "id", "fullname", "name"))
    # Techno construct_2: ObjectTypeClass(rtti, id, true, is_stealthy,
    #   is_selectable, is_legal_target, is_insignificant, is_immune,
    #   is_footprint, name, ininame) over AbstractTypeClass(rtti, id, name, ininame)
    text = insert_after_sig(text, "TechnoTypeClass", "mut is_nominal: bool",
        abstract_assign("rtti", "id", "name", "ininame")
        + object_assign("true", "false", "is_stealthy", "is_selectable",
                        "is_legal_target", "is_insignificant", "is_immune", "is_footprint"))
    # Aircraft construct_2: TechnoTypeClass(RTTI_AIRCRAFTTYPE, int(airtype),
    #   name, ininame, REMAP_NORMAL, verticaloffset, primaryoffset,
    #   primarylateral, primaryoffset, primarylateral, false, is_stealthy,
    #   is_selectable, is_legal_target, is_insignificant, is_immune, false,
    #   false, true, true, rotation, SPEED_WINGED) with horizontaloffset=0.
    ac_techno = """
        (*this).Remap = RemapType_REMAP_NORMAL;
        (*this).IsDoubleOwned = (false as u32);
        (*this).IsInvisible = (false as u32);
        (*this).IsLeader = (false as u32);
        (*this).IsScanner = (false as u32);
        (*this).IsNominal = (false as u32);
        (*this).IsTheater = (false as u32);
        (*this).IsTurretEquipped = (false as u32);
        (*this).IsRepairable = (true as u32);
        (*this).IsCrew = (false as u32);
        (*this).IsRemappable = (true as u32);
        (*this).IsCloakable = (false as u32);
        (*this).IsSelfHealing = (false as u32);
        (*this).IsExploding = (false as u32);
        (*this).MZone = MZoneType_MZONE_NORMAL;
        (*this).ThreatRange = 0;
        (*this).MaxPassengers = 0;
        (*this).SightRange = 0;
        (*this).Cost = 0;
        (*this).Level = (-1_i32 as u32);
        (*this).Prerequisite = 0;
        (*this).Risk = 0;
        (*this).Reward = 0;
        (*this).MaxSpeed = MPHType_MPH_IMMOBILE;
        (*this).Speed = SpeedType_SPEED_WINGED;
        (*this).MaxAmmo = -1;
        (*this).Ownable = 0;
        (*this).CameoData = 0;
        (*this).Rotation = rotation;
        (*this).ROT = 0;
        (*this).PrimaryWeapon = 0;
        (*this).SecondaryWeapon = 0;
        (*this).HorizontalOffset = 0;
        (*this).VerticalOffset = verticaloffset;
        (*this).PrimaryOffset = primaryoffset;
        (*this).PrimaryLateral = primarylateral;
        (*this).SecondaryOffset = primaryoffset;
        (*this).SecondaryLateral = primarylateral;
        (*this).Points = 0;
"""
    text = insert_after_sig(text, "AircraftTypeClass", "mut is_fixedwing: bool",
        abstract_assign("RTTIType_RTTI_AIRCRAFTTYPE", "(airtype as i32)", "name", "ininame")
        + object_assign("true", "false", "is_stealthy", "is_selectable",
                        "is_legal_target", "is_insignificant", "is_immune", "false")
        + ac_techno)
    # 3. Init_Heap: shipped `new AircraftTypeClass(X)` = Alloc + copy
    for plane in ["TransportHeli_14", "BadgerPlane_10", "U2Plane_11", "MigPlane_12",
                  "YakPlane_13", "AttackHeli_15", "OrcaHeli_16"]:
        leak = f"""(Box::leak(Box::new(
            (*{plane}_get_mut()),
        )) as *mut AircraftTypeClass);"""
        alloc = f"""{{ let __p: *mut AircraftTypeClass = (unsafe {{ TFixedIHeapClass::Alloc(&raw mut (*AircraftTypes_7_get_mut())) }}); if !__p.is_null() {{ *__p = *{plane}_get_mut(); }} }}"""
        if leak not in text: fail(f"Init_Heap leak copy for {plane} missing")
        text = text.replace(leak, alloc)
    # 5. casts and conversions
    fixes = [
        ("AbstractTypeClass::Name(this)",
         "AbstractTypeClass::Name(this as *const AbstractTypeClass)"),
        ("ObjectTypeClass::Graphic_Name(&raw const (*uclass))",
         "ObjectTypeClass::Graphic_Name(uclass as *const ObjectTypeClass)"),
        ("TechnoTypeClass::Max_Passengers(this)",
         "TechnoTypeClass::Max_Passengers(this as *const TechnoTypeClass)"),
        ("pub Class: *mut HouseTypeClass,", "pub Class: *const HouseTypeClass,"),
    ]
    for old, new in fixes:
        if old not in text: fail(f"fix target missing: {old}")
        text = text.replace(old, new)
    crt_old = """Box::new([(unsafe {
                                ObjectTypeClass::Graphic_Name(uclass as *const ObjectTypeClass)
                            })
                            .into()]),"""
    crt_new = """Box::new([CrtArg::Str(unsafe {
                                ObjectTypeClass::Graphic_Name(uclass as *const ObjectTypeClass)
                            })]),"""
    if crt_old not in text: fail("One_Time CrtArg conversion missing")
    text = text.replace(crt_old, crt_new)
    create_old = """pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
            AircraftClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p
        });
    }"""
    create_new = """pub unsafe fn Create_One_Of(self: &Self, house: &HouseClass) -> AircraftClass {
        let __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
        AircraftClass::construct(__p, self.Type, (*house.Class).House);
        *__p
    }"""
    if create_old not in text: fail("Create_One_Of body missing")
    text = text.replace(create_old, create_new)
    # 6. pointer-valued fields the lib compares against 0 are usize tokens
    #    (the shipped void* / Rect* / WeaponTypeClass* storage, held as the
    #    MFCD token value); GraphicName[256] also breaks the derived Default.
    field_fixes = [
        ("pub ImageData: *const c_void,", "pub ImageData: usize,"),
        ("pub DimensionData: *mut Rect,", "pub DimensionData: usize,"),
        ("pub RadarIcon: *const c_void,", "pub RadarIcon: usize,"),
        ("pub CameoData: *const c_void,", "pub CameoData: usize,"),
        ("pub PrimaryWeapon: *const WeaponTypeClass,", "pub PrimaryWeapon: usize,"),
        ("pub SecondaryWeapon: *const WeaponTypeClass,", "pub SecondaryWeapon: usize,"),
        ("(&raw mut (*this).ImageData).write(std::ptr::null());", "(&raw mut (*this).ImageData).write(0_usize);"),
        ("(&raw mut (*this).DimensionData).write(std::ptr::null_mut());", "(&raw mut (*this).DimensionData).write(0_usize);"),
        ("(&raw mut (*this).RadarIcon).write(std::ptr::null());", "(&raw mut (*this).RadarIcon).write(0_usize);"),
        ("(&raw mut (*this).CameoData).write(std::ptr::null());", "(&raw mut (*this).CameoData).write(0_usize);"),
        ("(&raw mut (*this).PrimaryWeapon).write(std::ptr::null());", "(&raw mut (*this).PrimaryWeapon).write(0_usize);"),
        ("(&raw mut (*this).SecondaryWeapon).write(std::ptr::null());", "(&raw mut (*this).SecondaryWeapon).write(0_usize);"),
        ("(*this).DimensionData = std::ptr::null_mut();", "(*this).DimensionData = 0;"),
        ("return (*this).ImageData;", "return (*this).ImageData as *const c_void;"),
        ("MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });", "MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) as usize });"),
        ("if !(((*this).PrimaryWeapon).is_null()) {", "if (((*this).PrimaryWeapon) != 0) {"),
        ("if !((*(*this).PrimaryWeapon).IsCamera != 0) {", "if !((*(((*this).PrimaryWeapon) as *const WeaponTypeClass)).IsCamera != 0) {"),
        ("#[derive(Copy, Clone, Default)]\npub struct TechnoTypeClass {", "#[derive(Copy, Clone)]\npub struct TechnoTypeClass {"),
        ("#[derive(Copy, Clone, Default)]\npub struct AircraftTypeClass {", "#[derive(Copy, Clone)]\npub struct AircraftTypeClass {"),
    ]
    for old, new in field_fixes:
        if old not in text: fail(f"field fix target missing: {old}")
        text = text.replace(old, new)
    # As_Reference returns &mut so the lib's method-call syntax resolves;
    # &mut coerces to the *mut/*const the other lib call sites declare.
    asref_old = "pub unsafe fn As_Reference(mut aircraft: AircraftType) -> *mut AircraftTypeClass {"
    asref_new = "pub unsafe fn As_Reference(mut aircraft: AircraftType) -> &'static mut AircraftTypeClass {"
    if asref_old not in text: fail("As_Reference signature missing")
    text = text.replace(asref_old, asref_new)
    if text.count("{") != text.count("}"): fail("braces unbalanced")
    Path(dst).write_text(text)
    print(f"patch_aadata: {src} -> {dst} ok")

if __name__ == "__main__":
    main()
