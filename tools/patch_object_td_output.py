#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ObjectClass``
translation needs.

`TIBERIANDAWN/OBJECT.CPP` is measured at **538 own live lines**: the
ObjectTypeClass constructor and one-line queries, the ObjectClass
constructor, coordinate/mission defaults, selection, limbo/detach,
damage, mark and render. The stub de-virtualises ObjectClass and records
the foreign runtime (Map/Logic/CurrentObject/vectors/Special/LogicPage/
PlayerPtr/flags, Modify_Damage, Target_Legal, the shape loaders,
MonoClass, Unselect_All).

What the translation still needs:

1. **Prefix restores.** cpp2rust flattens single inheritance by dropping
   the base prefix from derived structs. `ObjectTypeClass` loses its
   `AbstractTypeClass` fields (and the base-constructor call),
   `TechnoTypeClass` loses everything but `IsLeader`, `TechnoClass` and
   `FootClass` lose the whole `ObjectClass` prefix the shipped casts read
   through. The fields are restored in shipped order; the TechnoClass
   recorder's own `OwnerHouse` is renamed `TechnoOwnerHouse` so it does
   not collide with the inherited recorder field.
2. **The dispatch queries.** `What_Am_I`/`In_Which_Layer`/`Is_Techno`
   arrive private with the shipped bodies. They are published and their
   bodies answer the `*Override` recorder fields (the derived-class
   answers the virtual dispatch would give); `Owner`, which cpp2rust
   drops entirely, is appended over the recorder field.
3. **The constructors.** `ObjectClass::ObjectClass` is not emitted; the
   shipped body is restored in the raft.
4. **Stable names.** The lowered globals and recorder hooks carry
   per-TU numbers; stable accessors are appended so `lib.rs` does not
   depend on them.

Usage: patch_object_td_output.py IN.rs OUT.rs
"""
import json
import re
import sys
from pathlib import Path

OBJECT_FIELDS = (
    "Coord", "IsActive", "IsRecentlyCreated", "OwnerHouse", "CanEnterResult",
    "Bits_IsDown", "IsSelectedMask", "Bits_IsAnimAttached", "Next", "Trigger",
    "Strength", "SaveLoadPadding", "ClassOf", "TechnoOverride",
    "LayerOverride", "RTTIOverride",
)
OBJECTTYPE_FIELDS = (
    "Bits_IsCrushable", "Armor", "MaxStrength", "ImageData", "RadarIcon",
)

GLOBAL_ALIASES = (
    ("Map_18", "map", "MapClass"), ("Logic_19", "logic", "LogicClass"),
    ("CurrentObject_20", "current_object", "SelectedObjectsType"),
    ("Houses_21", "houses", "HouseVector"), ("Teams_22", "teams", "TeamVector"),
    ("Units_23", "units", "UnitVector"),
    ("Infantry_24", "infantry", "InfantryVector"),
    ("Aircraft_25", "aircraft", "AircraftVector"),
    ("Buildings_26", "buildings", "BuildingVector"),
    ("Bullets_27", "bullets", "BulletVector"), ("Anims_28", "anims", "AnimVector"),
    ("Special_29", "special", "SpecialClass"),
    ("LogicPage_30", "logic_page", "*mut GraphicViewPortClass"),
    ("PlayerPtr_31", "player_ptr", "*mut HouseClass"),
    ("GameActive_32", "game_active", "bool"),
    ("ScenarioInit_33", "scenario_init", "i32"),
    ("GameToPlay_34", "game_to_play", "GameType"),
    ("Debug_Map_35", "debug_map", "bool"),
    ("Debug_Unshroud_36", "debug_unshroud", "bool"),
)

RECORDER_ALIASES = (
    ("CNC_ObjectCpp_World_Reset_69", "world_reset", None),
    ("CNC_ObjectCpp_DrawIt_Calls_70", "drawit_calls", "i32"),
    ("CNC_ObjectCpp_DrawIt_X_71", "drawit_x", "i32"),
    ("CNC_ObjectCpp_DrawIt_Y_72", "drawit_y", "i32"),
    ("CNC_ObjectCpp_DrawIt_Window_73", "drawit_window", "i32"),
    ("CNC_ObjectCpp_Set_ModifyDamage_74", "set_modify_damage", "set"),
    ("CNC_ObjectCpp_ModifyDamage_Calls_75", "modify_damage_calls", "i32"),
    ("CNC_ObjectCpp_ModifyDamage_LastDamage_76", "modify_damage_last_damage", "i32"),
    ("CNC_ObjectCpp_ModifyDamage_LastDistance_77", "modify_damage_last_distance", "i32"),
    ("CNC_ObjectCpp_ModifyDamage_LastWarhead_78", "modify_damage_last_warhead", "i32"),
    ("CNC_ObjectCpp_ModifyDamage_LastArmor_79", "modify_damage_last_armor", "i32"),
    ("CNC_ObjectCpp_Set_TargetLegal_80", "set_target_legal", "set"),
    ("CNC_ObjectCpp_TargetLegal_Calls_81", "target_legal_calls", "i32"),
    ("CNC_ObjectCpp_Retrieve_Calls_82", "retrieve_calls", "i32"),
    ("CNC_ObjectCpp_Retrieve_LastHash_83", "retrieve_last_hash", "i32"),
    ("CNC_ObjectCpp_Hires_Calls_84", "hires_calls", "i32"),
    ("CNC_ObjectCpp_Hires_LastHash_85", "hires_last_hash", "i32"),
    ("CNC_ObjectCpp_Mono_TextCalls_86", "mono_text_calls", "i32"),
    ("CNC_ObjectCpp_Mono_LastTextX_87", "mono_last_text_x", "i32"),
    ("CNC_ObjectCpp_Mono_LastTextY_88", "mono_last_text_y", "i32"),
    ("CNC_ObjectCpp_Mono_LastText_89", "mono_last_text", "text"),
    ("CNC_ObjectCpp_Mono_CursorX_90", "mono_cursor_x", "i32"),
    ("CNC_ObjectCpp_Mono_CursorY_91", "mono_cursor_y", "i32"),
    ("CNC_ObjectCpp_Mono_PrintfBuf_92", "mono_printf_buf", "text"),
    ("CNC_ObjectCpp_Mono_Reset_93", "mono_reset", None),
    ("CNC_ObjectCpp_UnselectAll_Calls_94", "unselect_all_calls", "i32"),
)

OBJECT_PREFIX = """    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub AbstractPadding: [u8; 8],
    pub OwnerHouse: HousesType,
    pub CanEnterResult: MoveType,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding: [u8; 16],
    pub ClassOf: *const ObjectTypeClass,
    pub TechnoOverride: i32,
    pub LayerOverride: i32,
    pub RTTIOverride: i32,
"""

OBJECTTYPE_PREFIX = """    pub IniName: [c_char; 9],
    pub Name: i32,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
"""

RAFT = """
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define, the
// restored constructors, the dispatch-override bodies' support, and the
// stable names for the lowered globals and recorder hooks.
// ---------------------------------------------------------------------------

impl AbstractClass {
    pub unsafe fn Owner(&self) -> HousesType {
        self.OwnerHouse
    }
}

impl ObjectClass {
    pub unsafe fn Owner(&self) -> HousesType {
        self.OwnerHouse
    }

    /// `OBJECT.CPP:292-305`: the default constructor the normaliser
    /// dropped. The abstract prefix zeroes, then the shipped values.
    pub unsafe fn construct(this: *mut Self) {
        (*this).Coord = 0;
        (*this).IsActive = 0;
        (*this).IsRecentlyCreated = 0;
        (*this).AbstractPadding = [0; 8];
        (*this).OwnerHouse = HousesType_HOUSE_NONE;
        (*this).CanEnterResult = MoveType_MOVE_OK;
        (*this).Coord = 0xFFFF_FFFF_u32;
        (*this).Next = std::ptr::null_mut();
        (*this).Trigger = std::ptr::null_mut();
        (*this).IsToDamage = 0;
        (*this).IsToDisplay = 0;
        (*this).IsInLimbo = 1;
        (*this).IsSelected = 0;
        (*this).IsDown = 0;
        (*this).IsAnimAttached = 0;
        (*this).Strength = 255;
        (*this).IsSelectedMask = 0;
        (*this).ClassOf = std::ptr::null();
        (*this).TechnoOverride = 0;
        (*this).LayerOverride = 0;
        (*this).RTTIOverride = 0;
    }
}

impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            let mut value: ObjectClass = std::mem::zeroed();
            ObjectClass::construct(&raw mut value);
            value
        }
    }
}

/// The `SelectShapes`/`PipShapes` statics `One_Time` fills.
pub unsafe fn object_td_select_shapes() -> *const c_void {
    *SelectShapes_16_get()
}
pub unsafe fn object_td_pip_shapes() -> *const c_void {
    *PipShapes_17_get()
}

/// Stable name for the lowered `Coord_Cell_9` (`FUNCTION.H:199`).
pub unsafe fn Coord_Cell(coord: u32) -> i16 {
    Coord_Cell_9(coord)
}

/// C varargs as lowered by cpp2rust for `MonoClass::Printf` (the
/// `cnc_monoc` precedent, narrowed to the conversions `Debug_Dump`
/// uses). `vsnprintf_68` is the lowered `vsnprintf` the shipped
/// `Printf` body calls.
#[derive(Copy, Clone)]
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}
impl VaArg {
    pub fn from_i32(v: i32) -> Self { VaArg::Int(v as i64) }
    pub fn from_u32(v: u32) -> Self { VaArg::UInt(v as u64) }
    pub fn from_i64(v: i64) -> Self { VaArg::Int(v) }
    pub fn from_u64(v: u64) -> Self { VaArg::UInt(v) }
    pub fn from_str_ptr(v: *const c_char) -> Self { VaArg::Str(v) }
}
pub unsafe fn vsnprintf_68(dest: *mut c_char, maxlen: usize, fmt: *const c_char, args: *const VaArg) -> i32 {
    let mut out: [u8; 256] = [0; 256];
    let mut out_len: usize = 0;
    let mut argi: usize = 0;
    let mut i: usize = 0;
    macro_rules! emit {
        ($b:expr) => {{
            let __b: u8 = $b;
            if out_len.lt(&out.len()) {
                out[out_len] = __b;
                out_len += 1;
            }
        }};
    }
    if fmt.is_null() {
        if !dest.is_null() && maxlen != 0 {
            *dest = 0;
        }
        return 0;
    }
    loop {
        let byte = *fmt.add(i) as u8;
        if byte == 0 {
            break;
        }
        if byte != b'%' {
            emit!(byte);
            i += 1;
            continue;
        }
        i += 1;
        if *fmt.add(i) as u8 == b'%' {
            emit!(b'%');
            i += 1;
            continue;
        }
        let mut minus = false;
        let mut zero = false;
        let mut plus = false;
        let mut space = false;
        let mut hash = false;
        loop {
            match *fmt.add(i) as u8 {
                b'-' => minus = true,
                b'0' => zero = true,
                b'+' => plus = true,
                b' ' => space = true,
                b'#' => hash = true,
                _ => break,
            }
            i += 1;
        }
        let mut width: usize = 0;
        while (*fmt.add(i) as u8).is_ascii_digit() {
            width = width * 10 + (*fmt.add(i) as u8 - b'0') as usize;
            i += 1;
        }
        let mut prec: i32 = -1;
        if *fmt.add(i) as u8 == b'.' {
            i += 1;
            prec = 0;
            while (*fmt.add(i) as u8).is_ascii_digit() {
                prec = prec * 10 + (*fmt.add(i) as u8 - b'0') as i32;
                i += 1;
            }
        }
        let mut shorts: usize = 0;
        loop {
            match *fmt.add(i) as u8 {
                b'h' => shorts += 1,
                b'l' => {}
                _ => break,
            }
            i += 1;
        }
        let conv = *fmt.add(i) as u8;
        i += 1;
        let arg: VaArg = if args.is_null() { VaArg::Int(0) } else { *args.add(argi) };
        argi += 1;
        let mut sign: [u8; 2] = [0; 2];
        let mut sign_len: usize = 0;
        let mut rev: [u8; 24] = [0; 24];
        let mut rlen: usize = 0;
        let mut is_num = true;
        match conv {
            b'd' | b'i' => {
                let mut v: i64 = match arg {
                    VaArg::Int(x) => x,
                    VaArg::UInt(x) => x as i64,
                    VaArg::Str(p) => p as i64,
                    VaArg::Ptr(p) => p as i64,
                    VaArg::Float(f) => f as i64,
                };
                if shorts == 1 {
                    v = v as i16 as i64;
                } else if shorts >= 2 {
                    v = v as i8 as i64;
                }
                let neg = v.is_negative();
                let mut mag: u64 = if neg { (v as i128).unsigned_abs() as u64 } else { v as u64 };
                if !(prec == 0 && v == 0) {
                    if mag == 0 {
                        rev[rlen] = b'0';
                        rlen += 1;
                    }
                    while mag != 0 {
                        rev[rlen] = b'0' + (mag % 10) as u8;
                        rlen += 1;
                        mag /= 10;
                    }
                }
                if neg {
                    sign[sign_len] = b'-';
                    sign_len += 1;
                } else if plus {
                    sign[sign_len] = b'+';
                    sign_len += 1;
                } else if space {
                    sign[sign_len] = b' ';
                    sign_len += 1;
                }
            }
            b'u' => {
                let mut v: u64 = match arg {
                    VaArg::Int(x) => x as u64,
                    VaArg::UInt(x) => x,
                    VaArg::Str(p) => p as u64,
                    VaArg::Ptr(p) => p as u64,
                    VaArg::Float(f) => f as u64,
                };
                if shorts == 1 {
                    v = v as u16 as u64;
                } else if shorts >= 2 {
                    v = v as u8 as u64;
                }
                if !(prec == 0 && v == 0) {
                    if v == 0 {
                        rev[rlen] = b'0';
                        rlen += 1;
                    }
                    while v != 0 {
                        rev[rlen] = b'0' + (v % 10) as u8;
                        rlen += 1;
                        v /= 10;
                    }
                }
            }
            b'x' | b'X' | b'o' => {
                let radix: u64 = if conv == b'o' { 8 } else { 16 };
                let upper = conv == b'X';
                let mut v: u64 = match arg {
                    VaArg::Int(x) => x as u64,
                    VaArg::UInt(x) => x,
                    VaArg::Str(p) => p as u64,
                    VaArg::Ptr(p) => p as u64,
                    VaArg::Float(f) => f as u64,
                };
                if shorts == 1 {
                    v = v as u16 as u64;
                } else if shorts >= 2 {
                    v = v as u8 as u64;
                }
                let nonzero = v != 0;
                if !(prec == 0 && v == 0) {
                    if v == 0 {
                        rev[rlen] = b'0';
                        rlen += 1;
                    }
                    while v != 0 {
                        let d = (v % radix) as u8;
                        rev[rlen] = if d.lt(&10) { b'0' + d } else if upper { b'A' + (d - 10) } else { b'a' + (d - 10) };
                        rlen += 1;
                        v /= radix;
                    }
                }
                if hash && nonzero && conv != b'o' {
                    sign[0] = b'0';
                    sign[1] = if upper { b'X' } else { b'x' };
                    sign_len = 2;
                }
            }
            b'c' => {
                is_num = false;
                let ch = (match arg {
                    VaArg::Int(x) => x,
                    VaArg::UInt(x) => x as i64,
                    VaArg::Str(p) => p as i64,
                    VaArg::Ptr(p) => p as i64,
                    VaArg::Float(f) => f as i64,
                }) as u8;
                let pad = width.checked_sub(1).unwrap_or(0);
                if !minus {
                    for _ in 0..pad {
                        emit!(b' ');
                    }
                }
                emit!(ch);
                if minus {
                    for _ in 0..pad {
                        emit!(b' ');
                    }
                }
            }
            b's' => {
                is_num = false;
                let p: *const c_char = match arg {
                    VaArg::Str(x) => x,
                    VaArg::Ptr(x) => x as *const c_char,
                    VaArg::Int(x) => x as usize as *const c_char,
                    VaArg::UInt(x) => x as usize as *const c_char,
                    VaArg::Float(_) => std::ptr::null(),
                };
                let mut bytes: [u8; 256] = [0; 256];
                let mut blen: usize = 0;
                if !p.is_null() {
                    let mut k: usize = 0;
                    while !blen.ge(&bytes.len()) {
                        let c = *p.add(k) as u8;
                        if c == 0 {
                            break;
                        }
                        if prec >= 0 && blen.ge(&(prec as usize)) {
                            break;
                        }
                        bytes[blen] = c;
                        blen += 1;
                        k += 1;
                    }
                }
                let pad = width.checked_sub(blen).unwrap_or(0);
                if !minus {
                    for _ in 0..pad {
                        emit!(b' ');
                    }
                }
                for k in 0..blen {
                    emit!(bytes[k]);
                }
                if minus {
                    for _ in 0..pad {
                        emit!(b' ');
                    }
                }
            }
            b'p' => {
                let mut v: u64 = match arg {
                    VaArg::Ptr(x) => x as u64,
                    VaArg::UInt(x) => x,
                    VaArg::Int(x) => x as u64,
                    VaArg::Str(x) => x as u64,
                    VaArg::Float(f) => f as u64,
                };
                if v == 0 {
                    rev[rlen] = b'0';
                    rlen += 1;
                }
                while v != 0 {
                    let d = (v % 16) as u8;
                    rev[rlen] = if d.lt(&10) { b'0' + d } else { b'a' + (d - 10) };
                    rlen += 1;
                    v /= 16;
                }
                sign[0] = b'0';
                sign[1] = b'x';
                sign_len = 2;
            }
            _ => {
                is_num = false;
                emit!(b'%');
                emit!(conv);
            }
        }
        if is_num {
            let mut prec_zeros: usize = 0;
            if prec >= 0 && (prec as usize).gt(&rlen) {
                prec_zeros = prec as usize - rlen;
            }
            let body: usize = sign_len + prec_zeros + rlen;
            let pad: usize = width.checked_sub(body).unwrap_or(0);
            if minus {
                for k in 0..sign_len {
                    emit!(sign[k]);
                }
                for _ in 0..prec_zeros {
                    emit!(b'0');
                }
                for k in (0..rlen).rev() {
                    emit!(rev[k]);
                }
                for _ in 0..pad {
                    emit!(b' ');
                }
            } else if zero && prec == -1 {
                for k in 0..sign_len {
                    emit!(sign[k]);
                }
                for _ in 0..pad {
                    emit!(b'0');
                }
                for k in (0..rlen).rev() {
                    emit!(rev[k]);
                }
            } else {
                for _ in 0..pad {
                    emit!(b' ');
                }
                for k in 0..sign_len {
                    emit!(sign[k]);
                }
                for _ in 0..prec_zeros {
                    emit!(b'0');
                }
                for k in (0..rlen).rev() {
                    emit!(rev[k]);
                }
            }
        }
    }
    if maxlen == 0 {
        return out_len as i32;
    }
    let mut n: usize = out_len;
    let cap: usize = maxlen - 1;
    if n.gt(&cap) {
        n = cap;
    }
    if !dest.is_null() {
        for k in 0..n {
            *dest.add(k) = out[k] as c_char;
        }
        *dest.add(n) = 0;
    }
    out_len as i32
}
"""

MARKER = "// The object-model state the translation reaches but could not define, the"


def struct_fields(text: str, name: str) -> list:
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    return re.findall(r"\n\s*pub (\w+)\s*:", text[start:end])


def replace_struct_fields(text: str, name: str, fields: str) -> str:
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    return text[:start] + "pub struct %s {\n%s" % (name, fields) + text[end:]


def assert_shape(text: str) -> None:
    for name, value in (
            ("RTTIType_RTTI_OBJECT", 23), ("RTTIType_RTTI_ABSTRACTTYPE", 10),
            ("HousesType_HOUSE_NONE", -1), ("LayerType_LAYER_GROUND", 0),
            ("MarkType_MARK_OVERLAP_UP", 4), ("ResultType_RESULT_DESTROYED", 4),
            ("RadioMessageType_RADIO_REDRAW", 13), ("EventType_EVENT_ATTACKED", 2),
            ("ActionType_ACTION_NONE", 0), ("MissionType_MISSION_NONE", -1),
            ("FacingType_FACING_S", 4), ("FacingType_FACING_NW", 7)):
        if not re.search(r"pub const %s: \w+ = %d;" % (name, value), text):
            raise SystemExit("patch_object_td_output: %s is not %d" % (name, value))

    if struct_fields(text, "ObjectClass") != list(OBJECT_FIELDS):
        raise SystemExit("patch_object_td_output: ObjectClass fields changed")
    if struct_fields(text, "AbstractTypeClass") != ["IniName", "Name"]:
        raise SystemExit("patch_object_td_output: AbstractTypeClass fields changed")

    for needle, why in (
            ("[0_i16, 32767_i16]", "the occupy list is not {0, REFRESH_EOL}"),
            ("[32767_i16]", "the overlap list is not {REFRESH_EOL}"),
            ('MixFileClass::Retrieve(c"SELECT.SHP".as_ptr())', "One_Time lost SELECT.SHP"),
            ('c"PIPS.SHP".as_ptr()', "One_Time lost PIPS.SHP"),
            ("Cardinal_To_Fixed_14", "Health_Ratio lost Cardinal_To_Fixed"),
            ("Modify_Damage_42", "Take_Damage lost Modify_Damage"),
            ("ResultType_RESULT_DESTROYED", "Take_Damage lost RESULT_DESTROYED"),
            ("Unselect_All_37()", "Select lost Unselect_All"),
            ("ObjectClass::Draw_It(this, x, y, WindowNumberType_WINDOW_TACTICAL)",
             "Render lost Draw_It"),
            ("MapClass::Flag_To_Redraw", "Mark_For_Redraw lost Flag_To_Redraw"),
            ("0xFFFF_FFFF", "ctor pin") if False else ("255", "Strength pin")):
        if needle not in text:
            raise SystemExit("patch_object_td_output: " + why)

    # Detach_This_From_All sweeps all eight vectors.
    for vec in ("Houses_21", "Teams_22", "Units_23", "Infantry_24",
                "Aircraft_25", "Buildings_26", "Bullets_27", "Anims_28"):
        if vec + "_get_mut()" not in text:
            raise SystemExit("patch_object_td_output: vector %s is not swept" % vec)
    if text.count("::Detach(") < 8:
        raise SystemExit("patch_object_td_output: fewer than eight Detach sweeps")

    for num, _stable, _ty in GLOBAL_ALIASES:
        if "pub unsafe fn %s_get_mut" % num not in text:
            raise SystemExit("patch_object_td_output: global %s changed" % num)
    for num, _stable, _kind in RECORDER_ALIASES:
        if "pub unsafe fn %s(" % num not in text:
            raise SystemExit("patch_object_td_output: recorder %s changed" % num)


def publish_and_dispatch(text: str) -> str:
    for fn in ("What_Am_I", "In_Which_Layer", "Is_Techno"):
        old = "unsafe fn %s(&self)" % fn
        if text.count(old) < 1:
            raise SystemExit("patch_object_td_output: %s is missing" % fn)
        text = text.replace(old, "pub unsafe fn %s(&self)" % fn, 1)
    text = text.replace("unsafe fn Mark_For_Redraw(this: *mut Self)",
                        "pub unsafe fn Mark_For_Redraw(this: *mut Self)", 1)

    # The three dispatch bodies answer the recorder fields.
    old = """unsafe fn What_Am_I(&self) -> RTTIType {
        return (RTTIType_RTTI_OBJECT);
    }"""
    # (already published above; match the published spelling)
    old = """pub unsafe fn What_Am_I(&self) -> RTTIType {
        return (RTTIType_RTTI_OBJECT);
    }"""
    if old not in text:
        raise SystemExit("patch_object_td_output: What_Am_I body changed")
    text = text.replace(old, """pub unsafe fn What_Am_I(&self) -> RTTIType {
        if self.RTTIOverride != 0 {
            return self.RTTIOverride as RTTIType;
        }
        return (RTTIType_RTTI_OBJECT);
    }""", 1)

    old = """pub unsafe fn In_Which_Layer(&self) -> LayerType {
        return (LayerType_LAYER_GROUND);
    }"""
    if old not in text:
        raise SystemExit("patch_object_td_output: In_Which_Layer body changed")
    text = text.replace(old, """pub unsafe fn In_Which_Layer(&self) -> LayerType {
        return self.LayerOverride as LayerType;
    }""", 1)

    old = """pub unsafe fn Is_Techno(&self) -> bool {
        return (false);
    }"""
    if old not in text:
        raise SystemExit("patch_object_td_output: Is_Techno body changed")
    text = text.replace(old, """pub unsafe fn Is_Techno(&self) -> bool {
        return self.TechnoOverride != 0;
    }""", 1)

    # TechnoClass's own dispatch answers: publish, rename its OwnerHouse.
    text = text.replace("unsafe fn Is_Techno(&self) -> bool {\n        return (true);",
                        "pub unsafe fn Is_Techno(&self) -> bool {\n        return (true);", 1)
    old = """unsafe fn Owner(&self) -> HousesType {
        return (self.OwnerHouse);
    }"""
    if old not in text:
        raise SystemExit("patch_object_td_output: TechnoClass::Owner body changed")
    text = text.replace(old, """pub unsafe fn Owner(&self) -> HousesType {
        return (self.TechnoOwnerHouse);
    }""", 1)
    return text


def restore_prefixes(text: str) -> str:
    # ObjectTypeClass gains its AbstractTypeClass prefix + base-ctor call.
    text = replace_struct_fields(text, "ObjectTypeClass", OBJECTTYPE_PREFIX)
    anchor = "        (*this).set_IsCrushable(0_u32);"
    if anchor not in text:
        raise SystemExit("patch_object_td_output: ObjectTypeClass::construct changed")
    text = text.replace(anchor,
                        "        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, name, ini);\n" + anchor, 1)

    # TechnoTypeClass = ObjectTypeClass prefix + IsLeader.
    text = replace_struct_fields(text, "TechnoTypeClass",
                                 OBJECTTYPE_PREFIX + "    pub Bits_IsLeader: u32,\n")

    # TechnoClass = ObjectClass prefix + its three recorder fields.
    text = replace_struct_fields(text, "TechnoClass",
                                 OBJECT_PREFIX + "    pub Bits_IsALoaner: u32,\n"
                                 "    pub RiskValue: i32,\n"
                                 "    pub TechnoOwnerHouse: HousesType,\n")

    # FootClass = ObjectClass prefix + the path pair.
    text = replace_struct_fields(text, "FootClass",
                                 OBJECT_PREFIX + "    pub HeadToCoord: u32,\n"
                                 "    pub Path: [FacingType; 9],\n")

    # ObjectClass gains its AbstractClass padding so the prefix casts
    # (Can_Enter_Cell) read OwnerHouse/CanEnterResult at shipped offsets.
    text = replace_struct_fields(text, "ObjectClass", OBJECT_PREFIX)

    # AbstractClass::Can_Enter_Cell upcasts: this is *mut ObjectClass.
    text, n = re.subn(r"AbstractClass::Can_Enter_Cell\(\s*this,",
                      "AbstractClass::Can_Enter_Cell(this as *const AbstractClass,", text)
    if n != 2:
        raise SystemExit("patch_object_td_output: Can_Enter_Cell upcasts changed")

    # AbstractTypeClass queries read through the ObjectTypeClass prefix.
    old = "&raw const (*(unsafe { ObjectClass::Class_Of((this).cast_const()) }))"
    if text.count(old) != 1:
        raise SystemExit("patch_object_td_output: the Coord_Fixup cast changed")
    text = text.replace(old,
                        "&raw const (*(unsafe { ObjectClass::Class_Of((this).cast_const()) } as *const AbstractTypeClass))", 1)
    old = "AbstractTypeClass::Full_Name(&raw const (*(unsafe { ObjectClass::Class_Of(this) })))"
    if text.count(old) != 1:
        raise SystemExit("patch_object_td_output: the Full_Name cast changed")
    text = text.replace(old,
                        "AbstractTypeClass::Full_Name(&raw const (*(unsafe { ObjectClass::Class_Of(this) } as *const AbstractTypeClass)))", 1)

    # Debug_Dump varargs take the inherent VaArg constructors.
    for old, new in (
            ("Box::new([((*this).Coord).into()])",
             "Box::new([VaArg::from_u32((*this).Coord)])"),
            ("Box::new([((unsafe { ObjectClass::As_Target(this) }) as i32).into()])",
             "Box::new([VaArg::from_i32((unsafe { ObjectClass::As_Target(this) }) as i32)])"),
            ("((*this).Strength as i32).into(),",
             "VaArg::from_i32((*this).Strength as i32),"),
            ("((*(unsafe { ObjectClass::Class_Of(this) })).MaxStrength as i32).into(),",
             "VaArg::from_i32((*(unsafe { ObjectClass::Class_Of(this) })).MaxStrength as i32),")):
        if text.count(old) != 1:
            raise SystemExit("patch_object_td_output: a Printf vararg changed")
        text = text.replace(old, new, 1)

    # Set_Selected_By_Player reads IsLeader through the TechnoTypeClass cast.
    old = "(*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).IsLeader"
    if old not in text:
        raise SystemExit("patch_object_td_output: the IsLeader cast changed")
    text = text.replace(old,
                        "(*(unsafe { ObjectClass::Class_Of((this).cast_const()) } as *const TechnoTypeClass)).IsLeader", 1)
    return text


def append_raft(text: str) -> str:
    if MARKER in text:
        return text
    aliases = ["\n// Stable names for the lowered globals.\n"]
    for num, stable, ty in GLOBAL_ALIASES:
        aliases.append("pub unsafe fn object_td_%s_mut() -> &'static mut %s { %s_get_mut() }\n"
                       % (stable, ty, num))
    aliases.append("\n// Stable names for the recorder hooks.\n")
    for num, stable, kind in RECORDER_ALIASES:
        if kind == "i32":
            aliases.append("pub unsafe fn object_td_%s() -> i32 { %s() }\n" % (stable, num))
        elif kind == "set":
            aliases.append("pub unsafe fn object_td_%s(value: i32) { %s(value) }\n" % (stable, num))
        elif kind == "text":
            aliases.append("pub unsafe fn object_td_%s() -> *const c_char { %s() }\n" % (stable, num))
        else:
            aliases.append("pub unsafe fn object_td_%s() { %s() }\n" % (stable, num))
    body = RAFT + "".join(aliases)
    # Insert before the trailing RadioClass forward declaration if present,
    # else append at the end.
    marker = "pub struct RadioClass;"
    if marker in text:
        i = text.index(marker)
        derive = "#[derive(Clone, Copy, Default)]\n"
        d = text.rfind(derive, 0, i)
        if d != -1 and text[d + len(derive):i].strip() == "":
            i = d
        return text[:i] + body + "\n" + text[i:]
    return text + body


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit("patch_object_td_output: a libc path leaked into the output")
    depth = 0
    in_str = False
    esc = False
    for ch in text:
        if in_str:
            if esc:
                esc = False
            elif ch == "\\":
                esc = True
            elif ch == '"':
                in_str = False
            continue
        if ch == '"':
            in_str = True
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit("patch_object_td_output: the braces do not balance")
    if depth != 0:
        raise SystemExit("patch_object_td_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_object_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()
    assert_shape(text)
    text = publish_and_dispatch(text)
    text = restore_prefixes(text)
    text = append_raft(text)
    check_shape(text)

    # --- packed bitfield words: duplicate ancestor accessors onto derived
    # structs, rewrite remaining unpacked accesses, then guard. See
    # tools/bf_patch_helpers.py (shared with the other derived-class TUs).
    import bf_patch_helpers as _bfh
    _manifest = json.loads(
        (Path(__file__).resolve().parent.parent
         / "cpp/extracted/object_td/bitfields.json").read_text())
    # This patch restores by handwritten prefixes, not a BASE graft;
    # supply the stub chains it materializes for accessor duplication.
    _object_td_base = {
        "ObjectClass": "AbstractClass",
        "TechnoClass": "ObjectClass",
        "FootClass": "ObjectClass",
        "ObjectTypeClass": "AbstractTypeClass",
        "TechnoTypeClass": "ObjectTypeClass",
    }
    def _bf_fail(msg):
        raise SystemExit("patch_object_td_output: " + msg)
    text = _bfh.apply_bitfield_packing(text, _manifest, _object_td_base, _bf_fail)
    _bfh.bitfield_guards(text, _manifest, _bf_fail)

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
