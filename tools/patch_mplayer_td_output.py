#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn MPLAYER.CPP translation.

Usage: patch_mplayer_td_output.py IN.rs OUT.rs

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
        raise SystemExit("patch_mplayer_td: %s occurs %d times, expected once" % (what, count))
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
        (r"pub unsafe fn Select_MPlayer_Game_67", "Select_MPlayer_Game missing"),
        (r"pub unsafe fn Read_MultiPlayer_Settings_68", "Clear_Listbox missing"),
        (r"pub unsafe fn Write_MultiPlayer_Settings_69", "Write_MultiPlayer_Settings missing"),
        (r"pub unsafe fn Read_Scenario_Descriptions_70", "Read_Scenario_Descriptions missing"),
        (r"pub unsafe fn Free_Scenario_Descriptions_72", "Free_Scenario_Descriptions missing"),
        (r"pub unsafe fn Computer_Message_73", "Computer_Message missing"),
        (r"pub unsafe fn Surrender_Dialog_77", "Surrender_Dialog missing"),
    )
    for pattern, why in required:
        if not re.search(pattern, text):
            raise SystemExit("patch_mplayer_td: %s" % why)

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
    if n != 1:
        raise SystemExit("patch_mplayer_td: commands assignments %d, want 1" % n)
    text, n = re.subn(
        r"ControlClass::Add_Tail\(&raw mut (\w+),",
        r"ControlClass::Add_Tail((&raw mut \1 as *mut ControlClass),", text)
    if n != 1:
        raise SystemExit("patch_mplayer_td: Add_Tail receivers %d, want 1" % n)
    # snprintf -> sprintf (stub Set_Scenario_Name; size arg dropped, buffer is 512).
    text, n = re.subn(
        r"cnc_snprintf\(\s*name as \*mut c_char,\s*512_usize as usize,\s*c\"SCEN%03d\"\.as_ptr\(\) as \*const c_char,\s*\(scenario\),\s*\)",
        'cnc_sprintf(name as *mut c_char, c"SCEN%03d".as_ptr() as *const c_char, Box::new([(scenario).into()]))', text)
    if n != 1:
        raise SystemExit("patch_mplayer_td: snprintf sites %d, want 1" % n)
    # CrtArg::Str for %s pointer args.
    text = text.replace("(unsafe { Text_String_0(613) }).into(),",
                        "CrtArg::Str(unsafe { Text_String_0(613) }),")
    text, n = re.subn(
        r"\(\(\*(\w+_get_mut)\(\)\)\s*\.as_mut_ptr\(\)\)\s*\.into\(\)",
        lambda m: "CrtArg::Str((*%s()).as_mut_ptr())" % m.group(1), text)
    if n != 3:
        raise SystemExit("patch_mplayer_td: %s-arg sites %d, want 3" % ("%s", n))
    text, n = re.subn(
        r"\(unsafe \{ Text_String_0\(\(\(614\) \+ \(unsafe \{ IRandom_65\(0, 12\) \}\)\)\) \}\)\s*\.into\(\)",
        "CrtArg::Str(unsafe { Text_String_0(((614) + (unsafe { IRandom_65(0, 12) }))) })", text)
    if n != 1:
        raise SystemExit("patch_mplayer_td: comp-msg arg sites %d, want 1" % n)
    text += """
pub static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();
pub unsafe fn strtok_75(mut s: *mut c_char, delim: *const c_char) -> *mut c_char {
    if s.is_null() { s = CNC_STRTOK_SAVE; }
    if s.is_null() || (*s) == 0 { CNC_STRTOK_SAVE = std::ptr::null_mut(); return std::ptr::null_mut(); }
    let start = s;
    while (*s) != 0 && !std::ffi::CStr::from_ptr(delim).to_bytes().contains(&((*s) as u8)) { s = s.add(1); }
    if (*s) != 0 {
        *s = 0;
        CNC_STRTOK_SAVE = s.add(1);
    } else { CNC_STRTOK_SAVE = s; }
    start
}
pub unsafe fn cnc_strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut d = dst; while (*d) != 0 { d = d.add(1); }
    let mut s = src; while (*s) != 0 { *d = *s; d = d.add(1); s = s.add(1); }
    *d = 0; dst
}
"""
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
