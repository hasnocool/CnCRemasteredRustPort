#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Red Alert MPLAYER.CPP translation.

Usage: patch_mplayer_output.py IN.rs OUT.rs

Fixes (every replacement asserted):
1. **TextButtonClass flattening.** cpp2rust emits only the derived
   class's own fields, dropping the `ControlClass` base region. The
   shipped base fields are restored ahead of them (matching the C++
   layout), the base constructor call the translator dropped is
   re-inserted at the top of `TextButtonClass::construct`, and every
   derived-to-base pointer cast at the call sites (`commands`
   assignments, `Add_Tail` receivers, button `Turn_On`/`Turn_Off`/
   `Flag_To_Redraw`/`Draw_Me` calls) is spelled out.
"""
import re
import sys
from pathlib import Path


def replace_once(text, old, new, what):
    count = text.count(old)
    if count != 1:
        raise SystemExit("patch_mplayer_output: %s occurs %d times, expected once" % (what, count))
    return text.replace(old, new, 1)


CONTROL_FIELDS = """    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsOn: u32,
    pub ID: u32,
    pub Next: *mut ControlClass,
    pub Prev: *mut ControlClass,
"""


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    required = (
        (r"pub struct TextButtonClass \{", "TextButtonClass struct missing"),
        (r"pub struct ControlClass \{", "ControlClass struct missing"),
        (r"pub unsafe fn Select_MPlayer_Game_39", "Select_MPlayer_Game missing"),
        (r"pub unsafe fn Clear_Listbox_41", "Clear_Listbox missing"),
        (r"pub unsafe fn Clear_Vector_42", "Clear_Vector missing"),
        (r"pub unsafe fn Computer_Message_43", "Computer_Message missing"),
        (r"pub unsafe fn Surrender_Dialog_44", "Surrender_Dialog missing"),
        (r"pub unsafe fn Abort_Dialog_47", "Abort_Dialog missing"),
    )
    for pattern, why in required:
        if not re.search(pattern, text):
            raise SystemExit("patch_mplayer_output: %s" % why)

    # 1. Flatten TextButtonClass over ControlClass.
    text = replace_once(
        text,
        "pub struct TextButtonClass {\n    pub TextID: i32,",
        "pub struct TextButtonClass {\n" + CONTROL_FIELDS + "    pub TextID: i32,",
        "the TextButtonClass struct")
    text = replace_once(
        text,
        "        (&raw mut (*this).TextID).write(0_i32);",
        "        (unsafe { ControlClass::construct_1(this as *mut ControlClass, id, x, y, w, h, 0, 0) });\n        (&raw mut (*this).TextID).write(0_i32);",
        "the TextButtonClass base constructor call")

    # 2. Derived-to-base casts.
    text, n = re.subn(
        r"commands = \(&mut (\w+) as \*mut TextButtonClass\);",
        r"commands = (&raw mut \1 as *mut ControlClass);", text)
    if n != 3:
        raise SystemExit("patch_mplayer_output: commands assignments %d, want 3" % n)
    text, n = re.subn(
        r"ControlClass::Add_Tail\(&raw mut (\w+),",
        r"ControlClass::Add_Tail((&raw mut \1 as *mut ControlClass),", text)
    if n != 5:
        raise SystemExit("patch_mplayer_output: Add_Tail receivers %d, want 5" % n)
    text, n = re.subn(
        r"ControlClass::(Turn_On|Turn_Off|Flag_To_Redraw|Draw_Me)\(&raw mut \(\*buttons\[\(curbutton\) as usize\]\)(, \(true as i32\))?\)",
        r"ControlClass::\1((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)\2)", text)
    if n != 23:
        raise SystemExit("patch_mplayer_output: button base calls %d, want 23" % n)

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
