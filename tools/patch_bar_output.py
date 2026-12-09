#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``ProgressBarClass`` translation needs.

``REDALERT/BAR.CPP`` is ``ProgressBarClass``: a filled/background bargraph with
an optional outline. It includes ``function.h``; measured 71 own live lines.
There is no base class to flatten. The translation needs:

1. **The display layer.** ``LogicPage->Fill_Rect``/``Draw_Line`` and the free
   ``Hide_Mouse``/``Show_Mouse`` calls are routed onto the crate's recorders;
   the shipped arithmetic and every computed argument stay verbatim.
2. **The ``fixed`` value.** The closed stub supplies the members the unit uses,
   and the translator emits them inline. The struct is made ``Copy`` (the
   shipped copy constructor is a word copy), and two raw-bit helpers let the
   wrapper and the harness construct and read the exact 32-bit word.
3. **Published state.** cpp2rust emits every field and the three helper members
   private; the crate's wrapper and the parity test read them, so they are
   published without changing a single body.

Every shipped constant and call site is asserted before any rewrite, and the
post state is asserted again.

Usage: patch_bar_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The published fields of the bargraph, in the shipped order.
FIELDS = (
    "X", "Y", "Width", "Height", "BarColor", "BackColor", "BorderColor",
    "CurrentValue", "LastDisplayCurrent", "IsDrawn",
)

# The members the shipped source defines, and the inline helper it declares.
METHODS = ("construct", "Update", "Redraw", "Outline", "Is_Horizontal",
           "Is_Outlined")

# The raw translation's spelling of the page global. The index is stable for a
# deterministic translation of this unit; the assertion below fails loudly if
# that ever changes.
PAGE_OLD = (
    "&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3)))"
)
PAGE_NEW = "bar_logic_page()"

APPENDIX = '''
// ---------------------------------------------------------------------------
// The display layer the bargraph paints through. The addresses and arguments
// are the shipped ones; the calls are routed onto the crate's recorders, the
// way `checkboxstub.h` routes the checkbox's paints.
// ---------------------------------------------------------------------------

unsafe fn bar_logic_page() -> *mut GraphicViewPortClass {
    // The shipped `LogicPage` global is a `GraphicViewPortClass *`; the member
    // calls need a valid address, and nothing reads the object itself.
    static mut PAGE: GraphicViewPortClass = GraphicViewPortClass {};
    &raw mut PAGE
}

impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(_this: *mut Self, sx: i32, sy: i32, dx: i32,
                            dy: i32, color: u8) {
        crate::rec_fill_rect(sx, sy, dx, dy, color);
    }

    pub unsafe fn Draw_Line(_this: *mut Self, sx: i32, sy: i32, dx: i32,
                            dy: i32, color: u8) {
        crate::rec_draw_line(sx, sy, dx, dy, color);
    }
}

unsafe fn Hide_Mouse_4() {
    crate::rec_hide_mouse();
}

unsafe fn Show_Mouse_5() {
    crate::rec_show_mouse();
}
'''

RAW_HELPERS = '''    pub unsafe fn raw_bits(this: *const Self) -> u32 {
        (*this).Data.Raw
    }
    pub unsafe fn from_raw_bits(bits: u32) -> fixed {
        let mut out: fixed = std::mem::zeroed();
        out.Data.Raw = bits;
        out
    }
'''


def struct_body(text: str, name: str) -> str:
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    return text[start:end]


def publish_fields(text: str) -> str:
    body = struct_body(text, "ProgressBarClass")
    fixed_body = body
    for field in FIELDS:
        fixed_body = re.sub(
            r"\n(\s*)%s\s*:" % re.escape(field),
            lambda m: "\n%spub %s:" % (m.group(1), field), fixed_body)
    text = text.replace(body, fixed_body)
    body = struct_body(text, "ProgressBarClass")
    for field in FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), body) is None:
            raise SystemExit("patch_bar_output: the field `%s` is private" % field)
    return text


def make_fixed_copy(text: str) -> str:
    old = "#[repr(C)]\n\npub struct fixed {"
    if old not in text:
        raise SystemExit("patch_bar_output: the fixed struct shape changed")
    text = text.replace(
        old, "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct fixed {", 1)
    if "impl std::marker::Copy for fixed" in text:
        raise SystemExit("patch_bar_output: fixed already carried a Copy impl")
    return text


def add_raw_helpers(text: str) -> str:
    if "pub unsafe fn raw_bits(" in text:
        raise SystemExit("patch_bar_output: the raw helpers are already present")
    marker = "impl fixed {\n"
    if marker not in text:
        raise SystemExit("patch_bar_output: the fixed impl is missing")
    text = text.replace(marker, marker + RAW_HELPERS, 1)
    for need in ("(*this).Data.Raw", "out.Data.Raw = bits;"):
        if need not in text:
            raise SystemExit("patch_bar_output: the raw helper body is missing")
    return text


def publish_methods(text: str) -> str:
    for name in ("Is_Outlined", "Is_Horizontal", "Outline"):
        old = "unsafe fn %s(" % name
        if old not in text:
            raise SystemExit("patch_bar_output: `%s` is missing" % name)
        text = text.replace(old, "pub " + old, 1)
    return text


def assert_shape(text: str) -> None:
    for marker in ("pub struct ProgressBarClass {", "pub struct fixed {"):
        if text.count(marker) != 1:
            raise SystemExit("patch_bar_output: %s is missing or duplicated"
                             % marker)
    body = struct_body(text, "ProgressBarClass")
    if len(re.findall(r"\n\s*(pub )?\w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_bar_output: ProgressBarClass does not carry exactly the ten "
            "shipped fields")
    if not re.search(r"\n\s*IsDrawn\s*:\s*u32,", body):
        raise SystemExit(
            "patch_bar_output: IsDrawn is not one word (the shipped bitfield)")
    if text.count("pub unsafe fn construct(") != 1:
        raise SystemExit("patch_bar_output: the constructor is missing")
    for pair in (
            ("construct_1(&raw mut (*this).CurrentValue, 0);", "CurrentValue"),
            ("construct_1(&raw mut (*this).LastDisplayCurrent, 0);",
             "LastDisplayCurrent"),
            ("(&raw mut (*this).IsDrawn).write((false as u32));", "IsDrawn"),
            ("fixed::construct_2(&raw mut _rvalue, 1, 10);", "the 1/10 step"),
            ("fixed::operator_ge(", "the fixed comparison"),
            ("fixed::operator_mul(", "the fixed multiply"),
            ("(*me).IsDrawn = (true as u32);", "the drawn flag"),
            ("(*me).LastDisplayCurrent = (*this).CurrentValue;", "the last value")):
        if pair[0] not in text:
            raise SystemExit(
                "patch_bar_output: %s is missing (%s)" % (pair[0], pair[1]))
    if text.count(PAGE_OLD) != 8:
        raise SystemExit(
            "patch_bar_output: the LogicPage call shape changed (%d sites)"
            % text.count(PAGE_OLD))
    for call, count in (("Hide_Mouse_4", 1), ("Show_Mouse_5", 1)):
        if text.count(call) != count:
            raise SystemExit(
                "patch_bar_output: `%s` is missing or duplicated" % call)
    if text.count("GraphicViewPortClass::Fill_Rect") != 4:
        raise SystemExit(
            "patch_bar_output: the four Fill_Rect sites changed")
    if text.count("GraphicViewPortClass::Draw_Line") != 4:
        raise SystemExit(
            "patch_bar_output: the four outline Draw_Line sites changed")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = make_fixed_copy(text)
    text = publish_fields(text)
    text = publish_methods(text)
    text = add_raw_helpers(text)
    text = text.replace(PAGE_OLD, PAGE_NEW)

    if "LogicPage_3" in text:
        raise SystemExit(
            "patch_bar_output: a dangling LogicPage call survived the rewrite")

    if "pub unsafe fn __cpp2rust_init_globals() {" not in text:
        raise SystemExit(
            "patch_bar_output: the global initialiser is missing")
    text = text.rstrip() + "\n" + APPENDIX

    for needle in ("bar_logic_page()", "crate::rec_fill_rect(sx, sy, dx, dy, color);",
                   "crate::rec_draw_line(sx, sy, dx, dy, color);",
                   "crate::rec_hide_mouse();", "crate::rec_show_mouse();"):
        if needle not in text:
            raise SystemExit("patch_bar_output: %r is missing" % needle)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_bar_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_bar_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
