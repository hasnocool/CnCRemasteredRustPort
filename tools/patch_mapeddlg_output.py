#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/MAPEDDLG.CPP (cnc_mapeddlg).

  * flattens the GadgetClass -> ControlClass -> leaf gadget chain
    and MapEditClass over MouseClass (cpp2rust drops base fields);
  * routes `new TriggerTypeClass()` through the stub's scripted
    operator new and the delete sites through operator delete
    (terrain deletes through TerrainClass::operator delete);
  * renames the suffixed recorder/free functions to stable names
    (Fancy_Text_Print/Draw_Caption/Draw_All/Set_Selected_Index
    overloads keep their suffixes -- Rust has no overloading);
  * reroutes the stub's snprintf sites to cnc_sprintf and
    malloc_unsafe/free_unsafe to cnc_malloc/cnc_free.

Usage: patch_mapeddlg_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapeddlg_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapeddlg_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Flatten ControlClass over GadgetClass, then leaves over ControlClass.
    gadget = struct_fields(text, "GadgetClass")
    ctrl = struct_fields(text, "ControlClass")
    text = replace_n(text,
        "pub struct ControlClass {\n%s\n}" % ctrl,
        "pub struct ControlClass {\n%s\n%s\n}" % (gadget, ctrl),
        1, "ControlClass flatten")
    ctrl_full = struct_fields(text, "ControlClass")
    for name in ("TextButtonClass", "EditClass", "ListClass", "DropListClass",
                 "CheckBoxClass", "CheckListClass", "SliderClass",
                 "TListClass_CCPtr_TriggerTypeClass__"):
        fields = struct_fields(text, name)
        text = replace_n(text,
            "pub struct %s {\n%s\n}" % (name, fields),
            "pub struct %s {\n%s\n%s\n}" % (name, ctrl_full, fields),
            1, "%s flatten" % name)
    text = replace_n(text,
        "pub struct StaticButtonClass {}\n",
        "pub struct StaticButtonClass {\n%s\n}\n" % ctrl_full,
        1, "StaticButtonClass flatten")

    # Flatten MapEditClass over MouseClass.
    mouse = struct_fields(text, "MouseClass")
    med = struct_fields(text, "MapEditClass")
    text = replace_n(text,
        "pub struct MapEditClass {\n%s\n}" % med,
        "pub struct MapEditClass {\n%s\n%s\n}" % (mouse, med),
        1, "MapEditClass flatten")

    # MouseClass/MapClass upcasts.
    text = replace_n(text, "MouseClass::Render(this)",
                     "MouseClass::Render(this as *mut MouseClass)", 8,
                     "Render upcasts")
    text, n = re.subn(
        r"MouseClass::Set_Tactical_Position\(\s*this,",
        "MouseClass::Set_Tactical_Position(this as *mut MouseClass,", text)
    if n != 1:
        raise SystemExit("patch_mapeddlg_output: Set_Tactical_Position casts %d, want 1" % n)
    text, n = re.subn(
        r"MapClass::operator_index\(&raw mut \(\*this\),",
        r"MapClass::operator_index(&raw mut (*(this as *mut MapClass)),", text)
    if n != 9:
        raise SystemExit("patch_mapeddlg_output: MapClass casts %d, want 9" % n)

    # `new TriggerTypeClass()` site -> scripted operator new.
    text = replace_n(text,
        """                (*this).CurTrigger = {
                    let mut __p: *mut TriggerTypeClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    
                    __p
                };""",
        """                (*this).CurTrigger = {
                    let mut __p: *mut TriggerTypeClass =
                        (TriggerTypeClass::operator_new(::std::mem::size_of::<TriggerTypeClass>())
                            as *mut TriggerTypeClass);
                    __p
                };""",
        1, "new TriggerTypeClass site")

    # Terrain delete site -> TerrainClass::operator_delete (pooled).
    text = replace_n(text,
        """                                    let mut __p = terrain;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }""",
        """                                    let mut __p = terrain;
                                    if !__p.is_null() {
                                        TerrainClass::operator_delete(__p as *mut c_void)
                                    }""",
        1, "terrain delete site")

    # Trigger delete sites -> operator delete (malloc-backed allocation).
    text = replace_n(text,
        "::std::mem::drop(Box::from_raw(__p))",
        "TriggerTypeClass::operator_delete(__p as *mut c_void)",
        2, "trigger delete sites")

    # Stable recorder/free-function names (overloads keep suffixes).
    text = re.sub(r"\b(CNC_MAPEDDLG_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Call_Back", "Cell_Coord", "Cell_X", "Cell_Y",
                 "Clear_Scenario", "Clear_Vector", "Coord_Cell", "Coord_X",
                 "Coord_XCell", "Coord_Y", "Coord_YCell",
                 "Detach_This_From_All", "Dialog_Box",
                 "Disect_Scenario_Name", "Fill_In_Data", "Flag_Cell",
                 "Flag_To_Redraw", "Get_Mouse_X", "Get_Mouse_Y", "Hide_Mouse",
                 "Init_Theater", "PNBubble_Sort", "Plain_Text_Print",
                 "Read_Scenario_INI", "Reset_Theater_Shapes",
                 "Set_Logic_Page", "Show_Mouse", "WWMessageBox",
                 "Write_Scenario_INI", "XY_Cell", "XY_Coord", "fancy_record",
                 "hash_cstr", "player_letter"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    text = text.replace("malloc_unsafe(", "cnc_malloc(")
    text = text.replace("free_unsafe(", "cnc_free(")

    # snprintf("%s") sites -> cnc_sprintf (eight stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*((?:(?!cnc_snprintf).)+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 7:
        raise SystemExit("patch_mapeddlg_output: snprintf %%s sites patched %d, want 7" % n)

    # snprintf("Theme%d") site -> cnc_sprintf Signed.
    text, n = re.subn(
        r"cnc_snprintf\(\s*((?:(?!cnc_snprintf).)+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*c\"Theme%d\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        lambda m: 'cnc_sprintf(%s, c"Theme%%d".as_ptr(), Box::new([CrtArg::Signed((%s) as i64)]))' % (m.group(1), m.group(2)),
        text, flags=re.S)
    if n != 1:
        raise SystemExit("patch_mapeddlg_output: snprintf Theme%%d sites patched %d, want 1" % n)

    # snprintf("SC%c%02d%c%c.INI") site -> cnc_sprintf Signed args.
    text = replace_n(text,
        """            cnc_snprintf(
                (*this).ScenarioName.as_mut_ptr() as *mut c_char,
                ::std::mem::size_of::<[c_char; 64]>() as usize,
                c"SC%c%02d%c%c.INI".as_ptr() as *const c_char,
                ((unsafe { player_letter(player) }) as i32),
                (scen_num),
                (if ((var as i32) >= (0)) && ((var as i32) < (26)) {
                    ((('A' as c_char) as i32) + ((var as c_char) as i32))
                } else {
                    (('A' as c_char) as i32)
                }),
                (if ((dir as i32) == (ScenarioDirType_SCEN_DIR_EAST as i32)) {
                    ('E' as c_char)
                } else {
                    ('W' as c_char)
                } as i32),
            )""",
        """            cnc_sprintf(
                (*this).ScenarioName.as_mut_ptr(),
                c"SC%c%02d%c%c.INI".as_ptr(),
                Box::new([
                    CrtArg::Signed(((unsafe { player_letter(player) }) as i32) as i64),
                    CrtArg::Signed((scen_num) as i64),
                    CrtArg::Signed(((if ((var as i32) >= (0)) && ((var as i32) < (26)) {
                        ((('A' as c_char) as i32) + ((var as c_char) as i32))
                    } else {
                        (('A' as c_char) as i32)
                    })) as i64),
                    CrtArg::Signed((((if ((dir as i32) == (ScenarioDirType_SCEN_DIR_EAST as i32)) {
                        ('E' as c_char)
                    } else {
                        ('W' as c_char)
                    }) as i32)) as i64),
                ]),
            )""",
        1, "snprintf SC site")

    # EditClass::Set_Text snprintf (literal 64 size) -> cnc_sprintf.
    text, n = re.subn(
        r"cnc_snprintf\(\s*\(\*this\)\.Buf as \*mut c_char,\s*64_usize as usize,\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*\(text\),\s*\)",
        'cnc_sprintf((*this).Buf as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((text))]))',
        text)
    if n != 1:
        raise SystemExit("patch_mapeddlg_output: Set_Text snprintf sites patched %d, want 1" % n)

    # TListClass constructor (cpp2rust drops the template ctor).
    text = replace_n(text,
        "impl TListClass_CCPtr_TriggerTypeClass__ {\n",
        "impl TListClass_CCPtr_TriggerTypeClass__ {\n"
        "pub unsafe fn construct(this: *mut Self, mut _id: i32, mut _x: i32, mut _y: i32, mut _w: i32, mut _h: i32, mut _flags: i32, mut _up: *const c_void, mut _down: *const c_void) {\n"
        "        (*record_23_get_mut()).TListCtorCalls.postfix_inc();\n"
        "        (&raw mut (*this).Count_).write(0_i32);\n"
        "        (&raw mut (*this).SelectedIndex).write(0_i32);\n"
        "    }\n",
        1, "TListClass construct")

    # GadgetClass upcasts for Turn_On/Turn_Off on local gadgets.
    text, n = re.subn(
        r"GadgetClass::(Turn_On|Turn_Off)\(&raw mut (\w+)\)",
        r"GadgetClass::\1(&raw mut \2 as *mut GadgetClass)", text)
    if n != 40:
        raise SystemExit("patch_mapeddlg_output: Turn casts %d, want 40" % n)

    # GadgetClass upcasts for Add_Tail chains.
    text, n = re.subn(
        r"GadgetClass::Add_Tail\(&raw mut (\w+), &mut \(\*commands\)\)",
        r"GadgetClass::Add_Tail(&raw mut \1 as *mut GadgetClass, &mut (*(commands as *mut GadgetClass)))", text)
    if n != 50:
        raise SystemExit("patch_mapeddlg_output: Add_Tail casts %d, want 50" % n)

    # commands list head upcasts to ControlClass*.
    text = replace_n(text,
        "commands = (&mut editbtn as *mut EditClass);",
        "commands = (&raw mut editbtn as *mut ControlClass);",
        1, "editbtn commands upcast")
    text = replace_n(text,
        "commands = (&mut okbtn as *mut TextButtonClass);",
        "commands = (&raw mut okbtn as *mut ControlClass);",
        2, "okbtn commands upcast")
    text = replace_n(text,
        "commands = (&mut triggerlist as *mut TListClass_CCPtr_TriggerTypeClass__);",
        "commands = (&raw mut triggerlist as *mut ControlClass);",
        1, "triggerlist commands upcast")

    # GadgetClass upcasts for commands-list method calls.
    text, n = re.subn(
        r"GadgetClass::(Draw_All_7|Draw_All_8|Input|Flag_List_To_Redraw)\(&raw mut \(\*commands\)",
        r"GadgetClass::\1(&raw mut (*(commands as *mut GadgetClass))", text)
    if n != 9:
        raise SystemExit("patch_mapeddlg_output: commands casts %d, want 9" % n)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
