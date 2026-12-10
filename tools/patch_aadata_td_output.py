#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/AADATA.CPP (AircraftTypeClass).

Asserts shipped shape, then:
1. hoists base fields (Abstract->Object/Techno/Aircraft, Object->Techno/Aircraft,
   Techno->Aircraft) since cpp2rust drops base data and its ctor calls;
2. restores base-ctor assignments inside TechnoTypeClass::construct_2 and
   AircraftTypeClass::construct_2 (shipped TECHNO.CPP:149 / OBJECT.CPP:113 /
   ABSTRACT.CPP:96 bodies);
3. defines the extern globals the translation reaches (Weapons, Buildings,
   LastTheater, Theaters) and the two recorder functions;
4. adds HouseClass::Can_Build, fixes Create_One_Of cast and Max_Pips base call.
Usage: patch_aadata_td_output.py IN.rs OUT.rs
"""
import re, sys
from pathlib import Path

def fail(msg):
    print(f"patch_aadata_td: {msg}", file=sys.stderr); raise SystemExit(1)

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

def main():
    src, dst = sys.argv[1], sys.argv[2]
    text = Path(src).read_text()
    for needle in ["AircraftType_AIRCRAFT_COUNT: AircraftType = 5",
                   "pub struct AircraftTypeClass", "pub struct TechnoTypeClass",
                   "Weapons_11", "Buildings_10", "LastTheater_8", "Theaters_7"]:
        if needle not in text: fail(f"missing shipped marker: {needle}")
    # 1. hoist fields, base-first order
    hoists = {
        "ObjectTypeClass": ["AbstractTypeClass"],
        "TechnoTypeClass": ["AbstractTypeClass","ObjectTypeClass"],
        "AircraftTypeClass": ["AbstractTypeClass","ObjectTypeClass","TechnoTypeClass"],
    }
    # process derived in reverse so offsets/insertions do not disturb earlier searches badly:
    # collect field lines first from pristine text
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
    # 2a. Techno construct_2: insert Abstract+Object assignments at body start.
    # Locate impl TechnoTypeClass block then its construct_2 (the 3rd? construct_1 is NoInit, construct_2 full)
    def insert_after_sig(text, impl_name, sig_frag, insertion):
        im = re.search(rf"impl {impl_name} \{{", text)
        if not im: fail(f"impl {impl_name} missing")
        sm = re.search(re.escape(sig_frag), text[im.end():])
        if not sm: fail(f"{sig_frag} in {impl_name} missing")
        start = im.end()+sm.start()
        # find opening brace of function body: first '{' at depth after signature closing ') {'
        brace = text.index("{", start)
        return text[:brace+1] + insertion + text[brace+1:]
    abstract_assign = """
        (*this).Name = name;
        (unsafe { let ___dest: *mut c_char = (*this).IniName.as_mut_ptr(); let ___n: usize = ::std::mem::size_of::<[c_char; 9]>(); cnc_strncpy(___dest, __INI__, ___n) });
        ((*this).IniName[((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) = ('\\0' as c_char);
"""
    object_assign_tmpl = """
        (*this).IsSentient = ({sentient} as u32);
        (*this).IsFlammable = ({flammable} as u32);
        (*this).IsCrushable = ({crushable} as u32);
        (*this).IsStealthy = ({stealthy} as u32);
        (*this).IsSelectable = ({selectable} as u32);
        (*this).IsLegalTarget = ({legal} as u32);
        (*this).IsInsignificant = ({insig} as u32);
        (*this).IsImmune = ({immune} as u32);
        (*this).Armor = {armor};
        (*this).MaxStrength = {strength};
        (*this).ImageData = std::ptr::null();
"""
    techno_obj = object_assign_tmpl.format(sentient="true", flammable="is_flammable", crushable="is_crushable",
        stealthy="is_stealthy", selectable="is_selectable", legal="is_legal_target", insig="is_insignificant",
        immune="is_immune", armor="armor", strength="strength")
    # Techno construct_2 signature contains "mut is_flammable: bool" unique-ish within impl
    text = insert_after_sig(text, "TechnoTypeClass", "mut is_flammable: bool", abstract_assign.replace("__INI__", "ininame") + techno_obj)
    # 2b. Aircraft construct_2: full Techno+Object+Abstract assignments with TD mapping.
    # AircraftTypeClass ctor calls TechnoTypeClass(name, ininame, level, pre, is_leader,
    #   false, false, is_transporter, false, is_crushable, is_stealthy, is_selectable,
    #   is_legal_target, is_insignificant, is_immune, is_theater, is_twoshooter, false,
    #   is_repairable, is_buildable, is_crew, ammo, strength, maxspeed, sightrange, cost,
    #   scenario, risk, reward, ownable, primary, secondary, armor)
    # Techno then calls ObjectTypeClass(true, is_flammable=false, ...)
    ac_obj = object_assign_tmpl.format(sentient="true", flammable="false", crushable="is_crushable",
        stealthy="is_stealthy", selectable="is_selectable", legal="is_legal_target", insig="is_insignificant",
        immune="is_immune", armor="armor", strength="strength")
    ac_techno = """
        (*this).Level = level;
        (*this).Pre = pre;
        (*this).MaxAmmo = ammo;
        (*this).MaxSpeed = maxspeed;
        (*this).CameoData = std::ptr::null();
        (*this).Primary = primary;
        (*this).Secondary = secondary;
        (*this).Cost = cost;
        (*this).IsLeader = (is_leader as u32);
        (*this).IsScanner = (false as u32);
        (*this).IsTransporter = (is_transporter as u32);
        (*this).IsTwoShooter = (is_twoshooter as u32);
        (*this).IsBuildable = (is_buildable as u32);
        (*this).IsCrew = (is_crew as u32);
        (*this).IsTheater = (is_theater as u32);
        (*this).IsRepairable = (is_repairable as u32);
        (*this).IsTurretEquipped = (false as u32);
        (*this).IsNominal = (false as u32);
        (*this).Ownable = (ownable as u16);
        (*this).Reward = reward;
        (*this).Scenario = (scenario as u8);
        (*this).SightRange = sightrange;
        (*this).Risk = 0;
        if ((primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            (*this).Risk = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))[(primary) as usize].Attack as i32)
                * (((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))[(primary) as usize].Range) >> (4)))
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_11))[(primary) as usize].ROF as i32));
        }
"""
    text = insert_after_sig(text, "AircraftTypeClass", "mut is_twoshooter: bool", abstract_assign.replace("__INI__", "ininame") + ac_obj + ac_techno)
    # 3. globals + recorders + Can_Build (append before end)
    globals_rs = '''
// ---- extern globals reached by the shipped bodies (CONST.CPP / EXTERNS.H) ----
pub static mut Weapons_11: std::cell::LazyCell<[WeaponTypeClass; 25]> = std::cell::LazyCell::new(|| [
    WeaponTypeClass { Fires: 0, Attack: 125, ROF: 40, Range: 0x0580, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 25, ROF: 50, Range: 0x0400, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 1, ROF: 7, Range: 0x01C0, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 15, ROF: 20, Range: 0x0200, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 30, ROF: 60, Range: 0x0400, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 35, ROF: 50, Range: 0x0200, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 50, ROF: 50, Range: 0x0200, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 80, ROF: 70, Range: 0x0200, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 50, ROF: 60, Range: 0x0340, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 25, ROF: 60, Range: 0x0400, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 30, ROF: 50, Range: 0x04C0, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 40, ROF: 80, Range: 0x04C0, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 40, ROF: 60, Range: 0x0600, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 75, ROF: 80, Range: 0x0500, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 75, ROF: 80, Range: 0x0600, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 150, ROF: 65, Range: 0x0600, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 15, ROF: 30, Range: 0x0400, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 60, ROF: 35, Range: 0x0780, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 60, ROF: 40, Range: 0x0680, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 100, ROF: 20, Range: 0x0480, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 200, ROF: 90, Range: 0x0780, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 50, ROF: 50, Range: 0x0780, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 100, ROF: 200, Range: 0x0A00, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 100, ROF: 30, Range: 0x0180, Sound: 0, Anim: 0 },
    WeaponTypeClass { Fires: 0, Attack: 155, ROF: 30, Range: 0x0180, Sound: 0, Anim: 0 },
]);
pub static mut Buildings_10: std::cell::LazyCell<BuildingHeap> = std::cell::LazyCell::new(|| BuildingHeap::default());
pub static mut LastTheater_8: std::cell::LazyCell<TheaterType> = std::cell::LazyCell::new(|| TheaterType_THEATER_TEMPERATE);
pub static mut Theaters_7: std::cell::LazyCell<[TheaterDataType; 4]> = std::cell::LazyCell::new(|| [
    TheaterDataType { Name: [b'D' as c_char, b'E' as c_char, b'S' as c_char, b'E' as c_char, b'R' as c_char, b'T' as c_char, 0,0,0,0,0,0,0,0,0,0], Root: [b'D' as c_char, b'E' as c_char, b'S' as c_char, b'E' as c_char, b'R' as c_char, b'T' as c_char, 0,0,0,0], Suffix: [b'D' as c_char, b'E' as c_char, b'S' as c_char, 0] },
    TheaterDataType { Name: [b'J' as c_char, b'U' as c_char, b'N' as c_char, b'G' as c_char, b'L' as c_char, b'E' as c_char, 0,0,0,0,0,0,0,0,0,0], Root: [b'J' as c_char, b'U' as c_char, b'N' as c_char, b'G' as c_char, b'L' as c_char, b'E' as c_char, 0,0,0,0], Suffix: [b'J' as c_char, b'U' as c_char, b'N' as c_char, 0] },
    TheaterDataType { Name: [b'T' as c_char, b'E' as c_char, b'M' as c_char, b'P' as c_char, b'E' as c_char, b'R' as c_char, b'A' as c_char, b'T' as c_char, b'E' as c_char, 0,0,0,0,0,0,0], Root: [b'T' as c_char, b'E' as c_char, b'M' as c_char, b'P' as c_char, b'E' as c_char, b'R' as c_char, b'A' as c_char, b'T' as c_char, 0,0], Suffix: [b'T' as c_char, b'E' as c_char, b'M' as c_char, 0] },
    TheaterDataType { Name: [b'W' as c_char, b'I' as c_char, b'N' as c_char, b'T' as c_char, b'E' as c_char, b'R' as c_char, 0,0,0,0,0,0,0,0,0,0], Root: [b'W' as c_char, b'I' as c_char, b'N' as c_char, b'T' as c_char, b'E' as c_char, b'R' as c_char, 0,0,0,0], Suffix: [b'W' as c_char, b'I' as c_char, b'N' as c_char, 0] },
]);
pub static mut CNC_RES_FACTOR_TD: i32 = 0;
pub static mut CNC_CAN_BUILD_TD: i32 = 0;
pub static mut CNC_REC_TYPE_TD: i32 = -1;
pub static mut CNC_REC_HOUSE_TD: i32 = -1;
pub unsafe fn CNC_Resolution_Factor_TD_6() -> i32 { CNC_RES_FACTOR_TD }
pub unsafe fn CNC_Record_Aircraft_TD_9(type_: i32, house: i32) { CNC_REC_TYPE_TD = type_; CNC_REC_HOUSE_TD = house; }
impl HouseClass {
    pub unsafe fn Can_Build(this: *const Self, _a: AircraftType, _h: HousesType) -> bool { CNC_CAN_BUILD_TD != 0 }
}
'''
    text = text.rstrip() + "\n" + globals_rs
    # 4. fixes
    if "TechnoTypeClass::Max_Passengers(this)" not in text: fail("Max_Passengers call missing")
    text = text.replace("return (unsafe { TechnoTypeClass::Max_Passengers(this) });",
                        "return (if ((*this).IsTransporter != 0) { 5 } else { 0 });")
    # Create_One_Of: __p typed *mut AircraftClass returned as *mut ObjectClass
    text = text.replace("AircraftClass::construct(__p, (*this).Type, (*(*house).Class).House);\n            __p",
                        "AircraftClass::construct(__p, (*this).Type, (*(*house).Class).House);\n            __p as *mut ObjectClass")
    text = text.replace("((*uclass).IniName.as_ptr()).into()", "CrtArg::Str((*uclass).IniName.as_ptr())")
    # Init's "%.4sICNH": cnc_support apply_spec pads precision as width, so build manually.
    init_sprintf = """(unsafe {
                            cnc_sprintf(
                                buffer.as_mut_ptr(),
                                c"%.4sICNH".as_ptr(),
                                Box::new([CrtArg::Str((*uclass).IniName.as_ptr())]),
                            )
                        });"""
    init_manual = """(unsafe {
                            let __src = (*uclass).IniName.as_ptr();
                            let mut __n = 0usize;
                            while __n < 4 && *__src.add(__n) != 0 { buffer[__n] = *__src.add(__n); __n += 1; }
                            buffer[__n] = b'I' as c_char; buffer[__n+1] = b'C' as c_char; buffer[__n+2] = b'N' as c_char; buffer[__n+3] = b'H' as c_char; buffer[__n+4] = 0;
                        });"""
    if init_sprintf not in text: fail("Init %.4s sprintf missing")
    text = text.replace(init_sprintf, init_manual)
    if text.count("{") != text.count("}"): fail("braces unbalanced")
    Path(dst).write_text(text)
    print(f"patch_aadata_td: {src} -> {dst} ok")

if __name__ == "__main__":
    main()
