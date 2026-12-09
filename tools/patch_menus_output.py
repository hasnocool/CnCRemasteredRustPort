#!/usr/bin/env python3
"""Apply the closure-specific fixes the `menus` translation needs.

`REDALERT/MENUS.CPP` is translated against `menusstub.h`, whose gadget
hierarchy is four classes deep (`GadgetClass` -> `ControlClass` ->
`ToggleClass` -> `TextButtonClass`). cpp2rust emits each class's own fields
only and no base-constructor calls, so the patch:

1. **hoists every base's fields to the derived's offset zero**, in C++
   declaration order. The module casts a `TextButtonClass *` to `ControlClass *`
   / `ToggleClass *` / `GadgetClass *`, which C++'s single inheritance makes
   sound and which the Rust structs have to spell.
2. **restores the three base-constructor calls** the shipped constructors
   begin with (`GadgetClass`, `ControlClass` with
   `LEFTPRESS|LEFTRELEASE|sticky`, `ToggleClass`).
3. **casts every inherited-method receiver**: `GadgetClass::X(this)` inside a
   derived impl, and the `buttons[curbutton]` / `commands` pointers in
   `Main_Menu`.
4. **fixes the one fallthrough switch**. `Check_Menu`'s `KN_LMOUSE` case falls
   through into `KN_RETURN`; cpp2rust emits its `switch!` macro for that,
   which this crate does not carry. The arm is rewritten to the two statements
   the fallthrough performs (`select = newitem; break`) and the whole switch
   becomes a labelled block. Every other arm keeps its `break`.
5. **publishes every field** the wrapper reads.

Usage: patch_menus_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GADGET_FIELDS = ("X", "Y", "Width", "Height", "Flags", "IsToRepaint",
                 "IsSticky", "IsDisabled", "Next", "Prev", "CNC_Kind",
                 "CNC_ID")
CONTROL_FIELDS = ("ID", "Peer")
TOGGLE_FIELDS = ("IsPressed", "IsOn", "IsToggleType")
TEXTBTN_FIELDS = ("IsBlackBorder", "String", "PrintFlags")


def field_lines(text, struct_name):
    marker = "pub struct %s {" % struct_name
    i = text.index(marker)
    body = text[i:text.index("\n}\n", i)]
    out = []
    for line in body.splitlines():
        m = re.match(r"\s*(?:pub\s+)?(\w+)\s*:", line)
        if m:
            out.append((m.group(1), line.strip().rstrip(",")))
    return out


def hoist(text, base, derived, expected):
    fields = field_lines(text, base)
    if [n for n, _ in fields] != list(expected):
        raise SystemExit(
            "patch_menus_output: %s's fields are not the expected %s"
            % (base, ", ".join(n for n, _ in fields)))
    marker = "pub struct %s {" % derived
    i = text.index(marker)
    hoisted = ["    pub %s: %s," % (name, decl.split(":", 1)[1].strip())
               for name, decl in fields]
    return text[:i] + marker + "\n" + "\n".join(hoisted) + text[i + len(marker):]


def impl_blocks(text):
    for match in re.finditer(r"^impl (\w+) \{", text, re.M):
        brace = match.end() - 1
        depth = 0
        for k in range(brace, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    yield (match.start(), k + 1, match.group(1))
                    break


def cast_base_receivers(text):
    out = text
    for start, end, kind in sorted(impl_blocks(text), reverse=True):
        if kind not in ("ControlClass", "ToggleClass", "TextButtonClass"):
            continue
        block = out[start:end]
        block = re.sub(r"\bGadgetClass::(\w+)\(this\b",
                       lambda m: "GadgetClass::%s(this as *mut GadgetClass"
                       % m.group(1), block)
        out = out[:start] + block + out[end:]
    return out


def restore_constructors(text):
    def prepend(struct_name, signature, call):
        marker = "pub struct %s {" % struct_name
        impl = text.index("impl %s {" % struct_name, text.index(marker))
        fn = text.index("pub unsafe fn construct(", impl)
        close = text.index("\n    ) {\n", fn)
        at = close + len("\n    ) {\n")
        return text[:at] + "        " + call + "\n" + text[at:]

    text = prepend("ControlClass", "construct",
                   "GadgetClass::construct(this as *mut GadgetClass, "
                   "x, y, w, h, flags, sticky);")
    text = prepend("ToggleClass", "construct",
                   "ControlClass::construct(this as *mut ControlClass, "
                   "id, x, y, w, h, 5, 1);")
    text = prepend("TextButtonClass", "construct",
                   "ToggleClass::construct(this as *mut ToggleClass, "
                   "id, x, y, w, h);")
    return text


def fix_switch(text):
    start = text.index("    switch!(match key {")
    open_brace = text.index("{", start)
    depth = 0
    close = None
    for i in range(open_brace, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                close = i
                break
    if close is None:
        raise SystemExit("patch_menus_output: the Check_Menu switch is unclosed")

    body = text[open_brace + 1:close]
    body = body.replace("break;", "break 'switch_;")
    fallthrough = re.search(
        r"\n            \} else \{\n"
        r"                \(\*UnknownKey_\d+_get_mut\(\)\) = key;", body)
    if fallthrough is None:
        raise SystemExit("patch_menus_output: the fallthrough arm moved")
    original = fallthrough.group(0)
    body = body[:fallthrough.start()] + (
        "\n                select = newitem;\n"
        "                break 'switch_;\n") + original + body[fallthrough.end():]
    if "break;" in body:
        raise SystemExit("patch_menus_output: a raw break survived")
    if "select = newitem;" not in body:
        raise SystemExit("patch_menus_output: the fallthrough rewrite is missing")

    suffix = text[close:]
    if not suffix.startswith("});"):
        raise SystemExit("patch_menus_output: the switch macro tail moved")
    return (text[:start] + "    'switch_: { match key {" + body + "} };"
            + suffix[3:])


def cast_main_menu(text):
    text = text.replace(
        "commands = (&mut startbtn as *mut TextButtonClass);",
        "commands = (&mut startbtn as *mut TextButtonClass as *mut ControlClass);")
    text = re.sub(
        r"GadgetClass::Add_Tail\(&raw mut (\w+), &mut \(\*commands\)\)",
        r"GadgetClass::Add_Tail(&raw mut \1 as *mut TextButtonClass "
        r"as *mut GadgetClass, &mut (*commands) as *mut ControlClass "
        r"as *mut GadgetClass)", text)
    text = text.replace(
        "GadgetClass::Draw_All(&raw mut (*commands),",
        "GadgetClass::Draw_All(&raw mut (*commands) as *mut ControlClass "
        "as *mut GadgetClass,")
    text = text.replace(
        "GadgetClass::Input(&raw mut (*commands))",
        "GadgetClass::Input(&raw mut (*commands) as *mut ControlClass "
        "as *mut GadgetClass)")
    text = re.sub(
        r"ToggleClass::(Turn_On|Turn_Off)\(&raw mut "
        r"\(\*buttons\[\(curbutton\) as usize\]\)\)",
        r"ToggleClass::\1(&raw mut (*buttons[(curbutton) as usize]) "
        r"as *mut TextButtonClass as *mut ToggleClass)", text)
    text = re.sub(
        r"GadgetClass::Flag_To_Redraw\(&raw mut "
        r"\(\*buttons\[\(curbutton\) as usize\]\)\)",
        r"GadgetClass::Flag_To_Redraw(&raw mut "
        r"(*buttons[(curbutton) as usize]) as *mut TextButtonClass "
        r"as *mut GadgetClass)", text)
    text = re.sub(
        r"GadgetClass::Draw_Me\(\s*&raw mut "
        r"\(\*buttons\[\(curbutton\) as usize\]\),",
        r"GadgetClass::Draw_Me(&raw mut "
        r"(*buttons[(curbutton) as usize]) as *mut TextButtonClass "
        r"as *mut GadgetClass,", text)
    return text


def publish_state(text):
    for struct_name, fields in (
            ("GadgetClass", GADGET_FIELDS),
            ("ControlClass", GADGET_FIELDS + CONTROL_FIELDS),
            ("ToggleClass", GADGET_FIELDS + CONTROL_FIELDS + TOGGLE_FIELDS),
            ("TextButtonClass", GADGET_FIELDS + CONTROL_FIELDS
             + TOGGLE_FIELDS + TEXTBTN_FIELDS)):
        marker = "pub struct %s {" % struct_name
        i = text.index(marker)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for name in fields:
            body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                          lambda m: "\n%spub %s:" % (m.group(1), name), body)
        text = text[:i] + body + text[j:]
    return text


def stable_aliases(text):
    """Name the numbered generated items the Rust wrapper calls.

    cpp2rust numbers functions, getters and statics by emission order, so the
    suffix is not stable across a regen, and the wrapper must not spell it.
    These aliases are the only names `src/lib.rs` uses.
    """
    def name(pattern):
        match = re.search(r"\b(%s_\d+)\b" % pattern, text)
        if match is None:
            raise SystemExit("patch_menus_output: %s is missing" % pattern)
        return match.group(1)

    def getter(member):
        match = re.search(r"\b(%s_\d+_get_mut)\b" % member, text)
        if match is None:
            raise SystemExit("patch_menus_output: %s accessor is missing" % member)
        return match.group(1)

    reset = name("CNC_Menus_Record_Reset")
    get = name("CNC_Menus_Record_Get")
    push = name("CNC_Menus_Push_Input")
    mouse = name("CNC_Menus_Set_Mouse")
    expansions = name("CNC_Menus_Set_Expansions")
    running = name("CNC_Menus_Set_Running_As_DLL")
    required = name("CNC_Menus_Set_Required_CD")
    volume = name("CNC_Menus_Set_Options_Volume")
    setup = name("Setup_Menu")
    check = name("Check_Menu")
    dismiss = name("Do_Menu")
    main_menu = name("Main_Menu")
    select = name("Select_To_Entry")
    coords = name("Coordinates_In_Region")
    flash = name("Flash_Line")

    aliases = [
        "pub unsafe fn cnc_menus_impl_reset() { %s() }" % reset,
        "pub unsafe fn cnc_menus_impl_record() -> *const CNC_Menus_Record { %s() }" % get,
        "pub unsafe fn cnc_menus_impl_push_input(key: i32) { %s(key) }" % push,
        "pub unsafe fn cnc_menus_impl_set_mouse(x: i32, y: i32) { %s(x, y) }" % mouse,
        "pub unsafe fn cnc_menus_impl_set_expansions(on: i32) { %s(on) }" % expansions,
        "pub unsafe fn cnc_menus_impl_set_running_as_dll(on: i32) { %s(on) }" % running,
        "pub unsafe fn cnc_menus_impl_set_required_cd(cd: i32) { %s(cd) }" % required,
        "pub unsafe fn cnc_menus_impl_set_options_volume(volume: i32) { %s(volume) }" % volume,
        "pub unsafe fn cnc_menus_impl_setup_menu(menu: i32, text: *mut *const c_char, "
        "field: u64, index: i32, skip: i32) { %s(menu, text, field, index, skip) }" % setup,
        "pub unsafe fn cnc_menus_impl_check_menu(menu: i32, text: *mut *const c_char, "
        "selection: *mut c_char, field: i64, index: i32) -> i32 { "
        "%s(menu, text, selection, field, index) }" % check,
        "pub unsafe fn cnc_menus_impl_do_menu(text: *mut *const c_char) -> i32 { %s(text, false) }" % dismiss,
        "pub unsafe fn cnc_menus_impl_main_menu(timeout: u64) -> i32 { %s(timeout) }" % main_menu,
        "pub unsafe fn cnc_menus_impl_select(select: i32, bitfield: u64, index: i32) -> i32 { "
        "%s(select, bitfield, index) }" % select,
        "pub unsafe fn cnc_menus_impl_coords(x: i32, y: i32, inx1: i32, iny1: i32, "
        "inx2: i32, iny2: i32) -> i32 { %s(x, y, inx1, iny1, inx2, iny2) }" % coords,
        "pub unsafe fn cnc_menus_impl_flash(text: *const c_char, x: i32, y: i32, "
        "nfgc: u32, hfgc: u32, bgc: u32) { %s(text, x, y, nfgc, hfgc, bgc) }" % flash,
        "pub unsafe fn cnc_menus_tick_count_mut() -> &'static mut u64 { %s() }"
        % getter("TickCount"),
        "pub unsafe fn cnc_menus_win_x_mut() -> &'static mut u32 { %s() }" % getter("WinX"),
        "pub unsafe fn cnc_menus_win_y_mut() -> &'static mut u32 { %s() }" % getter("WinY"),
        "pub unsafe fn cnc_menus_font_width_mut() -> &'static mut i32 { %s() }"
        % getter("FontWidth"),
        "pub unsafe fn cnc_menus_font_height_mut() -> &'static mut i32 { %s() }"
        % getter("FontHeight"),
        "pub unsafe fn cnc_menus_font_spacing_mut() -> &'static mut i32 { %s() }"
        % getter("FontYSpacing"),
        "pub unsafe fn cnc_menus_menu_list_mut() -> &'static mut [[i32; 8]; 8] { %s() }"
        % getter("MenuList"),
        "pub unsafe fn cnc_menus_window_list_mut() -> &'static mut [[i32; 9]; 9] { %s() }"
        % getter("WindowList"),
        "pub unsafe fn cnc_menus_unknown_key_mut() -> &'static mut i32 { %s() }"
        % getter("UnknownKey"),
    ]
    return text + "\n" + "\n".join(aliases) + "\n"


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for name in ("GadgetClass", "ControlClass", "ToggleClass",
                 "TextButtonClass"):
        if name not in text:
            raise SystemExit("patch_menus_output: %s is missing" % name)
    for name in ("Setup_Menu", "Check_Menu", "Do_Menu", "Main_Menu"):
        if re.search(r"\b%s_\d+\(" % name, text) is None:
            raise SystemExit("patch_menus_output: %s is missing" % name)

    text = hoist(text, "GadgetClass", "ControlClass", GADGET_FIELDS)
    text = hoist(text, "ControlClass", "ToggleClass",
                 GADGET_FIELDS + CONTROL_FIELDS)
    text = hoist(text, "ToggleClass", "TextButtonClass",
                 GADGET_FIELDS + CONTROL_FIELDS + TOGGLE_FIELDS)
    text = restore_constructors(text)
    text = cast_base_receivers(text)
    text = cast_main_menu(text)
    text = fix_switch(text)
    text = publish_state(text)
    text = stable_aliases(text)
    dest.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
