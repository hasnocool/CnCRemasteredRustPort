#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Red Alert ``DisplayClass`` translation.

cpp2rust follows only direct bases and drops base fields, so:

1. **Flattened prefixes restored** (declaration order): Pipe into
   BufferPipe, Straw into BufferStraw, ObjectType into TechnoType and
   the other type classes, the Object/Techno/Foot chain into every
   object class, Layer into LogicClass, Gadget into TacticalClass,
   and MapClass into DisplayClass.
2. **Qualified base calls rebound**: `MapClass::X(this)` /
   `GadgetClass::X(this)` inside derived impls cast `this` to the
   base pointer (identical flattened prefix).
3. **switch! lowered** to `match` (arm breaks dropped; the inner
   loop break in the ACTION_NOMOVE arm is a labelled break and kept).
4. The one `object_unsafe!` the normaliser missed (its argument
   contains a `;` inside `size_of::<[c_char; 32000]>`) rewritten to
   an explicit zeroed local + `BufferPipe::construct`.
5. Trailing-comma getter return types (`-> &'static T_,`) fixed.
6. DisplayClass private fields widened to pub for the crate API.

Usage: patch_display_td.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_once(text: str, old: str, new: str, what: str) -> str:
    if text.count(old) != 1:
        raise SystemExit(
            "patch_display_td: expected exactly one %s, found %d"
            % (what, text.count(old)))
    return text.replace(old, new)


BASES = {
    "BufferPipe": "Pipe",
    "BufferStraw": "Straw",
    "TechnoTypeClass": "ObjectTypeClass",
    "BuildingTypeClass": "TechnoTypeClass",
    "UnitTypeClass": "TechnoTypeClass",
    "InfantryTypeClass": "TechnoTypeClass",
    "AircraftTypeClass": "TechnoTypeClass",
    "VesselTypeClass": "TechnoTypeClass",
    "TerrainTypeClass": "ObjectTypeClass",
    "BulletTypeClass": "ObjectTypeClass",
    "AnimTypeClass": "ObjectTypeClass",
    "TechnoClass": "ObjectClass",
    "FootClass": "TechnoClass",
    "UnitClass": "FootClass",
    "InfantryClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "AircraftClass": "FootClass",
    "VesselClass": "TechnoClass",
    "TerrainClass": "ObjectClass",
    "AnimClass": "ObjectClass",
    "LogicClass": "LayerClass",
    "DisplayClass_TacticalClass": "GadgetClass",
    "DisplayClass": "MapClass",
    "MixFileClass": "MFCD",
}

FIELD_RE = re.compile(r"^    (pub )?([A-Za-z_][A-Za-z0-9_]*): (.+),$", re.M)


def struct_fields(text: str, name: str) -> list[str]:
    m = re.search(r"(?:pub )?struct %s \{\}\n" % name, text)
    if m:
        return []
    m = re.search(r"(?:pub )?struct %s \{\n(.*?)\n\}\n" % name, text, re.S)
    if not m:
        raise SystemExit("patch_display_td: struct %s not found" % name)
    return FIELD_RE.findall(m.group(1))


def flattened(text: str, name: str, memo: dict) -> list[tuple]:
    if name in memo:
        return memo[name]
    own = struct_fields(text, name)
    base = BASES.get(name)
    if base:
        prefix = flattened(text, base, memo)
        seen = {fname for _, fname, _ in prefix}
        fields = prefix + [f for f in own if f[1] not in seen]
    else:
        fields = own
    memo[name] = fields
    return fields


def fix_flatten(text: str) -> str:
    memo: dict = {}
    for name in BASES:
        flat = flattened(text, name, memo)
        base = BASES[name]
        prefix = flattened(text, base, memo)
        if not prefix:
            continue
        prefix_lines = "".join(
            "    %s%s: %s,\n" % ("pub " if pub else "", fname, ftype)
            for pub, fname, ftype in prefix)
        # Empty struct form (with or without pub).
        for empty in ("pub struct %s {}" % name, "struct %s {}" % name):
            if empty in text:
                text = text.replace(
                    empty,
                    "pub struct %s {\n%s}" % (name, prefix_lines), 1)
                break
        else:
            empty = None
        if empty is not None:
            continue
        m = re.search(r"((?:pub )?struct %s \{\n)(.*?)(\n\}\n)" % name, text, re.S)
        if not m:
            raise SystemExit("patch_display_td: struct block %s not found" % name)
        text = text[:m.start()] + m.group(1) + prefix_lines + m.group(2) + m.group(3) + text[m.end():]
    return text


def dedupe_struct_fields(text: str, name: str) -> str:
    m = re.search(r"((?:pub )?struct %s \{\n)(.*?)(\n\}\n)" % name, text, re.S)
    if not m:
        return text
    seen = set()
    out_lines = []
    for line in m.group(2).split("\n"):
        fm = re.match(r"^    (?:pub )?(\w+):", line)
        if fm:
            if fm.group(1) in seen:
                continue
            seen.add(fm.group(1))
        out_lines.append(line)
    return text[:m.start()] + m.group(1) + "\n".join(out_lines) + m.group(3) + text[m.end():]


def fix_trailing_commas(text: str) -> str:
    for _ in range(4):
        text, n = re.subn(r"(-> &'static (?:mut )?[A-Za-z0-9_]+), \{", r"\1 {", text)
        if n == 0:
            break
    return text


def fix_switch(text: str) -> str:
    lines = text.split("\n")
    out = []
    in_switch = False
    depth = 0
    switches = 0
    for line in lines:
        if not in_switch and "switch!(match (action as i32) {" in line:
            line = line.replace("switch!(match (action as i32) {",
                                "match (action as i32) {")
            in_switch = True
            switches += 1
            depth = line.count("{") - line.count("}")
            out.append(line)
            continue
        if in_switch:
            if line.strip() == "break;":
                continue
            depth += line.count("{") - line.count("}")
            if depth <= 0 and line.strip() == "});":
                line = line.replace("});", "}")
                in_switch = False
                out.append(line)
                continue
        out.append(line)
    if switches < 1:
        raise SystemExit("patch_display_td: expected >=1 switches, found %d" % switches)
    if in_switch:
        raise SystemExit("patch_display_td: unterminated switch")
    return "\n".join(out)


BUFFERPIPE_OLD = """        object_unsafe!(
            bpipe,
            BufferPipe(
                ((*_staging_buffer_81_get_mut()).as_mut_ptr()
                    as *mut c_void),
                (::std::mem::size_of::<[c_char; 32000]>() as i32)
            )
        );"""
BUFFERPIPE_NEW = """        let mut bpipe: BufferPipe = std::mem::zeroed();
        BufferPipe::construct(
            &raw mut bpipe,
            ((*_staging_buffer_81_get_mut()).as_mut_ptr() as *mut c_void),
            (::std::mem::size_of::<[c_char; 32000]>() as i32),
        );"""


CAST_BASES = ("MapClass", "GadgetClass", "ObjectClass", "TechnoClass",
              "FootClass", "LayerClass", "ObjectTypeClass",
              "TechnoTypeClass", "Pipe", "Straw")


def fix_base_calls(text: str) -> str:
    for base in CAST_BASES:
        text = re.sub(
            r"\b%s::([A-Za-z_0-9]+)\(\s*&raw const \(\*this\)" % base,
            r"%s::\1(&raw const (*(this as *const %s))" % (base, base), text)
        text = re.sub(
            r"\b%s::([A-Za-z_0-9]+)\(\s*&raw mut \(\*this\)" % base,
            r"%s::\1(&raw mut (*(this as *mut %s))" % (base, base), text)
        text = re.sub(
            r"\b%s::([A-Za-z_0-9]+)\(\s*&raw const \(\*([A-Za-z_][A-Za-z0-9_]*)\)" % base,
            r"%s::\1(&raw const (*(\2 as *const %s))" % (base, base), text)
        text = re.sub(
            r"\b%s::([A-Za-z_0-9]+)\(\s*&raw mut \(\*([A-Za-z_][A-Za-z0-9_]*)\)" % base,
            r"%s::\1(&raw mut (*(\2 as *mut %s))" % (base, base), text)
    # Map global (DisplayClass) passed to MapClass callees.
    text = re.sub(
        r"(MapClass::[A-Za-z_0-9]+\(\s*)&raw mut \(\*Map_136_get_mut\(\)\)",
        r"\1&raw mut (*(Map_136_get_mut() as *mut DisplayClass as *mut MapClass))", text)
    text = re.sub(
        r"(MapClass::[A-Za-z_0-9]+\(\s*)&raw const \(\*Map_136_get_mut\(\)\)",
        r"\1&raw const (*(Map_136_get_mut() as *mut DisplayClass as *const MapClass))", text)
    # Logic global (LogicClass) passed to LayerClass callees.
    text = re.sub(
        r"(LayerClass::[A-Za-z_0-9]+\(\s*)&raw const \(\*Logic_63_get_mut\(\)\)",
        r"\1&raw const (*(Logic_63_get_mut() as *mut LogicClass as *const LayerClass))", text)
    text = re.sub(
        r"(LayerClass::[A-Za-z_0-9]+\(\s*)&raw mut \(\*Logic_63_get_mut\(\)\)",
        r"\1&raw mut (*(Logic_63_get_mut() as *mut LogicClass as *mut LayerClass))", text)
    # TacButton (TacticalClass) passed to GadgetClass callees.
    text = re.sub(
        r"(GadgetClass::[A-Za-z_0-9]+\(\s*)&raw mut \(\*TacButton_131_get_mut\(\)\)",
        r"\1&raw mut (*(TacButton_131_get_mut() as *mut DisplayClass_TacticalClass as *mut GadgetClass))", text)
    text = re.sub(
        r"(MapClass::Add_A_Button\([^)]*?)&mut \(\*TacButton_131_get_mut\(\)\)",
        r"\1(TacButton_131_get_mut() as *mut DisplayClass_TacticalClass as *mut GadgetClass)", text, flags=re.S)
    text, _ = re.subn(
        r"\b(MapClass|GadgetClass)::([A-Za-z_0-9]+)\(\s*this\s*,",
        r"\1::\2(this as *mut \1,", text)
    text, _ = re.subn(
        r"\b(MapClass|GadgetClass)::([A-Za-z_0-9]+)\(\s*this\s*\)",
        r"\1::\2(this as *mut \1)", text)
    return text


def fix_base_calls_old(text: str) -> str:
    new, n = re.subn(
        r"\b(MapClass|GadgetClass)::([A-Za-z_0-9]+)\(\s*this\s*,",
        r"\1::\2(this as *mut \1,", text)
    new, n2 = re.subn(
        r"\b(MapClass|GadgetClass)::([A-Za-z_0-9]+)\(\s*this\s*\)",
        r"\1::\2(this as *mut \1)", new)
    return new


def widen_display_fields(text: str) -> str:
    m = re.search(r"(pub struct DisplayClass \{\n)(.*?)(\n\}\n)", text, re.S)
    if not m:
        raise SystemExit("patch_display_td: DisplayClass block not found")
    body = m.group(2)
    body = re.sub(r"^    ([A-Za-z_][A-Za-z0-9_]*):", r"    pub \1:", body, flags=re.M)
    return text[:m.start()] + m.group(1) + body + m.group(3) + text[m.end():]


def fix_big_default(text: str) -> str:
    # Pipe/Straw carry [u8; 65536] buffers: std has no Default for
    # arrays that large, and every use zero-initialises instead.
    for name in ("Pipe", "Straw", "BufferPipe", "BufferStraw"):
        text = re.sub(r"#\[derive\(Copy, Clone, Default\)\]\n(pub struct %s \{)" % name,
                      r"#[derive(Copy, Clone)]\n\1", text)
    return text


ATTACK_OLD = """                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_STAY_ATTACK, wsmall)
                        });
                    }
                }
                __v if __v == (ActionType_ACTION_HARVEST as i32) => {"""
ATTACK_NEW = """                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_STAY_ATTACK, wsmall)
                        });
                    } else {
                        (unsafe {
                            MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_ATTACK, wsmall)
                        });
                    }
                }
                __v if __v == (ActionType_ACTION_HARVEST as i32) => {"""


def fix_default_literals(text: str) -> str:
    # Manual Default impls with struct literals miss the flattened
    # prefix fields; the zeroed form (used by the other structs) is
    # exactly the C++ value-initialised state for these PODs.
    pat = re.compile(
        r"impl Default for ([A-Za-z0-9_]+) \{\n"
        r"    fn default\(\) -> Self \{\n"
        r"        unsafe \{\n"
        r"            \1 \{.*?\n            \}\n"
        r"        \}\n    \}\n\}\n", re.S)
    def repl(m):
        return ("impl Default for %s {\n"
                "    fn default() -> Self {\n"
                "        unsafe { std::mem::zeroed() }\n"
                "    }\n}\n" % m.group(1))
    text, n = pat.subn(repl, text)
    return text


def fix_big_array_defaults(text: str) -> str:
    # Strip `, Default` derives from structs carrying arrays > 32
    # (std has no Default impl for those; uses zero-initialise).
    out = []
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i]
        m = re.match(r"#\[derive\(Copy, Clone, Default\)\]$", line)
        if m and i + 1 < len(lines):
            # scan struct body for a big array field
            big = False
            j = i + 1
            if "struct " in lines[j]:
                depth = lines[j].count("{") - lines[j].count("}")
                j += 1
                while j < len(lines) and depth > 0:
                    depth += lines[j].count("{") - lines[j].count("}")
                    for mm in re.finditer(r";\s*(\d+)\]", lines[j]):
                        if int(mm.group(1)) > 32:
                            big = True
                    j += 1
            if big:
                line = "#[derive(Copy, Clone)]"
        out.append(line)
        i += 1
    return "\n".join(out)



def fix_operator_index_bounds(text: str) -> str:
    # Fix unchecked Data.offset in operator_index_6/7 for VectorClass_CellClass_.
    # Precondition: index must be in [0, Count_) for valid access.
    # On out-of-range, return pointer to static zeroed CellClass to avoid OOB deref.
    old6 = """    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        return &mut (*(*this).Data.offset((index) as isize));
    }"""
    new6 = """    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, Count_) for valid cell access.
        if index < 0 || index >= (*this).Count_ {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &mut ZERO_CELL;
        }
        return &mut (*(*this).Data.offset((index) as isize));
    }"""
    old7 = """    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        return &(*(*this).Data.offset((index) as isize));
    }"""
    new7 = """    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, Count_) for valid cell access.
        if index < 0 || index >= (*this).Count_ {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &ZERO_CELL;
        }
        return &(*(*this).Data.offset((index) as isize));
    }"""
    if old6 not in text:
        raise SystemExit("patch_display_td: operator_index_6 pattern not found")
    if old7 not in text:
        raise SystemExit("patch_display_td: operator_index_7 pattern not found")
    text = text.replace(old6, new6)
    text = text.replace(old7, new7)
    return text

def main() -> None:
    text = Path(sys.argv[1]).read_text()
    text = fix_big_default(text)
    text = fix_flatten(text)
    for _name in BASES:
        text = dedupe_struct_fields(text, _name)
    text = widen_display_fields(text)
    text = fix_trailing_commas(text)
    text = fix_switch(text)
    # TD output has no BufferPipe object_unsafe site (TD Init_Theater
    # writes via CCFileClass/Fading_Table_Name); apply only if present.
    if BUFFERPIPE_OLD in text:
        text = replace_once(text, BUFFERPIPE_OLD, BUFFERPIPE_NEW,
                            "the BufferPipe object_unsafe")
    text = fix_base_calls(text)
    if ATTACK_OLD in text:
        text = replace_once(text, ATTACK_OLD, ATTACK_NEW, "the ATTACK fallthrough")
    nomove_old = """                        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, mouse_type, wsmall) });
                    }
                }
                _ => {"""
    nomove_new = """                        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, mouse_type, wsmall) });
                    } else {
                        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_MOVE, wsmall) });
                    }
                }
                _ => {"""
    if nomove_old in text:
        text = replace_once(text, nomove_old, nomove_new, "the shadow NOMOVE fallthrough")

    text = fix_default_literals(text)
    text = fix_big_array_defaults(text)
    text = fix_operator_index_bounds(text)
    crt_pat = re.compile(
        r"Box::new\(\[\s*\(\(\*Theaters_\d+_get_mut\(\)\)\s*\[(.*?)\]\s*\.Root\s*\.as_ptr\(\)\)\s*\.into\(\),\s*\]\s*\)",
        re.S)
    text, n_crt = crt_pat.subn(
        r"Box::new([CrtArg::Str(((*Theaters_76_get_mut())[\1].Root.as_ptr()))])", text)
    if n_crt < 1:
        raise SystemExit(f"patch_display_td: sprintf Root args {n_crt}")
    for fname in ("Redraw_Icons", "Redraw_Shadow", "Redraw_Shadow_Rects",
                  "Good_Reinforcement_Cell",
                  "Mouse_Right_Press", "Mouse_Left_Up", "Mouse_Left_Release",
                  "Mouse_Left_Press", "Mouse_Left_Held"):
        text, n = re.subn(r"^unsafe fn %s\(" % fname,
                          r"pub unsafe fn %s(" % fname, text, flags=re.M)
        if n > 1:
            raise SystemExit("patch_display_td: widen %s found %d" % (fname, n))
    for fname in ("Action", "Selection_At_Mouse", "Command_Object"):
        old = "impl DisplayClass_TacticalClass {\nunsafe fn %s(" % fname
        if old in text:
            text = text.replace(old, "impl DisplayClass_TacticalClass {\npub unsafe fn %s(" % fname, 1)
    resize_old = re.compile(
        r"let mut __p: \*mut CellClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*__p")
    resize_new = ("let __p: *mut CellClass = (*this).Data.offset(i as isize);\n"
                    "std::ptr::write(__p, std::mem::zeroed());\n"
                    "(*__p).Owner = HousesType_HOUSE_NONE;\n"
                    "(*__p).InfType = HousesType_HOUSE_NONE;\n"
                    "(*__p).Overlay = OverlayType_OVERLAY_NONE;\n"
                    "(*__p).Smudge = SmudgeType_SMUDGE_NONE;\n"
                    "(*__p).ClearToMoveResult = true;\n"
                    "(*__p).SpotFree = [true; 5];")
    text, n = resize_old.subn(resize_new, text)
    if n != 1:
        raise SystemExit("patch_display_td: CellClass Resize loop found %d" % n)
    for sname in ("VectorClass_CellClass_",
                  "DynamicVectorClass_ObjectClass_ptr_",
                  "DynamicVectorArrayClass_ObjectClass_ptr__20__0_",
                  "DynamicVectorClass_const_ObjectTypeClass_ptr_"):
        mm = re.search(r"(pub struct %s \{\n)(.*?)(\n\}\n)" % sname, text, re.S)
        if mm:
            body = re.sub(r"^    ([A-Za-z_][A-Za-z0-9_]*):", r"    pub \1:", mm.group(2), flags=re.M)
            text = text[:mm.start()] + mm.group(1) + body + mm.group(3) + text[mm.end():]
    if "impl Default for LogicClass" not in text:
        text += ("\nimpl Default for LogicClass {\n"
                 "    fn default() -> Self { unsafe { std::mem::zeroed() } }\n}\n")
    # TheaterData is MFCD* in the stub; TD assigns `new MixFileClass`.
    text = text.replace(
        "let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));\n                MixFileClass::construct(__p, (fullname.as_mut_ptr()).cast_const());",
        "let mut __p: *mut MFCD = Box::leak(Box::new(std::mem::zeroed()));\n                MixFileClass::construct(__p as *mut MixFileClass, (fullname.as_mut_ptr()).cast_const());")
    # TRIG%d snprintf site -> dedicated helper (see lib.rs).
    text = text.replace("""cnc_snprintf(
                (*buf_234_get_mut()).as_mut_ptr()
                    as *mut c_char,
                ::std::mem::size_of::<[c_char; 32]>() as usize,
                c"TRIG%d".as_ptr() as *const c_char,
                ((*this).Id),
            )""", """cnc_snprintf_trig(
                (*buf_234_get_mut()).as_mut_ptr()
                    as *mut c_char,
                ::std::mem::size_of::<[c_char; 32]>() as usize,
                ((*this).Id),
            )""")
    # TD RemapTables is [HOUSE_COUNT][3][256] (RA: [..][16][256]); the
    # One_Time ghost-colour copy indexes ((hindex+11)*16) into the last
    # row, which C++ flat-overflows but Rust bounds-checks. Flatten.
    _flat_dst = ("let _dst: *mut c_void = ((*RemapTables_121_get_mut()).as_mut_ptr() as *mut u8)"
                 ".add(((hindex as usize) * 3 + (fade as usize)) * 256"
                 " + (((hindex as i32) + (11)) * (16)) as usize) as *mut c_void;")
    _flat_src = ("let _src: *const c_void = ((*RemapTables_121_get_mut()).as_mut_ptr() as *mut u8)"
                 ".add(((hindex as usize) * 3 + (fade as usize)) * 256"
                 " + (((0) + (11)) * (16)) as usize) as *const c_void;")
    text, _n = re.subn(r"let _dst: \*mut c_void =\s*\(\(&mut \(\*RemapTables_121_get_mut\(\)\).*?as \*mut c_void\);", _flat_dst, text, flags=re.S)
    if _n != 1:
        raise SystemExit(f"patch_display_td: RemapTables dst {_n}")
    text, _n = re.subn(r"let _src: \*const c_void =\s*\(\(&mut \(\*RemapTables_121_get_mut\(\)\).*?as \*const c_void\);", _flat_src, text, flags=re.S)
    if _n != 1:
        raise SystemExit(f"patch_display_td: RemapTables src {_n}")
    # hindex==0 makes dst==src (identical ranges): ptr::copy, not
    # copy_nonoverlapping, or debug UB checks abort in One_Time.
    # Pinned: Mem_Copy size is cnc_long (i32), so plain `16`
    # (pre-pin: `16_i64`).
    _n = text.count("Mem_Copy_0(_dst, _src, 16)")
    if _n != 1:
        raise SystemExit(f"patch_display_td: remap self-copy sites {_n}")
    text = text.replace("Mem_Copy_0(_dst, _src, 16)",
                        "std::ptr::copy(_src as *const u8, _dst as *mut u8, 16)")
    # Last row (hindex=HOUSE_COUNT-1, fade=2) flat-overflows the
    # allocation by 80 bytes in C++ (into adjacent BSS); guard the
    # copy so the Rust static is not corrupted.
    _guard_pat = re.compile(
        r"let _dst: \*mut c_void =.*?std::ptr::copy\(_src as \*const u8, _dst as \*mut u8, 16\)", re.S)
    _guarded = ("let _base = (*RemapTables_121_get_mut()).as_mut_ptr() as *mut u8;\n"
                "                            let _row = ((hindex as usize) * 3 + (fade as usize)) * 256;\n"
                "                            let _doff = _row + (((hindex as i32) + (11)) * (16)) as usize;\n"
                "                            let _soff = _row + (((0) + (11)) * (16)) as usize;\n"
                "                            if _doff + 16 <= 7680 { std::ptr::copy(_base.add(_soff), _base.add(_doff), 16) }")
    text, _n = _guard_pat.subn(_guarded, text)
    if _n != 1:
        raise SystemExit(f"patch_display_td: remap guard {_n}")
    # Init_Theater copies 768 bytes between 256-byte palette buffers
    # (stub DummyIconset / PaletteClass::Data[256]); in Rust that
    # overflows into adjacent statics (zeroing ShadowShapes_132).
    # Clamp to the allocation size; compared state (Data[256]) is
    # identical to the C++ half.
    # Pinned: plain `768` size arg (pre-pin: `768_i64`); the prepare
    # UB guard already clamps the C++ side to 256, so 0 sites is normal.
    _n = text.count("Mem_Copy_0(_dst, _src, 768)")
    if _n not in (0, 2):
        raise SystemExit(f"patch_display_td: 768 sites {_n}")
    text = text.replace("Mem_Copy_0(_dst, _src, 768)", "Mem_Copy_0(_dst, _src, 256)")
    # TD-only extern global (DISPLAY.CPP:134) has uses but no definition:
    # supply the LazyCell static the lowering expects.
    if "TheaterIcons_250" in text and "static mut TheaterIcons_250" not in text:
        text += ("\nstatic mut TheaterIcons_250: std::cell::LazyCell<*mut MixFileClass> =\n"
                 "    std::cell::LazyCell::new(|| std::ptr::null_mut());\n")
    # TD stub's const-ObjectClass* overload was dropped; the non-const
    # twin (_272) is identical for the recorder closure.
    text = text.replace("Best_Object_Action_259((object).cast_const())",
                        "Best_Object_Action_272(object)")
    # Shadow NOMOVE fallthrough: empty CurrentObject falls into the
    # default arm (Set_Default_Mouse CAN_MOVE) in C++; the match
    # lowering drops it. Restore the else branch.
    _nomove_old = ("(unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, mouse_type, wwsmall) });\n"
                   "                    }\n"
                   "                }\n"
                   "                _ => {")
    _nomove_new = ("(unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, mouse_type, wwsmall) });\n"
                   "                    } else {\n"
                   "                        (unsafe { MapClass::Set_Default_Mouse(this as *mut MapClass, MouseType_MOUSE_CAN_MOVE, wwsmall) });\n"
                   "                    }\n"
                   "                }\n"
                   "                _ => {")
    if _nomove_old in text:
        text = text.replace(_nomove_old, _nomove_new, 1)
    else:
        raise SystemExit("patch_display_td: shadow NOMOVE fallthrough site missing")
    if "switch!" in text or "object_unsafe!" in text:
        raise SystemExit("patch_display_td: leftover runtime macro")
    Path(sys.argv[2]).write_text(text)


if __name__ == "__main__":
    main()
