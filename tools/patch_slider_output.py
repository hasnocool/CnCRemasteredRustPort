#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``SliderClass`` translation
needs.

``REDALERT/SLIDER.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is **150 own live lines**. The three
``*Class`` names it reaches are ``SliderClass`` (the module), ``GaugeClass``
(its base) and ``ShapeButtonClass`` (the two peer buttons the constructor
allocates). The base is supplied by ``sliderstub.h`` de-virtualised: the
shipped gadget/control/gauge state and bodies, with the two virtual calls
(``Set_Value``, ``Draw_Thumb``) and ``Thumb_Pixels`` dispatching to the
slider's overrides.

**The thumb arithmetic is the whole risk.** ``Recalc_Thumb`` sizes the thumb
with ``length * fixed(Thumb, MaxValue)`` and clamps it to at least 4 pixels;
``ThumbStart`` is ``length * fixed(CurValue, MaxValue)`` clamped to
``length-ThumbSize``. ``Set_Value`` clamps to ``MaxValue-Thumb``; ``Bump``
moves by one thumb and ``Step`` by one value. A carried-over constant or a
missing virtual dispatch would still compile and still move, which is why the
shape and every one of those spellings is asserted here before any rewrite,
and pinned again by the Rust tests and the C++ harness.

What the translation still needs:

1. **The base constructor.** cpp2rust drops the ``: GaugeClass(id, x, y, w,
   h)`` initialiser from ``SliderClass::construct``. The shipped base
   construction is restored at the head of the body.
2. **The dropped destructor.** cpp2rust emitted the shipped ``delete
   PlusGadget``/``delete MinusGadget`` bodies inside
   ``DestructibleUnsafe::destroy``, which the normaliser removes. They are
   restored as ``destroy_0``.
3. **The qualified base calls.** The raw translation spells the shipped
   ``GaugeClass::Set_Maximum``/``Set_Value``/``Draw_Me``/``Action`` calls as
   unqualified ``self.`` calls inside ``SliderClass``'s own methods -- infinite
   recursion once the base is flattened. They are rebound to the base methods
   over the identical flattened prefix.
4. **The virtual dispatch.** Inside the flattened ``GaugeClass`` bodies,
   ``Set_Value``, ``Draw_Thumb`` and ``Thumb_Pixels`` are the slider's
   overrides in the shipped object; they are rebound to ``SliderClass``.
5. **The display layer.** ``LogicPage``/``SeenBuff``, the two conditional
   mouse calls, ``Draw_Box``, ``Get_Mouse_X``/``Get_Mouse_Y``,
   ``GaugeClass::ColorScheme`` and ``GaugeClass::StuckOn`` are routed onto the
   crate's recorders and statics, the way ``dial8stub.h`` routes its display.

Usage: patch_slider_output.py IN.rs OUT.rs
"""

import re
import sys
from pathlib import Path


def matching_brace(text: str, open_brace: int) -> int:
    depth = 0
    for i in range(open_brace, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
    raise SystemExit("patch_slider_output: unbalanced braces")


def impl_block(text: str, header: str) -> tuple[int, int]:
    start = text.find(header)
    if start == -1:
        raise SystemExit("patch_slider_output: `%s` is missing" % header)
    if text.find(header, start + 1) != -1:
        raise SystemExit("patch_slider_output: `%s` is duplicated" % header)
    brace = text.find("{", start)
    return start, matching_brace(text, brace)


def replace_in_fn(text: str, impl_header: str, fn_header: str,
                  pairs: tuple[tuple[str, str], ...], expected: int) -> str:
    start, end = impl_block(text, impl_header)
    body = text[start:end]
    at = body.find(fn_header)
    if at == -1:
        raise SystemExit(
            "patch_slider_output: `%s` is missing from `%s`"
            % (fn_header, impl_header))
    brace = body.find("{", at + len(fn_header))
    fn_end = matching_brace(body, brace)
    fn = body[at:fn_end]
    for old, new in pairs:
        if fn.count(old) != expected:
            raise SystemExit(
                "patch_slider_output: `%s` occurs %d times in `%s`, expected %d"
                % (old, fn.count(old), fn_header, expected))
        fn = fn.replace(old, new)
    return text[:start] + body[:at] + fn + body[fn_end:] + text[end:]


def struct_body(text: str, name: str) -> str:
    start = text.find("pub struct %s {" % name)
    if start == -1:
        raise SystemExit("patch_slider_output: the `%s` struct is missing" % name)
    if text.find("pub struct %s {" % name, start + 1) != -1:
        raise SystemExit(
            "patch_slider_output: the `%s` struct is duplicated" % name)
    end = text.find("\n}\n", start)
    return text[start:end]


def assert_shape(text: str) -> None:
    if "pub type KeyNumType = u32;" not in text:
        raise SystemExit("patch_slider_output: KeyNumType is not integral")
    for needle, why in (
            ("pub const KeyNumType_KN_NONE: KeyNumType = 0;",
             "KN_NONE is not the shipped 0"),
            ("pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;",
             "KN_BUTTON is not the shipped 0x8000"),
            ("pub const anon_0_LEFTPRESS: anon_0 = 1;",
             "LEFTPRESS is not the shipped 0x0001"),
            ("pub const anon_0_LEFTHELD: anon_0 = 2;",
             "LEFTHELD is not the shipped 0x0002"),
            ("pub const anon_0_LEFTRELEASE: anon_0 = 4;",
             "LEFTRELEASE is not the shipped 0x0004"),
            ("pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;",
             "BOXSTYLE_DOWN is not the shipped 0"),
            ("pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;",
             "BOXSTYLE_RAISED is not the shipped 1"),
            ("(*this).Set_Maximum(255)", "the gauge maximum is not the shipped 255"),
            ("(*this).Set_Value(0)", "the gauge value is not the shipped 0"),
            ("(*this).HasThumb = (true as u32);", "HasThumb does not start true"),
            ("(*this).IsHorizontal = (((w) > (h)) as u32);",
             "IsHorizontal is not the shipped width>height"),
            ("(*this).IsColorized = (true as u32);",
             "the gauge does not start colorized"),
            ("(*this).ClickDiff = 0;", "ClickDiff does not start at 0"),
            ("(*this).IsSticky = (true as u32);", "IsSticky does not start true"),
    ):
        if needle not in text:
            raise SystemExit("patch_slider_output: " + why)

    g = struct_body(text, "GaugeClass")
    for field, kind in (
            ("X", "i32"), ("Y", "i32"), ("Width", "i32"), ("Height", "i32"),
            ("Flags", "u32"), ("IsToRepaint", "u32"), ("IsSticky", "u32"),
            ("IsDisabled", "u32"), ("ID", "u32"), ("IsColorized", "u32"),
            ("HasThumb", "u32"), ("IsHorizontal", "u32"), ("MaxValue", "i32"),
            ("CurValue", "i32"), ("ClickDiff", "i32")):
        if re.search(r"\n\s*(?:pub )?%s: %s," % (field, kind), g) is None:
            raise SystemExit(
                "patch_slider_output: the gauge field `%s: %s` is missing"
                % (field, kind))
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", g)) != 15:
        raise SystemExit(
            "patch_slider_output: GaugeClass does not carry exactly its fifteen "
            "flattened fields")

    s = struct_body(text, "SliderClass")
    for field, kind in (
            ("PlusGadget", "*mut ShapeButtonClass"),
            ("MinusGadget", "*mut ShapeButtonClass"),
            ("BelongToList", "u32"), ("Thumb", "i32"),
            ("ThumbSize", "i32"), ("ThumbStart", "i32")):
        if re.search(r"\n\s*(?:pub )?%s: %s," % (re.escape(field), re.escape(kind)),
                     s) is None:
            raise SystemExit(
                "patch_slider_output: the slider field `%s: %s` is missing"
                % (field, kind))
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", s)) != 21:
        raise SystemExit(
            "patch_slider_output: SliderClass does not carry exactly its six own "
            "fields plus the fifteen flattened gauge fields")

    for needle, why in (
            ("(*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);",
             "the belong-to-list flag is not the shipped truth value"),
            ("MFCD::Retrieve", "the plus/minus shapes are not retrieved"),
            ("c\"BTN-PLUS.SHP\"", "the plus shape name changed"),
            ("c\"BTN-MINS.SHP\"", "the minus shape name changed"),
            ("(((*this).X) + ((*this).Width)) + (2)",
             "the plus button is not at X+Width+2"),
            ("((*this).X) - (6)", "the minus button is not at X-6"),
            ("self.Thumb = (unsafe { min_3(value, self.MaxValue) });",
             "Set_Thumb_Size does not clamp to the maximum"),
            ("self.Thumb = (unsafe { max_4(self.Thumb, 1) });",
             "Set_Thumb_Size does not clamp to at least 1"),
            ("(*this).ThumbSize = (unsafe { max_4(size, 4) });",
             "Recalc_Thumb does not clamp the thumb to 4 pixels"),
            ("(*this).ThumbStart = (unsafe { min_3(start, ((length) - ((*this).ThumbSize))) });",
             "Recalc_Thumb's ThumbStart clamp changed"),
            ("value = (unsafe { min_3(value, ((self.MaxValue) - (self.Thumb))) });",
             "Set_Value does not clamp to MaxValue-Thumb"),
            ("let _value: i32 = ((self.CurValue) - (self.Thumb));",
             "Bump-up is not CurValue-Thumb"),
            ("let _value: i32 = ((self.CurValue) + (self.Thumb));",
             "Bump-down is not CurValue+Thumb"),
            ("let _value: i32 = ((self.CurValue) - (1));",
             "Step-up is not CurValue-1"),
            ("let _value: i32 = ((self.CurValue) + (1));",
             "Step-down is not CurValue+1"),
            ("Draw_Box_11(x, _y, 4, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)",
             "the horizontal drawn thumb is not the shipped 4-pixel box"),
            ("Draw_Box_11(_x, x, _w, 4, BoxStyleEnum_BOXSTYLE_RAISED, true)",
             "the vertical drawn thumb is not the shipped 4-pixel box")):
        if needle not in text:
            raise SystemExit("patch_slider_output: " + why)

    if text.count("(*this).IsColorized = 0_u32;") != 1:
        raise SystemExit(
            "patch_slider_output: the slider does not clear IsColorized")


def publish(text: str) -> str:
    start, end = impl_block(text, "impl SliderClass {")
    body = text[start:end]
    for name in ("construct", "Set_Thumb_Size", "Recalc_Thumb", "Bump", "Step",
                 "Peer_To_Peer", "Draw_Me", "Set_Maximum", "Set_Value",
                 "Thumb_Pixels", "Action", "Draw_Thumb"):
        body = re.sub(r"(?m)^(pub )?unsafe fn %s\(" % re.escape(name),
                      "pub unsafe fn %s(" % name, body)
    text = text[:start] + body + text[end:]

    s = struct_body(text, "SliderClass")
    s2 = s
    for field in ("PlusGadget", "MinusGadget", "BelongToList", "Thumb",
                  "ThumbSize", "ThumbStart"):
        s2 = re.sub(r"(?m)^    %s\s*:" % re.escape(field),
                    "    pub %s:" % field, s2)
    return text.replace(s, s2, 1)


CONSTRUCT_MARKER = (
    "        (&raw mut (*this).PlusGadget).write(std::ptr::null_mut());\n"
)
BASE_INIT = (
    "        // `SliderClass::SliderClass(...) : GaugeClass(id, x, y, w, h)`,\n"
    "        // restored: cpp2rust drops the base initialiser.\n"
    "        (unsafe {\n"
    "            GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,\n"
    "                                  id, x, y, w, h)\n"
    "        });\n"
)

FREE_ROUTES = (
    ("Conditional_Hide_Mouse_10(", "crate::rec_hide_mouse("),
    ("Conditional_Show_Mouse_12()", "crate::rec_show_mouse()"),
    ("Draw_Box_11(", "crate::rec_draw_box("),
    ("Get_Mouse_X_13()", "crate::mouse_x()"),
    ("Get_Mouse_Y_14()", "crate::mouse_y()"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_9))",
     "crate::slider_color_scheme()"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_8))",
     "(*crate::slider_stuck_on_ptr())"),
    ("(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))",
     "crate::slider_logic_page()"),
    ("(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))\n"
     "                        as *mut GraphicViewPortClass)",
     "crate::slider_seen_buff()"),
    ("(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))\n"
     "                    as *mut GraphicViewPortClass)",
     "crate::slider_seen_buff()"),
    ("&mut *&raw mut LogicPage_6", "crate::slider_logic_page()"),
    ("&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))",
     "crate::slider_logic_page()"),
)

APPENDIX = """
// ---------------------------------------------------------------------------
// The display and input closure the slider is driven through. The addresses
// and arguments are the shipped ones; the calls are routed onto the crate's
// recorders, the way `dial8stub.h` routes its display.
// ---------------------------------------------------------------------------

impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        _this: *mut Self,
        sx: i32,
        sy: i32,
        dx: i32,
        dy: i32,
        color: u8,
    ) {
        crate::rec_fill_rect(sx, sy, dx, dy, color);
    }
}

/// The shipped `SliderClass::~SliderClass` destructor
/// (`SLIDER.CPP:117-130`). cpp2rust emitted it inside
/// `DestructibleUnsafe::destroy`, which the normaliser drops.
pub unsafe fn destroy_0(this: *mut SliderClass) {
    if !((*this).PlusGadget).is_null() {
        let __p = (*this).PlusGadget;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
        (*this).PlusGadget = std::ptr::null_mut();
    }
    if !((*this).MinusGadget).is_null() {
        let __p = (*this).MinusGadget;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
        (*this).MinusGadget = std::ptr::null_mut();
    }
}
"""


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_slider_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()

    assert_shape(text)

    # `fixed` is a plain `u32`; cpp2rust's returned-by-value product copies it.
    if "pub struct fixed {" not in text:
        raise SystemExit("patch_slider_output: the fixed struct is missing")
    text = text.replace("pub struct fixed {",
                        "#[derive(Copy, Clone)]\npub struct fixed {", 1)

    text = text.replace(CONSTRUCT_MARKER, BASE_INIT + CONSTRUCT_MARKER, 1)
    for old, new in FREE_ROUTES:
        text = text.replace(old, new)

    # The `Fill_Rect` receiver is the shipped `LogicPage` pointer itself; the
    # lazy-cell chain cpp2rust wrapped around the global is not needed once the
    # receiver is a crate recorder.
    text = re.sub(
        r"&raw mut \(\*\(\*std::cell::LazyCell::force_mut\(\s*"
        r"crate::slider_logic_page\(\),\s*\)\)\)",
        "crate::slider_logic_page()", text)

    # The two `*this` upcasts the constructor makes to `ControlClass &`.
    text = text.replace(
        "let _arg0: *mut ControlClass = &mut (*this);",
        "let _arg0: *mut ControlClass = "
        "&mut *(this as *mut SliderClass as *mut ControlClass);")

    # `ShapeButtonClass` is a different type, so compare through the base.
    text = text.replace(
        "if ((whom) == (self.PlusGadget)) {",
        "if ((whom) == (self.PlusGadget as *mut ControlClass)) {")
    text = text.replace(
        "if ((whom) == (self.MinusGadget)) {",
        "if ((whom) == (self.MinusGadget as *mut ControlClass)) {")

    # The slider's own methods call the base then re-derive the thumb; the
    # unqualified `self.` spellings would recurse.
    text = replace_in_fn(
        text, "impl SliderClass {", "unsafe fn Set_Maximum(",
        (("self.Set_Maximum(value)",
          "GaugeClass::Set_Maximum("
          "&mut *(self as *mut SliderClass as *mut GaugeClass), value)"),), 1)
    text = replace_in_fn(
        text, "impl SliderClass {", "unsafe fn Set_Value(",
        (("self.Set_Value(value)",
          "GaugeClass::Set_Value("
          "&mut *(self as *mut SliderClass as *mut GaugeClass), value)"),), 1)
    text = replace_in_fn(
        text, "impl SliderClass {", "unsafe fn Draw_Me(",
        (("self.Draw_Me(forced)",
          "GaugeClass::Draw_Me("
          "&mut *(self as *mut SliderClass as *mut GaugeClass), forced)"),), 1)
    text = replace_in_fn(
        text, "impl SliderClass {", "unsafe fn Action(",
        (("self.Action(",
          "GaugeClass::Action("
          "&mut *(self as *mut SliderClass as *mut GaugeClass), "),), 4)

    text = text.replace(
        "GaugeClass::Flag_To_Redraw((self as *mut SliderClass))",
        "GaugeClass::Flag_To_Redraw("
        "(self as *mut SliderClass as *mut GaugeClass))")
    text = text.replace(
        "ControlClass::Draw_Me((self as *mut SliderClass), forced)",
        "ControlClass::Draw_Me("
        "(self as *mut SliderClass as *mut ControlClass), forced)")
    text = text.replace(
        "ControlClass::Draw_Me((self as *mut GaugeClass), forced)",
        "ControlClass::Draw_Me("
        "(self as *mut GaugeClass as *mut ControlClass), forced)")

    # Within the flattened gauge bodies, the three virtual members dispatch to
    # the slider's overrides in the shipped object.
    text = replace_in_fn(
        text, "impl GaugeClass {", "unsafe fn Draw_Me(&mut self",
        (("(unsafe { self.Draw_Thumb() });",
          "(unsafe { SliderClass::Draw_Thumb("
          "&mut *(self as *mut GaugeClass as *mut SliderClass)) });"),), 1)
    text = replace_in_fn(
        text, "impl GaugeClass {", "unsafe fn Action(&mut self",
        (("self.Set_Value(",
          "SliderClass::Set_Value("
          "&mut *(self as *mut GaugeClass as *mut SliderClass), "),
         ("(unsafe { self.Thumb_Pixels() })",
          "(unsafe { SliderClass::Thumb_Pixels("
          "&mut *(self as *mut GaugeClass as *mut SliderClass)) })")), 1)

    text = publish(text)

    marker = "pub unsafe fn __cpp2rust_init_globals() {"
    if marker not in text:
        raise SystemExit(
            "patch_slider_output: the global initialiser is missing")
    text = text.rstrip() + "\n\n" + APPENDIX

    for needle, why in (
            ("GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,",
             "the base constructor was not restored"),
            ("pub unsafe fn destroy_0(this: *mut SliderClass)",
             "the shipped destructor was not restored"),
            ("GaugeClass::Set_Maximum(&mut *(self as *mut SliderClass as *mut GaugeClass)",
             "SliderClass::Set_Maximum still recurses"),
            ("GaugeClass::Set_Value(&mut *(self as *mut SliderClass as *mut GaugeClass)",
             "SliderClass::Set_Value still recurses"),
            ("GaugeClass::Draw_Me(&mut *(self as *mut SliderClass as *mut GaugeClass)",
             "SliderClass::Draw_Me still recurses"),
            ("GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass)",
             "SliderClass::Action still recurses"),
            ("SliderClass::Set_Value(&mut *(self as *mut GaugeClass as *mut SliderClass)",
             "the gauge's virtual Set_Value was not rebound"),
            ("SliderClass::Draw_Thumb(&mut *(self as *mut GaugeClass as *mut SliderClass)",
             "the gauge's virtual Draw_Thumb was not rebound"),
            ("SliderClass::Thumb_Pixels(&mut *(self as *mut GaugeClass as *mut SliderClass)",
             "the gauge's virtual Thumb_Pixels was not rebound"),
            ("crate::rec_draw_box(", "the Draw_Box recorder route is missing"),
            ("crate::rec_hide_mouse(", "the hide-mouse route is missing"),
            ("crate::rec_fill_rect(", "the fill recorder is missing")):
        if needle not in text:
            raise SystemExit("patch_slider_output: " + why)

    for leftover in ("self.Set_Maximum(value)\n", "self.Set_Value(value)\n",
                     "self.Draw_Me(forced)\n", "self.Action(flags, key)\n",
                     "StuckOn_8", "LogicPage_6", "SeenBuff_7",
                     "ColorScheme_9", "Draw_Box_11", "Conditional_Hide_Mouse_10",
                     "Conditional_Show_Mouse_12", "Get_Mouse_X_13",
                     "Get_Mouse_Y_14"):
        if leftover in text:
            raise SystemExit(
                "patch_slider_output: a dangling `%s` survived" % leftover)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_slider_output: braces unbalanced by %d" % depth)

    Path(sys.argv[2]).write_text(text)
    print("patch_slider_output: %d bytes written to %s"
          % (len(text), sys.argv[2]))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
