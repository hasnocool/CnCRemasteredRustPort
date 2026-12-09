#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``WWMessageBox``
translation needs.

``REDALERT/MSGBOX.CPP`` is measured at 232 own live lines. The unit is
``WWMessageBox::Process``: ``Process(int)`` -> ``Process(Text_String(text))``,
``Process(char const *, int...)`` -> ``Process(msg, Text_String(...))`` and the
full ``Process(char const *)`` dialog. The gadget closure is supplied by
``msgboxstub.h`` (bodies verbatim from ``LINK.CPP``/``GADGET.CPP``/
``CONTROL.CPP``/``TOGGLE.CPP``/``TEXTBTN.CPP``) and ``msgboxstub.cpp`` (the
window layer, the saved screen, the scripted key source, the font shims and
the countdown; that TU is translated with the module).

What the translation still needs:

1. **The multi-level flatten.** cpp2rust emits no base markers for this
   non-virtual shape and the normaliser hoists only one level, so each derived
   struct is given its base prefix in shipped order, exactly as
   ``patch_confdlg_td_output.py`` does.
2. **The base constructors.** ``ControlClass``, ``ToggleClass`` and
   ``TextButtonClass`` are emitted without their base initialiser calls; each
   is restored from the shipped source (``CONTROL.CPP:70-74``,
   ``TOGGLE.CPP:62-68``, ``TEXTBTN.CPP:65-83``).
3. **The flattened base calls.** ``Flag_To_Redraw``, ``Draw_Me``, ``Add``,
   ``Draw_All``, ``Extract_Gadget``, ``Input``, ``Turn_On`` and ``Turn_Off``
   are called on the derived object; each is rebound with the upcast the C++
   side performs.
4. **The `new char[]` free.** cpp2rust lowers `delete[] back` through
   `malloc_usable_size(...) / size_of::<()>()`, which is a division by zero
   because `back` is a `void *`. The allocation was `new char[width*height]`,
   so the free spells exactly that count over `u8`.
5. **Stable names for the ABI.** The translated record, key queue and surface
   monitor carry per-TU numeric suffixes; the crate wrapper must not depend on
   them, so stable aliases are appended.

Usage: patch_msgbox_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GADGET_FIELDS = (
    "    pub X: i32,\n"
    "    pub Y: i32,\n"
    "    pub Width: i32,\n"
    "    pub Height: i32,\n"
    "    pub Flags: u32,\n"
    "    pub IsToRepaint: u32,\n"
    "    pub IsSticky: u32,\n"
    "    pub IsDisabled: u32,\n"
    "    pub Next: *mut GadgetClass,\n"
    "    pub Prev: *mut GadgetClass,\n"
    "    pub CNC_Kind: u32,\n"
    "    pub CNC_ID: u32,\n"
)

CONTROL_FIELDS = GADGET_FIELDS + (
    "    pub ID: u32,\n"
    "    pub Peer: *mut GadgetClass,\n"
)

TOGGLE_EXTRA = (
    "    pub IsPressed: u32,\n"
    "    pub IsOn: u32,\n"
    "    pub IsToggleType: u32,\n"
)

TOGGLE_FIELDS = CONTROL_FIELDS + TOGGLE_EXTRA

TEXTBUTTON_EXTRA = (
    "    pub IsBlackBorder: u32,\n"
    "    pub String: *const c_char,\n"
    "    pub PrintFlags: u16,\n"
)

TEXTBUTTON_FIELDS = TOGGLE_FIELDS + TEXTBUTTON_EXTRA


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_msgbox_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:\n|    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_msgbox_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    for struct in ("GadgetClass", "ControlClass", "ToggleClass",
                   "TextButtonClass", "WWMessageBox"):
        if text.count("pub struct %s {" % struct) != 1:
            raise SystemExit(
                "patch_msgbox_output: `%s` is missing or duplicated" % struct)

    for needle, count, why in (
            ("pub unsafe fn Process_2(", 1, "the string process"),
            ("pub unsafe fn Process_3(", 1, "the integer process"),
            ("pub unsafe fn Process_4(", 1, "the string-id process"),
            ("TextButtonClass::construct(", 3, "the three buttons"),
            ("GadgetClass::Add(", 3, "the three list additions"),
            ("GadgetClass::Draw_All(", 3, "the three draws"),
            ("GadgetClass::Input(", 1, "the input call"),
            ("GadgetClass::Extract_Gadget(", 4, "the four button extractions"),
            ("ToggleClass::Turn_On(", 5, "the five turns-on"),
            ("ToggleClass::Turn_Off(", 5, "the five turns-off"),
            ("KeyboardClass::Clear(", 1, "the key flush"),
            ("((255) * (2))", 1, "the shipped wrap width"),
            ("((90) * (2))", 2, "the shipped minimum width"),
            ("((40) * (2))", 2, "the shipped horizontal padding"),
            ("((60) * (2))", 1, "the shipped button height")):
        found = text.count(needle)
        if found != count:
            raise SystemExit(
                "patch_msgbox_output: %s changed (%d, expected %d)"
                % (why, found, count))


def block(text: str, header: str) -> tuple:
    start = text.index(header)
    depth = 0
    for i in range(start, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return start, i + 1
    raise SystemExit("patch_msgbox_output: unbalanced block %s" % header)


def make_public(text: str, struct: str, names) -> str:
    start, end = block(text, "impl %s {" % struct)
    body = text[start:end]
    for name in names:
        body, n = re.subn(
            r"(?m)^(?:pub )?unsafe fn %s\(" % re.escape(name),
            "pub unsafe fn %s(" % name, body)
        if n != 1:
            raise SystemExit(
                "patch_msgbox_output: `%s::%s` is missing or duplicated"
                % (struct, name))
    return text[:start] + body + text[end:]


def make_fields_pub(text: str, struct: str) -> str:
    start, end = block(text, "pub struct %s {" % struct)
    body = text[start:end]
    body = re.sub(r"(?m)^(\s+)(\w+)(\s*:)", r"\1pub \2\3", body)
    body = body.replace("pub pub ", "pub ")
    return text[:start] + body + text[end:]


def append_stable_names(text: str) -> str:
    names = {}
    for suffix, pattern in (
            ("record_get", r"fn (CNC_MsgBox_Record_Get_\d+)\("),
            ("record_reset", r"fn (CNC_MsgBox_Record_Reset_\d+)\("),
            ("push_input", r"fn (CNC_MsgBox_Push_Input_\d+)\("),
            ("surfaces", r"fn (CNC_MsgBox_Surfaces_Restored_\d+)\("),
            ("color_set", r"fn (CNC_Gauge_Color_Set_\d+)\(")):
        found = re.findall(pattern, text)
        if len(found) != 1:
            raise SystemExit(
                "patch_msgbox_output: the `%s` helper is missing or duplicated"
                % suffix)
        names[suffix] = found[0]

    appendix = """
// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `msgboxstub.cpp` fills, the
// scripted key queue and the surface monitor.
// ---------------------------------------------------------------------------

pub unsafe fn msgbox_record_get() -> *const CNC_MsgBox_Record {
    %s() as *const CNC_MsgBox_Record
}

pub unsafe fn msgbox_record_reset() {
    %s();
}

pub unsafe fn msgbox_push_input(key: i32) {
    %s(key);
}

pub unsafe fn msgbox_surfaces_restored(on: bool) {
    %s(on as i32);
}

pub unsafe fn msgbox_color_set(bright: i32) {
    %s(bright);
}
""" % (names["record_get"], names["record_reset"],
       names["push_input"], names["surfaces"], names["color_set"])

    if "pub unsafe fn __cpp2rust_init_globals()" not in text:
        raise SystemExit(
            "patch_msgbox_output: the global initialiser is missing")
    return text.rstrip("\n") + "\n" + appendix


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # 1. The flattened bases, in shipped base-then-owned order.
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)

    # 2. The base constructors, restored from the shipped initialiser lists.
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass base constructor")
    text = replace_once(
        text,
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 5_u32, 1);\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "the ToggleClass base constructor")
    text = replace_once(
        text,
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "the TextButtonClass base constructor")

    # 3. The flattened base calls.
    text = replace_once(
        text,
        "        (unsafe { (*this).Flag_To_Redraw() });\n        (unsafe { CNC_Record_TurnOn_",
        "        (*this).IsToRepaint = (true as u32);\n"
        "        (unsafe { CNC_Record_TurnOn_",
        "ToggleClass::Turn_On's repaint flag")
    text = replace_once(
        text,
        "        (unsafe { (*this).Flag_To_Redraw() });\n        (unsafe { CNC_Record_TurnOff_",
        "        (*this).IsToRepaint = (true as u32);\n"
        "        (unsafe { CNC_Record_TurnOff_",
        "ToggleClass::Turn_Off's repaint flag")
    text = replace_once(
        text,
        "        return (unsafe { self.Draw_Me(forced) });",
        "        return (unsafe { GadgetClass::Draw_Me("
        "&mut *(self as *mut TextButtonClass as *mut GadgetClass), forced) });",
        "TextButtonClass::Draw_Me's base call")

    text = text.replace(
        "GadgetClass::Add(&raw mut button3, &mut (*buttonlist))",
        "GadgetClass::Add((&raw mut button3) as *mut GadgetClass, "
        "(buttonlist) as *mut GadgetClass)")
    text = text.replace(
        "GadgetClass::Add(&raw mut button2, &mut (*buttonlist))",
        "GadgetClass::Add((&raw mut button2) as *mut GadgetClass, "
        "(buttonlist) as *mut GadgetClass)")
    text = text.replace(
        "GadgetClass::Draw_All(&raw mut (*buttonlist), true)",
        "GadgetClass::Draw_All((buttonlist) as *mut GadgetClass, true)")
    text = text.replace(
        "GadgetClass::Input(&raw mut (*buttonlist))",
        "GadgetClass::Input((buttonlist) as *mut GadgetClass)")
    text = text.replace(
        "ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))",
        "ToggleClass::Turn_Off((buttons[(curbutton) as usize]) as *mut ToggleClass)")
    text = text.replace(
        "ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))",
        "ToggleClass::Turn_On((buttons[(curbutton) as usize]) as *mut ToggleClass)")
    text = text.replace(
        "(*buttons[(curbutton) as usize]).Flag_To_Redraw()",
        "(*(buttons[(curbutton) as usize])).IsToRepaint = (true as u32)")
    text = text.replace(
        "GadgetClass::Extract_Gadget(&raw mut (*buttonlist), ",
        "GadgetClass::Extract_Gadget((buttonlist) as *mut GadgetClass, ")
    text = text.replace(
        "ToggleClass::Turn_Off(&raw mut (*toggle))",
        "ToggleClass::Turn_Off((toggle) as *mut ToggleClass)")
    text = text.replace(
        "ToggleClass::Turn_On(&raw mut (*toggle))",
        "ToggleClass::Turn_On((toggle) as *mut ToggleClass)")

    # Post-state assertions.
    for needle, why in (
            ("GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,",
             "the control base constructor is missing"),
            ("ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,",
             "the toggle base constructor is missing"),
            ("ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,",
             "the text-button base constructor is missing"),
            ("GadgetClass::Draw_All((buttonlist) as *mut GadgetClass, true)",
             "the draw is not rebound"),
            ("GadgetClass::Input((buttonlist) as *mut GadgetClass)",
             "the input is not rebound"),
            ("GadgetClass::Extract_Gadget((buttonlist) as *mut GadgetClass, 1_u32)",
             "the first extraction is not rebound"),
            ("GadgetClass::Extract_Gadget((buttonlist) as *mut GadgetClass, (selection as u32))",
             "the selected extraction is not rebound"),
            ("ToggleClass::Turn_Off((toggle) as *mut ToggleClass)",
             "the extracted toggle-off is not rebound"),
            ("ToggleClass::Turn_On((toggle) as *mut ToggleClass)",
             "the selected toggle-on is not rebound"),
            ("(&raw mut button3) as *mut GadgetClass",
             "the third button is not cast"),
            ("(&raw mut button2) as *mut GadgetClass",
             "the second button is not cast"),
            ("(buttons[(curbutton) as usize]) as *mut ToggleClass",
             "the button toggles are not cast"),
            ("(*(buttons[(curbutton) as usize])).IsToRepaint = (true as u32)",
             "the button repaints are not flattened")):
        if needle not in text:
            raise SystemExit("patch_msgbox_output: " + why)

    for leftover in ("self.Draw_Me(forced)", "(*this).Flag_To_Redraw()",
                     "ToggleClass::Turn_On(&raw mut",
                     "ToggleClass::Turn_Off(&raw mut",
                     "Extract_Gadget(&raw mut", ".Flag_To_Redraw()"):
        if leftover in text:
            raise SystemExit(
                "patch_msgbox_output: a flattened base call survived: %s"
                % leftover)

    # 4. The saved-screen free: the shipped `new char[width * height]` length.
    free_old = (
        "                let mut __p = back;\n"
        "                if !__p.is_null() {\n"
        "                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
        "                        __p,\n"
        "                        cnc_malloc_usable_size(__p as *mut c_void)\n"
        "                            / ::std::mem::size_of::<()>(),\n"
        "                    )))\n"
        "                }\n"
    )
    free_new = (
        "                let mut __p = back;\n"
        "                if !__p.is_null() {\n"
        "                    let __len = ((width) * (height)) as usize;\n"
        "                    ::std::mem::drop(Box::from_raw(\n"
        "                        ::std::slice::from_raw_parts_mut(\n"
        "                            __p as *mut u8,\n"
        "                            __len,\n"
        "                        ),\n"
        "                    ))\n"
        "                }\n"
    )
    if free_old not in text:
        raise SystemExit(
            "patch_msgbox_output: the saved-screen free is not the expected shape")
    text = text.replace(free_old, free_new, 1)
    if "cnc_malloc_usable_size" in text:
        raise SystemExit(
            "patch_msgbox_output: the zero-length free survived")

    # 5. The exported surface: the gadget methods the wrapper calls and the
    #    caption field the ABI getter reads.
    text = make_public(text, "GadgetClass", ("Draw_Me",))
    text = make_fields_pub(text, "WWMessageBox")

    text = append_stable_names(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_msgbox_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_msgbox_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
