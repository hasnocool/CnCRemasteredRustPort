#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/MAPEDDLG.CPP (cnc_mapeddlg_td).

  * flattens the GadgetClass -> ControlClass -> leaf gadget chain
    and MapEditClass over MouseClass (cpp2rust drops base fields);
  * deduplicates the hoisted local RedrawType typedefs (the
    Size_Map variant's REDRAW_MAP constant is renamed);
  * routes `new TriggerClass()` through the stub's scripted
    operator new and the delete sites through operator delete
    (terrain deletes through TerrainClass::operator delete);
  * renames the suffixed recorder/free functions to stable names
    (CCMessageBoxClass::Process overloads keep their suffixes);
  * reroutes the stub's snprintf sites to cnc_sprintf and
    malloc_unsafe/free_unsafe to cnc_malloc/cnc_free.

Usage: patch_mapeddlg_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapeddlg_td_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapeddlg_td_output: struct %s not found" % name)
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
    for name in ("TextButtonClass", "EditClass", "ListClass", "CheckListClass"):
        fields = struct_fields(text, name)
        text = replace_n(text,
            "pub struct %s {\n%s\n}" % (name, fields),
            "pub struct %s {\n%s\n%s\n}" % (name, ctrl_full, fields),
            1, "%s flatten" % name)

    # Flatten MapEditClass over MouseClass.
    mouse = struct_fields(text, "MouseClass")
    med = struct_fields(text, "MapEditClass")
    text = replace_n(text,
        "pub struct MapEditClass {\n%s\n}" % med,
        "pub struct MapEditClass {\n%s\n%s\n}" % (mouse, med),
        1, "MapEditClass flatten")

    # RedrawType typedefs: six identical BUTTONS blocks (keep first)
    # and one MAP block (rename its unique constant, drop the rest).
    buttons_block = (
        "pub type RedrawType = u32;\n"
        "pub const RedrawType_REDRAW_NONE: RedrawType = 0;\n"
        "pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;\n"
        "pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;\n"
        "pub const RedrawType_REDRAW_ALL: RedrawType = 2;\n")
    if text.count(buttons_block) != 6:
        raise SystemExit("patch_mapeddlg_td_output: BUTTONS RedrawType blocks %d, want 6" % text.count(buttons_block))
    first = text.find(buttons_block)
    head, tail = text[:first + len(buttons_block)], text[first + len(buttons_block):]
    text = head + tail.replace(buttons_block, "")
    map_block = (
        "pub type RedrawType = u32;\n"
        "pub const RedrawType_REDRAW_NONE: RedrawType = 0;\n"
        "pub const RedrawType_REDRAW_MAP: RedrawType = 1;\n"
        "pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;\n"
        "pub const RedrawType_REDRAW_ALL: RedrawType = 2;\n")
    text = text.replace("RedrawType_REDRAW_MAP", "SizeRedrawType_REDRAW_MAP")
    map_block = map_block.replace("RedrawType_REDRAW_MAP", "SizeRedrawType_REDRAW_MAP")
    text = replace_n(text, map_block,
                     "pub const SizeRedrawType_REDRAW_MAP: RedrawType = 1;\n",
                     1, "MAP RedrawType block")

    # MouseClass/MapClass upcasts.
    text = replace_n(text, "MouseClass::Render(this)",
                     "MouseClass::Render(this as *mut MouseClass)", 11,
                     "Render upcasts")
    text, n = re.subn(
        r"MouseClass::Set_Tactical_Position\(\s*this,",
        "MouseClass::Set_Tactical_Position(this as *mut MouseClass,", text)
    if n != 1:
        raise SystemExit("patch_mapeddlg_td_output: Set_Tactical_Position casts %d, want 1" % n)
    text, n = re.subn(
        r"MapClass::operator_index\(&raw mut \(\*this\),",
        r"MapClass::operator_index(&raw mut (*(this as *mut MapClass)),", text)
    if n != 9:
        raise SystemExit("patch_mapeddlg_td_output: MapClass casts %d, want 9" % n)

    # `new TriggerClass()` site -> scripted operator new.
    text = replace_n(text,
        """                (*this).CurTrigger = {
                    let mut __p: *mut TriggerClass = Box::leak(Box::new(std::mem::zeroed()));
                    
                    __p
                };""",
        """                (*this).CurTrigger = {
                    let mut __p: *mut TriggerClass =
                        (TriggerClass::operator_new(::std::mem::size_of::<TriggerClass>())
                            as *mut TriggerClass);
                    __p
                };""",
        1, "new TriggerClass site")

    # Terrain delete site -> TerrainClass::operator_delete (pooled).
    text, n = re.subn(
        r"let mut __p = terrain;\s*if !__p\.is_null\(\) \{\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\}",
        "let mut __p = terrain;\n                                if !__p.is_null() {\n                                    TerrainClass::operator_delete(__p as *mut c_void)\n                                }",
        text)
    if n != 1:
        raise SystemExit("patch_mapeddlg_td_output: terrain delete sites patched %d, want 1" % n)

    # Trigger delete site -> operator delete (malloc-backed allocation).
    text = replace_n(text,
        "::std::mem::drop(Box::from_raw(__p))",
        "TriggerClass::operator_delete(__p as *mut c_void)",
        1, "trigger delete site")

    # Stable recorder/free-function names (Process overloads keep suffixes).
    text = re.sub(r"\b(CNC_MAPEDDLG_TD_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Build_MPlayerID", "Call_Back", "CCMessageBox", "Cell_Coord",
                 "Cell_X", "Cell_Y", "Clear_Scenario", "Coord_Cell", "Coord_X",
                 "Coord_XCell", "Coord_Y", "Coord_YCell", "Dialog_Box",
                 "Draw_Caption", "Fancy_Text_Print", "Fill_In_Data",
                 "Flag_Cell", "Flag_To_Redraw", "Get_Mouse_X", "Get_Mouse_Y",
                 "Hide_Mouse", "Hires_Retrieve", "Init_Clear", "Init_Theater",
                 "Read_Scenario_Ini", "Set_Logic_Page", "Set_Palette",
                 "Set_Scenario_Name", "Show_Mouse",
                 "WWGetPrivateProfileString", "Write_Scenario_Ini",
                 "XY_Cell", "XY_Coord", "hash_cstr", "player_letter",
                 "td_fclose", "td_fopen"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    # GadgetClass upcasts for Turn_On/Turn_Off on local gadgets.
    text, n = re.subn(
        r"GadgetClass::(Turn_On|Turn_Off)\(&raw mut (\w+)\)",
        r"GadgetClass::\1(&raw mut \2 as *mut GadgetClass)", text)
    if n != 116:
        raise SystemExit("patch_mapeddlg_td_output: Turn casts %d, want 116" % n)

    # GadgetClass upcasts for Add_Tail chains.
    text, n = re.subn(
        r"GadgetClass::Add_Tail\(&raw mut (\w+), &mut \(\*commands\)\)",
        r"GadgetClass::Add_Tail(&raw mut \1 as *mut GadgetClass, &mut (*(commands as *mut GadgetClass)))", text)
    if n != 50:
        raise SystemExit("patch_mapeddlg_td_output: Add_Tail casts %d, want 50" % n)

    # GadgetClass upcasts for Zap sites on local gadgets.
    text, n = re.subn(
        r"GadgetClass::Zap\(&raw mut (\w+)\)",
        r"GadgetClass::Zap(&raw mut \1 as *mut GadgetClass)", text)
    if n != 13:
        raise SystemExit("patch_mapeddlg_td_output: Zap casts %d, want 13" % n)

    # GadgetClass upcasts for commands-list method calls.
    text, n = re.subn(
        r"GadgetClass::(Draw_All|Input|Flag_List_To_Redraw)\(&raw mut \(\*commands\)",
        r"GadgetClass::\1(&raw mut (*(commands as *mut GadgetClass))", text)
    if n != 13:
        raise SystemExit("patch_mapeddlg_td_output: commands casts %d, want 13" % n)

    # commands list head upcasts to ControlClass*.
    for old, new, cnt, what in (
        ("commands = (&mut editbtn as *mut EditClass);",
         "commands = (&raw mut editbtn as *mut ControlClass);", 1, "editbtn commands upcast"),
        ("commands = (&mut okbtn as *mut TextButtonClass);",
         "commands = (&raw mut okbtn as *mut ControlClass);", 2, "okbtn commands upcast"),
        ("commands = (&mut theaterbtn as *mut ListClass);",
         "commands = (&raw mut theaterbtn as *mut ControlClass);", 1, "theaterbtn commands upcast"),
        ("commands = (&mut triggerlist as *mut ListClass);",
         "commands = (&raw mut triggerlist as *mut ControlClass);", 1, "triggerlist commands upcast"),
        ("commands = (&mut triggerlist as *mut CheckListClass);",
         "commands = (&raw mut triggerlist as *mut ControlClass);", 1, "checktriggerlist commands upcast"),
        ("commands = (&mut teamlist as *mut CheckListClass);",
         "commands = (&raw mut teamlist as *mut ControlClass);", 1, "teamlist commands upcast"),
    ):
        text = replace_n(text, old, new, cnt, what)

    text = text.replace("malloc_unsafe(", "cnc_malloc(")
    text = text.replace("free_unsafe(", "cnc_free(")

    # snprintf("%s") sites -> cnc_sprintf (thirteen stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*((?:(?!cnc_snprintf).)+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 9:
        raise SystemExit("patch_mapeddlg_td_output: snprintf %%s sites patched %d, want 9" % n)


    # Remaining "%s" snprintf sites with literal/variable sizes -> cnc_sprintf.
    text, n = re.subn(
        r"cnc_snprintf\(\s*((?:(?!cnc_snprintf).)+?),\s*(?:64_usize as usize|\(size as usize\) as usize),\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 4:
        raise SystemExit("patch_mapeddlg_td_output: literal-size snprintf %%s sites patched %d, want 4" % n)

    # snprintf("[%s]") site -> cnc_sprintf Str.
    text, n = re.subn(
        r"cnc_snprintf\(\s*((?:(?!cnc_snprintf).)+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*c\"\[%s\]\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        lambda m: 'cnc_sprintf(%s, c"[%%s]".as_ptr(), Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)),
        text, flags=re.S)
    if n != 1:
        raise SystemExit("patch_mapeddlg_td_output: snprintf [%%s] sites patched %d, want 1" % n)

    # snprintf("SC%c%02d%c%c.INI") site -> cnc_sprintf Signed args.
    text = replace_n(text,
        """            cnc_snprintf(
                buffer as *mut c_char,
                64_usize as usize,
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
                buffer as *mut c_char,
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

    # FILE* from the fopen macro maps to the stub's TDFileTag storage.
    text = text.replace("::libc::FILE", "TDFileTag")

    # Select_Trigger sprintf string arguments -> CrtArg::Str.
    text, n = re.subn(
        r"\(unsafe \{\s*(TriggerClass::(?:Get_Name|Name_From_Event|Name_From_Action)\(.*?)\s*\}\)\s*\.into\(\),",
        r"CrtArg::Str((unsafe { \1 })),", text, flags=re.S)
    if n != 3:
        raise SystemExit("patch_mapeddlg_td_output: trigger sprintf CrtArg sites %d, want 3" % n)

    # Set_House_Buttons commands upcast (ControlClass -> GadgetClass).
    text, n = re.subn(
        r"(MapEditClass::Set_House_Buttons\(\s*this,\s*house,)\s*(commands,)",
        r"\1\n                            (commands as *mut GadgetClass),", text)
    if n != 2:
        raise SystemExit("patch_mapeddlg_td_output: Set_House_Buttons casts %d, want 2" % n)

    # Import sprintf string arguments -> CrtArg::Str.
    text = replace_n(text,
        "Box::new([(tbuffer).into(), (eventptr).into(), (actionptr).into()])",
        "Box::new([CrtArg::Str((tbuffer)), CrtArg::Str((eventptr)), CrtArg::Str((actionptr))])",
        1, "import triggers sprintf CrtArg site")
    text = replace_n(text,
        "Box::new([(tbuffer).into()])",
        "Box::new([CrtArg::Str((tbuffer))])",
        1, "import teams sprintf CrtArg site")

    # Translator numbering for atol/strtok drifted with stub edits;
    # pin them to the lib.rs shim names.
    text, n = re.subn(r"\batol_\d+\b", "atol_122", text)
    if n != 4:
        raise SystemExit("patch_mapeddlg_td_output: atol sites %d, want 4" % n)
    text, n = re.subn(r"\bstrtok_\d+\b", "strtok_133", text)
    if n != 9:
        raise SystemExit("patch_mapeddlg_td_output: strtok sites %d, want 9" % n)

    # Import_Triggers `new TriggerClass()` site -> scripted operator new.
    text = replace_n(text,
        """                    trigger = {
                        let mut __p: *mut TriggerClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        
                        __p
                    };""",
        """                    trigger = {
                        let mut __p: *mut TriggerClass =
                            (TriggerClass::operator_new(::std::mem::size_of::<TriggerClass>())
                                as *mut TriggerClass);
                        __p
                    };""",
        1, "import new TriggerClass site")

    # cnc_sprintf has no %ld conversion; these values fit in %d.
    text = replace_n(text, 'c"%ld".as_ptr()', 'c"%d".as_ptr()', 6,
                     "%%ld sprintf sites")

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
