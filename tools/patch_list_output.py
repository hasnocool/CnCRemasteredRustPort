#!/usr/bin/env python3
"""Post-cpp2rust fixes for cnc_list (see tools/regen_list.sh).

Asserts the shipped shape, then:
  * adds the flattened base fields cpp2rust dropped from every derived
    struct (Link Next/Prev, Gadget X/Y/Width/Height/Flags/IsToRepaint/
    IsSticky/IsDisabled, Control ID/Peer), in C++ layout order;
  * inserts the base-class constructor calls cpp2rust dropped (Link ->
    Gadget -> Control -> Toggle/Gauge -> Shape/Slider -> List), and a
    hand-written LinkClass::construct;
  * restores the copy constructor and destructor the normaliser dropped
    (ListClass copy at LIST.CPP:112-129; destructor calls
    Remove_Scroll_Bar at LIST.CPP:156-159), with the hand-written copy
    constructors for each flattened base;
  * publishes ListClass's own fields and methods for the lib.rs ABI.
"""
import re
import sys
from pathlib import Path

LINK_FIELDS = "    pub Next: *mut LinkClass,\n    pub Prev: *mut LinkClass,\n"
GADGET_FIELDS = (
    "    pub X: i32,\n    pub Y: i32,\n    pub Width: i32,\n    pub Height: i32,\n"
    "    pub Flags: u32,\n    pub IsToRepaint: u32,\n    pub IsSticky: u32,\n"
    "    pub IsDisabled: u32,\n"
)
CONTROL_FIELDS = "    pub ID: u32,\n    pub Peer: *mut GadgetClass,\n"
TOGGLE_FIELDS = (
    "    pub IsPressed: u32,\n    pub IsOn: u32,\n    pub IsToggleType: u32,\n"
)
GAUGE_FIELDS = (
    "    pub HasThumb: u32,\n    pub IsHorizontal: u32,\n    pub IsColorized: u32,\n"
    "    pub ClickDiff: i32,\n    pub MaxValue: i32,\n    pub CurValue: i32,\n"
)
BASE_TO_CONTROL = LINK_FIELDS + GADGET_FIELDS + CONTROL_FIELDS
BASE_TO_TOGGLE = BASE_TO_CONTROL + TOGGLE_FIELDS
BASE_TO_GAUGE = BASE_TO_CONTROL + GAUGE_FIELDS

LINK_CONSTRUCT = """
pub unsafe fn construct(this: *mut Self) {
    (*this).Next = std::ptr::null_mut();
    (*this).Prev = std::ptr::null_mut();
}
pub unsafe fn construct_copy(this: *mut Self, link: *const Self) {
    (*this).Next = std::ptr::null_mut();
    (*this).Prev = std::ptr::null_mut();
    (unsafe { LinkClass::Add(this, link as *mut LinkClass) });
}
"""

GADGET_CONSTRUCT_COPY = """
pub unsafe fn construct_copy(this: *mut Self, gadget: *const Self) {
    (*this).Next = std::ptr::null_mut();
    (*this).Prev = std::ptr::null_mut();
    (*this).X = (*gadget).X;
    (*this).Y = (*gadget).Y;
    (*this).Width = (*gadget).Width;
    (*this).Height = (*gadget).Height;
    (*this).IsToRepaint = (*gadget).IsToRepaint;
    (*this).IsSticky = (*gadget).IsSticky;
    (*this).IsDisabled = (*gadget).IsDisabled;
    (*this).Flags = (*gadget).Flags;
}
"""

CONTROL_CONSTRUCT_COPY = """
pub unsafe fn construct_copy(this: *mut Self, control: *const Self) {
    (unsafe { GadgetClass::construct_copy(this as *mut GadgetClass, control as *const GadgetClass) });
    (*this).ID = (*control).ID;
    (*this).Peer = (*control).Peer;
}
"""

TOGGLE_CONSTRUCT_COPY = """
pub unsafe fn construct_copy(this: *mut Self, toggle: *const Self) {
    (unsafe { ControlClass::construct_copy(this as *mut ControlClass, toggle as *const ControlClass) });
    (*this).IsPressed = (*toggle).IsPressed;
    (*this).IsOn = (*toggle).IsOn;
    (*this).IsToggleType = (*toggle).IsToggleType;
}
"""

SHAPE_CONSTRUCT_COPY = """
pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
    (unsafe { ToggleClass::construct_copy(this as *mut ToggleClass, other as *const ToggleClass) });
    (*this).ShapeData = (*other).ShapeData;
    (*this).ReflectButtonState = (*other).ReflectButtonState;
}
"""

GAUGE_CONSTRUCT_COPY = """
pub unsafe fn construct_copy(this: *mut Self, gauge: *const Self) {
    (unsafe { ControlClass::construct_copy(this as *mut ControlClass, gauge as *const ControlClass) });
    (*this).HasThumb = (*gauge).HasThumb;
    (*this).IsHorizontal = (*gauge).IsHorizontal;
    (*this).IsColorized = (*gauge).IsColorized;
    (*this).ClickDiff = (*gauge).ClickDiff;
    (*this).MaxValue = (*gauge).MaxValue;
    (*this).CurValue = (*gauge).CurValue;
}
"""

SLIDER_CONSTRUCT_COPY = """
pub unsafe fn construct_copy(this: *mut Self, slider: *const Self) {
    (unsafe { GaugeClass::construct_copy(this as *mut GaugeClass, slider as *const GaugeClass) });
    (*this).BelongToList = (*slider).BelongToList;
    (*this).Thumb = (*slider).Thumb;
    (*this).ThumbSize = (*slider).ThumbSize;
    (*this).ThumbStart = (*slider).ThumbStart;
}
"""

LIST_COPY = """
pub unsafe fn construct_copy(this: *mut Self, list: *const Self) {
    (unsafe { ControlClass::construct_copy(this as *mut ControlClass, list as *const ControlClass) });
    (*this).TextFlags = (*list).TextFlags;
    (*this).Tabs = (*list).Tabs;
    (*this).List = (*list).List;
    (*this).LineHeight = (*list).LineHeight;
    (*this).LineCount = (*list).LineCount;
    (*this).IsScrollActive = (*list).IsScrollActive;
    (unsafe { ShapeButtonClass::construct_copy(&raw mut (*this).UpGadget, &raw const (*list).UpGadget) });
    (unsafe { ShapeButtonClass::construct_copy(&raw mut (*this).DownGadget, &raw const (*list).DownGadget) });
    (unsafe { SliderClass::construct_copy(&raw mut (*this).ScrollGadget, &raw const (*list).ScrollGadget) });
    (*this).SelectedIndex = (*list).SelectedIndex;
    (*this).CurrentTopIndex = (*list).CurrentTopIndex;
    (unsafe { ControlClass::Make_Peer(&raw mut (*this).UpGadget as *mut ControlClass, this as *mut GadgetClass) });
    (unsafe { ControlClass::Make_Peer(&raw mut (*this).DownGadget as *mut ControlClass, this as *mut GadgetClass) });
    (unsafe { ControlClass::Make_Peer(&raw mut (*this).ScrollGadget as *mut ControlClass, this as *mut GadgetClass) });
}
pub unsafe fn destruct(this: *mut Self) {
    (unsafe { (*this).Remove_Scroll_Bar() });
}
"""


def sub_once(text, old, new, what):
    if old not in text:
        raise SystemExit("patch_list: missing anchor for %s" % what)
    return text.replace(old, new, 1)


def main() -> int:
    text = Path(sys.argv[1]).read_text()

    for needle in ("pub struct ListClass", "fn Add_Item_4", "fn Draw_Me(&mut self",
                   "fn Set_Selected_Index_20", "BOXSTYLE_BOX"):
        if needle not in text:
            raise SystemExit("patch_list: shipped shape gone: %s" % needle)

    # Flattened base fields, C++ layout order.
    text = sub_once(text,
        "pub struct GadgetClass {\n    pub X: i32,",
        "pub struct GadgetClass {\n" + LINK_FIELDS + "    pub X: i32,",
        "GadgetClass fields")
    text = sub_once(text,
        "pub struct ControlClass {\n    pub ID: u32,",
        "pub struct ControlClass {\n" + LINK_FIELDS + GADGET_FIELDS + "    pub ID: u32,",
        "ControlClass fields")
    text = sub_once(text,
        "pub struct ToggleClass {\n    pub IsPressed: u32,",
        "pub struct ToggleClass {\n" + BASE_TO_CONTROL + "    pub IsPressed: u32,",
        "ToggleClass fields")
    text = sub_once(text,
        "pub struct ShapeButtonClass {\n    pub ShapeData: *const c_void,",
        "pub struct ShapeButtonClass {\n" + BASE_TO_TOGGLE + "    pub ShapeData: *const c_void,",
        "ShapeButtonClass fields")
    text = sub_once(text,
        "pub struct GaugeClass {\n    pub HasThumb: u32,",
        "pub struct GaugeClass {\n" + BASE_TO_CONTROL + "    pub HasThumb: u32,",
        "GaugeClass fields")
    text = sub_once(text,
        "pub struct SliderClass {\n    pub BelongToList: u32,",
        "pub struct SliderClass {\n" + BASE_TO_GAUGE + "    pub BelongToList: u32,",
        "SliderClass fields")
    text = sub_once(text,
        "pub struct ListClass {\n    pub ID: u32,\n    pub Peer: *mut GadgetClass,\n\n    TextFlags: u16,",
        "pub struct ListClass {\n" + BASE_TO_CONTROL + "    pub TextFlags: u16,",
        "ListClass fields")
    for field in ("Tabs", "List:", "LineHeight", "LineCount", "IsScrollActive",
                  "UpGadget", "DownGadget", "ScrollGadget", "SelectedIndex",
                  "CurrentTopIndex"):
        text = re.sub(r"^    (%s)" % re.escape(field), r"    pub \1", text, count=1, flags=re.M)

    # LinkClass hand-written constructors, first in its impl.
    text = sub_once(text, "impl LinkClass {\npub unsafe fn Get_Next",
                    "impl LinkClass {\n" + LINK_CONSTRUCT + "pub unsafe fn Get_Next",
                    "LinkClass construct")

    # Base constructor calls cpp2rust dropped.
    text = sub_once(text,
        "        (&raw mut (*this).X).write(x);",
        "        (unsafe { LinkClass::construct(this as *mut LinkClass) });\n        (&raw mut (*this).X).write(x);",
        "GadgetClass base construct")
    text = sub_once(text,
        "        (&raw mut (*this).ID).write(id);",
        "        (unsafe { GadgetClass::construct(this as *mut GadgetClass, x, y, w, h, flags, sticky) });\n        (&raw mut (*this).ID).write(id);",
        "ControlClass base construct")
    text = sub_once(text,
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        (unsafe { ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, ((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32, (true as i32)) });\n        (&raw mut (*this).IsPressed).write((false as u32));",
        "ToggleClass base construct")
    text = sub_once(text,
        "        (&raw mut (*this).ShapeData).write(std::ptr::null());",
        "        (unsafe { ToggleClass::construct(this as *mut ToggleClass, id, x, y, 0, 0) });\n        (&raw mut (*this).ShapeData).write(std::ptr::null());",
        "ShapeButtonClass base construct")
    text = sub_once(text,
        "        (&raw mut (*this).HasThumb).write(0_u32);",
        "        (unsafe { ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, (((anon_1_LEFTHELD as i32) | (anon_1_LEFTPRESS as i32)) | (anon_1_LEFTRELEASE as i32)) as u32, (true as i32)) });\n        (&raw mut (*this).HasThumb).write(0_u32);",
        "GaugeClass base construct")
    text = sub_once(text,
        "        (&raw mut (*this).BelongToList).write(0_u32);",
        "        (unsafe { GaugeClass::construct(this as *mut GaugeClass, id, x, y, w, h) });\n        (&raw mut (*this).BelongToList).write(0_u32);",
        "SliderClass base construct")
    text = sub_once(text,
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "        (unsafe { ControlClass::construct(this as *mut ControlClass, id as u32, x, y, w, h, (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) | (anon_1_KEYBOARD as i32)) as u32, (false as i32)) });\n        (&raw mut (*this).TextFlags).write(0_u16);",
        "ListClass base construct")

    # Hand-written copy constructors for the flattened bases.
    text = sub_once(text, "pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {",
                    GADGET_CONSTRUCT_COPY + "pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {",
                    "GadgetClass copy ctor")
    text = sub_once(text, "pub unsafe fn Make_Peer(this: *mut Self, gadget: *mut GadgetClass) {",
                    CONTROL_CONSTRUCT_COPY + "pub unsafe fn Make_Peer(this: *mut Self, gadget: *mut GadgetClass) {",
                    "ControlClass copy ctor")
    text = sub_once(text, "pub unsafe fn Set_Shape(this: *mut Self, mut data: *const c_void) {",
                    SHAPE_CONSTRUCT_COPY + "pub unsafe fn Set_Shape(this: *mut Self, mut data: *const c_void) {",
                    "ShapeButtonClass copy ctor")
    text = sub_once(text, "pub unsafe fn Get_Value(this: *const Self) -> i32 {",
                    GAUGE_CONSTRUCT_COPY + "pub unsafe fn Get_Value(this: *const Self) -> i32 {",
                    "GaugeClass copy ctor")
    text = sub_once(text, "pub unsafe fn Thumb_Pixels(this: *mut Self) -> i32 {",
                    SLIDER_CONSTRUCT_COPY + "pub unsafe fn Thumb_Pixels(this: *mut Self) -> i32 {",
                    "SliderClass copy ctor")

    # ToggleClass copy ctor: insert before its impl's closing is hard to
    # anchor; append a second impl block after ToggleClass construct.
    text = sub_once(text,
        "        (&raw mut (*this).IsToggleType).write((false as u32));\n    }\n}",
        "        (&raw mut (*this).IsToggleType).write((false as u32));\n    }\n"
        + TOGGLE_CONSTRUCT_COPY + "}",
        "ToggleClass copy ctor")

    # ListClass copy ctor + destructor, before Count.
    text = sub_once(text, "unsafe fn Count(&self) -> i32 {",
                    LIST_COPY + "pub unsafe fn Count(&self) -> i32 {",
                    "ListClass copy ctor/destructor")

    # Rebind implicit upcasts cpp2rust emitted with the derived pointer type.
    for base in ("ControlClass", "GadgetClass", "LinkClass"):
        text = re.sub(r"(%s::\w+\()\(self as \*mut ListClass\)" % base,
                      r"\1(self as *mut %s)" % base, text)
    text = text.replace("LinkClass::Get_Next((this).cast_const())", "LinkClass::Get_Next(this as *const LinkClass)")
    text = text.replace("LinkClass::Get_Prev((this).cast_const())", "LinkClass::Get_Prev(this as *const LinkClass)")
    text = text.replace("LinkClass::Remove(this)", "LinkClass::Remove(this as *mut LinkClass)")
    text = text.replace("GadgetClass::Action(this,", "GadgetClass::Action(this as *mut GadgetClass,")
    text = text.replace("GadgetClass::Draw_Me(this,", "GadgetClass::Draw_Me(this as *mut GadgetClass,")
    text = text.replace("GadgetClass::Flag_To_Redraw(this)", "GadgetClass::Flag_To_Redraw(this as *mut GadgetClass)")
    text = text.replace("(&mut self.UpGadget as *mut ShapeButtonClass)", "(&mut self.UpGadget as *mut ControlClass)")
    text = text.replace("(&mut self.DownGadget as *mut ShapeButtonClass)", "(&mut self.DownGadget as *mut ControlClass)")
    text = text.replace("(&mut self.ScrollGadget as *mut SliderClass)", "(&mut self.ScrollGadget as *mut ControlClass)")
    text = text.replace("let _gadget: *mut GadgetClass = &mut (*(self as *mut ListClass));",
                        "let _gadget: *mut GadgetClass = ((self as *mut Self) as *mut GadgetClass);")
    text = text.replace("ControlClass::Make_Peer(&raw mut self.UpGadget,", "ControlClass::Make_Peer(&raw mut self.UpGadget as *mut ControlClass,")
    text = text.replace("ControlClass::Make_Peer(&raw mut self.DownGadget,", "ControlClass::Make_Peer(&raw mut self.DownGadget as *mut ControlClass,")
    text = text.replace("ControlClass::Make_Peer(&raw mut self.ScrollGadget,", "ControlClass::Make_Peer(&raw mut self.ScrollGadget as *mut ControlClass,")
    text = text.replace("GaugeClass::Get_Value(&raw const self.ScrollGadget)", "GaugeClass::Get_Value(&raw const self.ScrollGadget as *const GaugeClass)")

    text = text.replace("(self as *mut ControlClass)", "((self as *mut Self) as *mut ControlClass)")
    text = text.replace("(self as *mut GadgetClass)", "((self as *mut Self) as *mut GadgetClass)")
    text = text.replace("(self as *mut LinkClass)", "((self as *mut Self) as *mut LinkClass)")
    text = text.replace("(&mut self.UpGadget as *mut ControlClass)", "(&raw mut self.UpGadget as *mut ControlClass)")
    text = text.replace("(&mut self.DownGadget as *mut ControlClass)", "(&raw mut self.DownGadget as *mut ControlClass)")
    text = text.replace("(&mut self.ScrollGadget as *mut ControlClass)", "(&raw mut self.ScrollGadget as *mut ControlClass)")
    text = text.replace("let _list: *mut LinkClass = &mut (*(self as *mut ListClass));",
                        "let _list: *mut LinkClass = (self as *mut Self) as *mut LinkClass;")
    text = text.replace("LinkClass::Add(&raw mut self.UpGadget,", "LinkClass::Add(&raw mut self.UpGadget as *mut LinkClass,")
    text = text.replace("LinkClass::Add(&raw mut self.DownGadget,", "LinkClass::Add(&raw mut self.DownGadget as *mut LinkClass,")
    text = text.replace("LinkClass::Add(&raw mut self.ScrollGadget,", "LinkClass::Add(&raw mut self.ScrollGadget as *mut LinkClass,")
    text = text.replace("LinkClass::Add_Head(&raw mut self.UpGadget,", "LinkClass::Add_Head(&raw mut self.UpGadget as *mut LinkClass,")
    text = text.replace("LinkClass::Add_Head(&raw mut self.DownGadget,", "LinkClass::Add_Head(&raw mut self.DownGadget as *mut LinkClass,")
    text = text.replace("LinkClass::Add_Head(&raw mut self.ScrollGadget,", "LinkClass::Add_Head(&raw mut self.ScrollGadget as *mut LinkClass,")
    text = text.replace("LinkClass::Add_Tail(&raw mut self.UpGadget,", "LinkClass::Add_Tail(&raw mut self.UpGadget as *mut LinkClass,")
    text = text.replace("LinkClass::Add_Tail(&raw mut self.DownGadget,", "LinkClass::Add_Tail(&raw mut self.DownGadget as *mut LinkClass,")
    text = text.replace("LinkClass::Add_Tail(&raw mut self.ScrollGadget,", "LinkClass::Add_Tail(&raw mut self.ScrollGadget as *mut LinkClass,")
    text = text.replace("GadgetClass::Remove(&raw mut self.ScrollGadget)", "GadgetClass::Remove(&raw mut self.ScrollGadget as *mut GadgetClass)")
    text = text.replace("GadgetClass::Remove(&raw mut self.DownGadget)", "GadgetClass::Remove(&raw mut self.DownGadget as *mut GadgetClass)")
    text = text.replace("GadgetClass::Remove(&raw mut self.UpGadget)", "GadgetClass::Remove(&raw mut self.UpGadget as *mut GadgetClass)")
    text = text.replace("GaugeClass::Set_Maximum(this,", "GaugeClass::Set_Maximum(this as *mut GaugeClass,")
    text = text.replace("GaugeClass::Set_Value(this,", "GaugeClass::Set_Value(this as *mut GaugeClass,")
    text = text.replace("LinkClass::Head_Of_List_6((self as *mut ListClass))", "LinkClass::Head_Of_List_6((self as *mut Self) as *mut LinkClass)")
    text = text.replace("GadgetClass::Flag_To_Redraw(&raw mut self.UpGadget)", "GadgetClass::Flag_To_Redraw(&raw mut self.UpGadget as *mut GadgetClass)")
    text = text.replace("GadgetClass::Flag_To_Redraw(&raw mut self.DownGadget)", "GadgetClass::Flag_To_Redraw(&raw mut self.DownGadget as *mut GadgetClass)")
    text = text.replace("GadgetClass::Flag_To_Redraw(&raw mut self.ScrollGadget)", "GadgetClass::Flag_To_Redraw(&raw mut self.ScrollGadget as *mut GadgetClass)")

    # Publish ListClass's remaining methods.
    text = re.sub(r"^unsafe fn (\w+)\(&", r"pub unsafe fn \1(&", text, flags=re.M)
    text = re.sub(r"^unsafe fn (\w+)\(&mut self", r"pub unsafe fn \1(&mut self", text, flags=re.M)

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
