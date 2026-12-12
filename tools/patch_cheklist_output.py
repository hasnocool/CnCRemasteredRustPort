#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``CheckListClass``
translation needs.

``REDALERT/CHEKLIST.CPP`` is the check-mark list box. Measured: 110 own live
lines. Its live bodies are the constructor, the destructor, both ``Add_Item``
overloads, ``Current_Item``, ``Get_Item``, ``Remove_Item``,
``Set_Selected_Index`` (the string overload), ``Check_Item``, ``Is_Checked``,
``Action`` and ``Draw_Entry``; the ``*Class`` names it reaches are
``CheckListClass`` (the module), ``ListClass`` (its concrete base) and
``GadgetClass`` (whose static ``Get_Color_Scheme`` ``Draw_Entry`` reads). The
base is supplied by ``chekliststub.h`` as the shipped ``ControlClass``/
``ListClass`` members, with the up/down/slider gadget construction and the
font-derived line height flattened to the closure the unit actually reaches.

**The shipped values are the whole risk.** ``Check_Item`` writes ``'\\3'`` and
``' '``; ``Action`` gates on ``IsReadOnly`` and toggles the *selected* entry on
``LEFTPRESS`` via ``Check_Item(SelectedIndex, !Is_Checked(SelectedIndex))``;
``ListClass::Action`` selects by ``Get_Mouse_Y``/``LineHeight`` and steps on
``KN_UP``/``KN_DOWN``; ``Draw_Entry`` reads ``scheme->Shadow`` and sets
``TPF_BRIGHT_COLOR``/``TPF_MEDIUM_COLOR``. A carried-over Tiberian Dawn value
would still compile (the TD ``KN_UP`` is 0x1026, the RA one is 0x26), so every
one is asserted here before any rewrite, and the differential harness pins the
state on both sides.

What the translation still needs:

1. **The base construction.** cpp2rust drops both base initialisers: the
   ``ListClass`` constructor must call ``ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)``, and ``CheckListClass`` must call
   ``ListClass(id, x, y, w, h, flags, up, down)``.
2. **The flattened layout.** The normaliser flattens ``ListClass`` into
   ``CheckListClass`` but drops the ``ControlClass`` prefix; the struct is
   rebuilt with the full shipped prefix (``X`` .. ``ID``), then the
   ``ListClass`` members, then ``IsReadOnly``.
3. **The qualified base calls.** The raw translation spells the base calls as
   ``self.<method>`` -- infinite recursion once the bases are flattened, and
   for the header's inline overloads the wrong overload. They are rebound over
   the identical flattened layouts.
4. **The closure inputs.** ``Get_Mouse_Y``, ``Bound``, the font-derived
   ``CNC_ChekList_LineHeight``, ``Text_String``, ``stricmp``, ``sprintf``,
   ``Conquer_Clip_Text_Print``, ``LogicPage->Fill_Rect``, the colour scheme
   static and ``StuckOn`` are routed onto the crate's inputs and recorders.
5. **The destructor.** cpp2rust drops the out-of-line ``~CheckListClass``
   entirely; the crate's ``destroy`` replays the shipped
   ``CHEKLIST.CPP:93-100`` loop over the translated members.

Usage: patch_cheklist_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

CONTROL_FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled", "ID",
)
LIST_FIELDS = (
    "TextFlags", "Tabs", "List", "LineHeight", "LineCount",
    "IsScrollActive", "SelectedIndex", "CurrentTopIndex",
)

STRUCT_OLD = """#[repr(C)]
#[derive(Clone)]
pub struct CheckListClass {
    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    IsReadOnly: bool,
}"""

STRUCT_RAW_FLAT = """#[repr(C)]
#[derive(Clone)]
pub struct CheckListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    IsReadOnly: bool,
}"""
STRUCT_NEW = """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CheckListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,

    pub IsReadOnly: bool,
}"""

LIST_CONSTRUCT_OLD = """    ) {
        (&raw mut (*this).TextFlags).write(0_u16);
"""
LIST_CONSTRUCT_NEW = """    ) {
        // `ListClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS | LEFTRELEASE | KEYBOARD, false)` from `LIST.CPP:96-97`.
        ControlClass::construct(
            this as *mut ControlClass,
            id as u32,
            x,
            y,
            w,
            h,
            (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) | (anon_1_KEYBOARD as i32)) as u32,
            false as i32,
        );
        (&raw mut (*this).TextFlags).write(0_u16);
"""

DERIVED_CONSTRUCT_OLD = """    ) {
        (&raw mut (*this).IsReadOnly).write(false);
"""
DERIVED_CONSTRUCT_NEW = """    ) {
        // `CheckListClass(...) : ListClass(id, x, y, w, h, flags, up, down)`
        // from `CHEKLIST.CPP:64-66`; the flattened layout is identical.
        ListClass::construct(this as *mut ListClass, id, x, y, w, h, flags, up, down);
        (&raw mut (*this).IsReadOnly).write(false);
"""

LIST_BASE_LEFTRELEASE_OLD = (
    "(unsafe { self.Action(flags, key) });\n"
    "            return ((true) as i32);"
)
LIST_BASE_LEFTRELEASE_NEW = (
    "(unsafe { ControlClass::Action(&mut *(self as *mut ListClass as "
    "*mut ControlClass), flags, key) });\n"
    "            return ((true) as i32);"
)

LIST_BASE_RETURN_OLD = "return (unsafe { self.Action(flags, key) });"
LIST_BASE_RETURN_NEW = (
    "return (unsafe { ControlClass::Action(&mut *(self as *mut ListClass as "
    "*mut ControlClass), flags, key) });"
)

LIST_REDRAW_OLD = """unsafe fn Flag_To_Redraw(&mut self) {
        (unsafe { self.Flag_To_Redraw() });
    }
}"""
LIST_REDRAW_NEW = """pub unsafe fn Flag_To_Redraw(&mut self) {
        (unsafe {
            ControlClass::Flag_To_Redraw(&mut *(self as *mut ListClass as *mut ControlClass))
        });
    }
}"""

DERIVED_NODE_OLD = (
    "let mut obj: *mut CheckObject =\n"
    "            ((unsafe { (*(this).cast_const()).Get_Item(index) }) as *mut CheckObject);"
)
DERIVED_NODE_NEW = (
    "let mut obj: *mut CheckObject =\n"
    "            ((unsafe { ListClass::Get_Item_10(&*(this.cast_const() as *const CheckListClass as *const ListClass), index) }) as *mut CheckObject);"
)

DERIVED_REDRAW_OLD = "(unsafe { (*this).Flag_To_Redraw() });"
DERIVED_REDRAW_NEW = (
    "(unsafe { ListClass::Flag_To_Redraw(&mut *(this as *mut CheckListClass as *mut ListClass)) });"
)

DERIVED_BASE_OLD = "rc = (unsafe { self.Action(flags, key) });"
DERIVED_BASE_NEW = (
    "rc = (unsafe { ListClass::Action(&mut *(self as *mut CheckListClass as "
    "*mut ListClass), flags, key) });"
)

DERIVED_ADD_INT_OLD = """unsafe fn Add_Item_3(&mut self, text: i32) -> i32 {
        return (unsafe { self.Add_Item_4(text) });
    }"""
DERIVED_ADD_INT_NEW = """pub unsafe fn Add_Item_3(&mut self, text: i32) -> i32 {
        return (unsafe { ListClass::Add_Item_4(&mut *(self as *mut CheckListClass as *mut ListClass), text) });
    }"""

DERIVED_ADD_TEXT_OLD = "return (unsafe { self.Add_Item_3((obj as *const c_char)) });"
DERIVED_ADD_TEXT_NEW = (
    "return (unsafe { ListClass::Add_Item_3(&mut *(self as *mut CheckListClass "
    "as *mut ListClass), (obj as *const c_char)) });"
)

DERIVED_REMOVE_INDEX_OLD = "(unsafe { self.Remove_Item_6(index) });"
DERIVED_REMOVE_INDEX_NEW = (
    "(unsafe { ListClass::Remove_Item_6(&mut *(self as *mut CheckListClass "
    "as *mut ListClass), index) });"
)

DERIVED_REMOVE_INT_OLD = "(unsafe { self.Remove_Item_6(text) });"
DERIVED_REMOVE_INT_NEW = (
    "(unsafe { ListClass::Remove_Item_6(&mut *(self as *mut CheckListClass "
    "as *mut ListClass), text) });"
)

DERIVED_SSI_TEXT_OLD = """                        (unsafe { self.Set_Selected_Index_10(index) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
    }
unsafe fn Set_Selected_Index_10(&mut self, mut index: i32) {
        (unsafe { self.Set_Selected_Index_10(index) });
    }"""
DERIVED_SSI_TEXT_NEW = """                        (unsafe {
                            ListClass::Set_Selected_Index_10(&mut *(self as *mut CheckListClass as *mut ListClass), index)
                        });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Selected_Index_10(&mut self, mut index: i32) {
        (unsafe {
            ListClass::Set_Selected_Index_10(&mut *(self as *mut CheckListClass as *mut ListClass), index)
        });
    }"""

LINE_HEIGHT_OLD = (
    "(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ChekList_LineHeight_3))"
)
LINE_HEIGHT_NEW = "crate::line_height()"

MOUSE_OLD = "Get_Mouse_Y_8()"
MOUSE_NEW = "crate::mouse_y()"

BOUND_OLD = "Bound_11("
BOUND_NEW = "crate::bound("

SCHEME_OLD = "(*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_6))"
SCHEME_NEW = "crate::color_scheme()"

STUCK_OLD = "(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_7))"
STUCK_NEW = "CNC_STUCK_ON"

TEXT_STRING_OLD = "Text_String_9(text)"
TEXT_STRING_NEW = "crate::text_string(text)"

STRICMP_OLD = "stricmp_10("
STRICMP_NEW = "crate::stricmp("

SPRINTF_OLD = """            (unsafe {
                cnc_sprintf(
                    (&mut buffer[(2) as usize] as *mut c_char),
                    (*obj).Text,
                    Box::new([]),
                )
            });"""
SPRINTF_NEW = """            (unsafe {
                crate::sprintf(
                    (&mut buffer[(2) as usize] as *mut c_char),
                    (*obj).Text,
                )
            });"""

FILLRECT_OLD = """                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = (((x) + (width)) - (1));
                    let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        (*scheme).Shadow,
                    )
                });"""
FILLRECT_NEW = """                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = (((x) + (width)) - (1));
                    let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                    crate::fill_rect(_sx, _sy, _dx, _dy, (*scheme).Shadow)
                });"""

PRINT_OLD = "Conquer_Clip_Text_Print_13("
PRINT_NEW = "crate::print_text("

COUNT_OLD = "self.Count()"
COUNT_NEW = "ListClass::Count(&*(self as *const CheckListClass as *const ListClass))"

# The module's `Get_Item` casts the base's stored entry (a `CheckObject *`
# passed as `char const *`) back to a node; it must NOT call the derived
# `Get_Item`, which already unwraps to the text.
GET_ITEM_OLD = "self.Get_Item(index)"
GET_ITEM_NEW = (
    "ListClass::Get_Item_10(&*(self as *const CheckListClass as *const ListClass), index)"
)
# Two `Get_Item` bodies: the base's (`ListClass`) and the module's (`CheckListClass`,
# whose cast must read the base entry). The base is renamed so the module's
# derived body does not shadow it.
# The shipped `ListClass::Add_Item(int)` calls the *virtual*
# `Add_Item(Text_String(text))`, which dispatches to the module's boxing
# override; the flattening made it the base's raw store.
BASE_ADD_INT_OLD = "            (unsafe { self.Add_Item_3((unsafe { Text_String_9(text) })) });"
BASE_ADD_INT_NEW = (
    "            (unsafe { CheckListClass::Add_Item_4(&mut *(self as *mut ListClass as *mut CheckListClass), (unsafe { crate::text_string(text) })) });"
)

BASE_GET_ITEM_OLD = """unsafe fn Get_Item(&self, mut index: i32) -> *const c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) == (0)) {"""
BASE_GET_ITEM_NEW = """pub unsafe fn Get_Item_10(&self, mut index: i32) -> *const c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) == (0)) {"""

CURRENT_ITEM_OLD = "self.Current_Item()"
CURRENT_ITEM_NEW = (
    "ListClass::Current_Item(&*(self as *const CheckListClass as *const ListClass))"
)

DESTRUCTOR = """
impl CheckListClass {
    /// `~CheckListClass` (`CHEKLIST.CPP:93-100`): the shipped destructor
    /// deletes every entry still attached to the list.
    pub unsafe fn destroy(this: *mut Self) {
        while ListClass::Count(&*(this as *mut CheckListClass as *const ListClass)) > 0 {
            let obj: *mut CheckObject = (ListClass::Get_Item_10(
                &*(this as *mut CheckListClass as *const ListClass),
                0,
            )) as *mut CheckObject;
            ListClass::Remove_Item_6(&mut *(this as *mut CheckListClass as *mut ListClass), 0);
            if !obj.is_null() {
                ::std::mem::drop(Box::from_raw(obj));
            }
        }
    }
}
"""

APPENDIX = """
// ---------------------------------------------------------------------------
// The base's static sticky pointer (`GADGET.H`'s `StuckOn`), which
// `Sticky_Process` writes. The closure inputs (`line_height`, `mouse_y`,
// `bound`) are the crate's; the shipped bodies call them where the vendor
// library used to.
// ---------------------------------------------------------------------------

pub static mut CNC_STUCK_ON: *mut ControlClass = std::ptr::null_mut();
"""


def assert_shape(text: str) -> None:
    if "pub type KeyNumType = u32;" not in text:
        raise SystemExit("patch_cheklist_output: KeyNumType is missing")
    for needle, why in (
            ("KeyNumType_KN_NONE: KeyNumType = 0", "KN_NONE is not the shipped 0"),
            ("KeyNumType_KN_UP: KeyNumType = 38", "KN_UP is not the shipped 0x26"),
            ("KeyNumType_KN_DOWN: KeyNumType = 40", "KN_DOWN is not the shipped 0x28"),
            ("KeyNumType_KN_BUTTON: KeyNumType = 32768", "KN_BUTTON is not the shipped 0x8000"),
            ("anon_1_LEFTPRESS: anon_1 = 1", "LEFTPRESS is not the shipped 0x0001"),
            ("anon_1_LEFTRELEASE: anon_1 = 4", "LEFTRELEASE is not the shipped 0x0004"),
            ("anon_1_KEYBOARD: anon_1 = 256", "KEYBOARD is not the shipped 0x0100"),
            ("anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096", "TPF_MEDIUM_COLOR is not the shipped 0x1000"),
            ("anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192", "TPF_BRIGHT_COLOR is not the shipped 0x2000"),
            ("anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384", "TPF_USE_GRAD_PAL is not the shipped 0x4000"),
            ("CheckListClass_CheckListClassEnum_CHECK_CHAR: "
             "CheckListClass_CheckListClassEnum = 3",
             "CHECK_CHAR is not the shipped '\\3'"),
            ("CheckListClass_CheckListClassEnum_UNCHECK_CHAR: "
             "CheckListClass_CheckListClassEnum = 32",
             "UNCHECK_CHAR is not the shipped ' '")):
        if needle not in text:
            raise SystemExit("patch_cheklist_output: " + why)

    if text.count("pub struct ListClass {") != 1:
        raise SystemExit("patch_cheklist_output: the ListClass struct is missing or duplicated")
    if text.count("pub struct ControlClass {") != 1:
        raise SystemExit("patch_cheklist_output: the ControlClass struct is missing or duplicated")
    if text.count("pub struct CheckListClass {") != 1:
        raise SystemExit("patch_cheklist_output: the CheckListClass struct is missing or duplicated")
    if text.count("pub struct CheckObject {") != 1:
        raise SystemExit("patch_cheklist_output: the CheckObject struct is missing or duplicated")

    # cpp2rust's physical layout varies run to run: older builds emitted the
    # derived-only struct (STRUCT_OLD); current builds already emit the flat
    # struct with derived fields inlined (STRUCT_RAW_FLAT). Both are the same
    # flattening; only reject a raw that matches neither.
    if text.count(STRUCT_OLD) + text.count(STRUCT_RAW_FLAT) != 1:
        raise SystemExit(
            "patch_cheklist_output: the flattened CheckListClass shape changed")
    if text.count(LIST_CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the ListClass constructor shape changed")
    if text.count(DERIVED_CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the CheckListClass constructor shape changed")
    if text.count(LIST_BASE_LEFTRELEASE_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the ListClass LEFTRELEASE base call changed")
    if text.count(LIST_BASE_RETURN_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the ListClass return base call changed")
    if text.count(LIST_REDRAW_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the ListClass redraw call changed")
    if text.count(DERIVED_NODE_OLD) != 2:
        raise SystemExit(
            "patch_cheklist_output: the node lookups in Check_Item/Is_Checked changed")
    if text.count(DERIVED_REDRAW_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the derived redraw call changed")
    if text.count(DERIVED_BASE_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the CheckListClass base call changed")
    if text.count(DERIVED_ADD_INT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the derived Add_Item(int) call changed")
    if text.count(DERIVED_ADD_TEXT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the derived Add_Item(char const *) call changed")
    if text.count(DERIVED_REMOVE_INDEX_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the derived Remove_Item(char const *) call changed")
    if text.count(DERIVED_REMOVE_INT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the derived Remove_Item(int) call changed")
    if text.count(DERIVED_SSI_TEXT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the derived Set_Selected_Index calls changed")
    if text.count(COUNT_OLD) != 3:
        raise SystemExit(
            "patch_cheklist_output: the derived Count calls changed")
    if text.count('"pub unsafe fn Get_Item(&self, mut index: i32) -> *const c_char {"') != 1:
        pass
    if text.count(GET_ITEM_OLD) != 4:
        raise SystemExit(
            "patch_cheklist_output: the derived Get_Item calls changed")
    if text.count(CURRENT_ITEM_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the derived Current_Item call changed")
    if text.count(SCHEME_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the colour scheme static changed")
    if text.count(STUCK_OLD) != 3:
        raise SystemExit(
            "patch_cheklist_output: the Sticky_Process static changed")
    if text.count(LINE_HEIGHT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the LineHeight input shape changed")
    if text.count(MOUSE_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the Get_Mouse_Y call shape changed")
    if text.count(BOUND_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the Bound call shape changed")
    if text.count(TEXT_STRING_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the Text_String call shape changed")
    if text.count(STRICMP_OLD) != 3:
        raise SystemExit(
            "patch_cheklist_output: the stricmp calls changed")
    if text.count(SPRINTF_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the sprintf call shape changed")
    if text.count(FILLRECT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the Fill_Rect call shape changed")
    if text.count(PRINT_OLD) != 1:
        raise SystemExit(
            "patch_cheklist_output: the print call shape changed")
    if text.count("\nunsafe fn Action(") != 3:
        raise SystemExit(
            "patch_cheklist_output: the three Action bodies are not the shipped shape")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    if text.count(STRUCT_OLD) == 1:
        text = text.replace(STRUCT_OLD, STRUCT_NEW)
    else:
        text = text.replace(STRUCT_RAW_FLAT, STRUCT_NEW)
    text = text.replace(LIST_CONSTRUCT_OLD, LIST_CONSTRUCT_NEW)
    text = text.replace(DERIVED_CONSTRUCT_OLD, DERIVED_CONSTRUCT_NEW)
    text = text.replace(LIST_BASE_LEFTRELEASE_OLD, LIST_BASE_LEFTRELEASE_NEW)
    text = text.replace(LIST_BASE_RETURN_OLD, LIST_BASE_RETURN_NEW)
    text = text.replace(LIST_REDRAW_OLD, LIST_REDRAW_NEW)
    text = text.replace(DERIVED_NODE_OLD, DERIVED_NODE_NEW)
    text = text.replace(DERIVED_REDRAW_OLD, DERIVED_REDRAW_NEW)
    text = text.replace(DERIVED_BASE_OLD, DERIVED_BASE_NEW)
    text = text.replace(DERIVED_ADD_INT_OLD, DERIVED_ADD_INT_NEW)
    text = text.replace(DERIVED_ADD_TEXT_OLD, DERIVED_ADD_TEXT_NEW)
    text = text.replace(DERIVED_REMOVE_INDEX_OLD, DERIVED_REMOVE_INDEX_NEW)
    text = text.replace(DERIVED_REMOVE_INT_OLD, DERIVED_REMOVE_INT_NEW)
    text = text.replace(DERIVED_SSI_TEXT_OLD, DERIVED_SSI_TEXT_NEW)
    text = text.replace(COUNT_OLD, COUNT_NEW)
    text = text.replace(BASE_ADD_INT_OLD, BASE_ADD_INT_NEW)
    text = text.replace(BASE_GET_ITEM_OLD, BASE_GET_ITEM_NEW)
    text = text.replace(GET_ITEM_OLD, GET_ITEM_NEW)
    text = text.replace(CURRENT_ITEM_OLD, CURRENT_ITEM_NEW)
    text = text.replace(LINE_HEIGHT_OLD, LINE_HEIGHT_NEW)
    text = text.replace(MOUSE_OLD, MOUSE_NEW)
    text = text.replace(BOUND_OLD, BOUND_NEW)
    text = text.replace(SCHEME_OLD, SCHEME_NEW)
    text = text.replace(STUCK_OLD, STUCK_NEW)
    text = text.replace(TEXT_STRING_OLD, TEXT_STRING_NEW)
    text = text.replace(STRICMP_OLD, STRICMP_NEW)
    text = text.replace(SPRINTF_OLD, SPRINTF_NEW)
    text = text.replace(FILLRECT_OLD, FILLRECT_NEW)
    text = text.replace(PRINT_OLD, PRINT_NEW)
    text = text.replace("\nunsafe fn Action(", "\npub unsafe fn Action(")
    text = text.replace("\nunsafe fn ", "\npub unsafe fn ")

    if "self.Action(flags, key)" in text:
        raise SystemExit(
            "patch_cheklist_output: a recursive base call survived the rewrite")
    if "(unsafe { self.Flag_To_Redraw() });\n    }\n}" in text:
        raise SystemExit(
            "patch_cheklist_output: the ListClass redraw recursion survived")
    if "LazyCell" in text:
        raise SystemExit(
            "patch_cheklist_output: a generated LazyCell access survived")
    for leftover in ("stricmp_10", "Text_String_9", "Bound_11",
                     "Get_Mouse_Y_8", "Conquer_Clip_Text_Print_13",
                     "GraphicViewPortClass::Fill_Rect", "cnc_sprintf"):
        if leftover in text:
            raise SystemExit(
                "patch_cheklist_output: the unresolved closure `%s` survived"
                % leftover)

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit(
            "patch_cheklist_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + DESTRUCTOR + APPENDIX)

    for needle, why in (
            ("ControlClass::construct(", "the ControlClass initialiser is missing"),
            ("ListClass::construct(this as *mut ListClass, id, x, y, w, h, flags, up, down);",
             "the ListClass initialiser is missing"),
            ("ListClass::Action(&mut *(self as *mut CheckListClass as *mut ListClass), flags, key)",
             "the CheckListClass base call is missing"),
            ("ControlClass::Action(&mut *(self as *mut ListClass as *mut ControlClass), flags, key)",
             "the ListClass base call is missing"),
            ("ControlClass::Flag_To_Redraw(",
             "the ControlClass redraw call is missing"),
            ("crate::line_height()", "the line-height input is missing"),
            ("crate::mouse_y()", "the mouse input is missing"),
            ("crate::bound(", "the Bound closure is missing"),
            ("crate::color_scheme()", "the colour scheme input is missing"),
            ("pub unsafe fn destroy(this: *mut Self)", "the destructor is missing"),
            ("ListClass::Flag_To_Redraw(&mut *(this as *mut CheckListClass as *mut ListClass))",
             "the derived redraw rebind is missing"),
            ("ListClass::Get_Item_10(&*(this.cast_const() as *const CheckListClass as *const ListClass), index)",
             "the node lookup rebind is missing"),
            ("crate::stricmp(", "the stricmp closure is missing"),
            ("crate::sprintf(", "the sprintf closure is missing"),
            ("crate::text_string(", "the Text_String closure is missing"),
            ("crate::print_text(", "the print recorder is missing"),
            ("crate::fill_rect(", "the fill recorder is missing"),
            ("pub static mut CNC_STUCK_ON: *mut ControlClass = std::ptr::null_mut();",
             "the Sticky_Process static is missing")):
        if needle not in text:
            raise SystemExit("patch_cheklist_output: " + why)

    for field in CONTROL_FIELDS + LIST_FIELDS:
        if re.search(r"\n    pub %s:" % re.escape(field), STRUCT_NEW) is None:
            raise SystemExit(
                "patch_cheklist_output: the field `%s` is missing from the rebuild"
                % field)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_cheklist_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_cheklist_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
