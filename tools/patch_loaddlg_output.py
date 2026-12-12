#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``LoadOptionsClass``
translation needs.

``REDALERT/LOADDLG.CPP`` is the load/save/delete dialog: the constructor and
destructor, ``Process``, and the four list helpers. ``loaddlgstub.h`` supplies
the de-virtualised gadget closure (``GadgetClass`` with ``LinkClass``
flattened, ``ControlClass``, ``ToggleClass``, ``TextButtonClass``,
``EditClass``, ``ListClass``), ``CDTimerClass<SystemTimerClass>``, the
window/display/save-game layer, ``Session``/``Theme``/``Keyboard``/``MFCD``/
``WWMessageBox``/``Speak``, and a scripted input and message source.
``loaddlgstub.cpp`` defines the recorders and the fixtures.

cpp2rust does not emit the base/derived markers that
``normalize_cpp2rust.py`` hoists fields from, so this post-pass performs the
same flatten at the Rust level for the five gadget classes, then restores the
base initialisers the translation cannot see:

1. **The flattened prefixes.** ``ControlClass`` gets the whole ``GadgetClass``
   prefix; ``ToggleClass`` gets ``ControlClass``'s; ``TextButtonClass`` and
   ``EditClass``/``ListClass`` get theirs. The field order is the shipped
   base-then-owned order, so a derived pointer is a valid base pointer.
2. **The base initialisers.** The raw ``construct`` functions only initialise
   the struct's own fields. Each gets its shipped base-constructor call:
   ``ControlClass`` -> ``GadgetClass(x,y,w,h,flags,sticky)``;
   ``ToggleClass`` -> ``ControlClass(id,x,y,w,h,LEFTPRESS|LEFTRELEASE,true)``;
   ``TextButtonClass`` -> ``ToggleClass(id,x,y,w,h)``; ``EditClass`` ->
   ``ControlClass(id,x,y,w,h,LEFTPRESS)``; ``ListClass`` ->
   ``ControlClass(id,x,y,w,h,LEFTPRESS|LEFTRELEASE|KEYBOARD,false)``.
3. **The qualified base calls.** The flattened layout is identical, so the
   ``GadgetClass::Flag_To_Redraw``/``Set_Focus`` calls inside the gadget
   methods and the ``Add_Tail``/``Flag_List_To_Redraw``/``Input``/``Draw_All``
   calls in ``Process`` cast the derived pointer to the base pointer.
4. **The stack edit gadget.** cpp2rust lowers the constructor statement to its
   ``object_unsafe!`` runtime macro; it is rewritten to the explicit
   ``EditClass::construct`` call the other three gadgets already use.
5. **The file name and the unlink.** ``sprintf(fname, "SAVEGAME.%03d",
   game_num)`` is rebound to the crate's fixed-format shim, and the
   ``extern "C" unlink`` the stub defines is the recorded one, not ``libc``.

The shipped values are asserted before any rewrite: ``RESFACTOR`` 2, the
dialog enum (``NONE`` 0, ``LOAD`` 1, ``SAVE`` 2, ``WWDELETE`` 3), the button
ids 100-105, the Red Alert text ids, the ``TPF`` bits 6/16/256, the switch
keys 4109/4123 and the button bit 0x8000.

Usage: patch_loaddlg_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The flattened base prefixes, in shipped base-then-owned order.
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

TOGGLE_FIELDS = CONTROL_FIELDS + (
    "    pub IsPressed: u32,\n"
    "    pub IsOn: u32,\n"
    "    pub IsToggleType: u32,\n"
)

TEXTBUTTON_FIELDS = TOGGLE_FIELDS + (
    "    pub IsBlackBorder: u32,\n"
    "    pub String: *const c_char,\n"
    "    pub PrintFlags: u16,\n"
)

EDIT_FIELDS = CONTROL_FIELDS + (
    "    pub TextFlags: u16,\n"
    "    pub EditFlags: EditClass_EditStyle,\n"
    "    pub String: *mut c_char,\n"
    "    pub MaxLength: i32,\n"
    "    pub Length: i32,\n"
    "    pub Color: *mut RemapControlType,\n"
    "    pub IsReadOnly: i32,\n"
)

LIST_FIELDS = CONTROL_FIELDS + (
    "    pub TextFlags: u16,\n"
    "    pub List: DynamicVectorClass_const_char_ptr_,\n"
    "    pub LineHeight: i32,\n"
    "    pub LineCount: i32,\n"
    "    pub SelectedIndex: i32,\n"
    "    pub CurrentTopIndex: i32,\n"
)

OBJECT_EDIT_OLD = """        object_unsafe!(
            editbtn,
            EditClass(
                (anon_28_BUTTON_EDIT as i32),
                game_descr.as_mut_ptr(),
                (((::std::mem::size_of::<[c_char; 44]>() as usize).wrapping_sub(4_usize))
                    as i32),
                (((6) | (16)) as u16),
                d_edit_x,
                d_edit_y,
                d_edit_w,
                -1_i32,
                EditClass_EditStyle_ALPHANUMERIC
            )
        );"""

# normalize_cpp2rust.py's `_expand_object_unsafe` already rewrites every
# `object_unsafe!(name, Type(args))` (including this one) to the
# zeroed-local + `Type::construct` form before this patch runs, so the
# raw macro above never reaches here. This is that expansion, verbatim
# (note the 4-space second line `construct_call` emits); fix_edit_object
# canonicalises it to OBJECT_EDIT_NEW. Verified: HEAD and current
# normalize produce byte-identical loaddlg output, so this is a
# pre-existing stale expectation, not a normalize regression.
OBJECT_EDIT_NORMALIZED = (
    """        let mut editbtn: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut editbtn,"""
    + " \n"
    + """                (anon_28_BUTTON_EDIT as i32),
                game_descr.as_mut_ptr(),
                (((::std::mem::size_of::<[c_char; 44]>() as usize).wrapping_sub(4_usize))
                    as i32),
                (((6) | (16)) as u16),
                d_edit_x,
                d_edit_y,
                d_edit_w,
                -1_i32,
                EditClass_EditStyle_ALPHANUMERIC
            );"""
)

OBJECT_EDIT_NEW = """        let mut editbtn: EditClass = std::mem::zeroed();
        EditClass::construct(&raw mut editbtn,
            (anon_28_BUTTON_EDIT as i32),
            game_descr.as_mut_ptr(),
            (((::std::mem::size_of::<[c_char; 44]>() as usize).wrapping_sub(4_usize))
                as i32),
            (((6) | (16)) as u16),
            d_edit_x,
            d_edit_y,
            d_edit_w,
            -1_i32,
            EditClass_EditStyle_ALPHANUMERIC
        );"""

SPRINTF_OLD = """                            (unsafe {
                                cnc_sprintf(
                                    fname.as_mut_ptr(),
                                    c"SAVEGAME.%03d".as_ptr(),
                                    Box::new([(game_num).into()]),
                                )
                            });"""

SPRINTF_NEW = """                            (unsafe {
                                crate::savegame_name(fname.as_mut_ptr(), game_num)
                            });"""


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_loaddlg_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s (?:\{\n(?:    (?:pub )?[^\n]*\n)*\}|\{\})" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_loaddlg_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"GameEnum_GAME_NORMAL: GameEnum = 0;",
        r"GameEnum_GAME_SKIRMISH: GameEnum = 5;",
        r"LoadOptionsClass_OperationModeEnum_LOAD: LoadOptionsClass_OperationModeEnum = 1;",
        r"LoadOptionsClass_OperationModeEnum_SAVE: LoadOptionsClass_OperationModeEnum = 2;",
        r"LoadOptionsClass_OperationModeEnum_WWDELETE: LoadOptionsClass_OperationModeEnum = 3;",
        r"anon_28_BUTTON_LOAD: anon_28 = 100;",
        r"anon_28_BUTTON_SAVE: anon_28 = 101;",
        r"anon_28_BUTTON_DELETE: anon_28 = 102;",
        r"anon_28_BUTTON_CANCEL: anon_28 = 103;",
        r"anon_28_BUTTON_LIST: anon_28 = 104;",
        r"anon_28_BUTTON_EDIT: anon_28 = 105;",
        r"GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;",
        r"GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;",
        r"GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;",
        r"EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_loaddlg_output: the shipped value %r is missing"
                % pattern)

    # The call sites carry the shipped constants.
    call_shape = (
        ("RESFACTOR", re.compile(r"\(\(250\) \* \(2\)\)")),
        ("load caption", re.compile(r"caption = 35;")),
        ("save caption", re.compile(r"caption = 36;")),
        ("delete caption", re.compile(r"caption = 37;")),
        ("load button text", re.compile(r"btn_txt = 38;")),
        ("save button text", re.compile(r"btn_txt = 39;")),
        ("delete button text", re.compile(r"btn_txt = 40;")),
        ("cancel text", re.compile(r"\n\s*19,\n")),
        ("list flags", re.compile(r"\(\(\(6\) \| \(16\)\) as u16\)")),
        ("button flags", re.compile(r"\(\(\(\(256\) \| \(6\)\) \| \(16\)\) as u16\)")),
        ("edit flags", re.compile(r"\(\(\(6\) \| \(16\)\) as u16\)")),
        ("fancy flags", re.compile(r"\(\(\(\(6\) \| \(16\)\) \| \(256\)\) as u16\)")),
        ("mission description", re.compile(r"\n\s*160,")),
        ("no saves", re.compile(r"304,")),
        ("loading", re.compile(r"357,")),
        ("error loading", re.compile(r"180,")),
        ("obsolete savegame", re.compile(r"181,")),
        ("must enter description", re.compile(r"182,")),
        ("space cannot save", re.compile(r"350,")),
        ("error saving", re.compile(r"183,")),
        ("game was saved", re.compile(r"349,")),
        ("delete query", re.compile(r"184,\n\s*13,\n\s*14,")),
        ("return key", re.compile(r"\(input\) == \(4109\)")),
        ("escape key", re.compile(r"__v == \(4123\)")),
        ("button bit", re.compile(r"\| \(32768\)")),
        ("disk space", re.compile(r"\(\(1024\) \* \(4096\)\)")),
        ("save list height", re.compile(r"list_ht -= 30;")),
        ("game description size", re.compile(r"size_of::<\[c_char; 44\]>")),
        ("display width", re.compile(r"\(\*\*?\(320\) \* \(2\)\)|\(\(320\) \* \(2\)\)")),
        ("tick rate", re.compile(r"\(\(15\) \* \(4\)\)")),
    )
    for what, pattern in call_shape:
        if not pattern.search(text):
            raise SystemExit(
                "patch_loaddlg_output: the shipped %s call is missing" % what)

    if text.count("GadgetClass::Add_Tail(") != 3:
        raise SystemExit(
            "patch_loaddlg_output: expected exactly three Add_Tail calls, found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_loaddlg_output: expected exactly one Input call")
    if text.count("GadgetClass::Flag_List_To_Redraw(") != 1:
        raise SystemExit(
            "patch_loaddlg_output: expected exactly one Flag_List_To_Redraw call")
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_loaddlg_output: expected exactly one Draw_All call")
    if text.count("cnc_sprintf(") != 1:
        raise SystemExit(
            "patch_loaddlg_output: expected exactly one cnc_sprintf call")
    if text.count("object_unsafe!(") != 0:
        raise SystemExit(
            "patch_loaddlg_output: expected no object_unsafe macros "
            "(normalize expands them all), found %d"
            % text.count("object_unsafe!("))
    if text.count("libc::unlink(") != 1:
        raise SystemExit(
            "patch_loaddlg_output: expected exactly one libc::unlink call")


def fix_edit_object(text: str) -> str:
    if text.count(OBJECT_EDIT_OLD) == 1:
        return replace_once(text, OBJECT_EDIT_OLD, OBJECT_EDIT_NEW,
                            "the stack edit gadget constructor")
    return replace_once(text, OBJECT_EDIT_NORMALIZED, OBJECT_EDIT_NEW,
                        "the stack edit gadget constructor")


def fix_extract_gadget(text: str) -> str:
    old = """pub unsafe fn Extract_Gadget(this: *mut Self, mut id: i32) -> *mut GadgetClass {
        (unsafe { CNC_Record_Extract_21() });
        let mut gadget: *mut ControlClass = this;
        'loop_: while !((gadget).is_null()) {
            if (((*gadget).ID) == (id as u32)) {
                return (gadget);
            }
            gadget =
                ((unsafe { GadgetClass::Get_Next(&raw const (*gadget)) }) as *mut ControlClass);
        }
        return std::ptr::null_mut();
    }"""
    new = """pub unsafe fn Extract_Gadget(this: *mut Self, mut id: i32) -> *mut GadgetClass {
        (unsafe { CNC_Record_Extract_21() });
        let mut gadget: *mut GadgetClass = this as *mut ControlClass as *mut GadgetClass;
        'loop_: while !((gadget).is_null()) {
            if (((*(gadget as *mut ControlClass)).ID) == (id as u32)) {
                return (gadget);
            }
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*gadget)) });
        }
        return std::ptr::null_mut();
    }"""
    return replace_once(text, old, new, "the Extract_Gadget walk")


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "EditClass", EDIT_FIELDS)
    text = replace_struct(text, "ListClass", LIST_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    # `ControlClass::construct` -> the shipped GadgetClass initialiser.
    text = replace_once(
        text,
        "        mut sticky: i32,\n"
        "    ) {\n"
        "        (&raw mut (*this).ID).write(id);",
        "        mut sticky: i32,\n"
        "    ) {\n"
        "        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass field initialisers")

    # `ToggleClass::construct` -> `ControlClass(id, x, y, w, h,
    # LEFTPRESS|LEFTRELEASE, true)` (`TOGGLE.CPP:62-67`).
    text = replace_once(
        text,
        "        mut h: i32,\n"
        "    ) {\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        mut h: i32,\n"
        "    ) {\n"
        "        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 5_u32, 1_i32);\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "the ToggleClass field initialisers")

    # `TextButtonClass::construct` -> `ToggleClass(id, x, y, w, h)`.
    text = replace_once(
        text,
        "        mut blackborder: i32,\n"
        "    ) {\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "        mut blackborder: i32,\n"
        "    ) {\n"
        "        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "the TextButtonClass field initialisers")

    # `EditClass::construct` -> `ControlClass(id, x, y, w, h, LEFTPRESS)`.
    text = replace_once(
        text,
        "        mut style: EditClass_EditStyle,\n"
        "    ) {\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "        mut style: EditClass_EditStyle,\n"
        "    ) {\n"
        "        ControlClass::construct(this as *mut EditClass as *mut ControlClass,\n"
        "            id as u32, x, y, w, h, 1_u32, 0_i32);\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "the EditClass field initialisers")

    # `ListClass::construct` -> `ControlClass(id, x, y, w, h,
    # LEFTPRESS|LEFTRELEASE|KEYBOARD, false)` (`LIST.CPP:79-112`).
    text = replace_once(
        text,
        "        mut down: *const c_void,\n"
        "    ) {\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "        mut down: *const c_void,\n"
        "    ) {\n"
        "        ControlClass::construct(this as *mut ListClass as *mut ControlClass,\n"
        "            id as u32, x, y, w, h, 0x105_u32, 0_i32);\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "the ListClass field initialisers")
    return text


def flatten_calls(text: str) -> str:
    # The two toggle bodies flag the flattened base gate.
    text = replace_once(
        text,
        "        (*this).IsOn = (true as u32);\n"
        "        (unsafe { GadgetClass::Flag_To_Redraw(this) });",
        "        (*this).IsOn = (true as u32);\n"
        "        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut ToggleClass"
        " as *mut GadgetClass) });",
        "the ToggleClass Turn_On redraw")
    text = replace_once(
        text,
        "        (*this).IsOn = (false as u32);\n"
        "        (unsafe { GadgetClass::Flag_To_Redraw(this) });",
        "        (*this).IsOn = (false as u32);\n"
        "        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut ToggleClass"
        " as *mut GadgetClass) });",
        "the ToggleClass Turn_Off redraw")

    # TextButtonClass::Set_Text.
    text = replace_once(
        text,
        "        (*this).String = text;\n"
        "        (unsafe { GadgetClass::Flag_To_Redraw(this) });",
        "        (*this).String = text;\n"
        "        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass"
        " as *mut GadgetClass) });",
        "the TextButtonClass redraw")

    # EditClass::Set_Text.
    text = replace_once(
        text,
        "        (*this).Length = ((cnc_strlen(((*this).String).cast_const())) as i32);\n"
        "        (unsafe { GadgetClass::Flag_To_Redraw(this) });",
        "        (*this).Length = ((cnc_strlen(((*this).String).cast_const())) as i32);\n"
        "        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut EditClass"
        " as *mut GadgetClass) });",
        "the EditClass redraw")

    # ListClass::Add_Item.
    text = replace_once(
        text,
        "            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut (*this).List, &text) });\n"
        "            (unsafe { GadgetClass::Flag_To_Redraw(this) });",
        "            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut (*this).List, &text) });\n"
        "            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut ListClass"
        " as *mut GadgetClass) });",
        "the ListClass redraw")

    text = replace_once(
        text,
        "(unsafe { GadgetClass::Set_Focus(this) });",
        "(unsafe { GadgetClass::Set_Focus(this as *mut EditClass"
        " as *mut GadgetClass) });",
        "the EditClass Set_Focus call")

    # `commands = &button` upcasts the TextButtonClass to its ControlClass base.
    text = replace_once(
        text,
        "commands = (&mut button as *mut TextButtonClass);",
        "commands = (&mut button as *mut TextButtonClass as *mut ControlClass);",
        "the commands upcast")

    # The three `cancelbtn.Turn_Off()` calls upcast to ToggleClass.
    old_off = "ToggleClass::Turn_Off(&raw mut cancelbtn)"
    if text.count(old_off) != 3:
        raise SystemExit(
            "patch_loaddlg_output: expected three cancelbtn Turn_Off calls, found %d"
            % text.count(old_off))
    text = text.replace(
        old_off,
        "ToggleClass::Turn_Off(&raw mut cancelbtn as *mut TextButtonClass"
        " as *mut ToggleClass)")

    pairs = (
        ("GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands))",
         "GadgetClass::Add_Tail(&raw mut cancelbtn as *mut TextButtonClass"
         " as *mut GadgetClass, commands as *mut GadgetClass)"),
        ("GadgetClass::Add_Tail(&raw mut listbtn, &mut (*commands))",
         "GadgetClass::Add_Tail(&raw mut listbtn as *mut ListClass"
         " as *mut GadgetClass, commands as *mut GadgetClass)"),
        ("GadgetClass::Add_Tail(&raw mut editbtn, &mut (*commands))",
         "GadgetClass::Add_Tail(&raw mut editbtn as *mut EditClass"
         " as *mut GadgetClass, commands as *mut GadgetClass)"),
        ("GadgetClass::Flag_List_To_Redraw(&raw mut (*commands))",
         "GadgetClass::Flag_List_To_Redraw(commands as *mut GadgetClass)"),
        ("GadgetClass::Input(&raw mut (*commands))",
         "GadgetClass::Input(commands as *mut GadgetClass)"),
        ("GadgetClass::Draw_All(&raw mut (*commands), true)",
         "GadgetClass::Draw_All(commands as *mut GadgetClass, true)"),
        ("GadgetClass::Flag_To_Redraw(&raw mut editbtn)",
         "GadgetClass::Flag_To_Redraw(&raw mut editbtn as *mut EditClass"
         " as *mut GadgetClass)"),
        ("GadgetClass::Flag_To_Redraw(&raw mut (*toggle))",
         "GadgetClass::Flag_To_Redraw(&raw mut (*toggle) as *mut ToggleClass"
         " as *mut GadgetClass)"),
    )
    for old_call, new_call in pairs:
        text = replace_once(text, old_call, new_call, old_call)
    return text


def route_helpers(text: str) -> str:
    text = replace_once(text, SPRINTF_OLD, SPRINTF_NEW,
                        "the SAVEGAME.%03d sprintf call")

    match = re.search(r"pub unsafe fn (unlink_\d+)\(", text)
    if match is None:
        raise SystemExit(
            "patch_loaddlg_output: the recorded unlink definition is missing")
    text = text.replace("libc::unlink(", match.group(1) + "(", 1)

    for leftover in ("cnc_sprintf", "libc::", "object_unsafe!"):
        if leftover in text:
            raise SystemExit(
                "patch_loaddlg_output: the runtime name %r survived the rewrite"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_loaddlg_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = fix_edit_object(text)
    text = fix_extract_gadget(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = route_helpers(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_loaddlg_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
