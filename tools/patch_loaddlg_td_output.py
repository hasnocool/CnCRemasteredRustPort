#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``LoadOptionsClass``
translation needs.

``TIBERIANDAWN/LOADDLG.CPP`` is the load/save/delete dialog: the constructor and
destructor, ``Process``, and the four list helpers. ``loaddlgstub.h`` supplies
the de-virtualised gadget closure (``GadgetClass`` with ``LinkClass``
flattened, ``ControlClass``, ``ToggleClass``, ``TextButtonClass``,
``EditClass``, ``ListClass``), the window/display/save-game layer, and a
scripted input and message source. ``loaddlgstub.cpp`` defines the recorders
and the fixtures.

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
   methods and the ``Add_Tail``/``Flag_List_To_Redraw``/``Input``/
   ``Flag_To_Redraw`` calls in ``Process`` cast the derived pointer to the base
   pointer.
4. **The file name.** cpp2rust lowers ``sprintf(fname, "SAVEGAME.%03d",
   game_num)`` to the ``cnc_sprintf`` varargs helper; it is rebound to the
   crate's fixed-format shim, which writes exactly the shipped string.

The shipped values are asserted before any rewrite: the dialog enum
(``NONE`` 0, ``LOAD`` 1, ``SAVE`` 2, ``WWDELETE`` 3), the button ids 100-105,
the text ids, the ``TPF`` bits 6/16/256/16384, the switch keys 4109/4123 and
the button bit 0x8000.

Usage: patch_loaddlg_td_output.py IN.rs OUT.rs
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
    "    pub Color: i32,\n"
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

# `GraphicBufferClass : GraphicViewPortClass` (`GBUFFER.H`), the same flatten.
VIEWPORT_FIELDS = (
    "    pub Width: i32,\n"
    "    pub Height: i32,\n"
    "    pub CNC_ID: i32,\n"
)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_loaddlg_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s (?:\{\n(?:    (?:pub )?[^\n]*\n)*\}|\{\})" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_loaddlg_td_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"LoadOptionsClass_OperationModeEnum_NONE: LoadOptionsClass_OperationModeEnum = 0;",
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
                "patch_loaddlg_td_output: the shipped value %r is missing"
                % pattern)

    # The call sites carry the shipped constants.
    call_shape = (
        ("load caption", re.compile(r"caption = 53;")),
        ("save caption", re.compile(r"caption = 54;")),
        ("delete caption", re.compile(r"caption = 55;")),
        ("load button text", re.compile(r"btn_txt = 56;")),
        ("save button text", re.compile(r"btn_txt = 57;")),
        ("delete button text", re.compile(r"btn_txt = 58;")),
        ("cancel text", re.compile(r"27,\n")),
        ("list flags", re.compile(r"\(\(\(6\) \| \(16\)\) as u16\)")),
        ("button flags", re.compile(r"\(\(\(\(6\) \| \(256\)\) \| \(16\)\) as u16\)")),
        ("edit flags", re.compile(r"\(\(\(\(6\) \| \(16384\)\) \| \(16\)\) as u16\)")),
        ("fancy flags", re.compile(
            r"\(\(\(\(\(6\) \| \(16384\)\) \| \(256\)\) \| \(16\)\) as u16\)")),
        ("mission description", re.compile(r"\n\s*217,")),
        ("no saves", re.compile(r"648, 0, 0, 0")),
        ("loading", re.compile(r"707,")),
        ("error loading", re.compile(r"244,")),
        ("obsolete savegame", re.compile(r"245,")),
        ("must enter description", re.compile(r"246,")),
        ("space cannot save", re.compile(r"700,")),
        ("error saving", re.compile(r"247,")),
        ("game was saved", re.compile(r"699,")),
        ("delete query", re.compile(r"248,\n\s*18,\n\s*19,")),
        ("return key", re.compile(r"\(input\) == \(4109\)")),
        ("escape key", re.compile(r"__v == \(4123\)")),
        ("button bit", re.compile(r"\| \(32768\)")),
        ("disk space", re.compile(r"\(\(1024\) \* \(4096\)\)")),
        ("save list height", re.compile(r"list_ht -= 30;")),
        ("game description size", re.compile(r"cnc_strlen\(\(game_descr")),
        ("display width", re.compile(r"GraphicViewPortClass::Get_Width")),
        ("display height", re.compile(r"GraphicViewPortClass::Get_Height")),
    )
    for what, pattern in call_shape:
        if not pattern.search(text):
            raise SystemExit(
                "patch_loaddlg_td_output: the shipped %s call is missing" % what)

    if text.count("GadgetClass::Add_Tail(") != 3:
        raise SystemExit(
            "patch_loaddlg_td_output: expected exactly three Add_Tail calls, found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_loaddlg_td_output: expected exactly one Input call")
    if text.count("GadgetClass::Flag_List_To_Redraw(") != 1:
        raise SystemExit(
            "patch_loaddlg_td_output: expected exactly one Flag_List_To_Redraw call")
    if text.count("cnc_sprintf(") != 1:
        raise SystemExit(
            "patch_loaddlg_td_output: expected exactly one cnc_sprintf call")


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "GraphicBufferClass", VIEWPORT_FIELDS)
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
    # The two 8-space `Flag_To_Redraw(this)` bodies, in shipped order:
    # TextButtonClass::Set_Text, then EditClass::Set_Text.
    old = "(unsafe { GadgetClass::Flag_To_Redraw(this) });"
    if text.count(old) != 3:
        raise SystemExit(
            "patch_loaddlg_td_output: expected three Flag_To_Redraw calls, "
            "found %d" % text.count(old))
    text = text.replace(
        old,
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass"
        " as *mut GadgetClass) });",
        1)
    text = text.replace(
        old,
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut EditClass"
        " as *mut GadgetClass) });",
        1)

    text = replace_once(
        text,
        "(unsafe { GadgetClass::Set_Focus(this) });",
        "(unsafe { GadgetClass::Set_Focus(this as *mut EditClass"
        " as *mut GadgetClass) });",
        "the EditClass Set_Focus call")

    text = replace_once(
        text,
        "(unsafe { GadgetClass::Flag_To_Redraw(this) });",
        "(unsafe { GadgetClass::Flag_To_Redraw(this as *mut ListClass"
        " as *mut GadgetClass) });",
        "the ListClass Flag_To_Redraw call")

    # `commands = &button` upcasts the TextButtonClass to its ControlClass base.
    text = replace_once(
        text,
        "commands = (&mut button as *mut TextButtonClass);",
        "commands = (&mut button as *mut TextButtonClass as *mut ControlClass);",
        "the commands upcast")

    # `GraphicBufferClass::Clear` reaches the flattened viewport base.
    for page in ("HiddenPage_4", "VisiblePage_3"):
        old_page = "&raw mut (*%s_get_mut())," % page
        count = text.count(old_page)
        if count == 0:
            raise SystemExit(
                "patch_loaddlg_td_output: the %s Clear call is missing" % page)
        text = text.replace(
            old_page,
            "&raw mut (*%s_get_mut()) as *mut GraphicBufferClass"
            " as *mut GraphicViewPortClass," % page)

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
        ("GadgetClass::Flag_To_Redraw(&raw mut editbtn)",
         "GadgetClass::Flag_To_Redraw(&raw mut editbtn as *mut EditClass"
         " as *mut GadgetClass)"),
    )
    for old_call, new_call in pairs:
        text = replace_once(text, old_call, new_call, old_call)
    return text


def route_sprintf(text: str) -> str:
    old = (
        "                            (unsafe {\n"
        "                                cnc_sprintf(\n"
        "                                    fname.as_mut_ptr(),\n"
        '                                    c"SAVEGAME.%03d".as_ptr(),\n'
        "                                    Box::new([(game_num).into()]),\n"
        "                                )\n"
        "                            });"
    )
    new = (
        "                            (unsafe {\n"
        "                                crate::savegame_name(fname.as_mut_ptr(), game_num)\n"
        "                            });"
    )
    text = replace_once(text, old, new, "the SAVEGAME.%03d sprintf call")
    if "cnc_sprintf" in text:
        raise SystemExit(
            "patch_loaddlg_td_output: a cnc_sprintf call survived the rewrite")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_loaddlg_td_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = route_sprintf(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_loaddlg_td_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
