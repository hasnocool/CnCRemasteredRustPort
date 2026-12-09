#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `StaticButtonClass` translation needs.

`REDALERT/STATBTN.CPP` is 82 own live lines: `StaticButtonClass`'s two
constructors, `Draw_Me`, `Set_Text`, `Draw_Background` and `Draw_Text`. It
derives from `GadgetClass`, and cpp2rust cannot spell concrete inheritance: the
raw translation drops the base fields from `StaticButtonClass` and its
constructors, emits a `Draw_Me` that calls itself recursively instead of the
base, and lowers `new(&Background) Buffer(Width*Height)` into a leaked `Buffer`
that never reaches `Background`. The normaliser flattens the base fields into
the derived struct and drops the `GadgetClass for StaticButtonClass` trait impl;
this pass finishes the flattening and asserts the shipped shape before it
rewrites anything:

1. **The base is flattened, not dropped.** `GadgetClass`'s `X`, `Y`, `Width`,
   `Height`, `IsToRepaint`, `IsSticky`, `IsDisabled`, `Flags` are the first
   fields, and `construct_1` must initialise them exactly as
   `GadgetClass(x, y, w, h, 0)` does (`REDALERT/GADGET.CPP:109-117`).
2. **The default constructor is restored.** The shipped
   `StaticButtonClass(void)` is `GadgetClass(0, 0, 0, 0, FlagEnum(0))`,
   `String(NULL)`, `PrintFlags(TPF_8POINT)`; the translation emitted it only as
   a `DefaultConstructibleUnsafe` impl the normaliser drops.
3. **The base call is the base's body.** The recursive `self.Draw_Me(forced)`
   becomes `GadgetClass::Draw_Me` applied to the flattened prefix
   (`REDALERT/GADGET.CPP:423-431`).
4. **The placement new reaches `Background`.** The shipped
   `new(&Background) Buffer(Width*Height)` is a placement construction into the
   member; the translation leaks a temporary. The rewrite constructs into
   `self.Background`, which is what `Get_Buffer()` afterwards reads.
5. **The shipped widths and values.** `PrintFlags` is 16 bits
   (`TextPrintType`), the base fields 32, and `TPF_8POINT`/`TPF_CENTER`/
   `TPF_RIGHT` are 0x0002 / 0x0100 / 0x0200.
6. **The closure globals are emitted.** `LogicPage`/`SeenBuff` are not emitted;
   `FontHeight`, `FontYSpacing` and `GadgetClass::ColorScheme` survive only as
   `LazyCell` references to statics that do not exist. They are spelled here,
   and the display calls route onto the crate's recorders the way
   `txtlabelstub.h` routes its printers.
7. **`Buffer`'s missing constructors are spelled.** cpp2rust declares
   `Buffer` but its constructors live in the stub TU. The Rust model carries
   the same pointer/size contract (`Get_Buffer` non-null iff allocated,
   `Get_Size` = the requested size); the memory itself is display-layer work.

Usage: patch_statbtn_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# Every published field of the flattened button, with the shipped width.
FIELDS = (
    ("X", "i32", "int"),
    ("Y", "i32", "int"),
    ("Width", "i32", "int"),
    ("Height", "i32", "int"),
    ("IsToRepaint", "u32", "unsigned:1"),
    ("IsSticky", "u32", "unsigned:1"),
    ("IsDisabled", "u32", "unsigned:1"),
    ("Flags", "u32", "unsigned"),
    ("Background", "Buffer", "Buffer"),
    ("String", "*mut c_char", "char *"),
    ("PrintFlags", "u16", "TextPrintType, unsigned short"),
)

# The `RemapControlType` fields and their shipped widths (`DEFINES.H:3498`).
REMAP_FIELDS = (
    ("BrightColor", "u8"),
    ("Color", "u8"),
    ("RemapTable", "[u8; 256]"),
    ("FontRemap", "[u8; 16]"),
    ("Shadow", "u8"),
    ("Background", "u8"),
    ("Corners", "u8"),
    ("Highlight", "u8"),
    ("Box", "u8"),
    ("Bright", "u8"),
    ("Underline", "u8"),
    ("Bar", "u8"),
)

# The recursive spelling the raw translation emits for the base call.
RECURSIVE_BASE_CALL = "self.Draw_Me(forced)"
BASE_CALL = ("GadgetClass::Draw_Me(&mut *((self as *mut Self) as *mut GadgetClass), "
             "forced)")

# The base initialiser, body-verbatim from `REDALERT/GADGET.CPP:109-117` with
# the button's own `GadgetClass(x, y, w, h, FlagEnum(0))` arguments.
BASE_INIT = """        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = 0_u32;
        (*this).IsDisabled = (false as u32);
"""

# The translation's leaked placement-new temporary.
PLACEMENT_OLD = """            {
                let mut __p: *mut Buffer = Box::leak(Box::new(std::mem::zeroed()));
                Buffer::construct_2(__p, ((self.Width) * (self.Height)));
                __p
            };"""
PLACEMENT_NEW = """            (unsafe {
                Buffer::construct_2(
                    &raw mut self.Background,
                    ((self.Width) * (self.Height)),
                )
            });"""

DEFAULT_CONSTRUCT = """pub unsafe fn construct(this: *mut Self) {
        // `StaticButtonClass(void) : GadgetClass(0, 0, 0, 0, FlagEnum(0))`,
        // `String(NULL)`, `PrintFlags(TPF_8POINT)`
        // (`REDALERT/STATBTN.CPP:104-109`).
        (*this).X = 0_i32;
        (*this).Y = 0_i32;
        (*this).Width = 0_i32;
        (*this).Height = 0_i32;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = 0_u32;
        (*this).IsDisabled = (false as u32);
        Buffer::construct_1(&raw mut (*this).Background, std::ptr::null_mut(), 0);
        (*this).String = std::ptr::null_mut();
        (*this).PrintFlags = 2_u16;
    }
"""

APPENDIX = r'''
// ---------------------------------------------------------------------------
// The closure globals and definitions. cpp2rust does not emit `LogicPage`,
// `SeenBuff`, `FontHeight`, `FontYSpacing` or `GadgetClass::ColorScheme`; it
// leaves `LazyCell` references to statics that do not exist. They are spelled
// here with the shipped initial state, and the display calls route onto the
// crate's recorders the way `txtlabelstub.h` routes its printers.
// ---------------------------------------------------------------------------

static mut STATBTN_ON_SEEN_PAGE: bool = true;
static mut STATBTN_FONT_HEIGHT: i8 = 12;
static mut STATBTN_FONT_Y_SPACING: i32 = 3;
static mut STATBTN_COLOR_SCHEME: *mut RemapControlType = std::ptr::null_mut();

/// The shipped `LogicPage == &SeenBuff` gate. The stub's shipped initial state
/// is the seen buffer (`statbtnstub.cpp`), so one bool is the whole closure.
unsafe fn statbtn_logic_page_is_seen() -> bool {
    STATBTN_ON_SEEN_PAGE
}

static mut STATBTN_SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut STATBTN_OTHER_PAGE: GraphicViewPortClass = GraphicViewPortClass {};

/// The `LogicPage` the capture calls receive. The shipped global always points
/// at one of the two pages.
unsafe fn statbtn_current_page() -> *mut GraphicViewPortClass {
    if STATBTN_ON_SEEN_PAGE {
        &raw mut STATBTN_SEEN_BUFF
    } else {
        &raw mut STATBTN_OTHER_PAGE
    }
}

/// `0` moves the page away from the seen buffer, anything else back to it.
pub unsafe fn statbtn_set_logic_page_raw(on_seen: i32) {
    STATBTN_ON_SEEN_PAGE = on_seen != 0;
}

/// Set the shipped `FontHeight` (a `char`) and `FontYSpacing` (`int`).
pub unsafe fn statbtn_set_font(height: i8, y_spacing: i32) {
    STATBTN_FONT_HEIGHT = height;
    STATBTN_FONT_Y_SPACING = y_spacing;
}

/// Set the shipped `GadgetClass::ColorScheme`.
pub unsafe fn statbtn_set_color_scheme(scheme: *mut RemapControlType) {
    STATBTN_COLOR_SCHEME = scheme;
}

/// `WIN32LIB/FONT.H:71`'s `String_Pixel_Width`, routed onto the recorder. The
/// display layer owns the metric; the harness pins one deterministic formula
/// on both sides.
pub unsafe fn String_Pixel_Width_6(string: *const c_char) -> u32 {
    crate::rec_string_pixel_width(string)
}

/// `FUNCTION.H:601`'s renderer, routed onto the recorder. The shipped call has
/// no varargs at this site; the translation passes an empty array.
pub unsafe fn Fancy_Text_Print_11(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut RemapControlType,
    back: u32,
    flag: u16,
    _varargs: Box<[c_char; 0]>,
) {
    crate::rec_fancy_text_print(
        text,
        x,
        y,
        fore,
        STATBTN_COLOR_SCHEME,
        back,
        flag,
    );
}

/// `DRAWBUFF.H:42`'s `Buffer_To_Page`, routed onto the recorder.
pub unsafe fn Buffer_To_Page_10(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    buffer: *mut c_void,
    _view: &mut GraphicViewPortClass,
) {
    crate::rec_buffer_to_page(x, y, w, h, buffer);
}

/// `MOUSE.H:116-117`, routed onto the recorders.
pub unsafe fn Conditional_Hide_Mouse_7(x1: i32, y1: i32, x2: i32, y2: i32) {
    crate::rec_hide_mouse(x1, y1, x2, y2);
}

pub unsafe fn Conditional_Show_Mouse_8() {
    crate::rec_show_mouse();
}

/// The display surface's capture calls, routed onto the recorders.
impl GraphicViewPortClass {
    pub unsafe fn To_Buffer(
        _this: *mut Self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        buff: *mut c_void,
        size: i64,
    ) -> i64 {
        crate::rec_to_buffer(x, y, w, h, buff, size);
        0
    }

    pub unsafe fn Lock(_this: *mut Self) -> i32 {
        crate::rec_lock()
    }

    pub unsafe fn Unlock(_this: *mut Self) -> i32 {
        crate::rec_unlock()
    }
}

/// `BUFF.H:58`'s constructors, which cpp2rust declared but could not emit (the
/// bodies are the stub TU's). The observable contract is the one this unit
/// reads: `Get_Buffer` is null exactly when nothing is allocated, and
/// `Get_Size` is the requested byte count. The memory itself is display-layer
/// work, so an allocated buffer gets a non-null sentinel.
impl Buffer {
    pub unsafe fn construct_1(this: *mut Self, ptr: *mut c_void, size: i32) {
        (*this).BufferPtr = ptr;
        (*this).Size = size;
        (*this).IsAllocated = false;
    }

    pub unsafe fn construct_2(this: *mut Self, size: i32) {
        if size > 0 {
            (*this).BufferPtr = 1_usize as *mut c_void;
            (*this).Size = size;
            (*this).IsAllocated = true;
        } else {
            (*this).BufferPtr = std::ptr::null_mut();
            (*this).Size = size;
            (*this).IsAllocated = false;
        }
    }
}
'''


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_statbtn_output: the %s struct is missing" % name)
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
    for name in ("StaticButtonClass", "Buffer", "GadgetClass",
                 "GraphicViewPortClass", "RemapControlType"):
        if "pub struct %s {" % name not in text:
            raise SystemExit("patch_statbtn_output: %s is missing" % name)

    remap = struct_body(text, "RemapControlType")
    for field, width in REMAP_FIELDS:
        pattern = r"\n\s*(?:pub\s+)?%s:\s*%s," % (re.escape(field), re.escape(width))
        if not re.search(pattern, remap):
            raise SystemExit(
                "patch_statbtn_output: RemapControlType::%s is not %s "
                "(DEFINES.H:3498)" % (field, width))

    button = struct_body(text, "StaticButtonClass")
    for field, width, shipped in FIELDS:
        pattern = r"\n\s*(?:pub\s+)?%s:\s*%s," % (re.escape(field), re.escape(width))
        if not re.search(pattern, button):
            found = re.search(r"\n\s*(?:pub\s+)?%s:\s*([^,]+),"
                              % re.escape(field), button)
            seen = found.group(1).strip() if found else "absent"
            raise SystemExit(
                "patch_statbtn_output: StaticButtonClass::%s is %s, the shipped "
                "width is %s (%s)" % (field, seen, width, shipped))

    buffer_struct = struct_body(text, "Buffer")
    for field, width in (("BufferPtr", r"\*mut c_void"), ("Size", "i32"),
                         ("IsAllocated", "bool")):
        if not re.search(r"\n\s*(?:pub\s+)?%s:\s*%s," % (re.escape(field),
                                                        width), buffer_struct):
            raise SystemExit(
                "patch_statbtn_output: Buffer::%s is not %s (BUFF.H)" % (field, width))

    base = struct_body(text, "GadgetClass")
    for field in ("X", "Y", "Width", "Height", "Flags", "IsToRepaint",
                  "IsSticky", "IsDisabled"):
        if not re.search(r"\n\s*(?:pub\s+)?%s:" % re.escape(field), base):
            raise SystemExit(
                "patch_statbtn_output: the base field %s was dropped" % field)

    members = impl_blocks(text, "StaticButtonClass")
    if len(re.findall(r"pub unsafe fn construct_1\(", members)) != 1:
        raise SystemExit(
            "patch_statbtn_output: StaticButtonClass::construct_1 is not exactly one")
    for method in ("Set_Text", "Draw_Background", "Draw_Text", "Draw_Me"):
        count = len(re.findall(r"unsafe fn %s\(" % method, members))
        if count != 1:
            raise SystemExit(
                "patch_statbtn_output: StaticButtonClass::%s appears %d times, "
                "the shipped header has one definition" % (method, count))

    if not re.search(r"pub unsafe fn construct_1\(\s*this: \*mut Self,"
                     r"\s*mut _a0: u32,\s*mut text: \*const c_char,"
                     r"\s*mut style: u16,\s*mut x: i32,\s*mut y: i32,"
                     r"\s*mut w: i32,\s*mut h: i32,", members):
        raise SystemExit(
            "patch_statbtn_output: the shipped constructor signature changed")

    for constant, value in (("anon_0_TPF_8POINT", "2"),
                            ("anon_0_TPF_CENTER", "256"),
                            ("anon_0_TPF_RIGHT", "512")):
        if ("pub const %s: anon_0 = %s;" % (constant, value)) not in text:
            raise SystemExit(
                "patch_statbtn_output: %s is not %s "
                "(DEFINES.H:2853)" % (constant, value))

    for token in ("TPF_CENTER", "TPF_RIGHT", "(self.Width) / (2)",
                  "(self.Width) - (1)", "self.String", "self.PrintFlags",
                  "GadgetClass::Get_Color_Scheme()", "Fancy_Text_Print_11",
                  "String_Pixel_Width_6", "FontHeight_4", "FontYSpacing_3",
                  "Buffer_To_Page_10", "LogicPage_1", "SeenBuff_2",
                  "Conditional_Hide_Mouse_7", "Conditional_Show_Mouse_8",
                  "ColorScheme_5", "Box::new([])"):
        if token not in text:
            raise SystemExit(
                "patch_statbtn_output: the source no longer reaches %r" % token)

    if "self.Flag_To_Redraw()" not in members:
        raise SystemExit(
            "patch_statbtn_output: Set_Text no longer flags the gadget to redraw")
    if "(resize) && (!((self.String).is_null()))" not in members:
        raise SystemExit(
            "patch_statbtn_output: the resize branch changed")
    if "self.Background = _buffer;" not in members:
        raise SystemExit(
            "patch_statbtn_output: the resize reset `Background = Buffer()` "
            "changed")
    if "((self.Width) > (0))" not in members or "((self.Height) > (0))" not in members:
        raise SystemExit(
            "patch_statbtn_output: the background allocation gate changed")
    if RECURSIVE_BASE_CALL not in members:
        raise SystemExit(
            "patch_statbtn_output: the recursive base call is absent; "
            "the raw translation shape changed")
    if PLACEMENT_OLD not in text:
        raise SystemExit(
            "patch_statbtn_output: the placement-new temporary shape changed")
    if "fn construct_1(" not in impl_blocks(text, "GadgetClass"):
        raise SystemExit(
            "patch_statbtn_output: GadgetClass's five-argument constructor is "
            "missing from the closure")


def publish_fields(text: str) -> str:
    """Make the member and closure fields reachable from the crate wrapper."""
    for name in ("Buffer", "StaticButtonClass"):
        body = struct_body(text, name)
        new_body = re.sub(r"\n    (BufferPtr|Size|IsAllocated|Background|String|PrintFlags):",
                          r"\n    pub \1:", body)
        text = text.replace(body, new_body, 1)
    return text


def flatten_base(text: str) -> str:
    """Route the base calls and initialise the flattened base."""
    if RECURSIVE_BASE_CALL not in text:
        raise SystemExit("patch_statbtn_output: no base call to flatten")
    text = text.replace(RECURSIVE_BASE_CALL, BASE_CALL, 1)

    # `Set_Text` calls `Flag_To_Redraw()`, which lives on the base.
    flag_old = "self.Flag_To_Redraw()"
    flag_new = ("GadgetClass::Flag_To_Redraw("
                "&mut *((self as *mut Self) as *mut GadgetClass))")
    if flag_old not in text:
        raise SystemExit(
            "patch_statbtn_output: the Flag_To_Redraw call is absent")
    text = text.replace(flag_old, flag_new, 1)

    marker = "        Buffer::construct_1(&raw mut (*this).Background, std::ptr::null_mut(), 0);\n        (&raw mut (*this).String).write(std::ptr::null_mut());"
    if marker not in text:
        raise SystemExit(
            "patch_statbtn_output: the constructor's member initialisers moved")
    text = text.replace(marker, BASE_INIT + marker.replace(
        "        Buffer::construct_1(&raw mut (*this).Background, std::ptr::null_mut(), 0);\n        (&raw mut (*this).String).write(std::ptr::null_mut());",
        "        Buffer::construct_1(&raw mut (*this).Background, std::ptr::null_mut(), 0);\n        (&raw mut (*this).String).write(std::ptr::null_mut());"), 1)

    if RECURSIVE_BASE_CALL in text:
        raise SystemExit(
            "patch_statbtn_output: the recursive base call survived")
    return text


def fix_placement_new(text: str) -> str:
    if PLACEMENT_OLD not in text:
        raise SystemExit("patch_statbtn_output: no placement-new temporary")
    text = text.replace(PLACEMENT_OLD, PLACEMENT_NEW, 1)
    if "Box::leak(Box::new(std::mem::zeroed()))" in text:
        raise SystemExit(
            "patch_statbtn_output: the leaked placement-new temporary survived")
    return text


def add_default_constructor(text: str) -> str:
    if "pub unsafe fn construct(this: *mut Self)" in text:
        return text
    anchor = "unsafe fn Set_Text(&mut self, text: *const c_char, resize: bool) {"
    if anchor not in text:
        raise SystemExit(
            "patch_statbtn_output: Set_Text is missing for the default slot")
    return text.replace(
        anchor, DEFAULT_CONSTRUCT + "unsafe fn Set_Text(&mut self, text: *const c_char, resize: bool) {", 1)


def rewrite_globals(text: str) -> str:
    replacements = (
        ("(*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_4))",
         "STATBTN_FONT_HEIGHT"),
        ("(*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_3))",
         "STATBTN_FONT_Y_SPACING"),
        ("(*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_5))",
         "STATBTN_COLOR_SCHEME"),
    )
    for old, new in replacements:
        if old not in text:
            raise SystemExit(
                "patch_statbtn_output: the closure global %r is absent" % old)
        text = text.replace(old, new)

    page = re.compile(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut LogicPage_1\)\)\s*"
        r"==\s*\(&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut "
        r"SeenBuff_2\)\)\s*as \*mut GraphicViewPortClass\)\)")
    text, count = page.subn("statbtn_logic_page_is_seen())", text)
    if count != 2:
        raise SystemExit(
            "patch_statbtn_output: the LogicPage gate appears %d times, "
            "expected 2" % count)
    # The remaining page references are the arguments to `To_Buffer`,
    # `Lock` and `Unlock`, not the identity gate.
    page_ref = ("(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))")
    if page_ref not in text:
        raise SystemExit(
            "patch_statbtn_output: the LogicPage argument shape changed")
    text = text.replace(page_ref, "statbtn_current_page()")
    if "LazyCell" in text:
        raise SystemExit(
            "patch_statbtn_output: a LazyCell reference survived")
    return text


def publish_methods(text: str) -> str:
    """The shipped methods must be callable from the crate wrapper."""
    for name in ("construct", "construct_1", "Set_Text", "Draw_Background",
                 "Draw_Text", "Draw_Me"):
        text = re.sub(r"\nunsafe fn %s\(" % re.escape(name),
                      "\npub unsafe fn %s(" % name, text)
        if not re.search(r"pub unsafe fn %s\(" % name, text):
            raise SystemExit(
                "patch_statbtn_output: %s was not published" % name)
    for name in ("Draw_Me", "Flag_To_Redraw"):
        text = re.sub(r"\nunsafe fn %s\(" % re.escape(name),
                      "\npub unsafe fn %s(" % name, text)
    return text


def add_appendix(text: str) -> str:
    if "pub unsafe fn statbtn_set_font" in text:
        return text
    anchor = "\npub unsafe fn __cpp2rust_init_globals() {}"
    if anchor not in text:
        raise SystemExit(
            "patch_statbtn_output: the translation's tail is missing")
    return text.replace(anchor, APPENDIX + anchor, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = publish_fields(text)
    text = flatten_base(text)
    text = fix_placement_new(text)
    text = add_default_constructor(text)
    text = rewrite_globals(text)
    text = publish_methods(text)
    text = add_appendix(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_statbtn_output: a libc-qualified name survived")
    if "std::mem::zeroed()" in text and "Box::leak" in text:
        raise SystemExit(
            "patch_statbtn_output: a leaked temporary survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_statbtn_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_statbtn_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
