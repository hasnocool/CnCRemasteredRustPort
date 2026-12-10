#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``MAPSEL.CPP``
translation needs.

What cpp2rust leaves for this post-pass:

1. **The flattened buffer base.** ``GraphicBufferClass`` is emitted as an
   empty struct; the shipped ``GraphicViewPortClass`` region
   (``Width``/``Height``/``Pixels``/``CNC_ID``) is restored ahead of it,
   matching the C++ layout, and buffer-to-viewport references are cast at
   the viewport call sites (the prefix layout makes the cast sound).
2. **The delegating buffer constructors** are emitted empty; they are
   restored to the shipped bodies (set the dimensions, take the next
   recorder id, allocate the pixels), and a ``Drop`` impl records the
   shipped destructor's ``EV_DeleteBuffer`` (the pixels are the
   translator's leaked vec, as ``CNC_Ensure`` already leaves them).
3. **The frame switch** is emitted as ``switch!(match ...)`` with the
   C++ case-23 fallthrough into case 35 lost and ``break;`` arm bodies
   that would break the enclosing loop. The fallthrough is restored by
   duplicating the case-35 body into case 23 and dropping the breaks.
4. Small translator artefacts: the ``register_static_destructor`` calls
   (empty closures), the counter ``prefix_inc`` dereference, the
   ternary C-string cast for the country shape names, the shared-ref
   moves in the statics-touch list, and ``cnc_strstr`` (no shim exists;
   the appendix supplies it).

Usage: patch_mapsel_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_mapsel_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def assert_shape(text: str) -> None:
    required = (
        (r"pub unsafe fn Map_Selection_\d+\(", "Map_Selection is missing"),
        (r"pub unsafe fn Print_Statistics_\d+\(", "Print_Statistics is missing"),
        (r"pub unsafe fn Cycle_Call_Back_Delay_\d+\(", "Cycle_Call_Back_Delay is missing"),
        (r"pub unsafe fn LowMedHiStr_\d+\(", "LowMedHiStr is missing"),
        (r"pub unsafe fn Bit_It_In_Scale_\d+\(", "Bit_It_In_Scale is missing"),
        (r"pub unsafe fn Bit_It_In_\d+\(", "Bit_It_In is missing"),
        (r"pub struct countrylist \{", "the countrylist table is missing"),
        (r"pub struct GraphicBufferClass \{\}", "the empty buffer struct is missing"),
        (r"switch!\(match frame \{", "the frame switch is missing"),
        (r"__v if __v == 23 => \{", "case 23 is missing"),
        (r"__v if __v == 35 => \{", "case 35 is missing"),
        (r"__v if __v == 36 => \{", "case 36 is missing"),
        (r"register_static_destructor", "the static destructor calls are missing"),
        (r"cnc_strstr", "the strstr calls are missing"),
        (r"pub unsafe fn construct_1\(this: \*mut Self, mut w: i32, mut h: i32\) \{\}",
         "the empty buffer constructor is missing"),
        (r"pub unsafe fn CNC_Player_100_get_mut", "the player static is missing"),
        (r"CNC_MapselTD_EventCode_EV_DeleteBuffer",
         "the delete-buffer event is missing"),
    )
    for pattern, why in required:
        if not re.search(pattern, text):
            raise SystemExit("patch_mapsel_td_output: %s" % why)


BUFFER_FIELDS = """pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Pixels: *mut u8,
    pub CNC_ID: i32,
}"""


def flatten_buffer(text: str) -> str:
    return replace_once(text, "pub struct GraphicBufferClass {}",
                        BUFFER_FIELDS, "the empty GraphicBufferClass struct")


def fix_static_destructors(text: str) -> str:
    pattern = re.compile(r"\s*register_static_destructor\(\|\| \{\n[^}]*\}\);")
    text, count = pattern.subn("", text)
    if count != 4:
        raise SystemExit(
            "patch_mapsel_td_output: expected 4 static destructor calls, "
            "found %d" % count)
    return text


def fix_switch(text: str) -> str:
    # Capture the case-35 body (without its break) and duplicate it into
    # case 23, restoring the shipped fallthrough.
    match = re.search(
        r"__v if __v == 35 => \{([\s\S]*?)\n\s*break;\n\s*\}",
        text)
    if not match:
        raise SystemExit("patch_mapsel_td_output: case 35 body not found")
    body35 = match.group(1)
    # Insert the duplicated body just before the case-23 arm's closing
    # brace: the case-23 arm then runs its own body followed by case
    # 35's, restoring the shipped fallthrough.
    closing = "\n                    }\n                    __v if __v == 35 => {"
    text = replace_once(
        text, closing,
        body35 + closing,
        "the case-23 fallthrough insertion")
    # switch!(match ...) -> match ..., and drop the arm breaks (they
    # would break the enclosing loop, not the switch).
    text = replace_once(text, "switch!(match frame {", "match frame {",
                        "the switch macro")
    text = replace_once(text, "                    _ => {}\n                });",
                        "                    _ => {}\n                }",
                        "the switch closing")
    if text.count("\n                        break;\n") != 2:
        raise SystemExit(
            "patch_mapsel_td_output: expected the two switch breaks, "
            "found %d" % text.count("\n                        break;\n"))
    text = text.replace("\n                        break;\n", "\n")
    return text


def fix_counter(text: str) -> str:
    return replace_once(
        text,
        "((*(*_counter_75_get_mut()).prefix_inc()) & (3))",
        "(((*_counter_75_get_mut()).prefix_inc()) & (3))",
        "the counter prefix_inc dereference")


def fix_country_shape_name(text: str) -> str:
    pattern = re.compile(
        r"\(\*if \(\(house\) == \(HousesType_HOUSE_GOOD as i32\)\) \{\s*"
        r"\(&c\"COUNTRYE\.SHP\" as \*const \[c_char; 13\]\)\s*"
        r"\} else \{\s*"
        r"\(&c\"COUNTRYA\.SHP\" as \*const \[c_char; 13\]\)\s*\}\)\s*\.as_ptr\(\)")
    text, count = pattern.subn(
        '(if ((house) == (HousesType_HOUSE_GOOD as i32)) { '
        'c"COUNTRYE.SHP".as_ptr() } else { c"COUNTRYA.SHP".as_ptr() })',
        text)
    if count != 1:
        raise SystemExit(
            "patch_mapsel_td_output: expected one country-shape ternary, "
            "found %d" % count)
    return text


def fix_statics_touch(text: str) -> str:
    for name in ("SeenBuff_7", "HidPage_8", "SysMemPage_9", "HiddenPage_10"):
        text = replace_once(text, "*%s_get();" % name, "%s_get();" % name,
                            "the %s statics-touch move" % name)
    return text


def fix_ensure_and_return(text: str) -> str:
    count = text.count("CNC_Ensure_82((dest))")
    if count != 2:
        raise SystemExit(
            "patch_mapsel_td_output: expected two CNC_Ensure dest calls, "
            "found %d" % count)
    text = text.replace("CNC_Ensure_82((dest))",
                        "CNC_Ensure_82((dest as *mut GraphicViewPortClass))")
    text = replace_once(
        text, "CNC_Ensure_82(page)",
        "CNC_Ensure_82((page as *mut GraphicViewPortClass))",
        "the Buffer_Put_Pixel ensure cast")
    text = replace_once(text, "    return (page);\n}",
                        "    return (page as *mut GraphicViewPortClass);\n}",
                        "the Set_Logic_Page return")
    return text


RAW_MUT_BUFFERS = (
    "&raw mut (*SeenBuff_7_get_mut())",
    "&raw mut (*HidPage_8_get_mut())",
    "&raw mut (*SysMemPage_9_get_mut())",
    "&raw mut (*HiddenPage_10_get_mut())",
    "&raw mut (*(*PseudoSeenBuff_11_get_mut()))",
    "&raw mut (*(*TextPrintBuffer_12_get_mut()))",
    "&raw mut (*europe)",
    "&raw mut backpage",
    "&raw mut (*src)",
    "&raw mut (*dest)",
    "&raw mut (*page)",
)

REF_BUFFERS = (
    "&mut (*(*PseudoSeenBuff_11_get_mut()))",
    "&mut (*SysMemPage_9_get_mut())",
    "&mut (*europe)",
    "&mut backpage",
)

CALLERS = ("Blit_9(", "Blit_10(", "Animate_Frame_39(", "Set_Logic_Page_63(")


def cast_buffers(text: str) -> str:
    # The translator already cast some buffer references to
    # `*mut GraphicBufferClass`; where the parameter is the viewport
    # (the seen page), that cast is retargeted, and the blanket cast
    # below skips references that already carry a cast.
    seen_cast = re.compile(
        r"\(&raw mut \(\*SeenBuff_7_get_mut\(\)\)\s*as \*mut GraphicBufferClass\)")
    text, seen_count = seen_cast.subn(
        "(&raw mut (*SeenBuff_7_get_mut()) as *mut GraphicViewPortClass)",
        text)
    if seen_count < 1:
        raise SystemExit(
            "patch_mapsel_td_output: the seen-page cast is missing")
    for expr in RAW_MUT_BUFFERS:
        cast = "(%s as *mut GraphicBufferClass as *mut GraphicViewPortClass)" % expr
        text = re.sub(re.escape(expr) + r"(?!\s+as \*mut GraphicBufferClass\))",
                      cast.replace("\\", "\\\\"), text)
    # The backpage local's constructor takes the buffer pointer, not
    # the viewport: undo the blanket cast at that one call site.
    text = replace_once(
        text,
        "GraphicBufferClass::construct_1((&raw mut backpage as *mut GraphicBufferClass as *mut GraphicViewPortClass),",
        "GraphicBufferClass::construct_1(&raw mut backpage,",
        "the backpage constructor cast")
    for expr in REF_BUFFERS:
        cast = "(%s as *mut GraphicBufferClass as *mut GraphicViewPortClass)" % expr
        out = []
        pos = 0
        while True:
            idx = text.find(expr, pos)
            if idx < 0:
                out.append(text[pos:])
                break
            window = text[max(0, idx - 400):idx]
            nearest = None
            nearest_at = -1
            for caller in CALLERS:
                at = window.rfind(caller)
                if at > nearest_at:
                    nearest_at = at
                    nearest = caller
            out.append(text[pos:idx])
            if nearest in ("Blit_9(", "Blit_10("):
                out.append(cast)
            else:
                out.append(expr)
            pos = idx + len(expr)
        text = "".join(out)
    return text


CTOR_1_OLD = "    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {}"
CTOR_1_NEW = """    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pixels = std::ptr::null_mut();
        (*this).CNC_ID = (*CNC_NextBufferId_81_get_mut()).postfix_inc();
        CNC_Ensure_82(this as *mut GraphicViewPortClass);
    }"""
CTOR_2_OLD = """    pub unsafe fn construct_2(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
    ) {
    }"""
CTOR_2_NEW = """    pub unsafe fn construct_2(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
    ) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pixels = std::ptr::null_mut();
        (*this).CNC_ID = (*CNC_NextBufferId_81_get_mut()).postfix_inc();
        CNC_Ensure_82(this as *mut GraphicViewPortClass);
    }"""
CTOR_3_OLD = "    pub unsafe fn construct_3(this: *mut Self, mut w: i32, mut h: i32, mut flags: GBC_Enum) {}"
CTOR_3_NEW = """    pub unsafe fn construct_3(this: *mut Self, mut w: i32, mut h: i32, mut flags: GBC_Enum) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pixels = std::ptr::null_mut();
        (*this).CNC_ID = (*CNC_NextBufferId_81_get_mut()).postfix_inc();
        CNC_Ensure_82(this as *mut GraphicViewPortClass);
    }"""


def fix_buffer_constructors(text: str) -> str:
    text = replace_once(text, CTOR_1_OLD, CTOR_1_NEW,
                        "the two-argument buffer constructor")
    text = replace_once(text, CTOR_2_OLD, CTOR_2_NEW,
                        "the buffer-pointer buffer constructor")
    text = replace_once(text, CTOR_3_OLD, CTOR_3_NEW,
                        "the flags buffer constructor")
    return text


APPENDIX = """
// ---------------------------------------------------------------------------
// What the translation cannot spell: `strstr` (no shim exists), the
// buffer destructor record, and stable names for the crate wrapper.
// ---------------------------------------------------------------------------

/// `strstr` from the C library, for the animation-name table.
pub unsafe fn cnc_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    if haystack.is_null() || needle.is_null() {
        return std::ptr::null_mut();
    }
    let mut nlen: usize = 0;
    while *needle.add(nlen) != 0 {
        nlen += 1;
    }
    if nlen == 0 {
        return haystack as *mut c_char;
    }
    let mut i: usize = 0;
    loop {
        let mut j: usize = 0;
        while j < nlen && *haystack.add(i + j) == *needle.add(j) {
            j += 1;
        }
        if j == nlen {
            return haystack.add(i) as *mut c_char;
        }
        if *haystack.add(i) == 0 {
            return std::ptr::null_mut();
        }
        i += 1;
    }
}

impl Drop for GraphicBufferClass {
    fn drop(&mut self) {
        unsafe {
            CNC_Rec_88(
                (CNC_MapselTD_EventCode_EV_DeleteBuffer as i32),
                self.CNC_ID,
                self.Width,
                self.Height,
                0,
                0,
            );
        }
    }
}

/// The translated statics never run the shipped constructors, so the
/// player object's `Class` back-pointer is wired here (the crate
/// calls this from its reset and house setters).
pub unsafe fn cnc_mapsel_td_init_player() {
    (*CNC_Player_100_get_mut()).Class =
        &raw mut (*CNC_PlayerType_84_get_mut());
}

pub unsafe fn cnc_mapsel_td_record_ptr() -> *const CNC_MapselTD_Record {
    CNC_MapselTD_Record_Get_115()
}

pub unsafe fn cnc_mapsel_td_record_reset() {
    CNC_MapselTD_Record_Reset_116()
}

pub unsafe fn cnc_mapsel_td_set_house(v: i32) {
    CNC_MapselTD_Set_House_117(v)
}

pub unsafe fn cnc_mapsel_td_set_scenario(v: i32) {
    CNC_MapselTD_Set_Scenario_118(v)
}

pub unsafe fn cnc_mapsel_td_set_scen_dir(v: i32) {
    CNC_MapselTD_Set_Scen_Dir_119(v)
}

pub unsafe fn cnc_mapsel_td_set_mouse(x: i32, y: i32) {
    CNC_MapselTD_Set_Mouse_120(x, y)
}

pub unsafe fn cnc_mapsel_td_set_mouse_state(v: i32) {
    CNC_MapselTD_Set_Mouse_State_121(v)
}

pub unsafe fn cnc_mapsel_td_arm_click_after_clears(clears: i32, key: i32) {
    CNC_MapselTD_Arm_Click_After_Clears_122(clears, key)
}

pub unsafe fn cnc_mapsel_td_set_control_q(v: i32) {
    CNC_MapselTD_Set_Control_Q_123(v)
}

pub unsafe fn cnc_mapsel_td_set_countdown(v: i32) {
    CNC_MapselTD_Set_Countdown_124(v)
}

pub unsafe fn cnc_mapsel_td_reset_rng(seed: u32) {
    CNC_MapselTD_Reset_Rng_125(seed)
}

pub unsafe fn cnc_mapsel_td_set_click_pixel(x: i32, y: i32, color: i32) {
    CNC_MapselTD_Set_Click_Pixel_126(x, y, color)
}

pub unsafe fn cnc_mapsel_td_push_key(key: i32) {
    CNC_MapselTD_Push_Key_127(key)
}

pub unsafe fn cnc_mapsel_td_scen_dir() -> i32 {
    CNC_MapselTD_Scen_Dir_128()
}

pub unsafe fn cnc_mapsel_td_scen_var() -> i32 {
    CNC_MapselTD_Scen_Var_129()
}

/// A fresh buffer with the shipped constructor applied.
pub unsafe fn cnc_mapsel_td_new_buffer(w: i32, h: i32) -> *mut GraphicBufferClass {
    let page: *mut GraphicBufferClass =
        Box::leak(Box::new(std::mem::zeroed::<GraphicBufferClass>()));
    GraphicBufferClass::construct_1(page, w, h);
    page
}

/// Release a buffer from `cnc_mapsel_td_new_buffer` (the shipped
/// destructor records the delete; the pixels stay leaked, as the
/// translator's `new unsigned char[]` lowering leaves them).
pub unsafe fn cnc_mapsel_td_free_buffer(page: *mut GraphicBufferClass) {
    if !page.is_null() {
        drop(Box::from_raw(page));
    }
}
"""


def main() -> int:
    if len(sys.argv) != 3:
        print("Usage: patch_mapsel_td_output.py IN.rs OUT.rs")
        return 2
    inp = Path(sys.argv[1])
    out = Path(sys.argv[2])

    text = inp.read_text()
    assert_shape(text)
    text = flatten_buffer(text)
    text = fix_static_destructors(text)
    text = fix_switch(text)
    text = fix_counter(text)
    text = fix_country_shape_name(text)
    text = fix_statics_touch(text)
    text = fix_ensure_and_return(text)
    text = cast_buffers(text)
    text = fix_buffer_constructors(text)
    text = text.rstrip("\n") + "\n" + APPENDIX
    out.write_text(text)
    print("patch_mapsel_td_output: assertions passed, wrote %s" % out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
