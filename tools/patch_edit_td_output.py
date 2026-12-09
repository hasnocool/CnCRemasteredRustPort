#!/usr/bin/env python3
"""Apply the closure-specific fixes the TiberianDawn ``EditClass`` translation
needs.

``TIBERIANDAWN/EDIT.CPP`` is ~156 own live lines: the constructor, destructor,
``Set_Text``, ``Draw_Me``, ``Action``, ``Draw_Background``, ``Draw_Text`` and
``Handle_Key``. Its bases ``ControlClass``/``GadgetClass`` are supplied
de-virtualised by ``editstub.h`` with the shipped bodies, and ``editstub.cpp``
supplies the gadget statics, the drawing/font recorders and the keyboard seam.

**The behaviours are the whole risk.** The TD constructor stores the print
flags, sets ``Color = CC_GREEN`` and calls ``Set_Text`` (`EDIT.CPP:80-105`);
``Action`` sets the focus on ``LEFTPRESS``, consumes ``KN_ESC``, and otherwise
routes the translated ASCII through ``Handle_Key`` (`EDIT.CPP:218-297`);
``Handle_Key`` rejects invisible and leading-space characters, upper-cases when
``UPPERCASE``, filters on ``NUMERIC``/``ALPHA``/``MISC`` and enforces
``MaxLength`` and the pixel width (`EDIT.CPP:377-462`).

What cpp2rust leaves for this post-pass:

1. **The flattened base prefix.** ``EditClass`` is emitted with only
   ``ID``/``Peer`` and its own fields; the ``GadgetClass`` region it uses
   (``X``/``Y``/``Width``/``Height``/``Flags``/``IsToRepaint``/``IsSticky``/
   ``IsDisabled``) is restored ahead of it, matching the C++ layout.
2. **The base constructor chain.** ``ControlClass::construct`` only writes
   ``ID``/``Peer``; the shipped ``GadgetClass(x, y, w, h, flags, sticky)``
   chain is restored, and ``EditClass::construct`` chains
   ``ControlClass(id, x, y, w, h, LEFTPRESS)`` (`EDIT.CPP:80-81`).
3. **The qualified base calls.** Every call spelled ``self.X`` where C++ named
   ``GadgetClass::X``/``ControlClass::X`` is rebound, so no flattened base call
   recurses.
4. **The missing base notification.** ``GadgetClass::Peer_To_Peer`` is the
   shipped empty body (`GADGET.H:138`); cpp2rust dropped it, so it is supplied.
5. **The C library predicates.** ``isgraph`` is a libc call cpp2rust names
   ``isgraph_17``; the ASCII definition is supplied.
6. **Published state and stable names** for the crate wrapper and the tests.

Usage: patch_edit_td_output.py IN.rs OUT.rs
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
    raise SystemExit("patch_edit_td_output: unbalanced braces")


def impl_block(text: str, header: str) -> tuple[int, int]:
    start = text.find(header)
    if start == -1:
        raise SystemExit("patch_edit_td_output: `%s` is missing" % header)
    brace = text.find("{", start)
    return start, matching_brace(text, brace)


def struct_end(text: str, name: str) -> tuple[int, int]:
    start = text.find("pub struct %s {" % name)
    if start == -1:
        raise SystemExit("patch_edit_td_output: the `%s` struct is missing" % name)
    if text.find("pub struct %s {" % name, start + 1) != -1:
        raise SystemExit("patch_edit_td_output: the `%s` struct is duplicated" % name)
    return start, text.find("\n}\n", start)


EDIT_FIELDS_OLD = """pub struct EditClass {
    pub ID: u32,
    Peer: *mut GadgetClass,
"""

EDIT_FIELDS_NEW = """pub struct EditClass {
    // The shipped bases, flattened in C++ order: GadgetClass's region first,
    // then ControlClass's ID and Peer link.
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    Peer: *mut GadgetClass,
"""

CONTROL_CONSTRUCT_BODY = """        (&raw mut (*this).ID).write((id as u32));
        (&raw mut (*this).Peer).write(std::ptr::null_mut());"""


CONTROL_CONSTRUCT_NEW_BODY = '        // `CONTROL.CPP:70-74`: the flattened base is\n        // `GadgetClass(x, y, w, h, flags, sticky)` over an identical layout.\n        GadgetClass::construct(\n            this as *mut GadgetClass, x, y, w, h, flags, sticky,\n        );\n        (&raw mut (*this).ID).write((id as u32));\n        (&raw mut (*this).Peer).write(std::ptr::null_mut());'

EDIT_CHAIN_OLD = """        (&raw mut (*this).IsReadOnly).write(0_i32);
        (*this).TextFlags"""

EDIT_CHAIN_NEW = """        (&raw mut (*this).IsReadOnly).write(0_i32);
        // `EDIT.CPP:80-81`: `ControlClass(id, x, y, w, h, LEFTPRESS)` first.
        ControlClass::construct(
            this as *mut ControlClass,
            (id as u32),
            x,
            y,
            w,
            h,
            (GadgetClass_FlagEnum_LEFTPRESS as u32),
            0,
        );
        (*this).TextFlags"""

PEER_TO_PEER = """
    /// `GADGET.H:138`'s empty base body, which cpp2rust dropped because the
    /// stub declares it inline.
    pub unsafe fn Peer_To_Peer(&mut self, _flags: u32, _key: *mut KeyNumType,
                               _from: *mut ControlClass) {}
"""

SHIM_IMPORT = ("\nuse cnc_support::libcshim::cnc_strlen;\n"
               "use cnc_support::postfix::*;")

VARARG_TAIL_FN = """    mut flag: u16,
    __args: Box<[VaArg]>,
) {
}"""
VARARG_TAIL_FN_STRIPPED = """    mut flag: u16,
) {
    let _ = (text, x, y, fore, back, flag);
}"""

VARARG_TAIL_CALL = """                    (*this).TextFlags,
                    Box::new([]),
                )"""
VARARG_TAIL_CALL_STRIPPED = """                    (*this).TextFlags,
                )"""

APPENDIX = """
// ---------------------------------------------------------------------------
// What the translation cannot spell: the libc predicates, the stable state
// accessors the crate wrapper needs, and the harness knobs for the closure
// recorders defined in `editstub.cpp`.
// ---------------------------------------------------------------------------

/// `isgraph` over the shipped ASCII range: printable and not a space.
pub unsafe fn isgraph_17(c: i32) -> i32 {
    (((0x21..=0x7e).contains(&c)) as i32)
}

/// `isalpha`, ASCII.
pub unsafe fn cnc_isalpha(c: i32) -> i32 {
    (((0x41..=0x5a).contains(&c) || (0x61..=0x7a).contains(&c)) as i32)
}

/// `isdigit`, ASCII.
pub unsafe fn cnc_isdigit(c: i32) -> i32 {
    (((0x30..=0x39).contains(&c)) as i32)
}

/// `isalnum`, ASCII.
pub unsafe fn cnc_isalnum(c: i32) -> i32 {
    ((cnc_isalpha(c) != 0 || cnc_isdigit(c) != 0) as i32)
}

pub unsafe fn cnc_edit_record_ptr() -> *const CNC_Edit_Record {
    Record_24_get()
}

/// Clear the recorder and put a sentinel in every argument slot, mirroring
/// `CNC_Edit_Record_Reset` in `editstub.cpp`.
pub unsafe fn cnc_edit_record_reset() {
    *Record_24_get_mut() = CNC_Edit_Record::default();
    let r = Record_24_get_mut();
    r.DrawMeForced = -1;
    r.DrawMeResult = -1;
}

pub unsafe fn cnc_edit_set_logic_page(on_seen: i32) {
    *LogicPage_1_get_mut() = if on_seen != 0 {
        &raw mut (*SeenBuff_2_get_mut())
    } else {
        &raw mut (*OtherPage_25_get_mut())
    };
}

pub unsafe fn cnc_edit_set_color_scheme(scheme: *mut RemapControlType) {
    *ColorScheme_9_get_mut() = scheme;
}

pub unsafe fn cnc_edit_set_font(height: i32, x_spacing: i32) {
    *FontHeight_4_get_mut() = (height as c_char);
    *FontXSpacing_3_get_mut() = x_spacing;
}

pub unsafe fn cnc_edit_set_keyboard_ascii(ascii: i32) {
    *EditStubAscii_26_get_mut() = ascii;
}

pub unsafe fn cnc_edit_reset_focus() {
    *Focused_8_get_mut() = std::ptr::null_mut();
    *StuckOn_7_get_mut() = std::ptr::null_mut();
}

pub unsafe fn cnc_edit_get_focused() -> *mut GadgetClass {
    *Focused_8_get_mut()
}

pub unsafe fn cnc_edit_get_x(this: *const EditClass) -> i32 { (*this).X }
pub unsafe fn cnc_edit_get_y(this: *const EditClass) -> i32 { (*this).Y }
pub unsafe fn cnc_edit_get_width(this: *const EditClass) -> i32 { (*this).Width }
pub unsafe fn cnc_edit_get_height(this: *const EditClass) -> i32 { (*this).Height }
pub unsafe fn cnc_edit_get_flags(this: *const EditClass) -> u32 { (*this).Flags }
pub unsafe fn cnc_edit_get_id(this: *const EditClass) -> u32 { (*this).ID }
pub unsafe fn cnc_edit_get_to_repaint(this: *const EditClass) -> u32 {
    (*this).IsToRepaint
}
pub unsafe fn cnc_edit_get_text(this: *const EditClass) -> *mut c_char {
    (*this).String
}
pub unsafe fn cnc_edit_get_max_length(this: *const EditClass) -> i32 {
    (*this).MaxLength
}
pub unsafe fn cnc_edit_get_length(this: *const EditClass) -> i32 {
    (*this).Length
}
pub unsafe fn cnc_edit_get_edit_flags(this: *const EditClass) -> u32 {
    (*this).EditFlags
}
pub unsafe fn cnc_edit_get_text_flags(this: *const EditClass) -> u16 {
    (*this).TextFlags
}
pub unsafe fn cnc_edit_get_color(this: *const EditClass) -> i32 {
    (*this).Color
}
pub unsafe fn cnc_edit_get_read_only(this: *const EditClass) -> i32 {
    (*this).IsReadOnly
}
pub unsafe fn cnc_edit_set_edit_flags(this: *mut EditClass, flags: u32) {
    (*this).EditFlags = flags;
}
pub unsafe fn cnc_edit_set_text_flags(this: *mut EditClass, flags: u16) {
    (*this).TextFlags = flags;
}
"""


def assert_shape(text: str) -> None:
    if "pub type KeyNumType = u32;" not in text:
        raise SystemExit("patch_edit_td_output: KeyNumType changed")
    for needle, why in (
            ("pub const KeyNumType_KN_NONE: KeyNumType = 0;",
             "KN_NONE is not the shipped 0"),
            ("pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;",
             "KN_BUTTON is not the shipped 0x8000"),
            ("pub const KeyNumType_KN_ESC: KeyNumType = 4123;",
             "KN_ESC is not the shipped 0x101B"),
            ("pub const KeyNumType_KN_RETURN: KeyNumType = 4109;",
             "KN_RETURN is not the shipped 0x100D"),
            ("pub const KeyNumType_KN_BACKSPACE: KeyNumType = 4104;",
             "KN_BACKSPACE is not the shipped 0x1008"),
            ("pub const anon_0_TPF_CENTER: anon_0 = 256;",
             "TPF_CENTER is not the shipped 0x100"),
            ("pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;",
             "TPF_BRIGHT_COLOR is not the shipped 0x2000"),
            ("pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;",
             "BOXSTYLE_BOX is not the shipped 4"),
            ("pub const ColorType_TBLACK: ColorType = 0;",
             "TBLACK is not the shipped 0"),
            ("pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;",
             "LEFTPRESS is not the shipped 1"),
            ("pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;",
             "LEFTRELEASE is not the shipped 4"),
            ("pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;",
             "KEYBOARD is not the shipped 0x100"),
            ("pub const EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;",
             "ALPHANUMERIC is not the shipped 7")):
        if needle not in text:
            raise SystemExit("patch_edit_td_output: " + why)

    if text.count(EDIT_FIELDS_OLD) != 1:
        raise SystemExit(
            "patch_edit_td_output: the EditClass base prefix shape changed")
    for name in ("GadgetClass", "ControlClass", "EditClass"):
        struct_end(text, name)
    if text.count("pub struct EditClass {") != 1:
        raise SystemExit("patch_edit_td_output: the EditClass struct changed")
    if text.count("pub unsafe fn construct(") != 3:
        raise SystemExit(
            "patch_edit_td_output: the three shipped constructors changed")
    if CONTROL_CONSTRUCT_BODY not in text:
        raise SystemExit(
            "patch_edit_td_output: the ControlClass constructor body changed")
    for needle, why in (
            ("(*this).TextFlags = flags;",
             "the constructor no longer stores the print flags"),
            ("(*this).Color = (CCPaletteType_CC_GREEN as i32);",
             "the constructor no longer sets CC_GREEN"),
            ("(((*FontHeight_4_get_mut()) as i32) + (2))",
             "the shipped height arithmetic changed"),
            ("Keyboard::To_ASCII(",
             "the keyboard translation is missing"),
            ("(*self.String.offset((self.Length.postfix_inc()) as isize)) =",
             "Handle_Key no longer appends the accepted character"),
            ("self.Length = ((cnc_strlen((self.String).cast_const())) as i32);",
             "Set_Text no longer recomputes Length"),
            ("self.MaxLength = ((max_len) - (1));",
             "Set_Text no longer stores max_len-1")):
        if needle not in text:
            raise SystemExit("patch_edit_td_output: " + why)

    for header, count in (("impl GadgetClass {", 1),
                          ("impl ControlClass {", 1),
                          ("impl EditClass {", 1)):
        if text.count(header) != count:
            raise SystemExit(
                "patch_edit_td_output: `%s` is missing or duplicated" % header)
    if "unsafe fn Peer_To_Peer" in text:
        raise SystemExit(
            "patch_edit_td_output: Peer_To_Peer is already present")


def rebind_impl(text: str, header: str, replacements: list) -> str:
    start, end = impl_block(text, header)
    body = text[start:end]
    for old, new in replacements:
        if old not in body:
            raise SystemExit(
                "patch_edit_td_output: `%s` is missing from `%s`" % (old, header))
        body = body.replace(old, new)
    return text[:start] + body + text[end:]


def publish_impl(text: str, header: str, methods: tuple) -> str:
    start, end = impl_block(text, header)
    body = text[start:end]
    for method in methods:
        body = body.replace("unsafe fn %s(" % method, "pub unsafe fn %s(" % method)
    return text[:start] + body + text[end:]


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_edit_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()

    assert_shape(text)

    # The C++ layout prefix, the two base constructor chains and the dropped
    # base notification.
    # cpp2rust emits `cnc_strlen` and the `postfix_*` increment operators as
    # bare names; `cnc_support` supplies both, so scope them in.
    _shim_at = text.find("use std::ffi::{c_char, c_void};")
    if _shim_at != -1:
        _shim_at += len("use std::ffi::{c_char, c_void};")
        text = text[:_shim_at] + SHIM_IMPORT + text[_shim_at:]
    else:
        text = SHIM_IMPORT + text

    text = text.replace(EDIT_FIELDS_OLD, EDIT_FIELDS_NEW)
    if CONTROL_CONSTRUCT_BODY in text and (
            "GadgetClass::construct(" not in
            text.split("impl ControlClass {")[1].split("unsafe fn ")[0]):
        text = text.replace(
            CONTROL_CONSTRUCT_BODY,
            CONTROL_CONSTRUCT_NEW_BODY, 1)
    text = text.replace(
        "impl ControlClass {\npub unsafe fn construct(\n"
        "        this: *mut Self,\n        mut id: i32,",
        "impl ControlClass {\npub unsafe fn construct(\n"
        "        this: *mut Self,\n        mut id: u32,")

    # `EditClass::construct` chains `id` straight through.
    text = text.replace(
        "        EditClass::construct(\n",
        "        EditClass::construct(\n")
    text = text.replace(EDIT_CHAIN_OLD, EDIT_CHAIN_NEW)

    start, end = impl_block(text, "impl GadgetClass {")
    brace = text.find("{", start)
    text = text[:brace + 1] + PEER_TO_PEER + text[brace + 1:]

    # `Fancy_Text_Print` is variadic in `FUNCTION.H:448-449`; cpp2rust lowers
    # the `...` to `Box<[VaArg]>`. TD still calls it (`EDIT.CPP:89`), so the
    # named arguments stay and the tail goes.
    text = text.replace(VARARG_TAIL_FN, VARARG_TAIL_FN_STRIPPED)
    text = text.replace(VARARG_TAIL_CALL, VARARG_TAIL_CALL_STRIPPED)

    # `ControlClass`'s two flattened base calls.
    text = rebind_impl(text, "impl ControlClass {", [
        ("(unsafe { self.Draw_Me(forced) })",
         "(unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });"),
        ("return (unsafe { self.Action(flags, key) });",
         "return (unsafe { GadgetClass::Action(&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });"),
    ])

    # `ControlClass::Draw_Me` -- the cpp2rust lowering (already rebound above)
    # has `self.Draw_Background()`, which is EditClass's own method, and a
    # stray `;`. `CONTROL.CPP:193-200` informs the peer and defers to
    # `GadgetClass::Draw_Me`.
    text = text.replace(
        "        if ((unsafe { GadgetClass::Draw_Me(&mut *(self as *mut "
        "ControlClass as *mut GadgetClass), forced) }); != 0) {\n"
        "            (unsafe { self.Draw_Background() });\n"
        "            return ((true) as i32);\n"
        "        }\n"
        "        return ((false) as i32);",
        "        if !(self.Peer).is_null() {\n"
        "            (unsafe { (*self.Peer).Draw_Me((false as i32)) });\n"
        "        }\n"
        "        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut "
        "ControlClass as *mut GadgetClass), forced) });")

    # `EditClass`'s flattened base calls. `ControlClass` owns Draw_Me/Action;
    # GadgetClass owns Set_Focus/Clear_Focus/Has_Focus/Flag_To_Redraw.
    edit_to_gadget = "&mut *(self as *mut EditClass as *mut GadgetClass)"
    text = rebind_impl(text, "impl EditClass {", [
        ("(unsafe { self.Draw_Me(forced) })",
         "(unsafe { ControlClass::Draw_Me(&mut *(self as *mut EditClass as *mut ControlClass), forced) })"),
        ("return (unsafe { self.Action(flags, key) });",
         "return (unsafe { ControlClass::Action(&mut *(self as *mut EditClass as *mut ControlClass), flags, key) });"),
        ("(unsafe { self.Has_Focus() })",
         "(unsafe { GadgetClass::Has_Focus(%s) })" % edit_to_gadget),
        ("(unsafe { self.Clear_Focus() });",
         "(unsafe { GadgetClass::Clear_Focus(%s) });" % edit_to_gadget),
        ("(unsafe { self.Flag_To_Redraw() });",
         "(unsafe { GadgetClass::Flag_To_Redraw(%s) });" % edit_to_gadget),
    ])

    # `EditClass::Action`'s `self.Set_Focus()` reaches the GadgetClass base.
    start, end = impl_block(text, "impl EditClass {")
    body = text[start:end]
    old = "(unsafe { self.Set_Focus() });"
    if old not in body:
        raise SystemExit(
            "patch_edit_td_output: Set_Focus call is missing")
    body = body.replace(
        old, "(unsafe { GadgetClass::Set_Focus(%s) });" % edit_to_gadget)
    text = text[:start] + body + text[end:]

    # Publish the methods the wrapper and the tests call.
    text = publish_impl(text, "impl GadgetClass {", (
        "Action", "Draw_Me", "Flag_To_Redraw", "Sticky_Process", "Set_Focus",
        "Clear_Focus", "Has_Focus"))
    text = publish_impl(text, "impl ControlClass {", (
        "Make_Peer", "Draw_Me", "Get_ID", "Action"))
    text = publish_impl(text, "impl EditClass {", (
        "Set_Text", "Draw_Background", "Draw_Text", "Handle_Key",
        "Draw_Me", "Action", "Get_Text"))

    text += APPENDIX

    # Post-state: the prefix, both chains, the rebinds and the published API.
    for needle, why in (
            ("pub struct EditClass {\n    // The shipped bases",
             "the EditClass base prefix was not restored"),
            ("GadgetClass::construct(\n            this as *mut GadgetClass, x, y, w, h, flags, sticky,",
             "the ControlClass base chain was not restored"),
            ("ControlClass::construct(\n            this as *mut ControlClass,\n            (id as u32),",
             "the EditClass base chain was not restored"),
            ("pub unsafe fn Peer_To_Peer(&mut self, _flags: u32,",
             "the base notification was not supplied"),
            ("GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass)",
             "the ControlClass base draw call was not rebound"),
            ("GadgetClass::Action(&mut *(self as *mut ControlClass as *mut GadgetClass)",
             "the ControlClass base action call was not rebound"),
            ("ControlClass::Draw_Me(&mut *(self as *mut EditClass as *mut ControlClass)",
             "the EditClass base draw call was not rebound"),
            ("ControlClass::Action(&mut *(self as *mut EditClass as *mut ControlClass)",
             "the EditClass base action call was not rebound"),
            ("GadgetClass::Has_Focus(", "the Has_Focus calls were not rebound"),
            ("pub unsafe fn isgraph_17(c: i32) -> i32",
             "the isgraph predicate is missing"),
            ("pub unsafe fn cnc_edit_record_ptr()",
             "the stable recorder accessor is missing")):
        if needle not in text:
            raise SystemExit("patch_edit_td_output: " + why)

    if re.search(r"self\.(Has_Focus|Clear_Focus|Flag_To_Redraw|Draw_Me|"
                 r"Action|Set_Focus)\(", text):
        raise SystemExit(
            "patch_edit_td_output: a dangling flattened base call survived")
    if "pub unsafe fn Handle_Key" not in text:
        raise SystemExit(
            "patch_edit_td_output: Handle_Key was not published")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(
            "patch_edit_td_output: braces unbalanced by %d" % depth)

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
