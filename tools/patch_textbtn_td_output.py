#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``TextButtonClass``
translation needs.

``TIBERIANDAWN/TEXTBTN.CPP`` is 137 own live lines: three constructors,
``Draw_Me``, both ``Set_Text`` overloads, ``Draw_Background`` and
``Draw_Text``. It derives from ``ToggleClass``, which derives from
``ControlClass`` and then ``GadgetClass``. cpp2rust cannot spell concrete
inheritance: the raw translation flattens only the immediate ``ToggleClass``
fields into ``TextButtonClass``, emits a ``Draw_Me`` that calls itself instead
of ``ControlClass::Draw_Me``, and lowers the base initialisers and the closure
globals into ``LazyCell`` references to statics that do not exist.

This pass finishes the flattening and asserts the shipped shape before it
rewrites anything:

1. **The base is flattened, not dropped.** The full shipped prefix --
   ``GadgetClass``'s ``X``, ``Y``, ``Width``, ``Height``, ``IsToRepaint``,
   ``IsSticky``, ``IsDisabled``, ``Flags``, then ``ControlClass``'s ``ID``
   and ``ToggleClass``'s ``IsPressed``/``IsOn``/``IsToggleType`` -- is the
   first field run, and both parameterised constructors initialise it exactly
   as ``ToggleClass(id, x, y, w, h)`` does (``TOGGLE.CPP:62-68`` over
   ``CONTROL.CPP:70-75`` over ``GADGET.CPP:101-117``).
2. **The base call is the base's body.** The recursive ``self.Draw_Me(forced)``
   becomes ``ControlClass::Draw_Me``'s shipped reduction,
   ``GadgetClass::Draw_Me`` over the flattened prefix (``CONTROL.CPP`` with a
   null ``Peer``).
3. **The redraw flag is the base's.** ``self.Flag_To_Redraw()`` becomes
   ``GadgetClass::Flag_To_Redraw`` over the flattened prefix
   (``GADGET.CPP:668-671``).
4. **The shipped widths and values.** ``PrintFlags`` is 16 bits
   (``TextPrintType``), the base fields 32, ``TPF_8POINT`` 0x0002,
   ``TPF_6PT_GRAD`` 0x0006, ``TPF_NOSHADOW`` 0x0010, ``TPF_CENTER`` 0x0100,
   ``TPF_MEDIUM_COLOR`` 0x1000, ``TPF_BRIGHT_COLOR`` 0x2000,
   ``TPF_USE_GRAD_PAL`` 0x4000; ``BOXSTYLE_DIS_RAISED`` 4,
   ``BOXSTYLE_GREEN_DOWN`` 6, ``BOXSTYLE_GREEN_RAISED`` 7,
   ``BOXSTYLE_GREEN_DIS_RAISED`` 9; ``BLACK`` 12, ``DKGREY``/``GREY`` 13,
   ``LTGREY`` 14, ``WHITE`` 15, ``RED`` 8, ``CC_GREEN``/``GREEN`` 3,
   ``TBLACK`` 0.
5. **The closure globals are emitted.** ``LogicPage``/``SeenBuff``,
   ``FontHeight`` and ``FontYSpacing`` survive only as ``LazyCell``
   references. They are spelled here with the shipped initial state, and the
   display, font and string calls route onto the crate's recorders the way
   ``textbtnstub.cpp`` records the sibling button. This game's
   ``Fancy_Text_Print`` takes the shipped colour index, not Red Alert's scheme
   pointer, so the recorder carries `fore` as an integer.

Usage: patch_textbtn_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# Every published field of the flattened button, with the shipped width and
# the class that owns it.
FIELDS = (
    ("X", "i32", "int", "GadgetClass"),
    ("Y", "i32", "int", "GadgetClass"),
    ("Width", "i32", "int", "GadgetClass"),
    ("Height", "i32", "int", "GadgetClass"),
    ("IsToRepaint", "u32", "unsigned:1", "GadgetClass"),
    ("IsSticky", "u32", "unsigned:1", "GadgetClass"),
    ("IsDisabled", "u32", "unsigned:1", "GadgetClass"),
    ("Flags", "u32", "unsigned", "GadgetClass"),
    ("ID", "u32", "unsigned", "ControlClass"),
    ("IsPressed", "u32", "unsigned:1", "ToggleClass"),
    ("IsOn", "u32", "unsigned:1", "ToggleClass"),
    ("IsToggleType", "u32", "unsigned:1", "ToggleClass"),
    ("IsBlackBorder", "u32", "unsigned:1", "TextButtonClass"),
    ("String", "*const c_char", "char const *", "TextButtonClass"),
    ("PrintFlags", "u16", "TextPrintType, unsigned short", "TextButtonClass"),
)

ROOT_OLD = """pub struct TextButtonClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    IsBlackBorder: u32,
    String: *const c_char,
    PrintFlags: u16,
}"""

ROOT_NEW = """pub struct TextButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Flags: u32,

    pub ID: u32,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    pub IsBlackBorder: u32,
    pub String: *const c_char,
    pub PrintFlags: u16,
}"""

# `TOGGLE.CPP:62-68` over `CONTROL.CPP:70-75` over `GADGET.CPP:101-117`, with
# the button's own `ToggleClass(id, x, y, w, h)` arguments. `GadgetClass`'s
# sticky branch re-ORs the same `LEFTPRESS|LEFTRELEASE` pair it was given.
BASE_INIT = """        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (true as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = (((GadgetClass_FlagEnum_LEFTPRESS as i32)
            | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        (*this).ID = id;
        (*this).IsPressed = (false as u32);
        (*this).IsOn = (false as u32);
        (*this).IsToggleType = (false as u32);
"""

DERIVED_INIT = "        (&raw mut (*this).IsBlackBorder).write(0_u32);"

RECURSIVE_DRAW = "if ((unsafe { self.Draw_Me(forced) }) != 0)"
BASE_DRAW = ("if ((unsafe { GadgetClass::Draw_Me("
             "&mut *((self as *mut Self) as *mut GadgetClass), forced) }) != 0)")

FLAG_OLD = "self.Flag_To_Redraw()"
FLAG_NEW = ("GadgetClass::Flag_To_Redraw("
            "&mut *((self as *mut Self) as *mut GadgetClass))")

DEFAULT_CONSTRUCT = """impl TextButtonClass {
pub unsafe fn construct(this: *mut Self) {
        // `TextButtonClass(void) : ToggleClass(0, 0, 0, 0, 0)`, then
        // `X = Y = 0`, `Width = Height = 0`, `IsBlackBorder = 0`,
        // `String = 0`, `PrintFlags = TPF_8POINT`
        // (`TIBERIANDAWN/TEXTBTN.CPP:96-107`).
        (*this).X = 0_i32;
        (*this).Y = 0_i32;
        (*this).Width = 0_i32;
        (*this).Height = 0_i32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (true as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = (((GadgetClass_FlagEnum_LEFTPRESS as i32)
            | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        (*this).ID = 0_u32;
        (*this).IsPressed = (false as u32);
        (*this).IsOn = (false as u32);
        (*this).IsToggleType = (false as u32);
        (*this).IsBlackBorder = 0_u32;
        (*this).String = std::ptr::null();
        (*this).PrintFlags = (anon_0_TPF_8POINT as u16);
    }
}

"""

APPENDIX = r'''
// ---------------------------------------------------------------------------
// The closure globals and definitions. cpp2rust does not emit `LogicPage`,
// `SeenBuff`, `FontHeight` or `FontYSpacing`; it leaves `LazyCell` references
// to statics that do not exist. They are spelled here with the shipped
// initial state, and the display, font and string calls route onto the crate's
// recorders the way `textbtnstub.cpp` records the sibling button.
// ---------------------------------------------------------------------------

static mut TEXTBTN_ON_SEEN_PAGE: bool = true;
static mut TEXTBTN_FONT_HEIGHT: i8 = 12;
static mut TEXTBTN_FONT_Y_SPACING: i32 = 3;

/// The shipped `LogicPage == &SeenBuff` gate. The stub's shipped initial state
/// is the seen buffer (`textbtnstub.cpp`), so one bool is the whole closure.
unsafe fn textbtn_logic_page_is_seen() -> bool {
    TEXTBTN_ON_SEEN_PAGE
}

static mut TEXTBTN_SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut TEXTBTN_OTHER_PAGE: GraphicViewPortClass = GraphicViewPortClass {};

/// The `LogicPage` the border call receives. The shipped global always points
/// at one of the two pages.
unsafe fn textbtn_current_page() -> *mut GraphicViewPortClass {
    if TEXTBTN_ON_SEEN_PAGE {
        &raw mut TEXTBTN_SEEN_BUFF
    } else {
        &raw mut TEXTBTN_OTHER_PAGE
    }
}

/// `0` moves the page away from the seen buffer, anything else back to it.
pub unsafe fn textbtn_set_logic_page_raw(on_seen: i32) {
    TEXTBTN_ON_SEEN_PAGE = on_seen != 0;
}

/// Set the shipped `FontHeight` (a `char`) and `FontYSpacing` (`int`).
pub unsafe fn textbtn_set_font(height: i8, y_spacing: i32) {
    TEXTBTN_FONT_HEIGHT = height;
    TEXTBTN_FONT_Y_SPACING = y_spacing;
}

/// `INLINE.H`'s `Text_String`, routed onto the recorder. The shipped body
/// reads the string tables; the harness pins one deterministic per-id string
/// on both sides.
pub unsafe fn Text_String_9(string: i32) -> *const c_char {
    crate::rec_text_string(string)
}

/// `WIN32LIB/FONT.H`'s `String_Pixel_Width`, routed onto the recorder. The
/// display layer owns the metric; the harness pins one deterministic formula
/// on both sides.
pub unsafe fn String_Pixel_Width_6(string: *const c_char) -> u32 {
    crate::rec_string_pixel_width(string)
}

/// `FUNCTION.H:448`'s renderer, routed onto the recorder. The shipped `fore`
/// is the colour index, an `unsigned`, not a scheme pointer. The call has no
/// varargs at this site; the translation passes an empty array.
pub unsafe fn Fancy_Text_Print_5(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    _varargs: Box<[c_char; 0]>,
) {
    crate::rec_fancy_text_print(text, x, y, fore, back, flag);
}

/// `FUNCTION.H:445`'s `Draw_Box`, routed onto the recorder.
pub unsafe fn Draw_Box_10(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    style: BoxStyleEnum,
    filled: bool,
) {
    crate::rec_draw_box(x, y, w, h, style, filled);
}

/// `WIN32LIB/MOUSE.H`, routed onto the recorders.
pub unsafe fn Conditional_Hide_Mouse_7(x1: i32, y1: i32, x2: i32, y2: i32) {
    crate::rec_hide_mouse(x1, y1, x2, y2);
}

pub unsafe fn Conditional_Show_Mouse_8() {
    crate::rec_show_mouse();
}

/// The display surface's border call, routed onto the recorder.
impl GraphicViewPortClass {
    pub unsafe fn Draw_Rect(
        _this: *mut Self,
        sx: i32,
        sy: i32,
        dx: i32,
        dy: i32,
        color: u8,
    ) {
        crate::rec_draw_rect(sx, sy, dx, dy, color);
    }
}
'''


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit(
            "patch_textbtn_td_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def impl_blocks(text: str, name: str) -> str:
    """Concatenate every `impl <name> { ... }` body (default impls excluded)."""
    bodies = []
    for match in re.finditer(r"impl %s \{" % re.escape(name), text):
        i = match.end() - 1
        depth = 0
        for k in range(i, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    bodies.append(text[i:k])
                    break
    return "\n".join(bodies)


def assert_shape(text: str) -> None:
    """Every member, its overload count and the shipped values, before rewrite."""
    for name in ("TextButtonClass", "ToggleClass", "ControlClass", "GadgetClass",
                 "GraphicViewPortClass"):
        if "pub struct %s {" % name not in text:
            raise SystemExit(
                "patch_textbtn_td_output: %s is missing" % name)

    if ROOT_OLD not in text:
        raise SystemExit(
            "patch_textbtn_td_output: the TextButtonClass shape changed")

    members = impl_blocks(text, "TextButtonClass")
    for method, count in (("construct_1", 1), ("construct_2", 1),
                          ("Set_Text_5", 1), ("Set_Text_6", 1),
                          ("Draw_Background", 1), ("Draw_Text", 1),
                          ("Draw_Me", 1), ("Set_Style", 1)):
        seen = len(re.findall(r"unsafe fn %s\(" % method, members))
        if seen != count:
            raise SystemExit(
                "patch_textbtn_td_output: TextButtonClass::%s appears %d "
                "times, expected %d" % (method, seen, count))

    if not re.search(r"pub unsafe fn construct_1\(\s*this: \*mut Self,"
                     r"\s*mut id: u32,\s*mut text: \*const c_char,"
                     r"\s*mut style: u16,\s*mut x: i32,\s*mut y: i32,"
                     r"\s*mut w: i32,\s*mut h: i32,"
                     r"\s*mut blackborder: i32,", members):
        raise SystemExit(
            "patch_textbtn_td_output: the char-pointer constructor "
            "signature changed")
    if not re.search(r"pub unsafe fn construct_2\(\s*this: \*mut Self,"
                     r"\s*mut id: u32,\s*mut text: i32,"
                     r"\s*mut style: u16,\s*mut x: i32,\s*mut y: i32,"
                     r"\s*mut w: i32,\s*mut h: i32,"
                     r"\s*mut blackborder: i32,", members):
        raise SystemExit(
            "patch_textbtn_td_output: the text-id constructor signature "
            "changed")

    for constant, value in (("anon_0_TPF_8POINT", "2"),
                            ("anon_0_TPF_6PT_GRAD", "6"),
                            ("anon_0_TPF_NOSHADOW", "16"),
                            ("anon_0_TPF_CENTER", "256"),
                            ("anon_0_TPF_MEDIUM_COLOR", "4096"),
                            ("anon_0_TPF_BRIGHT_COLOR", "8192"),
                            ("anon_0_TPF_USE_GRAD_PAL", "16384")):
        if ("pub const %s: anon_0 = %s;" % (constant, value)) not in text:
            raise SystemExit(
                "patch_textbtn_td_output: %s is not %s "
                "(DEFINES.H:1893)" % (constant, value))
    for constant, value in (("BoxStyleEnum_BOXSTYLE_DOWN", "0"),
                            ("BoxStyleEnum_BOXSTYLE_RAISED", "1"),
                            ("BoxStyleEnum_BOXSTYLE_DIS_RAISED", "4"),
                            ("BoxStyleEnum_BOXSTYLE_GREEN_DOWN", "6"),
                            ("BoxStyleEnum_BOXSTYLE_GREEN_RAISED", "7"),
                            ("BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED", "9"),
                            ("BoxStyleEnum_BOXSTYLE_COUNT", "12")):
        if ("pub const %s: BoxStyleEnum = %s;" % (constant, value)) not in text:
            raise SystemExit(
                "patch_textbtn_td_output: %s is not %s "
                "(DEFINES.H:1758)" % (constant, value))
    for constant, value in (("ColorType_TBLACK", "0"),
                            ("ColorType_GREEN", "3"),
                            ("ColorType_RED", "8"),
                            ("ColorType_BLACK", "12"),
                            ("ColorType_GREY", "13"),
                            ("ColorType_LTGREY", "14"),
                            ("ColorType_WHITE", "15")):
        if ("pub const %s: ColorType = %s;" % (constant, value)) not in text:
            raise SystemExit(
                "patch_textbtn_td_output: %s is not %s (WWSTD.H)"
                % (constant, value))

    for token in ("Text_String_9", "Set_Text_6", "resize", "IsBlackBorder",
                  "IsPressed", "IsOn", "IsDisabled", "String_Pixel_Width_6",
                  "FontHeight_4", "FontYSpacing_3", "Fancy_Text_Print_5",
                  "Draw_Box_10", "LogicPage_1", "SeenBuff_2",
                  "Conditional_Hide_Mouse_7", "Conditional_Show_Mouse_8",
                  "Box::new([])", "TPF_USE_GRAD_PAL", "TPF_BRIGHT_COLOR",
                  "TPF_MEDIUM_COLOR", "TPF_6PT_GRAD", "TPF_NOSHADOW",
                  "ColorType_GREEN", "(self.Width) >> (1)", "((self.Y) + (1))",
                  "((self.X) - (1))", "((self.Y) + (self.Height))",
                  "wrapping_add(8_u32)"):
        if token not in text:
            raise SystemExit(
                "patch_textbtn_td_output: the source no longer reaches %r"
                % token)

    for legacy in ("TPF_RIGHT", "Buffer", "RemapControlType"):
        if legacy in text:
            raise SystemExit(
                "patch_textbtn_td_output: the text button does not reach %r"
                % legacy)

    if "(text) != (0)" not in members:
        raise SystemExit(
            "patch_textbtn_td_output: the TXT_NONE guard changed")
    if "self.String = text;" not in members:
        raise SystemExit(
            "patch_textbtn_td_output: Set_Text(char const *) no longer "
            "stores the text")
    if "(*this).Set_Text_6(text, false)" not in members:
        raise SystemExit(
            "patch_textbtn_td_output: the text-id constructor no longer "
            "calls Set_Text(text, false)")
    if RECURSIVE_DRAW not in members:
        raise SystemExit(
            "patch_textbtn_td_output: the recursive Draw_Me call is absent; "
            "the raw translation shape changed")
    if FLAG_OLD not in members:
        raise SystemExit(
            "patch_textbtn_td_output: the Flag_To_Redraw call is absent")


def flatten_base(text: str) -> str:
    """Replace the immediate-base struct body and initialise the full prefix."""
    if ROOT_OLD not in text:
        raise SystemExit(
            "patch_textbtn_td_output: no TextButtonClass body to flatten")
    text = text.replace(ROOT_OLD, ROOT_NEW, 1)

    count = text.count(DERIVED_INIT)
    if count != 2:
        raise SystemExit(
            "patch_textbtn_td_output: the constructors' member initialisers "
            "appear %d times, expected 2" % count)
    text = text.replace(DERIVED_INIT, BASE_INIT + DERIVED_INIT)

    if RECURSIVE_DRAW not in text:
        raise SystemExit(
            "patch_textbtn_td_output: no base Draw_Me call to flatten")
    text = text.replace(RECURSIVE_DRAW, BASE_DRAW, 1)

    control_old = ("unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {\n"
                   "        return (unsafe { self.Draw_Me(forced) });\n"
                   "    }")
    control_new = ("pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {\n"
                   "        return (unsafe { GadgetClass::Draw_Me("
                   "&mut *((self as *mut Self) as *mut GadgetClass), forced) });\n"
                   "    }")
    if control_old not in text:
        raise SystemExit(
            "patch_textbtn_td_output: the ControlClass base body shape "
            "changed")
    text = text.replace(control_old, control_new, 1)

    if FLAG_OLD not in text:
        raise SystemExit(
            "patch_textbtn_td_output: no Flag_To_Redraw call to flatten")
    text = text.replace(FLAG_OLD, FLAG_NEW, 1)

    if "self.Draw_Me(forced)" in text:
        raise SystemExit(
            "patch_textbtn_td_output: a recursive self call survived (the "
            "ControlClass impl's dead body must not be reached)")
    return text


def rewrite_globals(text: str) -> str:
    replacements = (
        ("(*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))",
         "TEXTBTN_FONT_HEIGHT"),
        ("(*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_3))",
         "TEXTBTN_FONT_Y_SPACING"),
    )
    for old, new in replacements:
        if old not in text:
            raise SystemExit(
                "patch_textbtn_td_output: the closure global %r is absent"
                % old)
        text = text.replace(old, new)

    page = re.compile(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut LogicPage_1\)\)\s*"
        r"==\s*\(&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut "
        r"SeenBuff_2\)\)\s*as \*mut GraphicViewPortClass\)\)")
    text, count = page.subn("textbtn_logic_page_is_seen())", text)
    if count != 2:
        raise SystemExit(
            "patch_textbtn_td_output: the LogicPage gate appears %d times, "
            "expected 2" % count)

    page_ref = "(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))"
    if page_ref not in text:
        raise SystemExit(
            "patch_textbtn_td_output: the LogicPage argument shape changed")
    text = text.replace(page_ref, "textbtn_current_page()")
    if "LazyCell" in text:
        raise SystemExit(
            "patch_textbtn_td_output: a LazyCell reference survived")
    return text


def publish_methods(text: str) -> str:
    """The shipped methods must be callable from the crate wrapper."""
    for name in ("construct", "construct_1", "construct_2", "Set_Text_5",
                 "Set_Text_6", "Draw_Background", "Draw_Text", "Draw_Me",
                 "Set_Style"):
        text = re.sub(r"\nunsafe fn %s\(" % re.escape(name),
                      "\npub unsafe fn %s(" % name, text)
        if not re.search(r"pub unsafe fn %s\(" % re.escape(name), text):
            raise SystemExit(
                "patch_textbtn_td_output: %s was not published" % name)
    return text


def add_default_constructor(text: str) -> str:
    if "pub unsafe fn construct(this: *mut Self)" in text:
        return text
    anchor = "impl Default for TextButtonClass {"
    if anchor not in text:
        raise SystemExit(
            "patch_textbtn_td_output: the TextButtonClass Default impl is "
            "missing")
    return text.replace(anchor, DEFAULT_CONSTRUCT + anchor, 1)


def add_appendix(text: str) -> str:
    if "pub unsafe fn textbtn_set_font" in text:
        return text
    anchor = "\npub unsafe fn __cpp2rust_init_globals() {}"
    if anchor not in text:
        raise SystemExit(
            "patch_textbtn_td_output: the translation's tail is missing")
    return text.replace(anchor, APPENDIX + anchor, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten_base(text)
    text = rewrite_globals(text)
    text = publish_methods(text)
    text = add_default_constructor(text)
    text = add_appendix(text)

    if re.search(r"\blibc::", text):
        raise SystemExit(
            "patch_textbtn_td_output: a libc-qualified name survived")
    for field, width, _, owner in FIELDS:
        if not re.search(r"\n\s*pub %s: %s," % (re.escape(field),
                                                re.escape(width)),
                         struct_body(text, "TextButtonClass")):
            raise SystemExit(
                "patch_textbtn_td_output: the flattened field %s (%s) is "
                "not %s" % (field, owner, width))

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(
            "patch_textbtn_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_textbtn_td_output: %d bytes written to %s"
          % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
