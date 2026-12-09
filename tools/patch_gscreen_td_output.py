#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``GScreenClass``
translation needs.

``TIBERIANDAWN/GSCREEN.CPP`` live body is the display base: the constructor,
``One_Time``, the four initialisers, ``Flag_To_Redraw``, ``Input``,
``Add_A_Button``/``Remove_A_Button``, ``Render`` and ``Blit_Display``.

What cpp2rust leaves for this post-pass:

1. **The flattened buffer base.** ``GraphicBufferClass`` is emitted with only
   its ``Buffer`` member; the shipped ``GraphicViewPortClass`` region
   (``Width``/``Height``/``CNC_ID``) is restored ahead of it, matching the C++
   layout.
2. **The constructor spelling.** The only out-of-line buffer constructor is
   ``construct_1``; the ``new GraphicBufferClass(320, 200)`` expression was
   lowered to the removed default-constructor slot ``construct_2``.
3. **The derived-to-base call sites.** ``Get_Width``/``Get_Height``/``Blit``/
   ``Set_Logic_Page`` take a ``GraphicViewPortClass *``; the buffer pointers
   are cast to it.
4. **Published members** for the crate wrapper and the differential harness.

Usage: patch_gscreen_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_gscreen_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


BUFFER_FIELDS = """pub struct GraphicBufferClass {
    // The shipped `GraphicViewPortClass` base, flattened in C++ order.
    pub Width: i32,
    pub Height: i32,
    pub CNC_ID: i32,
    pub Buffer: [c_char; 8],
}"""

APPENDIX = """
// ---------------------------------------------------------------------------
// What the translation cannot spell: the shipped constructor, the state the
// crate wrapper reads, and the harness knobs for the recorders defined in
// `gscreenstub.cpp`.
// ---------------------------------------------------------------------------

impl GScreenClass {
    /// `GSCREEN.CPP:91-95`: the constructor sets both redraw flags.
    pub unsafe fn construct(this: *mut Self) {
        (*this).IsToUpdate = (true as u32);
        (*this).IsToRedraw = (true as u32);
    }
}

pub unsafe fn cnc_gscreen_flags(this: *const GScreenClass) -> i32 {
    ((((*this).IsToUpdate != 0) as i32) | (((*this).IsToRedraw != 0) as i32) << 1)
}

pub unsafe fn cnc_gscreen_set_seen_width(width: i32) {
    (*SeenBuff_1_get_mut()).Width = width;
    (*SeenBuff_1_get_mut()).Height = 200;
}

pub unsafe fn cnc_gscreen_expect_gadget(
    this: *mut GadgetClass, id: u32, kind: u32,
) {
    (*this).CNC_ID = id;
    (*this).CNC_Kind = kind;
}

pub unsafe fn cnc_gscreen_record_ptr() -> *const CNC_GScreen_Record {
    cnc_gscreen_record_get()
}

pub unsafe fn cnc_gscreen_record_reset() {
    cnc_gscreen_record_reset_fn();
}

pub unsafe fn cnc_gscreen_push_key(key: i32) {
    cnc_gscreen_push_key_fn(key);
}

pub unsafe fn cnc_gscreen_push_input(key: i32) {
    cnc_gscreen_push_input_fn(key);
}
"""


def assert_shape(text: str) -> None:
    required = (
        (r"pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;",
         "LEFTPRESS is not the shipped 1"),
        (r"pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;",
         "LEFTRELEASE is not the shipped 4"),
        (r"pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;",
         "RIGHTPRESS is not the shipped 0x10"),
        (r"THEATER_NONE: TheaterType = -1;",
         "THEATER_NONE is not the shipped -1"),
        (r"\b320\b", "the display width is missing"),
        (r"\b200\b", "the display height is missing"),
        (r"impl Default for GScreenClass",
         "the GScreenClass default constructor is missing"),
        (r"pub struct GScreenClass \{",
         "the GScreenClass struct is missing"),
        (r"GadgetClass::Draw_All\(", "Render does not draw the button list"),
        (r"GadgetClass::Add_Tail\(", "Add_A_Button does not link"),
        (r"GadgetClass::Remove\(", "Remove_A_Button does not unlink"),
        (r"GadgetClass::Is_List_To_Redraw\(",
         "Input does not test the list redraw flag"),
        (r"Lepton_To_Cell_\d+\(", "Render does not convert the message width"),
        (r"\* \(24\)", "the icon pixel width is not 24"),
        (r"Keyboard::Check\(\)", "Input does not read the keyboard"),
        (r"Set_Logic_Page_\d+\(", "the logic page is never set"),
        (r"Set_Logic_Page_\d+\(", "the logic page is never restored"),
        (r"GraphicViewPortClass::Blit\(", "Blit_Display does not blit"),
        (r"MouseClass::Draw_Mouse\(", "Blit_Display does not draw the mouse"),
        (r"MouseClass::Erase_Mouse\(", "Blit_Display does not erase the mouse"),
    )
    for pattern, why in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_gscreen_td_output: %s" % why)

    if text.count("GadgetClass::Add_Tail(") != 1:
        raise SystemExit(
            "patch_gscreen_td_output: expected exactly one Add_Tail call")
    if text.count("GadgetClass::Remove(") != 2:
        raise SystemExit(
            "patch_gscreen_td_output: expected exactly two Remove calls")
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_gscreen_td_output: expected exactly one Draw_All call")


def flatten_buffer(text: str) -> str:
    pattern = re.compile(
        r"pub struct GraphicBufferClass \{\n(?:    pub [^\n]*\n)*\}")
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_gscreen_td_output: the GraphicBufferClass struct occurs "
            "%d times, expected once" % len(matches))
    return pattern.sub(BUFFER_FIELDS, text, count=1)


def fix_constructor(text: str) -> str:
    if text.count("pub unsafe fn construct_1(") != 2:
        raise SystemExit(
            "patch_gscreen_td_output: expected the two construct_1 bodies")
    return replace_once(
        text,
        "GraphicBufferClass::construct_2(__p, 320, 200);",
        "GraphicBufferClass::construct_1(__p, 320, 200);",
        "the shadow-page constructor call")


def cast_buffer_calls(text: str) -> str:
    # `Set_Logic_Page(GraphicViewPortClass &)` reached from the two render
    # paths; the return is the previous page, which the unit stores as a base
    # pointer.
    pattern = re.compile(
        r"Set_Logic_Page_(\d+)\(&mut \(\*HidPage_(\d+)_get_mut\(\)\)\)")
    if len(pattern.findall(text)) != 2:
        raise SystemExit(
            "patch_gscreen_td_output: expected two Set_Logic_Page calls, "
            "found %d" % len(pattern.findall(text)))
    text = pattern.sub(
        lambda m: "(Set_Logic_Page_%s(((&raw mut (*HidPage_%s_get_mut()))"
                  " as *mut GraphicBufferClass) as *mut GraphicViewPortClass)"
                  " as *mut GraphicViewPortClass)"
                  % (m.group(1), m.group(2)),
        text)

    # `Blit_Display` reads the buffer through its base and blits it. The width
    # read on the left of the comparison is unaffected; the two reads inside
    # the blit are the ones that need the cast.
    width = re.compile(
        r"&raw mut \(\*HidPage_(\d+)_get_mut\(\)\),\n\s*\)\n\s*\}\);\n"
        r"\s*let _arg6")
    if len(width.findall(text)) != 1:
        raise SystemExit(
            "patch_gscreen_td_output: expected one blit width read")
    text = width.sub(
        lambda m: "((&raw mut (*HidPage_%s_get_mut()))\n"
                  "                            as *mut GraphicBufferClass)"
                  " as *mut GraphicViewPortClass,\n"
                  "                    )\n"
                  "                });\n"
                  "                let _arg6" % m.group(1),
        text)

    height = re.compile(
        r"GraphicViewPortClass::Get_Height\(\n\s*"
        r"&raw mut \(\*HidPage_(\d+)_get_mut\(\)\),")
    if len(height.findall(text)) != 1:
        raise SystemExit(
            "patch_gscreen_td_output: expected one blit height read")
    text = height.sub(
        lambda m: "GraphicViewPortClass::Get_Height(\n"
                  "                        ((&raw mut (*HidPage_%s_get_mut()))\n"
                  "                            as *mut GraphicBufferClass)"
                  " as *mut GraphicViewPortClass," % m.group(1),
        text)

    blit = re.compile(
        r"GraphicViewPortClass::Blit\(\n\s*"
        r"&raw mut \(\*HidPage_(\d+)_get_mut\(\)\),")
    if len(blit.findall(text)) != 1:
        raise SystemExit(
            "patch_gscreen_td_output: expected one blit source")
    text = blit.sub(
        lambda m: "GraphicViewPortClass::Blit(\n"
                  "                    ((&raw mut (*HidPage_%s_get_mut()))\n"
                  "                        as *mut GraphicBufferClass)"
                  " as *mut GraphicViewPortClass," % m.group(1),
        text)
    return text


# The record entry points get stable names; the translated stub numbers them.
RENAMES = (
    (r"CNC_GScreen_Record_Get_\d+", "cnc_gscreen_record_get"),
    (r"CNC_GScreen_Record_Reset_\d+", "cnc_gscreen_record_reset_fn"),
    (r"CNC_GScreen_Push_Key_\d+", "cnc_gscreen_push_key_fn"),
    (r"CNC_GScreen_Push_Input_\d+", "cnc_gscreen_push_input_fn"),
)


def stable_record_names(text: str) -> str:
    for pattern, name in RENAMES:
        if len(re.findall(pattern, text)) < 1:
            raise SystemExit(
                "patch_gscreen_td_output: %r is missing" % pattern)
        text = re.sub(pattern, name, text)
    return text


PUBLISH = (
    ("unsafe fn One_Time(",
     "the One_Time body"),
    ("unsafe fn Init(&mut self, theater: TheaterType)",
     "the Init body"),
    ("unsafe fn Init_Clear(",
     "the Init_Clear body"),
    ("unsafe fn Init_Theater(",
     "the Init_Theater body"),
    ("unsafe fn Init_IO(",
     "the Init_IO body"),
    ("unsafe fn Flag_To_Redraw(&mut self, complete: bool)",
     "the Flag_To_Redraw body"),
    ("unsafe fn Input(&mut self, key: *mut i32",
     "the Input body"),
    ("unsafe fn Add_A_Button(",
     "the Add_A_Button body"),
    ("unsafe fn Remove_A_Button(",
     "the Remove_A_Button body"),
    ("unsafe fn Render(&mut self)",
     "the Render body"),
)


def publish_members(text: str) -> str:
    for old, what in PUBLISH:
        text = replace_once(text, old, "pub " + old, what)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("Usage: patch_gscreen_td_output.py IN.rs OUT.rs")
        return 2
    inp = Path(sys.argv[1])
    out = Path(sys.argv[2])

    text = inp.read_text()
    assert_shape(text)
    text = flatten_buffer(text)
    text = fix_constructor(text)
    text = cast_buffer_calls(text)
    text = stable_record_names(text)
    text = publish_members(text)
    text = text.rstrip("\n") + "\n" + APPENDIX
    out.write_text(text)
    print("patch_gscreen_td_output: assertions passed, wrote %s" % out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
