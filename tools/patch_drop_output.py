#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``DropListClass`` translation needs.

``REDALERT/DROP.CPP`` is the Red Alert drop-down list box. Measured: 145 own
live lines. The class set is
``['ControlClass', 'DropListClass', 'EditClass', 'LinkClass']``; the base chain
through ``GadgetClass``, ``ToggleClass``, ``ShapeButtonClass``, ``ListClass``,
``GaugeClass`` and ``SliderClass`` is supplied by ``dropstub.h`` with every
reached body transcribed from the shipped sources.

**The shipped values are the whole risk.** ``EditClass(id, text, max_len,
flags, x, y, w, 9*RESFACTOR, ALPHANUMERIC)`` uses ``RESFACTOR`` = 2 under
``WIN32``, so the edit base's height argument is 18, and ``ALPHANUMERIC`` is 7
(``EDIT.H:41-46``). ``Peer_To_Peer`` writes ``ID | KN_BUTTON`` (0x8000), expands
on ``LEFTRELEASE`` (0x0004), and ``Expand`` offsets the list by
``Y+9*RESFACTOR``. A carried-over value would still compile, so every one is
asserted here before any rewrite and the differential harness pins the state on
both sides.

What the translation still needs:

1. **The flattened layout.** cpp2rust drops each base class's data members from
   the derived struct. Every struct is rebuilt with its full base prefix, base
   first, which is also the C++ layout (minus the vtable pointer) and the layout
   every generated ``this as *mut Base`` cast assumes.
2. **The base construction.** cpp2rust drops every base initialiser. Each
   ``construct`` is opened with the shipped base call, transcribed from
   ``CONTROL.CPP:70-75``, ``GADGET.CPP:101-117``, ``TOGGLE.CPP:62-67``,
   ``EDIT.CPP:80-106``, ``SHAPEBTN.CPP:85-92``, ``GAUGE.CPP:59-67``,
   ``SLIDER.CPP:63-90`` and ``LIST.CPP:79-80``.
3. **The base pointer conversions.** cpp2rust spells inherited calls with the
   derived pointer where C++ converts implicitly. The call sites are cast to the
   base pointer over the now-identical flattened layouts.
4. **The copy constructor and assignment operator.** cpp2rust lowers the two
   user-declared members into ``libcc2rs`` trait impls, which the normaliser
   drops. They are the unit's own bodies (``DROP.CPP:163-187``) and are restored
   here, including the shipped ``LinkClass::operator=`` re-splice and the
   copy-constructor's zeroed links and peer rebinding.
5. **The closure inputs.** ``FontHeight``/``FontYSpacing`` route onto the
   crate's inputs; ``Fancy_Text_Print`` onto the crate recorder; the shipped
   ``stricmp`` onto the same ``cnc_strcasecmp`` the C++ side calls.

Usage: patch_drop_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# ---------------------------------------------------------------------------
# The flattened layouts, base prefix first.
# ---------------------------------------------------------------------------

LINK = ["pub Next: *mut LinkClass", "pub Prev: *mut LinkClass"]
GADGET = LINK + [
    "pub X: i32", "pub Y: i32", "pub Width: i32", "pub Height: i32",
    "pub Flags: u32", "pub IsToRepaint: u32", "pub IsSticky: u32",
    "pub IsDisabled: u32",
]
CONTROL = GADGET + ["pub ID: u32", "pub Peer: *mut GadgetClass"]
TOGGLE = CONTROL + [
    "pub IsPressed: u32", "pub IsOn: u32", "pub IsToggleType: u32",
]
EDIT = CONTROL + [
    "pub TextFlags: u16",
    "pub EditFlags: EditClass_EditStyle",
    "pub String: *mut c_char",
    "pub MaxLength: i32",
    "pub Length: i32",
    "pub Color: *mut RemapControlType",
    "pub IsReadOnly: i32",
]
SHAPEBUTTON = TOGGLE + [
    "pub ReflectButtonState: u32",
    "pub ShapeData: *const c_void",
]
GAUGE = CONTROL + [
    "pub IsColorized: u32",
    "pub HasThumb: u32",
    "pub IsHorizontal: u32",
    "pub MaxValue: i32",
    "pub CurValue: i32",
    "pub ClickDiff: i32",
]
SLIDER = GAUGE + [
    "pub BelongToList: u32",
    "pub Thumb: i32",
    "pub ThumbSize: i32",
    "pub ThumbStart: i32",
]
LIST = CONTROL + [
    "pub TextFlags: u16",
    "pub Tabs: *const i32",
    "pub List: DynamicVectorClass",
    "pub LineHeight: i32",
    "pub LineCount: i32",
    "pub IsScrollActive: u32",
    "pub UpGadget: ShapeButtonClass",
    "pub DownGadget: ShapeButtonClass",
    "pub ScrollGadget: SliderClass",
    "pub SelectedIndex: i32",
    "pub CurrentTopIndex: i32",
]
DROP = EDIT + [
    "pub IsDropped: u32",
    "pub ListHeight: i32",
    "pub DropButton: ShapeButtonClass",
    "pub List: ListClass",
]

STRUCTS = {
    "LinkClass": ("#[derive(Copy, Clone)]", LINK),
    "GadgetClass": ("#[derive(Copy, Clone)]", GADGET),
    "ControlClass": ("#[derive(Copy, Clone)]", CONTROL),
    "ToggleClass": ("#[derive(Copy, Clone)]", TOGGLE),
    "EditClass": ("#[derive(Copy, Clone)]", EDIT),
    "ShapeButtonClass": ("#[derive(Copy, Clone)]", SHAPEBUTTON),
    "GaugeClass": ("#[derive(Copy, Clone)]", GAUGE),
    "SliderClass": ("#[derive(Copy, Clone)]", SLIDER),
    "DynamicVectorClass": (
        "#[derive(Copy, Clone)]",
        ["pub Items: [*const c_char; 64]", "pub ActiveCount: i32"],
    ),
    "ListClass": ("#[derive(Copy, Clone)]", LIST),
    "DropListClass": ("#[derive(Copy, Clone)]", DROP),
}

# The exact `) {` argument tails that identify a constructor body.
CONSTRUCT_TAILS = {
    "GadgetClass": (
        "        mut sticky: i32,\n    ) {\n"
        "        (&raw mut (*this).X).write(x);",
        "        mut sticky: i32,\n    ) {\n"
        "        (*this).Next = std::ptr::null_mut();\n"
        "        (*this).Prev = std::ptr::null_mut();\n"
        "        (&raw mut (*this).X).write(x);",
    ),
    "ControlClass": (
        "    ) {\n        (&raw mut (*this).ID).write(id);",
        "    ) {\n"
        "        // `ControlClass(...) : GadgetClass(x, y, w, h, flags, sticky)`\n"
        "        // from `CONTROL.CPP:70-72`; the flattened layout is identical.\n"
        "        GadgetClass::construct(this as *mut GadgetClass, x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
    ),
    "ToggleClass": (
        "    ) {\n        (&raw mut (*this).IsPressed).write((false as u32));",
        "    ) {\n"
        "        // `ToggleClass(...) : ControlClass(id, x, y, w, h,\n"
        "        //   LEFTPRESS|LEFTRELEASE, true)` from `TOGGLE.CPP:63-67`.\n"
        "        ControlClass::construct(this as *mut ControlClass, id, x, y, w, h,"
        " (1_u32 | 4_u32), 1);\n"
        "        (*this).IsPressed = (false as u32);",
    ),
    "EditClass": (
        "        mut style: EditClass_EditStyle,\n    ) {\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "        mut style: EditClass_EditStyle,\n    ) {\n"
        "        // `EditClass(...) : ControlClass(id, x, y, w, h, LEFTPRESS)`\n"
        "        // from `EDIT.CPP:80-81`.\n"
        "        ControlClass::construct(this as *mut ControlClass, id as u32, x, y, w, h,"
        " 1_u32, 0);\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
    ),
    "ShapeButtonClass": (
        "    ) {\n        (&raw mut (*this).ReflectButtonState).write((false as u32));",
        "    ) {\n"
        "        // `ShapeButtonClass(id, shape, x, y) : ToggleClass(id, x, y, 0, 0)`\n"
        "        // from `SHAPEBTN.CPP:85-88`.\n"
        "        ToggleClass::construct(this as *mut ToggleClass, id, x, y, 0, 0);\n"
        "        (*this).ReflectButtonState = (false as u32);",
    ),
    "GaugeClass": (
        "    ) {\n        (&raw mut (*this).IsColorized).write(0_u32);",
        "    ) {\n"
        "        // `GaugeClass(...) : ControlClass(id, x, y, w, h,\n"
        "        //   LEFTHELD|LEFTPRESS|LEFTRELEASE, true)` from `GAUGE.CPP:59-61`.\n"
        "        ControlClass::construct(this as *mut ControlClass, id, x, y, w, h,"
        " (2_u32 | 1_u32 | 4_u32), 1);\n"
        "        (*this).IsColorized = 0_u32;",
    ),
    "SliderClass": (
        "        mut belong_to_list: i32,\n    ) {\n"
        "        (&raw mut (*this).BelongToList).write(0_u32);",
        "        mut belong_to_list: i32,\n    ) {\n"
        "        // `SliderClass(...) : GaugeClass(id, x, y, w, h)` from\n"
        "        // `SLIDER.CPP:63-64`.\n"
        "        GaugeClass::construct(this as *mut GaugeClass, id, x, y, w, h);\n"
        "        (&raw mut (*this).BelongToList).write(0_u32);",
    ),
    "ListClass": (
        "        mut down: *const c_void,\n    ) {\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "        mut down: *const c_void,\n    ) {\n"
        "        // `ListClass(...) : ControlClass(id, x, y, w, h,\n"
        "        //   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)` from `LIST.CPP:79-80`.\n"
        "        ControlClass::construct(this as *mut ControlClass, id as u32, x, y, w, h,"
        " (1_u32 | 4_u32 | 256_u32), 0);\n"
        "        (*this).List = <DynamicVectorClass as Default>::default();\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
    ),
    "DropListClass": (
        "        mut down: *const c_void,\n    ) {\n"
        "        (&raw mut (*this).IsDropped).write((false as u32));",
        "        mut down: *const c_void,\n    ) {\n"
        "        // `DropListClass(...) : EditClass(id, text, max_len, flags, x, y, w,\n"
        "        //   9*RESFACTOR, ALPHANUMERIC)` from `DROP.CPP:39-49`.\n"
        "        EditClass::construct(this as *mut EditClass, id, text, max_len, flags,"
        " x, y, w, 18, 7);\n"
        "        (*this).IsDropped = (false as u32);",
    ),
}

# Inherited calls cpp2rust spells with the derived pointer.
CAST_RULES = {
    "LinkClass": {
        "Add": 0, "Add_Tail": 0, "Add_Head": 0, "Head_Of_List": 0,
        "Tail_Of_List": 0, "Remove": 0, "Zap": 0,
    },
    "GadgetClass": {
        "Flag_To_Redraw": 0, "Clear_Focus": 0, "Remove": 0, "Set_Position": 0,
    },
    "ControlClass": {"Make_Peer": 0},
}

APPENDIX = """
// The shipped gadget focus pointer (`GADGET.H:199`). Nothing in this unit sets
// it (no `Set_Focus` call is reached), so it stays null; `Clear_Focus`'s guard
// and `Has_Focus` read it exactly as the shipped bodies do.
static mut CNC_FOCUSED: *mut GadgetClass = std::ptr::null_mut();

// ---------------------------------------------------------------------------
// The unit's own copy constructor and assignment operator (`DROP.CPP:163-187`).
//
// cpp2rust lowers both into `libcc2rs` trait impls, which the normaliser drops.
// They are restored here over the flattened layouts. The C++ semantics are the
// shipped ones: every implicit base copy *construction* zeroes the intrusive
// `LinkClass` pointers (the shipped `GadgetClass` copy constructor
// default-constructs `LinkClass`), while every implicit base copy
// *assignment* runs the shipped `LinkClass::operator=`, which removes the
// destination from its list and re-splices it after the source.
// ---------------------------------------------------------------------------

unsafe fn link_assign(dst: *mut LinkClass, src: *const LinkClass) {
    if (dst as *const LinkClass) == src {
        return;
    }
    LinkClass::Remove(dst);
    LinkClass::Add(dst, src as *mut LinkClass);
}

unsafe fn gadget_copy_construct(dst: *mut GadgetClass, src: *const GadgetClass) {
    (*dst).Next = std::ptr::null_mut();
    (*dst).Prev = std::ptr::null_mut();
    (*dst).X = (*src).X;
    (*dst).Y = (*src).Y;
    (*dst).Width = (*src).Width;
    (*dst).Height = (*src).Height;
    (*dst).Flags = (*src).Flags;
    (*dst).IsToRepaint = (*src).IsToRepaint;
    (*dst).IsSticky = (*src).IsSticky;
    (*dst).IsDisabled = (*src).IsDisabled;
}

unsafe fn gadget_assign(dst: *mut GadgetClass, src: *const GadgetClass) {
    link_assign(dst as *mut LinkClass, src as *const LinkClass);
    (*dst).X = (*src).X;
    (*dst).Y = (*src).Y;
    (*dst).Width = (*src).Width;
    (*dst).Height = (*src).Height;
    (*dst).Flags = (*src).Flags;
    (*dst).IsToRepaint = (*src).IsToRepaint;
    (*dst).IsSticky = (*src).IsSticky;
    (*dst).IsDisabled = (*src).IsDisabled;
}

unsafe fn control_copy_construct(dst: *mut ControlClass, src: *const ControlClass) {
    gadget_copy_construct(dst as *mut GadgetClass, src as *const GadgetClass);
    (*dst).ID = (*src).ID;
    (*dst).Peer = (*src).Peer;
}

unsafe fn control_assign(dst: *mut ControlClass, src: *const ControlClass) {
    gadget_assign(dst as *mut GadgetClass, src as *const GadgetClass);
    (*dst).ID = (*src).ID;
    (*dst).Peer = (*src).Peer;
}

unsafe fn toggle_copy_construct(dst: *mut ToggleClass, src: *const ToggleClass) {
    control_copy_construct(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).IsPressed = (*src).IsPressed;
    (*dst).IsOn = (*src).IsOn;
    (*dst).IsToggleType = (*src).IsToggleType;
}

unsafe fn toggle_assign(dst: *mut ToggleClass, src: *const ToggleClass) {
    control_assign(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).IsPressed = (*src).IsPressed;
    (*dst).IsOn = (*src).IsOn;
    (*dst).IsToggleType = (*src).IsToggleType;
}

unsafe fn edit_copy_construct(dst: *mut EditClass, src: *const EditClass) {
    control_copy_construct(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).TextFlags = (*src).TextFlags;
    (*dst).EditFlags = (*src).EditFlags;
    (*dst).String = (*src).String;
    (*dst).MaxLength = (*src).MaxLength;
    (*dst).Length = (*src).Length;
    (*dst).Color = (*src).Color;
    (*dst).IsReadOnly = (*src).IsReadOnly;
}

unsafe fn edit_assign(dst: *mut EditClass, src: *const EditClass) {
    control_assign(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).TextFlags = (*src).TextFlags;
    (*dst).EditFlags = (*src).EditFlags;
    (*dst).String = (*src).String;
    (*dst).MaxLength = (*src).MaxLength;
    (*dst).Length = (*src).Length;
    (*dst).Color = (*src).Color;
    (*dst).IsReadOnly = (*src).IsReadOnly;
}

unsafe fn shapebutton_copy_construct(dst: *mut ShapeButtonClass, src: *const ShapeButtonClass) {
    toggle_copy_construct(dst as *mut ToggleClass, src as *const ToggleClass);
    (*dst).ReflectButtonState = (*src).ReflectButtonState;
    (*dst).ShapeData = (*src).ShapeData;
}

unsafe fn shapebutton_assign(dst: *mut ShapeButtonClass, src: *const ShapeButtonClass) {
    toggle_assign(dst as *mut ToggleClass, src as *const ToggleClass);
    (*dst).ReflectButtonState = (*src).ReflectButtonState;
    (*dst).ShapeData = (*src).ShapeData;
}

unsafe fn gauge_copy_construct(dst: *mut GaugeClass, src: *const GaugeClass) {
    control_copy_construct(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).IsColorized = (*src).IsColorized;
    (*dst).HasThumb = (*src).HasThumb;
    (*dst).IsHorizontal = (*src).IsHorizontal;
    (*dst).MaxValue = (*src).MaxValue;
    (*dst).CurValue = (*src).CurValue;
    (*dst).ClickDiff = (*src).ClickDiff;
}

unsafe fn gauge_assign(dst: *mut GaugeClass, src: *const GaugeClass) {
    control_assign(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).IsColorized = (*src).IsColorized;
    (*dst).HasThumb = (*src).HasThumb;
    (*dst).IsHorizontal = (*src).IsHorizontal;
    (*dst).MaxValue = (*src).MaxValue;
    (*dst).CurValue = (*src).CurValue;
    (*dst).ClickDiff = (*src).ClickDiff;
}

unsafe fn slider_copy_construct(dst: *mut SliderClass, src: *const SliderClass) {
    gauge_copy_construct(dst as *mut GaugeClass, src as *const GaugeClass);
    (*dst).BelongToList = (*src).BelongToList;
    (*dst).Thumb = (*src).Thumb;
    (*dst).ThumbSize = (*src).ThumbSize;
    (*dst).ThumbStart = (*src).ThumbStart;
}

unsafe fn slider_assign(dst: *mut SliderClass, src: *const SliderClass) {
    gauge_assign(dst as *mut GaugeClass, src as *const GaugeClass);
    (*dst).BelongToList = (*src).BelongToList;
    (*dst).Thumb = (*src).Thumb;
    (*dst).ThumbSize = (*src).ThumbSize;
    (*dst).ThumbStart = (*src).ThumbStart;
}

unsafe fn list_copy_construct(dst: *mut ListClass, src: *const ListClass) {
    control_copy_construct(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).TextFlags = (*src).TextFlags;
    (*dst).Tabs = (*src).Tabs;
    (*dst).List = (*src).List;
    (*dst).LineHeight = (*src).LineHeight;
    (*dst).LineCount = (*src).LineCount;
    (*dst).IsScrollActive = (*src).IsScrollActive;
    shapebutton_copy_construct(&raw mut (*dst).UpGadget, &raw const (*src).UpGadget);
    shapebutton_copy_construct(&raw mut (*dst).DownGadget, &raw const (*src).DownGadget);
    slider_copy_construct(&raw mut (*dst).ScrollGadget, &raw const (*src).ScrollGadget);
    (*dst).SelectedIndex = (*src).SelectedIndex;
    (*dst).CurrentTopIndex = (*src).CurrentTopIndex;
    ControlClass::Make_Peer(&raw mut (*dst).UpGadget as *mut ControlClass, dst as *mut GadgetClass);
    ControlClass::Make_Peer(&raw mut (*dst).DownGadget as *mut ControlClass, dst as *mut GadgetClass);
    ControlClass::Make_Peer(&raw mut (*dst).ScrollGadget as *mut ControlClass, dst as *mut GadgetClass);
}

unsafe fn list_assign(dst: *mut ListClass, src: *const ListClass) {
    control_assign(dst as *mut ControlClass, src as *const ControlClass);
    (*dst).TextFlags = (*src).TextFlags;
    (*dst).Tabs = (*src).Tabs;
    (*dst).List = (*src).List;
    (*dst).LineHeight = (*src).LineHeight;
    (*dst).LineCount = (*src).LineCount;
    (*dst).IsScrollActive = (*src).IsScrollActive;
    shapebutton_assign(&raw mut (*dst).UpGadget, &raw const (*src).UpGadget);
    shapebutton_assign(&raw mut (*dst).DownGadget, &raw const (*src).DownGadget);
    slider_assign(&raw mut (*dst).ScrollGadget, &raw const (*src).ScrollGadget);
    (*dst).SelectedIndex = (*src).SelectedIndex;
    (*dst).CurrentTopIndex = (*src).CurrentTopIndex;
}

impl DropListClass {
    /// `DropListClass(DropListClass const & list)` (`DROP.CPP:169-180`): the
    /// `EditClass` copy, the three own members, the two child copy
    /// constructions, then both peers rebound to the new object.
    pub unsafe fn copy_construct(dst: *mut Self, src: *const DropListClass) {
        edit_copy_construct(dst as *mut EditClass, src as *const EditClass);
        (*dst).IsDropped = (*src).IsDropped;
        (*dst).ListHeight = (*src).ListHeight;
        shapebutton_copy_construct(&raw mut (*dst).DropButton, &raw const (*src).DropButton);
        list_copy_construct(&raw mut (*dst).List, &raw const (*src).List);
        ControlClass::Make_Peer(&raw mut (*dst).List as *mut ControlClass, dst as *mut GadgetClass);
        ControlClass::Make_Peer(&raw mut (*dst).DropButton as *mut ControlClass, dst as *mut GadgetClass);
    }

    /// `DropListClass::operator=(DropListClass const & list)` (`DROP.CPP:163-169`
    /// and the copy at `:183-187`): the `EditClass` assignment, `List` and
    /// `DropButton` assignments, then both peers rebound.
    pub unsafe fn operator_assign(dst: *mut Self, src: *const DropListClass) -> *mut Self {
        if (dst as *const DropListClass) == src {
            return dst;
        }
        edit_assign(dst as *mut EditClass, src as *const EditClass);
        list_assign(&raw mut (*dst).List, &raw const (*src).List);
        (*dst).IsDropped = (*src).IsDropped;
        (*dst).ListHeight = (*src).ListHeight;
        shapebutton_assign(&raw mut (*dst).DropButton, &raw const (*src).DropButton);
        ControlClass::Make_Peer(&raw mut (*dst).List as *mut ControlClass, dst as *mut GadgetClass);
        ControlClass::Make_Peer(&raw mut (*dst).DropButton as *mut ControlClass, dst as *mut GadgetClass);
        dst
    }
}
"""


def find_close(text: str, open_index: int) -> int:
    depth = 0
    i = open_index
    n = len(text)
    quote = None
    while i < n:
        ch = text[i]
        if quote:
            if ch == "\\":
                i += 2
                continue
            if ch == quote:
                quote = None
            i += 1
            continue
        if ch in "\"'":
            quote = ch
            i += 1
            continue
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unbalanced call")


def split_args(text: str) -> list[str]:
    args = []
    depth = 0
    start = 0
    quote = None
    i = 0
    while i < len(text):
        ch = text[i]
        if quote:
            if ch == "\\":
                i += 2
                continue
            if ch == quote:
                quote = None
            i += 1
            continue
        if ch in "\"'":
            quote = ch
        elif ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            args.append(text[start:i])
            start = i + 1
        i += 1
    args.append(text[start:])
    return args


def cast_base_calls(text: str) -> str:
    out = []
    pos = 0
    pattern = re.compile(r"\b(LinkClass|GadgetClass|ControlClass)::(\w+)\(")
    while True:
        match = pattern.search(text, pos)
        if not match:
            out.append(text[pos:])
            break
        base, method = match.group(1), match.group(2)
        rules = CAST_RULES.get(base, {})
        if method not in rules:
            out.append(text[pos:match.end()])
            pos = match.end()
            continue
        callee_open = match.end() - 1
        close = find_close(text, callee_open)
        inner = text[callee_open + 1:close]
        args = split_args(inner)
        target = "*mut ControlClass" if (base, method) == ("ControlClass", "Make_Peer") else f"*mut {base}"
        index = rules[method]
        if index < len(args):
            arg = args[index].strip()
            if f"as {target}" not in arg:
                args[index] = f" ({arg}) as {target}" if not arg.startswith("(") else f" {arg} as {target}"
                # keep the original spacing style: a leading space after comma
                args[index] = args[index].lstrip() if index == 0 else " " + args[index].lstrip()
                inner = ",".join(args)
        out.append(text[pos:callee_open + 1])
        out.append(inner)
        out.append(")")
        pos = close + 1
    return "".join(out)


def replace_struct(text: str, name: str) -> str:
    marker = f"pub struct {name} {{"
    i = text.index(marker)
    repr_at = text.rfind("#[repr(C)]", 0, i)
    if repr_at == -1:
        raise SystemExit("patch_drop_output: %s has no repr" % name)
    brace = text.index("{", i)
    depth = 0
    end = brace
    while end < len(text):
        if text[end] == "{":
            depth += 1
        elif text[end] == "}":
            depth -= 1
            if depth == 0:
                break
        end += 1
    derive, fields = STRUCTS[name]
    body = "".join("    %s,\n" % field for field in fields)
    block = ("#[repr(C)]\n%s\npub struct %s {\n%s}"
             % (derive, name, body))
    return text[:repr_at] + block + text[end + 1:]


def assert_shape(text: str) -> None:
    for needle, why in (
            ("pub const anon_1_LEFTPRESS: anon_1 = 1", "LEFTPRESS is not 0x0001"),
            ("pub const anon_1_LEFTHELD: anon_1 = 2", "LEFTHELD is not 0x0002"),
            ("pub const anon_1_LEFTRELEASE: anon_1 = 4", "LEFTRELEASE is not 0x0004"),
            ("pub const anon_1_RIGHTPRESS: anon_1 = 16", "RIGHTPRESS is not 0x0010"),
            ("pub const anon_1_KEYBOARD: anon_1 = 256", "KEYBOARD is not 0x0100"),
            ("pub const anon_0_TPF_CENTER: anon_0 = 256", "TPF_CENTER is not 0x0100"),
            ("pub const KeyNumType_KN_BUTTON: KeyNumType = 32768",
             "KN_BUTTON is not 0x8000"),
            ("pub const EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7",
             "ALPHANUMERIC is not 0x0007"),
            ("(*this).List.Y = (((*this).Y) + ((9) * (2)));",
             "Expand does not use the shipped 9*RESFACTOR"),
            ("(self.ID) | (KeyNumType_KN_BUTTON as u32)",
             "the peer key is not ID|KN_BUTTON")):
        if needle not in text:
            raise SystemExit("patch_drop_output: " + why)

    for member in (
            "fn Expand(this: *mut Self)",
            "fn Collapse(this: *mut Self)",
            "fn Peer_To_Peer(",
            "fn Add_Item(",
            "fn Set_Selected_Index_11(",
            "fn Set_Selected_Index_12(",
            "fn Zap(&mut self)",
            "fn Set_Position(&mut self",
            "fn Add(&mut self"):
        if member not in text:
            raise SystemExit("patch_drop_output: %s did not translate" % member)


def main() -> int:
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    for name in STRUCTS:
        text = replace_struct(text, name)

    for tail, replacement in CONSTRUCT_TAILS.values():
        if text.count(tail) != 1:
            raise SystemExit(
                "patch_drop_output: the constructor anchor is not unique: %r"
                % tail[:60])
        text = text.replace(tail, replacement, 1)

    # C++ implicit derived-to-base conversions.
    text = text.replace(
        "let _gadget: *mut GadgetClass = &mut (*this);",
        "let _gadget: *mut GadgetClass = this as *mut GadgetClass;")
    text = text.replace(
        "let _list: *mut LinkClass = &mut (*this);",
        "let _list: *mut LinkClass = this as *mut LinkClass;")
    text = cast_base_calls(text)

    # `Peer_To_Peer` compares the peer reference against the two child
    # controls; the flattened base is at offset zero, so the cast is the
    # shipped upcast.
    text = text.replace(
        "(&mut self.DropButton as *mut ShapeButtonClass)",
        "(&mut self.DropButton as *mut ShapeButtonClass as *mut ControlClass)")
    text = text.replace(
        "(&mut self.List as *mut ListClass)",
        "(&mut self.List as *mut ListClass as *mut ControlClass)")

    # The closure inputs.
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_5))",
        "crate::font_height()")
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_6))",
        "crate::font_y_spacing()")
    text = text.replace("Fancy_Text_Print_10(", "crate::rec_fancy_text_print(")
    text = text.replace("stricmp_13(", "cnc_strcasecmp(")
    # The shipped gadget focus pointer (`GADGET.H:199`); cpp2rust emits the
    # reads and writes but not the static's definition.
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut Focused_9))",
        "CNC_FOCUSED")
    # The slider's two qualified base calls; the flattened base is at offset 0.
    text = text.replace(
        "GaugeClass::Set_Maximum(this, value)",
        "GaugeClass::Set_Maximum(this as *mut GaugeClass, value)")
    text = text.replace(
        "GaugeClass::Set_Value(this, value)",
        "GaugeClass::Set_Value(this as *mut GaugeClass, value)")
    # cpp2rust numbered the shape button's two constructors but emitted only
    # one body; the reached constructor is the four-argument one.
    text = text.replace("ShapeButtonClass::construct_2(", "ShapeButtonClass::construct_1(")
    # The add verbs return the shipped cast of the base result.
    for verb in ("Add", "Add_Tail", "Add_Head"):
        text = text.replace(
            "return &mut (*(unsafe { LinkClass::%s((self as *mut DropListClass) as *mut LinkClass, object) }));" % verb,
            "return (unsafe { LinkClass::%s((self as *mut DropListClass) as *mut LinkClass, object) }) as *mut DropListClass;" % verb)

    # The wrapper calls the shipped members across the module boundary.
    text = re.sub(r"^unsafe fn ", "pub unsafe fn ", text, flags=re.MULTILINE)

    text = text.rstrip() + "\n" + APPENDIX

    # Post state.
    for needle, why in (
            ("pub struct DropListClass {", "the drop struct is missing"),
            ("pub String: *mut c_char", "the flattened edit prefix is missing"),
            ("EditClass::construct(this as *mut EditClass", "the edit base is not constructed"),
            ("GadgetClass::construct(this as *mut GadgetClass", "the gadget base is not constructed"),
            ("ControlClass::construct(this as *mut ControlClass", "the control base is not constructed"),
            ("crate::font_height()", "the font-height input is missing"),
            ("crate::rec_fancy_text_print(", "the printer recorder is missing"),
            ("cnc_strcasecmp(", "the stricmp mapping is missing"),
            ("pub unsafe fn copy_construct(", "the copy constructor is missing"),
            ("pub unsafe fn operator_assign(", "the assignment operator is missing")):
        if needle not in text:
            raise SystemExit("patch_drop_output: " + why)

    for name in STRUCTS:
        if text.count("pub struct %s {" % name) != 1:
            raise SystemExit(
                "patch_drop_output: the %s struct is missing or duplicated" % name)

    dst.write_text(text)
    print("patch_drop_output: %s -> %s (%d bytes)" % (src, dst, len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
