#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/MAPEDIT.CPP (cnc_mapedit_td).

  * flattens TechnoTypeClass over ObjectTypeClass, the
    ObjectClass -> TechnoClass -> BuildingClass/InfantryClass/
    UnitClass chain, the GadgetClass subclasses, and MapEditClass
    over MouseClass (cpp2rust drops base fields; flattened layouts
    match the C++ base-first layout);
  * upcasts MouseClass/MapClass/GadgetClass call sites;
  * routes the one `delete CurrentObject[0]` site through the
    stub's recording operator delete (pooled objects are never
    freed);
  * renames the suffixed recorder/free functions to stable names
    (Fancy_Text_Print overloads keep their suffixes);
  * reroutes the stub's snprintf sites to cnc_sprintf.

Usage: patch_mapedit_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mapedit_td_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mapedit_td_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Flatten TechnoTypeClass over ObjectTypeClass.
    otype = struct_fields(text, "ObjectTypeClass")
    ttype = struct_fields(text, "TechnoTypeClass")
    text = replace_n(text,
        "pub struct TechnoTypeClass {\n%s\n}" % ttype,
        "pub struct TechnoTypeClass {\n%s\n%s\n}" % (otype, ttype),
        1, "TechnoTypeClass flatten")

    # Flatten ObjectClass -> TechnoClass -> Building/Infantry/Unit.
    obj = struct_fields(text, "ObjectClass")
    tech = struct_fields(text, "TechnoClass")
    text = replace_n(text,
        "pub struct TechnoClass {\n%s\n}" % tech,
        "pub struct TechnoClass {\n%s\n%s\n}" % (obj, tech),
        1, "TechnoClass flatten")
    bldg = struct_fields(text, "BuildingClass")
    text = replace_n(text,
        "pub struct BuildingClass {\n%s\n}" % bldg,
        "pub struct BuildingClass {\n%s\n%s\n%s\n}" % (obj, tech, bldg),
        1, "BuildingClass flatten")
    text = replace_n(text,
        "pub struct InfantryClass {}\n",
        "pub struct InfantryClass {\n%s\n%s\n}\n" % (obj, tech),
        1, "InfantryClass flatten")
    unit = struct_fields(text, "UnitClass")
    text = replace_n(text,
        "pub struct UnitClass {\n%s\n}" % unit,
        "pub struct UnitClass {\n%s\n%s\n%s\n}" % (obj, tech, unit),
        1, "UnitClass flatten")

    # Flatten GadgetClass subclasses.
    gadget = struct_fields(text, "GadgetClass")
    for name in ("ControlClass", "TextButtonClass", "GaugeClass",
                 "TriColorGaugeClass", "Dial8Class", "TextLabelClass"):
        text = replace_n(text,
            "pub struct %s {}\n" % name,
            "pub struct %s {\n%s\n}\n" % (name, gadget),
            1, "%s flatten" % name)
    lst = struct_fields(text, "ListClass")
    text = replace_n(text,
        "pub struct ListClass {\n%s\n}" % lst,
        "pub struct ListClass {\n%s\n%s\n}" % (gadget, lst),
        1, "ListClass flatten")

    # Flatten MapEditClass over MouseClass.
    mouse = struct_fields(text, "MouseClass")
    med = struct_fields(text, "MapEditClass")
    text = replace_n(text,
        "pub struct MapEditClass {\n%s\n}" % med,
        "pub struct MapEditClass {\n%s\n%s\n}" % (mouse, med),
        1, "MapEditClass flatten")

    # MouseClass upcasts (MapEditClass -> MouseClass).
    for meth, n in (("One_Time", 1), ("Init_IO", 1), ("Read_INI", 1),
                    ("Write_INI", 1), ("Render", 9), ("AI", 2),
                    ("Draw_It", 1), ("Scroll_Map", 1)):
        text = replace_n(text, "MouseClass::%s(this" % meth,
                         "MouseClass::%s(this as *mut MouseClass" % meth, n,
                         "MouseClass::%s upcast" % meth)

    # MapClass::operator[] upcasts (MapEditClass -> MapClass).
    text, n = re.subn(
        r"MapClass::operator_index\(&raw mut \(\*this\),",
        r"MapClass::operator_index(&raw mut (*(this as *mut MapClass)),", text)
    if n != 9:
        raise SystemExit("patch_mapedit_td_output: MapClass casts %d, want 9" % n)

    # delete site -> recording operator delete (pooled objects).
    text = replace_n(text,
        "::std::mem::drop(Box::from_raw(__p))",
        "ObjectClass::operator_delete(__p as *mut c_void)",
        1, "delete site")

    # Stable recorder/free-function names (overloads keep suffixes).
    text = re.sub(r"\b(CNC_MAPEDIT_TD_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Add_A_Button", "As_Target", "Call_Back", "CCMessageBox",
                 "Cell_Coord", "Cell_Object", "Cell_To_Lepton", "Cell_X",
                 "Cell_Y", "Click_Cell_Calc", "Closest_Free_Spot",
                 "Coord_Cell", "Coord_Whole", "Coord_X", "Coord_XCell",
                 "Coord_Y", "Coord_YCell", "Do_Menu", "Flag_Cell",
                 "Flag_To_Redraw", "Fixed_To_Cardinal", "Get_Mouse_X",
                 "Get_Mouse_Y", "Go_Editor", "Hide_Mouse", "Hires_Retrieve",
                 "Is_Spot_Free", "KN_To_Facing", "KN_To_KA", "Lepton_To_Cell",
                 "Lepton_To_Pixel", "Override_Mouse_Shape", "Pixel_To_Coord",
                 "Prog_End", "Remove_A_Button", "Set_Default_Mouse",
                 "Show_Mouse", "Start_Scenario", "Text_String",
                 "WWGetPrivateProfileInt", "WWWritePrivateProfileInt",
                 "XY_Cell", "XY_Coord", "fancy_record", "hash_cstr",
                 "pooled_index", "type_index"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    # GadgetClass upcasts at popup-control sites.
    text, n = re.subn(
        r"GadgetClass::(Turn_On|Turn_Off|Set_Value|Get_Value|Set_Direction|Get_Direction|Set_Selected_Index)\(\s*&raw mut \(\*\(\*this\)\.(\w+)\)",
        r"GadgetClass::\1(&raw mut (*((*this).\2 as *mut GadgetClass))", text)
    if n != 13:
        raise SystemExit("patch_mapedit_td_output: GadgetClass method casts %d, want 13" % n)
    text, n = re.subn(
        r"\b(Add_A_Button|Remove_A_Button)\(&mut \(\*\(\*this\)\.(\w+)\)",
        r"\1(&mut (*((*this).\2 as *mut GadgetClass))", text)
    if n != 41:
        raise SystemExit("patch_mapedit_td_output: Add/Remove_A_Button casts %d, want 41" % n)

    # sprintf("%s (%d)") string argument -> CrtArg::Str.
    text = replace_n(text, "(tptr).into(),", "CrtArg::Str((tptr)),", 1,
                     "sprintf %%s CrtArg site")

    # snprintf("%s") sites -> cnc_sprintf (three stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*((?:(?!cnc_snprintf).)+?),\s*::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize,\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 3:
        raise SystemExit("patch_mapedit_td_output: snprintf %%s sites patched %d, want 3" % n)

    # snprintf("TXT%d") site -> cnc_sprintf Signed.
    text, n = re.subn(
        r"cnc_snprintf\(\s*\(\*TextStringBuf_59_get_mut\(\)\)\.as_mut_ptr\(\)\s*as \*mut c_char,\s*::std::mem::size_of::<\[c_char; 32\]>\(\) as usize,\s*c\"TXT%d\"\.as_ptr\(\) as \*const c_char,\s*\(text\),\s*\)",
        'cnc_sprintf((*TextStringBuf_59_get_mut()).as_mut_ptr(), c"TXT%d".as_ptr(), Box::new([CrtArg::Signed((text) as i64)]))',
        text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: snprintf TXT%%d sites patched %d, want 1" % n)

    # MapEditClass Default literal gains the flattened MouseClass fields.
    text = replace_n(text,
        "            MapEditClass {\n",
        "            MapEditClass {\n"
        "                TacticalCoord: 0_i32,\n"
        "                ZoneCell: 0_i32,\n"
        "                TacPixelX: 0_i32,\n"
        "                TacPixelY: 0_i32,\n"
        "                TacLeptonWidth: 0_i16,\n"
        "                TacLeptonHeight: 0_i16,\n"
        "                PendingObject: std::ptr::null(),\n"
        "                PendingHouse: (-1_i32),\n"
        "                CurrentCell: 0_i32,\n"
        "                Waypoint: [(-1_i32); 28],\n"
        "                TotalValue: 0_i32,\n"
        "                CarryOverMoney: 0_i32,\n",
        1, "MapEditClass Default fields")


    # MouseClass upcasts for the remaining MouseClass methods.
    for meth, n in (("Set_Cursor_Pos", 1), ("Set_Tactical_Position", 2),
                    ("Unselect_All", 3)):
        text, k = re.subn(
            r"MouseClass::%s\(\s*this" % meth,
            "MouseClass::%s(this as *mut MouseClass" % meth, text)
        if k != n:
            raise SystemExit("patch_mapedit_td_output: MouseClass::%s casts %d, want %d" % (meth, k, n))

    # Pooled-object pointer returns: &raw mut ... as *mut ObjectClass.
    text, n = re.subn(
        r"return \(&mut \(\*PooledObjects_50_get_mut\(\)\)\s*\[\(next\) as usize\] as \*mut UnitClass\);",
        r"return (&raw mut (*PooledObjects_50_get_mut())[(next) as usize] as *mut ObjectClass);", text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: Next_Object return casts %d, want 1" % n)
    text, n = re.subn(
        r"return \(&mut \(\*PooledObjects_50_get_mut\(\)\)\s*\[\(\(\*record_28_get_mut\(\)\)\.CellObjectResult\) as usize\]\s*as \*mut UnitClass\);",
        r"return (&raw mut (*PooledObjects_50_get_mut())[((*record_28_get_mut()).CellObjectResult) as usize] as *mut ObjectClass);", text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: Cell_Object return casts %d, want 1" % n)
    text, n = re.subn(
        r"Items\[\(0\) as usize\] =\s*\(&mut \(\*PooledObjects_50_get_mut\(\)\)\[\(idx\) as usize\]\s*as \*mut UnitClass\)",
        r"Items[(0) as usize] = (&raw mut (*PooledObjects_50_get_mut())[(idx) as usize] as *mut ObjectClass)", text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: CurrentObject_Set casts %d, want 1" % n)
    text, n = re.subn(
        r"return \(&mut \(\*PooledObjects_50_get_mut\(\)\)\[\(idx\) as usize\]\s*as \*mut UnitClass\);",
        r"return (&raw mut (*PooledObjects_50_get_mut())[(idx) as usize] as *mut ObjectClass);", text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: Pooled_Ptr casts %d, want 1" % n)
    text, n = re.subn(
        r"\(&mut \(\*PooledObjects_50_get_mut\(\)\)\s*\[\(value\) as usize\] as \*mut UnitClass\)",
        r"(&raw mut (*PooledObjects_50_get_mut())[(value) as usize] as *mut ObjectClass)", text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: Occupier casts %d, want 1" % n)
    text, n = re.subn(
        r"\(\(&mut \(\*PooledObjects_50_get_mut\(\)\)\s*\[\(pooled_idx\) as usize\] as \*mut UnitClass\) as \*mut UnitClass\s*as \*mut BuildingClass\)",
        r"(&raw mut (*PooledObjects_50_get_mut())[(pooled_idx) as usize] as *mut BuildingClass)", text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: BaseNode casts %d, want 1" % n)
    text, n = re.subn(
        r"return \(&mut \(\*TypeTable_49_get_mut\(\)\)\[\(idx\) as usize\]\s*as \*mut TechnoTypeClass\);",
        r"return (&raw mut (*TypeTable_49_get_mut())[(idx) as usize] as *mut ObjectTypeClass);", text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: Type_Ptr casts %d, want 1" % n)
    text, n = re.subn(
        r"return \(&mut \(\*HouseTable_51_get_mut\(\)\)\[\(idx\) as usize\]\s*as \*mut HouseClass\);",
        r"return (&raw mut (*HouseTable_51_get_mut())[(idx) as usize] as *mut HouseClass);", text)
    if n != 1:
        raise SystemExit("patch_mapedit_td_output: House_Ptr casts %d, want 1" % n)

    # Verify_House Class_Of arguments -> *const ObjectTypeClass (balanced scan).
    def _cast_verify_args(s):
        out = []
        i = 0
        count = 0
        needle = "MapEditClass::Verify_House("
        cneedle = "ObjectClass::Class_Of("
        while True:
            j = s.find(needle, i)
            if j < 0:
                out.append(s[i:])
                break
            k = s.find(cneedle, j)
            if k < 0 or k - j > 200:
                out.append(s[i:j + len(needle)])
                i = j + len(needle)
                continue
            start = k + len(cneedle) - 1
            depth = 0
            q = start
            while q < len(s):
                if s[q] == "(":
                    depth += 1
                elif s[q] == ")":
                    depth -= 1
                    if depth == 0:
                        break
                q += 1
            end = q + 1
            r = end
            while r < len(s) and s[r] in " \t\n\r":
                r += 1
            insert_at = r + 2 if s[r:r + 2] == "})" else end
            out.append(s[i:insert_at])
            out.append(" as *const ObjectTypeClass")
            i = insert_at
            count += 1
        return "".join(out), count
    text, n = _cast_verify_args(text)
    if n != 9:
        raise SystemExit("patch_mapedit_td_output: Verify_House Class_Of casts %d, want 9" % n)

    # Mouse_Moved objtype assignment -> *const ObjectTypeClass.
    text = replace_n(text,
        "objtype = (unsafe { ObjectClass::Class_Of(&raw mut (*(*this).GrabbedObject)) });",
        "objtype = (unsafe { ObjectClass::Class_Of(&raw mut (*(*this).GrabbedObject)) }) as *const ObjectTypeClass;",
        1, "Mouse_Moved Class_Of cast")

    # Fatal's printf -> local cnc_printf shim (see lib.rs).
    text = replace_n(text,
        'libc::printf(c"%s\\n".as_ptr() as *const c_char, (txt))',
        'cnc_printf(c"%s\\n".as_ptr(), (txt))',
        1, "Fatal printf site")

    # cpp2rust_exit definition (normalize leaves the call undefined).
    if "cpp2rust_exit(" in text and "fn cpp2rust_exit" not in text:
        text += "\npub unsafe fn cpp2rust_exit(code: i32) {\n    std::process::exit(code);\n}\n"

    # Popup_Controls RTTI switch expects ObjectTypeClass const*.
    text = replace_n(text,
        "ObjectTypeClass::What_Am_I(&raw const (*objtype))",
        "ObjectTypeClass::What_Am_I(&raw const (*objtype) as *const ObjectTypeClass)",
        2, "What_Am_I upcast")

    # COORDINATE (i64) null comparison in Move_Grabbed_Object.
    # cnc_long pin: COORDINATE now i32, normalize spells `(new_coord as i64)`; accept either spelling.
    if text.count("if !((new_coord).is_null()) {") == 1:
        text = replace_n(text, "if !((new_coord).is_null()) {",
                         "if ((new_coord) != 0) {", 1, "new_coord null check")
    else:
        text = replace_n(text, "if !((new_coord as i64).is_null()) {",
                         "if ((new_coord) != 0) {", 1, "new_coord null check")
    # cnc_long pin: `(Default::default() as i32)` cannot infer; shipped spelling infers from target.
    text = replace_n(text, "new_coord = (Default::default() as i32);",
                     "new_coord = Default::default();", 2, "new_coord Default fallback")

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
