#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `TextLabelClass` translation needs.

`TIBERIANDAWN/TXTLABEL.CPP` is 22 own live lines: `TextLabelClass`'s constructor
and its overridden `Draw_Me`. It derives from `GadgetClass`, and cpp2rust cannot
spell concrete inheritance: the raw translation emits a `TextLabelClass` without
the base fields, a bogus `GadgetClass` trait impl, and a `Draw_Me` that calls
itself recursively instead of the base. The normaliser flattens the base fields
into the derived struct; this pass finishes the flattening and asserts the
shipped shape before it rewrites anything:

1. **The base is flattened, not dropped.** `GadgetClass`'s `X`, `Y`, `Width`,
   `Height`, `Flags`, `IsToRepaint`, `IsSticky`, `IsDisabled` are the first
   fields, and the constructor must initialise them exactly as
   `GadgetClass(x, y, 1, 1, 0, 0)` does (`TIBERIANDAWN/GADGET.CPP:101-117`).
2. **The base call is the base's body.** The recursive `self.Draw_Me(forced)`
   becomes `GadgetClass::Draw_Me` applied to the flattened prefix
   (`TIBERIANDAWN/GADGET.CPP:383-391`).
3. **The shipped widths.** `UserData` is 32 bits (the shipped `unsigned long` on
   Win32), `Style`/`CRC` are 16 (`TextPrintType` and `unsigned short`), `Color`/
   `PixWidth`/`X`/`Y`/`Width`/`Height` are 32, `Segments` is one byte, and
   `Text` is a `char *`.
4. **The two renderers are stand-ins.** `Draw_Me` chooses between
   `Fancy_Text_Print` and `Conquer_Clip_Text_Print` on `PixWidth == -1`; drawing
   is not this unit's arithmetic, so both are defined here to record the call and
   its arguments for the differential harness.

Usage: patch_txtlabel_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# Every published field of the flattened label, with the shipped width.
# `unsigned long UserData` is pinned to 32 bits; the host's `unsigned long` is
# 64, which is exactly the trap the recipe names.
FIELDS = (
    ("X", "i32", "int"),
    ("Y", "i32", "int"),
    ("Width", "i32", "int"),
    ("Height", "i32", "int"),
    ("Flags", "u32", "unsigned"),
    ("IsToRepaint", "u32", "unsigned:1"),
    ("IsSticky", "u32", "unsigned:1"),
    ("IsDisabled", "u32", "unsigned:1"),
    ("UserData", "u32", "unsigned long, pinned to 32 bits"),
    ("Style", "u16", "TextPrintType, unsigned short"),
    ("Text", "*mut c_char", "char *"),
    ("Color", "i32", "int"),
    ("PixWidth", "i32", "int"),
    ("Segments", "c_char", "char"),
    ("CRC", "u16", "unsigned short"),
)

# The recursive spelling the raw translation emits for the base call.
RECURSIVE_BASE_CALL = "self.Draw_Me(forced)"

# The base initialiser, body-verbatim from `TIBERIANDAWN/GADGET.CPP:101-117`
# with the label's own `GadgetClass(x, y, 1, 1, 0, 0)` arguments.
BASE_INIT = """        (*this).X = x;
        (*this).Y = y;
        (*this).Width = 1_i32;
        (*this).Height = 1_i32;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = 0_u32;
        (*this).IsDisabled = (false as u32);
"""

# The two renderers' stand-ins. They record what `Draw_Me` chose and with what,
# which is the observable part of the shipped call.
RENDERERS = r'''
// ---------------------------------------------------------------------------
// The two renderers `Draw_Me` reaches, stood in for.
//
// `Fancy_Text_Print("%s", ..., Text)` and `Conquer_Clip_Text_Print(Text, ...)`
// print to the screen; the screen is not this unit's arithmetic. Both record
// the call and its arguments instead, and the differential harness compares the
// records on the C++ side and the Rust side. The label's own `Draw_Me` is what
// is under test; the recorder is how its choice and arguments are observed.
// ---------------------------------------------------------------------------

/// Called by the label: 0 none, 1 `Fancy_Text_Print`, 2 `Conquer_Clip_Text_Print`.
pub static mut CNC_TXT_CALL_KIND: i32 = 0;
pub static mut CNC_TXT_CALL_X: u32 = 0;
pub static mut CNC_TXT_CALL_Y: u32 = 0;
pub static mut CNC_TXT_CALL_FORE: u32 = 0;
pub static mut CNC_TXT_CALL_BACK: u32 = 0;
pub static mut CNC_TXT_CALL_FLAG: u16 = 0;
pub static mut CNC_TXT_CALL_WIDTH: u32 = 0;
pub static mut CNC_TXT_CALL_TEXT: *const c_char = std::ptr::null();

/// Reset the recorder before a `Draw_Me` call.
pub unsafe fn cnc_txtlabel_td_reset_call() {
    CNC_TXT_CALL_KIND = 0;
    CNC_TXT_CALL_X = 0;
    CNC_TXT_CALL_Y = 0;
    CNC_TXT_CALL_FORE = 0;
    CNC_TXT_CALL_BACK = 0;
    CNC_TXT_CALL_FLAG = 0;
    CNC_TXT_CALL_WIDTH = 0;
    CNC_TXT_CALL_TEXT = std::ptr::null();
}

unsafe fn record_call(kind: i32, text: *const c_char, x: u32, y: u32,
                      fore: u32, back: u32, flag: u16, width: u32) {
    CNC_TXT_CALL_KIND = kind;
    CNC_TXT_CALL_TEXT = text;
    CNC_TXT_CALL_X = x;
    CNC_TXT_CALL_Y = y;
    CNC_TXT_CALL_FORE = fore;
    CNC_TXT_CALL_BACK = back;
    CNC_TXT_CALL_FLAG = flag;
    CNC_TXT_CALL_WIDTH = width;
}

/// `FUNCTION.H:448`'s variadic renderer, reduced to its recordable arguments.
/// The shipped call passes `"%s"` and the label's text as the only vararg, so
/// the recorder reads exactly that first argument.
pub unsafe fn Fancy_Text_Print_0(_text: *const c_char, x: u32, y: u32,
                                 fore: u32, back: u32, flag: u16,
                                 args: Box<[*mut c_char; 1]>) {
    let arg = *args.as_ptr();
    record_call(1, arg.cast_const(), x, y, fore, back, flag, 0);
}

/// `FUNCTION.H:444`'s clipping renderer, with the width the label supplies.
pub unsafe fn Conquer_Clip_Text_Print_1(text: *const c_char, x: u32, y: u32,
                                        fore: u32, back: u32, flag: u16,
                                        width: u32) {
    record_call(2, text, x, y, fore, back, flag, width);
}
'''


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_txtlabel_td_output: the %s struct is missing" % name)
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
    """Every member, its overload count and the shipped widths, before rewrite."""
    if "pub struct TextLabelClass {" not in text:
        raise SystemExit("patch_txtlabel_td_output: TextLabelClass is missing")
    if "pub struct GadgetClass {" not in text:
        raise SystemExit("patch_txtlabel_td_output: GadgetClass is missing")

    label = struct_body(text, "TextLabelClass")
    for field, width, shipped in FIELDS:
        pattern = r"\n\s*(?:pub\s+)?%s:\s*%s," % (re.escape(field), re.escape(width))
        if not re.search(pattern, label):
            found = re.search(r"\n\s*(?:pub\s+)?%s:\s*([^,]+),"
                              % re.escape(field), label)
            seen = found.group(1).strip() if found else "absent"
            raise SystemExit(
                "patch_txtlabel_td_output: TextLabelClass::%s is %s, the shipped "
                "width is %s (%s)" % (field, seen, width, shipped))

    base = struct_body(text, "GadgetClass")
    for field in ("X", "Y", "Width", "Height", "Flags", "IsToRepaint",
                  "IsSticky", "IsDisabled"):
        if not re.search(r"\n\s*(?:pub\s+)?%s:" % re.escape(field), base):
            raise SystemExit(
                "patch_txtlabel_td_output: the base field %s was dropped" % field)

    members = impl_blocks(text, "TextLabelClass")
    if len(re.findall(r"pub unsafe fn construct\(", members)) != 1:
        raise SystemExit(
            "patch_txtlabel_td_output: TextLabelClass::construct is not exactly one")
    for method in ("Draw_Me", "Set_Text"):
        count = len(re.findall(r"unsafe fn %s\(" % method, members))
        if count != 1:
            raise SystemExit(
                "patch_txtlabel_td_output: TextLabelClass::%s appears %d times, "
                "the shipped header has one definition" % (method, count))

    if not re.search(r"pub unsafe fn construct\(\s*this: \*mut Self,"
                     r"\s*mut txt: \*mut c_char,\s*mut x: i32,\s*mut y: i32,"
                     r"\s*mut color: i32,\s*mut style: u16,", members):
        raise SystemExit(
            "patch_txtlabel_td_output: the shipped constructor signature changed")
    if RECURSIVE_BASE_CALL not in members:
        raise SystemExit(
            "patch_txtlabel_td_output: the recursive base call is absent; "
            "the raw translation shape changed")
    if "fn construct_1(" not in impl_blocks(text, "GadgetClass"):
        raise SystemExit(
            "patch_txtlabel_td_output: GadgetClass's six-argument constructor is "
            "missing from the closure")


def flatten_base(text: str) -> str:
    """Route the base call at the base body and initialise the flattened base."""
    label = impl_blocks(text, "TextLabelClass")
    if RECURSIVE_BASE_CALL not in label:
        raise SystemExit("patch_txtlabel_td_output: no base call to flatten")
    # `TextLabelClass`'s prefix is the flattened `GadgetClass`: same `#[repr(C)]`
    # fields in the same order, so the base method applies to it directly.
    base_call = ("GadgetClass::Draw_Me(&mut *((self as *mut Self) "
                 "as *mut GadgetClass), forced)")
    text = text.replace(RECURSIVE_BASE_CALL, base_call, 1)

    marker = "        (*this).Text = txt;"
    if marker not in text:
        raise SystemExit(
            "patch_txtlabel_td_output: the constructor's member assignments moved")
    text = text.replace(marker, BASE_INIT + marker, 1)

    if RECURSIVE_BASE_CALL in text:
        raise SystemExit(
            "patch_txtlabel_td_output: the recursive base call survived")
    return text


def add_renderers(text: str) -> str:
    if "pub unsafe fn Fancy_Text_Print_0" in text:
        return text
    anchor = "\npub unsafe fn __cpp2rust_init_globals() {}"
    if anchor not in text:
        raise SystemExit(
            "patch_txtlabel_td_output: the translation's tail is missing")
    return text.replace(anchor, RENDERERS + anchor, 1)


def publish_methods(text: str) -> str:
    """The two shipped public methods and the base body must be callable."""
    for name in ("construct", "construct_1", "Draw_Me", "Set_Text"):
        text = re.sub(r"\nunsafe fn %s\(" % re.escape(name),
                      "\npub unsafe fn %s(" % name, text)
    for name in ("construct", "Draw_Me", "Set_Text"):
        if not re.search(r"pub unsafe fn %s\(" % name, text):
            raise SystemExit(
                "patch_txtlabel_td_output: %s was not published" % name)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = flatten_base(text)
    text = publish_methods(text)
    text = add_renderers(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_txtlabel_td_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_txtlabel_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_txtlabel_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
