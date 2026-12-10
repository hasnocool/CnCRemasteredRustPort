#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/MAPEDTM.CPP (cnc_mapedtm_td).

  * flattens TechnoTypeClass over ObjectTypeClass and
    ListClass/TextButtonClass/EditClass over GadgetClass
    (cpp2rust drops base fields);
  * restores the TeamTypeClass default constructor (normalize
    strips it) and routes the one `new TeamTypeClass()` site
    through the stub's scripted operator new (so the
    allocation-failure branch is reachable on both sides), with
    operator delete at the delete site;
  * renames the suffixed recorder/free functions to stable names
    (Fancy_Text_Print overloads keep their suffixes -- Rust has
    no overloading);
  * reroutes the stub's snprintf sites to cnc_sprintf and
    malloc_unsafe/free_unsafe to cnc_malloc/cnc_free.

Usage: patch_mapedtm_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapedtm_td_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapedtm_td_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Flatten TechnoTypeClass over ObjectTypeClass.
    otype = struct_fields(text, "ObjectTypeClass")
    text = replace_n(text,
        "pub struct TechnoTypeClass {}\n",
        "pub struct TechnoTypeClass {\n%s\n}\n" % otype,
        1, "TechnoTypeClass flatten")

    # Flatten ListClass / TextButtonClass / EditClass over GadgetClass.
    gadget = struct_fields(text, "GadgetClass")
    for name in ("ListClass", "TextButtonClass", "EditClass"):
        fields = struct_fields(text, name)
        text = replace_n(text,
            "pub struct %s {\n%s\n}" % (name, fields),
            "pub struct %s {\n%s\n%s\n}" % (name, gadget, fields),
            1, "%s flatten" % name)

    # TeamTypeClass default constructor (normalize strips it):
    # shipped ctor body (TEAMTYPE.CPP).
    text = replace_n(text,
        "impl TeamTypeClass {\n",
        "impl TeamTypeClass {\n"
        "pub unsafe fn construct(this: *mut Self) {\n"
        "        (&raw mut (*this).IniName).write([(0 as c_char); 9]);\n"
        "        (&raw mut (*this).Name).write(0_i32);\n"
        "        (&raw mut (*this).IsActive).write(false);\n"
        "        (&raw mut (*this).IsRoundAbout).write(false);\n"
        "        (&raw mut (*this).IsLearning).write(false);\n"
        "        (&raw mut (*this).IsSuicide).write(false);\n"
        "        (&raw mut (*this).IsAutocreate).write(false);\n"
        "        (&raw mut (*this).IsMercenary).write(false);\n"
        "        (&raw mut (*this).IsPrebuilt).write(true);\n"
        "        (&raw mut (*this).IsReinforcable).write(true);\n"
        "        (&raw mut (*this).IsTransient).write(false);\n"
        "        (&raw mut (*this).RecruitPriority).write(7_i32);\n"
        "        (&raw mut (*this).InitNum).write(0_i32);\n"
        "        (&raw mut (*this).MaxAllowed).write(0_i32);\n"
        "        (&raw mut (*this).Fear).write(0_i32);\n"
        "        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);\n"
        "        (&raw mut (*this).MissionCount).write(0_i32);\n"
        "        (&raw mut (*this).MissionList).write([TeamMissionTag { Mission: TeamMissionType_TMISSION_NONE, Argument: 0 }; 20]);\n"
        "        (&raw mut (*this).ClassCount).write(0_i32);\n"
        "        (&raw mut (*this).Class).write([std::ptr::null(); 5]);\n"
        "        (&raw mut (*this).DesiredNum).write([0_i32; 5]);\n"
        "    }\n",
        1, "TeamTypeClass construct")

    # MouseClass::Render upcasts (MapEditClass -> MouseClass).
    text = replace_n(text, "MouseClass::Render(this)",
                     "MouseClass::Render(this as *mut MouseClass)", 4,
                     "Render upcasts")

    # GadgetClass upcasts for the commands lists.
    text = replace_n(text,
        "commands = (&mut teamlist as *mut ListClass);",
        "commands = (&raw mut teamlist as *mut GadgetClass);",
        1, "teamlist commands upcast")
    text = replace_n(text,
        "commands = (&mut okbtn as *mut TextButtonClass);",
        "commands = (&raw mut okbtn as *mut GadgetClass);",
        2, "okbtn commands upcast")
    text, n = re.subn(
        r"GadgetClass::Add_Tail\(&raw mut (\w+),",
        r"GadgetClass::Add_Tail(&raw mut \1 as *mut GadgetClass,", text)
    if n != 28:
        raise SystemExit("patch_mapedtm_td_output: Add_Tail casts %d, want 28" % n)

    # Verify_House expects ObjectTypeClass const* (TechnoTypeClass upcast).
    text, n = re.subn(
        r"(MapEditClass::Verify_House\(\s+this,\s+house,\s+\(unsafe \{ \w+::As_Reference\(\w+\) \}\))(\s*,)",
        r"\1 as *const ObjectTypeClass\2", text)
    if n != 3:
        raise SystemExit("patch_mapedtm_td_output: Verify_House casts %d, want 3" % n)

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

    # delete site -> operator delete (malloc-backed allocation).
    text = replace_n(text,
        "::std::mem::drop(Box::from_raw(__p))",
        "TeamTypeClass::operator_delete(__p as *mut c_void)",
        1, "delete site")

    # Stable recorder/free-function names (overloads keep suffixes).
    text = re.sub(r"\b(CNC_MAPEDTM_TD_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Call_Back", "Change_Window", "CCMessageBox",
                 "Dialog_Box", "Draw_Box", "Draw_Caption",
                 "Flag_To_Redraw", "Get_Mouse_X", "Get_Mouse_Y",
                 "Hide_Mouse", "Hires_Retrieve", "Set_Logic_Page",
                 "Show_Mouse", "fancy_record", "hash_cstr", "team_register"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    text = text.replace("malloc_unsafe(", "cnc_malloc(")
    text = text.replace("free_unsafe(", "cnc_free(")

    # snprintf("%s") sites -> cnc_sprintf (four stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*(.+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 4:
        raise SystemExit("patch_mapedtm_td_output: snprintf %%s sites patched %d, want 4" % n)


    # The three dialogs each define a local RedrawType typedef with
    # identical values; cpp2rust hoists all three to module level.
    # Keep the first definition set, drop the duplicates.
    redraw_block = (
        "pub type RedrawType = u32;\n"
        "pub const RedrawType_REDRAW_NONE: RedrawType = 0;\n"
        "pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;\n"
        "pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;\n"
        "pub const RedrawType_REDRAW_ALL: RedrawType = 2;\n")
    if text.count(redraw_block) != 3:
        raise SystemExit("patch_mapedtm_td_output: RedrawType blocks %d, want 3" % text.count(redraw_block))
    first = text.find(redraw_block)
    head, tail = text[:first + len(redraw_block)], text[first + len(redraw_block):]
    text = head + tail.replace(redraw_block, "")

    # Turn_On/Turn_Off upcasts (TextButtonClass -> GadgetClass).
    text, n = re.subn(
        r"GadgetClass::(Turn_On|Turn_Off)\(&raw mut (\w+)\)",
        r"GadgetClass::\1(&raw mut \2 as *mut GadgetClass)", text)
    if n != 22:
        raise SystemExit("patch_mapedtm_td_output: Turn casts %d, want 22" % n)

    # Full_Name expects ObjectTypeClass const* (TechnoTypeClass upcast).
    text, n = re.subn(
        r"(ObjectTypeClass::Full_Name\(\s*)(&raw const \(\*\(\*teamclass\s*\.offset\(\(curclass\) as isize\)\)\))",
        r"\1(\2 as *const ObjectTypeClass)", text)
    if n != 2:
        raise SystemExit("patch_mapedtm_td_output: Full_Name casts %d, want 2" % n)

    # teamclass array allocation: typed const-pointer slice.
    text = replace_n(text,
        """        teamclass = ((Box::leak(
            (0..((((20) + (5)) + (22)) as usize))
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut TechnoTypeClass]>>(),
        )) as *mut *const TechnoTypeClass);""",
        """        teamclass = Box::leak(
            (0..((((20) + (5)) + (22)) as usize))
                .map(|_| std::ptr::null::<TechnoTypeClass>())
                .collect::<Box<[*const TechnoTypeClass]>>(),
        ).as_mut_ptr();""",
        1, "teamclass allocation")

    # sprintf string arguments -> CrtArg::Str (no From<*const c_char>).
    text, n = re.subn(
        r"(c\"%s:%d\"\.as_ptr\(\),\s*Box::new\(\[\s*)(\(\(\*\(\*\(.*?\.IniName\s*\.as_ptr\(\)\))(\s*\.into\(\),)",
        r"\1CrtArg::Str(\2),", text, flags=re.S)
    if n != 1:
        raise SystemExit("patch_mapedtm_td_output: %%s:%%d CrtArg sites %d, want 1" % n)
    text, n = re.subn(
        r"(Box::new\(\[\s*)\(unsafe \{\s*(TeamTypeClass::Name_From_Mission\(.*?)\s*\}\)\s*\.into\(\),",
        r"\1CrtArg::Str((unsafe { \2 })),", text, flags=re.S)
    if n != 2:
        raise SystemExit("patch_mapedtm_td_output: Name_From_Mission CrtArg sites %d, want 2" % n)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
