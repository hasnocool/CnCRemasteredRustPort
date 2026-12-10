#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/MAPEDTM.CPP (cnc_mapedtm).

  * flattens TListClass_CCPtr_TeamTypeClass__ and TextButtonClass
    over GadgetClass (cpp2rust drops base fields);
  * restores the dropped TeamTypeClass default constructor and
    routes the one `new TeamTypeClass()` site through the stub's
    scripted operator new (so the allocation-failure branch is
    reachable on both sides), with operator delete at the two
    delete sites;
  * renames the suffixed recorder/free functions to stable names
    (Fancy_Text_Print / Process overloads keep their suffixes --
    Rust has no overloading);
  * reroutes the stub's snprintf sites to cnc_sprintf and
    malloc_unsafe/free_unsafe to cnc_malloc/cnc_free.

Usage: patch_mapedtm_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapedtm_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapedtm_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Flatten TListClass / TextButtonClass over GadgetClass.
    gadget = struct_fields(text, "GadgetClass")
    for name in ("TListClass_CCPtr_TeamTypeClass__", "TextButtonClass"):
        fields = struct_fields(text, name)
        text = replace_n(text,
            "pub struct %s {\n%s\n}" % (name, fields),
            "pub struct %s {\n%s\n%s\n}" % (name, gadget, fields),
            1, "%s flatten" % name)

    # TeamTypeClass default constructor (cpp2rust drops it):
    # zeroed storage plus IsActive=true (shipped ctor body).
    text = replace_n(text,
        "impl TeamTypeClass {\n",
        "impl TeamTypeClass {\n"
        "pub unsafe fn construct(this: *mut Self) {\n"
        "        (&raw mut (*this).Name).write([(0 as c_char); 64]);\n"
        "        (&raw mut (*this).IsActive).write(true);\n"
        "        (&raw mut (*this).Idx).write(0_i32);\n"
        "        (&raw mut (*this).ClassCount).write(0_i32);\n"
        "        (&raw mut (*this).Members).write([TeamTypeClass_TeamMember::default(); 5]);\n"
        "    }\n",
        1, "TeamTypeClass construct")

    # TListClass 8-arg constructor (cpp2rust drops the template
    # ctor defined in the stub TU).
    text = replace_n(text,
        "impl TListClass_CCPtr_TeamTypeClass__ {\n",
        "impl TListClass_CCPtr_TeamTypeClass__ {\n"
        "pub unsafe fn construct_1(this: *mut Self, mut _id: i32, mut _x: i32, mut _y: i32, mut _w: i32, mut _h: i32, mut _flags: i32, mut _up: *const c_void, mut _down: *const c_void) {\n"
        "        (*record_3_get_mut()).ListCtorCalls.postfix_inc();\n"
        "        (&raw mut (*this).Count_).write(0_i32);\n"
        "        (&raw mut (*this).SelectedIndex).write(0_i32);\n"
        "        (&raw mut (*this).Tabs).write([0_i32; 4]);\n"
        "    }\n",
        1, "TListClass construct_1")

    # MouseClass::Render upcasts (MapEditClass -> MouseClass).
    text = replace_n(text, "MouseClass::Render(this)",
                     "MouseClass::Render(this as *mut MouseClass)", 5,
                     "Render upcasts")

# GadgetClass upcasts in Select_Team / Team_Members.
    text = replace_n(text,
        "commands = (&mut teamlist as *mut TListClass_CCPtr_TeamTypeClass__);",
        "commands = (&raw mut teamlist as *mut GadgetClass);",
        1, "teamlist commands upcast")
    text = replace_n(text,
        "commands = (&mut okbtn as *mut TextButtonClass);",
        "commands = (&raw mut okbtn as *mut GadgetClass);",
        1, "okbtn commands upcast")
    text, n = re.subn(
        r"GadgetClass::Add_Tail\(&raw mut (\w+),",
        r"GadgetClass::Add_Tail(&raw mut \1 as *mut GadgetClass,", text)
    if n != 5:
        raise SystemExit("patch_mapedtm_output: Add_Tail casts %d, want 5" % n)

    # `new TeamTypeClass()` site -> scripted operator new + construct.
    text = replace_n(text,
        """                        (*this).CurTeam = {
                            let mut __p: *mut TeamTypeClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            
                            __p
                        };""",
        """                        (*this).CurTeam = {
                            let mut __p: *mut TeamTypeClass =
                                (TeamTypeClass::operator_new(::std::mem::size_of::<TeamTypeClass>())
                                    as *mut TeamTypeClass);
                            if !__p.is_null() {
                                TeamTypeClass::construct(__p);
                            }
                            __p
                        };""",
        1, "new TeamTypeClass site")

    # delete sites -> operator delete (malloc-backed allocation).
    text = replace_n(text,
        "::std::mem::drop(Box::from_raw(__p))",
        "TeamTypeClass::operator_delete(__p as *mut c_void)",
        2, "delete sites")

    # Stable recorder/free-function names (overloads keep suffixes).
    text = re.sub(r"\b(CNC_MAPEDTM_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Call_Back", "Change_Window", "Detach_This_From_All",
                 "Dialog_Box", "Draw_Box", "Draw_Caption",
                 "Flag_To_Redraw", "Get_Mouse_X", "Get_Mouse_Y",
                 "Hide_Mouse", "PNBubble_Sort", "Set_Logic_Page",
                 "Show_Mouse", "WWMessageBox"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    text = text.replace("malloc_unsafe(", "cnc_malloc(")
    text = text.replace("free_unsafe(", "cnc_free(")

    # snprintf("MSG %d") site -> cnc_sprintf Signed.
    text = replace_n(text,
        """            cnc_snprintf(
                (*record_3_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char,
                ::std::mem::size_of::<[c_char; 128]>() as usize,
                c"MSG %d".as_ptr() as *const c_char,
                (message),
            )""",
        """            cnc_sprintf(
                (*record_3_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char,
                c"MSG %d".as_ptr(),
                Box::new([CrtArg::Signed((message) as i64)]),
            )""",
        1, "snprintf MSG %d site")

    # snprintf("%s") sites -> cnc_sprintf (four stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*(.+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 4:
        raise SystemExit("patch_mapedtm_output: snprintf %%s sites patched %d, want 4" % n)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
