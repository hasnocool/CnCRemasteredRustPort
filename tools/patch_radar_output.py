#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``RADAR.CPP``
translation needs.

What cpp2rust leaves for this post-pass:

1. **Flattened bases.** ``GraphicBufferClass`` is emitted empty (the
   viewport region is restored), ``RadarClass`` already carries the
   flattened ``DisplayClass`` fields except the colliding
   ``IsToRedraw`` (restored as ``DispIsToRedraw`` at its shipped
   offset), and ``MapClass``/``RadarClass_RTacticalClass``/
   ``TerrainClass``/``TechnoClass``/``InfantryClass`` are emitted with
   only their own fields (the shipped base regions are restored ahead
   of them, matching the C++ layout). Buffer/radar/map references are
   cast to the base/viewport pointer types at the base call sites.
2. **The inherent ``Map`` calls** the translator dropped the
   qualification from (`Click_Cell_Calc`, `Set_Tactical_Position`)
   are re-qualified.
3. Small translator artefacts: the ``register_static_destructor``
   calls, the shared-ref moves in the statics-touch list, and the
   ``CrtArg`` string conversions `cnc_sprintf` needs.

Usage: patch_radar_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_radar_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def assert_shape(text: str) -> None:
    required = (
        (r"pub struct RadarClass \{", "the RadarClass struct is missing"),
        (r"pub struct MapClass \{", "the MapClass struct is missing"),
        (r"pub struct GraphicBufferClass \{\}", "the empty buffer struct is missing"),
        (r"struct RadarClass_RTacticalClass \{\}", "the empty RTacticalClass struct is missing"),
        (r"pub struct DisplayClass \{", "the DisplayClass struct is missing"),
        (r"pub unsafe fn Zoom_Mode", "Zoom_Mode is missing"),
        (r"impl RadarClass_RTacticalClass \{",
         "the RTacticalClass impl is missing"),
        (r"unsafe fn Action\(&mut self, flags: u32, key: \*mut i32\) -> i32 \{",
         "the RTactical Action body is missing"),
        (r"register_static_destructor", "the static destructor calls are missing"),
        (r"CNC_Radar_EventCode_EV_FancyText", "the fancy-text event is missing"),
    )
    for pattern, why in required:
        if not re.search(pattern, text):
            raise SystemExit("patch_radar_output: %s" % why)


def struct_body(text: str, name: str) -> str:
    match = re.search(r"pub struct %s \{\n([\s\S]*?)\n\}" % name, text)
    if not match:
        raise SystemExit("patch_radar_output: struct %s not found" % name)
    return match.group(1)


def flatten_buffer(text: str) -> str:
    return replace_once(
        text, "pub struct GraphicBufferClass {}",
        """pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Pixels: *mut u8,
    pub CNC_ID: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub BackWidth: i32,
}""",
        "the empty GraphicBufferClass struct")


def flatten_radar_display(text: str) -> str:
    # Restore the DisplayClass IsToRedraw at its shipped offset in the
    # flattened RadarClass region, under a non-colliding name.
    text = replace_once(
        text,
        "    pub TacPixelY: i32,\n    pub IsToUpdate: u32,\n    pub Cells: *mut CellClass,\n\n    pub RadX: i32,",
        "    pub TacPixelY: i32,\n    pub DispIsToRedraw: u32,\n    pub IsToUpdate: u32,\n    pub Cells: *mut CellClass,\n\n    pub RadX: i32,",
        "the DisplayClass IsToRedraw slot")
    # The one qualified base access in the unit (RTactical::Action).
    text = replace_once(
        text,
        "(*Map_20_get_mut()).set_IsToRedraw(\n                                (true as u32));",
        "(*Map_20_get_mut()).DispIsToRedraw =\n                                (true as u32);",
        "the DisplayClass::IsToRedraw access")
    return text


def flatten_map(text: str) -> str:
    radar_body = struct_body(text, "RadarClass")
    pattern = re.compile(r"pub struct MapClass \{\n[\s\S]*?\n\}")
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_radar_output: the MapClass struct occurs %d times" % len(matches))
    new_struct = ("pub struct MapClass {\n" + radar_body +
                  "\n    pub IsSidebarActive: bool,\n    pub Repair: GadgetClass,\n    pub Upgrade: GadgetClass,\n    pub Zoom: GadgetClass,\n}")
    text = pattern.sub(new_struct, text, count=1)
    # The packed RadarClass flag word (copied into MapClass above via
    # radar_body) needs the same accessors on MapClass: MapClass methods
    # and Map_20_get_mut() receivers call get_/set_ on the flattened copy.
    acc = re.search(r"impl RadarClass \{[\s\S]*?pub fn get_IsToRedraw[\s\S]*?\n\}", text)
    if not acc:
        raise SystemExit(
            "patch_radar_output: the RadarClass bitfield accessors are missing")
    map_acc = acc.group(0).replace("impl RadarClass {", "impl MapClass {", 1)
    text = replace_once(
        text,
        "\n    pub Zoom: GadgetClass,\n}\n",
        "\n    pub Zoom: GadgetClass,\n}\n" + map_acc + "\n",
        "the MapClass bitfield accessors")
    # The flattened PixelStack array has no Default impl.
    text = replace_once(
        text,
        "#[derive(Copy, Clone, Default)]\npub struct MapClass {",
        "#[derive(Copy, Clone)]\npub struct MapClass {",
        "the MapClass Default derive")
    return text


def flatten_rtactical(text: str) -> str:
    return replace_once(
        text, "struct RadarClass_RTacticalClass {}",
        """pub struct RadarClass_RTacticalClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub CNC_ID: i32,
}""",
        "the empty RTacticalClass struct")


OBJECT_FIELDS = """    pub Next: *mut ObjectClass,
    pub Coord: u32,
    pub RTTIKind: i32,
    pub SelectedByPlayer: bool,
    pub ActionResult: ActionType,
    pub CNC_ID: i32,
"""


def flatten_objects(text: str) -> str:
    text = replace_once(
        text,
        "pub struct TerrainClass {\n    pub SortY: i32,",
        "pub struct TerrainClass {\n" + OBJECT_FIELDS + "    pub SortY: i32,",
        "the TerrainClass flatten")
    text = replace_once(
        text,
        "pub struct TechnoClass {\n    pub VisibleOnRadar: bool,",
        "pub struct TechnoClass {\n" + OBJECT_FIELDS + "    pub VisibleOnRadar: bool,",
        "the TechnoClass flatten")
    text = replace_once(
        text,
        "pub struct InfantryClass {\n    pub Type: InfantryType,",
        "pub struct InfantryClass {\n" + OBJECT_FIELDS +
        "    pub VisibleOnRadar: bool,\n    pub Type: InfantryType,",
        "the InfantryClass flatten")
    return text


def fix_static_destructors(text: str) -> str:
    pattern = re.compile(r"\s*register_static_destructor\(\|\| \{\n[^}]*\}\);")
    text, count = pattern.subn("", text)
    if count < 1:
        raise SystemExit("patch_radar_output: no static destructor calls found")
    return text


def fix_statics_touch(text: str) -> str:
    for name in ("HidPage_1", "_IconStage_30", "_TileStage_31"):
        text = replace_once(text, "*%s_get();" % name, "%s_get();" % name,
                            "the %s statics-touch move" % name)
    return text


def cast_display_calls(text: str) -> str:
    text = re.sub(
        r"(DisplayClass::\w+\()\s*\(self as \*mut RadarClass\)",
        r"\1(self as *mut RadarClass as *mut DisplayClass)", text)
    text = re.sub(
        r"(DisplayClass::\w+\()\s*\(self as \*const RadarClass\)",
        r"\1(self as *const RadarClass as *const DisplayClass)", text)
    text = re.sub(
        r"(DisplayClass::\w+\()\s*this,",
        r"\1(this as *mut DisplayClass),", text)
    text = re.sub(
        r"(DisplayClass::\w+\()\s*&raw mut \(\*this\)",
        r"\1(&raw mut (*this) as *mut RadarClass as *mut DisplayClass)", text)
    text = re.sub(
        r"(DisplayClass::\w+\()\s*&raw mut \(\*\(self as \*mut RadarClass\)\)",
        r"\1(&raw mut (*(self as *mut RadarClass)) as *mut RadarClass as *mut DisplayClass)",
        text)
    text = re.sub(
        r"(DisplayClass::\w+\()\s*&raw mut \(\*Map_20_get_mut\(\)\)",
        r"\1(&raw mut (*Map_20_get_mut()) as *mut MapClass as *mut DisplayClass)",
        text)
    text = re.sub(
        r"(DisplayClass::\w+\()\s*&raw const \(\*Map_20_get_mut\(\)\)",
        r"\1(&raw const (*Map_20_get_mut()) as *mut MapClass as *const DisplayClass)",
        text)
    text = re.sub(
        r"(RadarClass::\w+\()\s*&raw mut \(\*Map_20_get_mut\(\)\)",
        r"\1(&raw mut (*Map_20_get_mut()) as *mut MapClass as *mut RadarClass)",
        text)
    text = re.sub(
        r"(RadarClass::\w+\()\s*&raw const \(\*Map_20_get_mut\(\)\)",
        r"\1(&raw const (*Map_20_get_mut()) as *mut MapClass as *const RadarClass)",
        text)
    text = re.sub(
        r"(GadgetClass::Action\()\s*\(self as \*mut RadarClass_RTacticalClass\)",
        r"\1(self as *mut RadarClass_RTacticalClass as *mut GadgetClass)", text)
    return text


def fix_map_inherent_calls(text: str) -> str:
    text, count = re.subn(
        r"\(\*Map_20_get_mut\(\)\)\s*\.Click_Cell_Calc\(([^)]*)\)",
        r"RadarClass::Click_Cell_Calc(&*(&raw mut (*Map_20_get_mut()) as *mut MapClass as *mut RadarClass), \1)",
        text)
    if count != 2:
        raise SystemExit(
            "patch_radar_output: expected two Map Click_Cell_Calc calls, found %d" % count)
    text = replace_once(
        text,
        "(*Map_20_get_mut())\n                                    .Set_Tactical_Position((unsafe { Cell_Coord_27(cell) }))",
        "RadarClass::Set_Tactical_Position(&mut *(&raw mut (*Map_20_get_mut()) as *mut MapClass as *mut RadarClass), (unsafe { Cell_Coord_27(cell) }))",
        "the Map Set_Tactical_Position call")
    return text


def cast_viewport_calls(text: str) -> str:
    for expr in ("&raw mut (*_IconStage_30_get_mut())",
                 "&raw mut (*_TileStage_31_get_mut())"):
        cast = "(%s as *mut GraphicBufferClass as *mut GraphicViewPortClass)" % expr
        text = text.replace(expr, cast)
    text, count = re.subn(
        r"(GraphicViewPortClass::Blit_\d+\()\s*&raw mut \(\*HidPage_1_get_mut\(\)\)",
        r"\1(&raw mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass)",
        text)
    if count < 1:
        raise SystemExit("patch_radar_output: no HidPage Blit receiver found")
    text = text.replace(
        "&mut temp_surface",
        "(&mut temp_surface as *mut GraphicBufferClass as *mut GraphicViewPortClass)")
    text, count = re.subn(
        r"let _dest: \*mut GraphicViewPortClass =\s*&mut \(\*HidPage_1_get_mut\(\)\);",
        "let _dest: *mut GraphicViewPortClass =\n                                (&mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass);",
        text)
    if count != 1:
        raise SystemExit(
            "patch_radar_output: expected one HidPage dest let, found %d" % count)
    # The temporary surface in Set_Radar_Position: Init and the
    # two-stage blit take viewport references.
    text, count = re.subn(
        r"(GraphicViewPortClass::Init\()\s*&raw mut temp_surface",
        r"\1(&raw mut temp_surface as *mut GraphicBufferClass as *mut GraphicViewPortClass)",
        text)
    if count != 1:
        raise SystemExit(
            "patch_radar_output: expected one temp_surface Init, found %d" % count)
    text, count = re.subn(
        r"(GraphicViewPortClass::Blit_\d+\()\s*&raw mut temp_surface,",
        r"\1(&raw mut temp_surface as *mut GraphicBufferClass as *mut GraphicViewPortClass),",
        text)
    if count < 1:
        raise SystemExit("patch_radar_output: no temp_surface Blit receiver found")
    text, count = re.subn(
        r"(&raw mut temp_surface as \*mut GraphicBufferClass as \*mut GraphicViewPortClass)\),\s*&mut \(\*HidPage_1_get_mut\(\)\)",
        r"\1), (&mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass)",
        text)
    if count < 1:
        raise SystemExit("patch_radar_output: no temp_surface Blit dest found")
    # CNC_Ensure takes the viewport pointer.
    text = text.replace("CNC_Ensure_49(base)",
                        "CNC_Ensure_49((base as *mut GraphicViewPortClass))")
    text = text.replace("CNC_Ensure_49((dest))",
                        "CNC_Ensure_49((dest as *mut GraphicViewPortClass))")
    # The three HidPage-to-LogicPage casts retarget to the viewport.
    text, count = re.subn(
        r"(\(&raw mut \(\*HidPage_1_get_mut\(\)\)\s*as \*mut GraphicBufferClass)(?!\s+as \*mut GraphicViewPortClass)",
        r"\1 as *mut GraphicViewPortClass",
        text)
    if count != 3:
        raise SystemExit(
            "patch_radar_output: expected three HidPage LogicPage casts, found %d" % count)
    text = replace_once(
        text,
        "(*LogicPage_2_get_mut()) = (page);",
        "(*LogicPage_2_get_mut()) = (page as *mut GraphicViewPortClass);",
        "the Set_Logic_Page assignment")
    text, count = re.subn(
        r"(GraphicViewPortClass::Get_Pixel\()\s*&raw mut \(\*HidPage_1_get_mut\(\)\)",
        r"\1(&raw mut (*HidPage_1_get_mut()) as *mut GraphicBufferClass as *mut GraphicViewPortClass)",
        text)
    if count != 1:
        raise SystemExit(
            "patch_radar_output: expected one Logic_Pixel receiver, found %d" % count)
    return text


def fix_crtargs(text: str) -> str:
    text = replace_once(
        text,
        "Box::new([((*ptr).IniName.as_mut_ptr()).into()])",
        "Box::new([CrtArg::Str(((*ptr).IniName.as_mut_ptr()) as *const c_char)])",
        "the IniName sprintf argument")
    pattern = re.compile(
        r"Box::new\(\[\(if \(\*ptr\)\.IsHuman \{\s*"
        r"\(\(\*ptr\)\.IniName\.as_mut_ptr\(\)\)\.cast_const\(\)\s*"
        r"\} else \{\s*"
        r"\(unsafe \{ Text_String_\d+\(294\) \}\)\s*"
        r"\}\)\s*\.into\(\)\]\)")
    text, count = pattern.subn(
        "Box::new([CrtArg::Str(if (*ptr).IsHuman { "
        "((*ptr).IniName.as_mut_ptr()) as *const c_char } else { "
        "(unsafe { Text_String_47(294) }) })])",
        text)
    if count != 1:
        raise SystemExit(
            "patch_radar_output: expected one ternary sprintf argument, found %d" % count)
    return text

def fix_kills_sprintf(text: str) -> str:
    # `Draw_Names`' kills count is the one bare-width conversion in
    # the unit: shipped `sprintf(txt, "%2d", kills)` space-pads to
    # width 2 (`" 6"`), but the shared `cnc_sprintf` shim drops the
    # padding for a bare width and writes `"6"`. The recorder hashes
    # the text, so the kills events diverged (`" 6"` vs `"6"`).
    # Spell the conversion directly (appendix helper) instead of
    # routing it through the shim.
    return replace_once(
        text,
        """                (unsafe {
                    cnc_sprintf(
                        txt.as_mut_ptr(),
                        c"%2d".as_ptr(),
                        Box::new([(kills).into()]),
                    )
                });""",
        """                (unsafe {
                    cnc_radar_sprintf_2d(txt.as_mut_ptr(), kills);
                });""",
        "the Draw_Names kills sprintf")


APPENDIX = """
// ---------------------------------------------------------------------------
// What the translation cannot spell: the buffer destructor record, the
// player wiring the shipped static constructors would do, and stable
// names for the crate wrapper.
// ---------------------------------------------------------------------------

impl Drop for GraphicBufferClass {
    fn drop(&mut self) {
        unsafe {
            CNC_Rec_58(
                (CNC_Radar_EventCode_EV_DeleteBuffer as i32),
                self.CNC_ID,
                self.Width,
                self.Height,
                0,
                0,
            );
        }
    }
}

/// Wire the statics the shipped constructors would: the player object
/// and its type back-pointer (the record reset also does this; the
/// crate calls it first so a fresh process is never half-wired).
pub unsafe fn cnc_radar_init_player() {
    let mut i: i32 = 0;
    while i < 20 {
        (*CNC_Houses_74_get_mut().as_mut_ptr().add(i as usize)).Class =
            &raw mut (*CNC_HouseTypes_75_get_mut().as_mut_ptr().add(i as usize));
        (*CNC_HouseTypes_75_get_mut().as_mut_ptr().add(i as usize)).House = i;
        i += 1;
    }
    *PlayerPtr_7_get_mut() = &raw mut (*CNC_Houses_74_get_mut().as_mut_ptr());
    *LogicPage_2_get_mut() = &raw mut (*HidPage_1_get_mut()) as *mut GraphicViewPortClass;
    *Keyboard_6_get_mut() = &raw mut (*CNC_KeyboardObject_63_get_mut());
    // The shipped constructor state (the crate reset re-establishes
    // it, mirroring the harness's placement-new of the C++ global).
    (*Map_20_get_mut()).set_IsZoomed(1);
    (*Map_20_get_mut()).set_IsToRedraw(0);
    (*Map_20_get_mut()).set_RadarCursorRedraw(0);
    (*Map_20_get_mut()).set_DoesRadarExist(0);
    (*Map_20_get_mut()).set_IsRadarActive(0);
    (*Map_20_get_mut()).set_IsRadarActivating(0);
    (*Map_20_get_mut()).set_IsRadarDeactivating(0);
    (*Map_20_get_mut()).IsRadarJammedByPlayerMask = 0;
    (*Map_20_get_mut()).set_IsPulseActive(0);
    (*Map_20_get_mut()).RadarPulseFrame = 0;
    (*Map_20_get_mut()).SpecialRadarFrame = 0;
    (*Map_20_get_mut()).RadarAnimFrame = 0;
    (*Map_20_get_mut()).RadarX = 0;
    (*Map_20_get_mut()).RadarY = 0;
    (*Map_20_get_mut()).RadarCellWidth = 0;
    (*Map_20_get_mut()).RadarCellHeight = 0;
    (*Map_20_get_mut()).RadarCell = 0;
    (*Map_20_get_mut()).BaseX = 0;
    (*Map_20_get_mut()).BaseY = 0;
    (*Map_20_get_mut()).RadarWidth = 0;
    (*Map_20_get_mut()).RadarHeight = 0;
    (*Map_20_get_mut()).set_IsPlayerNames(0);
    (*Map_20_get_mut()).set_IsHouseSpy(0);
    (*Map_20_get_mut()).ZoomFactor = 0;
    (*Map_20_get_mut()).SpyingOn = 0;
    (*Map_20_get_mut()).PixelPtr = 0;
    (*Map_20_get_mut()).Cells = std::ptr::null_mut();
    (*Map_20_get_mut()).Repair.CNC_ID = 1;
    (*Map_20_get_mut()).Upgrade.CNC_ID = 2;
    (*Map_20_get_mut()).Zoom.CNC_ID = 3;
}

/// The global radar object as a `RadarClass` pointer (the flattened
/// prefix makes the cast sound).
/// Wire only (no field resets): the record-reset path calls this so
/// mid-setup resets do not wipe the radar view.
pub unsafe fn cnc_radar_wire_statics() {
    let mut i: i32 = 0;
    while i < 20 {
        (*CNC_Houses_74_get_mut().as_mut_ptr().add(i as usize)).Class =
            &raw mut (*CNC_HouseTypes_75_get_mut().as_mut_ptr().add(i as usize));
        (*CNC_HouseTypes_75_get_mut().as_mut_ptr().add(i as usize)).House = i;
        i += 1;
    }
    *PlayerPtr_7_get_mut() = &raw mut (*CNC_Houses_74_get_mut().as_mut_ptr());
    *LogicPage_2_get_mut() = &raw mut (*HidPage_1_get_mut()) as *mut GraphicViewPortClass;
    *Keyboard_6_get_mut() = &raw mut (*CNC_KeyboardObject_63_get_mut());
    (*Map_20_get_mut()).Repair.CNC_ID = 1;
    (*Map_20_get_mut()).Upgrade.CNC_ID = 2;
    (*Map_20_get_mut()).Zoom.CNC_ID = 3;
}

/// `sprintf(txt, "%2d", kills)` from `Draw_Names` (`RADAR.CPP:2544`),
/// spelled directly: the shared `cnc_sprintf` shim drops the space
/// padding of a bare width, writing `"6"` where the shipped C
/// `sprintf` writes `" 6"`. The width-2 space pad is live output
/// (right-aligned kills column), so format it here with C semantics.
pub unsafe fn cnc_radar_sprintf_2d(dst: *mut c_char, value: i32) {
    let text = format!("{:2}", value);
    let bytes = text.as_bytes();
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr().cast(), dst, bytes.len());
        *dst.add(bytes.len()) = 0;
    }
}

pub unsafe fn cnc_radar_map_ptr() -> *mut RadarClass {
    &raw mut (*Map_20_get_mut()) as *mut MapClass as *mut RadarClass
}

/// The radar view the harness geometry cases drive.
pub unsafe fn cnc_radar_set_radar_view(
    x: u32, y: u32, cell_w: u32, cell_h: u32, cell: u32,
    zoom: i32, base_x: u32, base_y: u32, width: u32, height: u32,
    zoomed: bool,
) {
    let map = &raw mut (*Map_20_get_mut());
    (*map).RadarX = x;
    (*map).RadarY = y;
    (*map).RadarCellWidth = cell_w;
    (*map).RadarCellHeight = cell_h;
    (*map).RadarCell = cell;
    (*map).ZoomFactor = zoom;
    (*map).BaseX = base_x;
    (*map).BaseY = base_y;
    (*map).RadarWidth = width;
    (*map).RadarHeight = height;
    (*map).set_IsZoomed(if zoomed { 1 } else { 0 });
}

pub unsafe fn cnc_radar_radar_x() -> u32 { (*Map_20_get_mut()).RadarX }
pub unsafe fn cnc_radar_radar_y() -> u32 { (*Map_20_get_mut()).RadarY }
pub unsafe fn cnc_radar_radar_cell() -> u32 { (*Map_20_get_mut()).RadarCell }
pub unsafe fn cnc_radar_base_x() -> u32 { (*Map_20_get_mut()).BaseX }
pub unsafe fn cnc_radar_base_y() -> u32 { (*Map_20_get_mut()).BaseY }
pub unsafe fn cnc_radar_zoom_factor() -> i32 { (*Map_20_get_mut()).ZoomFactor }
pub unsafe fn cnc_radar_is_zoomed() -> i32 { (*Map_20_get_mut()).get_IsZoomed() as i32 }
pub unsafe fn cnc_radar_is_player_names() -> i32 {
    (*Map_20_get_mut()).get_IsPlayerNames() as i32
}
pub unsafe fn cnc_radar_is_house_spy() -> i32 {
    (*Map_20_get_mut()).get_IsHouseSpy() as i32
}
pub unsafe fn cnc_radar_spying_on() -> i32 { (*Map_20_get_mut()).SpyingOn }
pub unsafe fn cnc_radar_pixel_ptr() -> u32 { (*Map_20_get_mut()).PixelPtr }
pub unsafe fn cnc_radar_special_frame() -> i32 {
    (*Map_20_get_mut()).SpecialRadarFrame
}
pub unsafe fn cnc_radar_anim_frame() -> i32 {
    (*Map_20_get_mut()).RadarAnimFrame
}
pub unsafe fn cnc_radar_pulse_frame() -> i32 {
    (*Map_20_get_mut()).RadarPulseFrame
}
pub unsafe fn cnc_radar_jammed_mask() -> u32 {
    (*Map_20_get_mut()).IsRadarJammedByPlayerMask
}
pub unsafe fn cnc_radar_display_is_to_redraw() -> u32 {
    (*Map_20_get_mut()).DispIsToRedraw
}
pub unsafe fn cnc_radar_set_anim_frame(frame: i32) {
    (*Map_20_get_mut()).RadarAnimFrame = frame;
}
pub unsafe fn cnc_radar_set_special_frame(frame: i32) {
    (*Map_20_get_mut()).SpecialRadarFrame = frame;
}

/// The tactical button the RTactical action runs on.
pub unsafe fn cnc_radar_button_ptr() -> *mut RadarClass_RTacticalClass {
    &raw mut (*RadarButton_19_get_mut())
}
"""


PUBLISH = (
    ("unsafe fn One_Time(&mut self)", "the One_Time body"),
    ("unsafe fn Init_Clear(&mut self)", "the Init_Clear body"),
    ("unsafe fn Draw_It(&mut self, mut forced: bool)", "the Draw_It body"),
    ("unsafe fn Click_Cell_Calc(&self, mut x: i32, mut y: i32) -> i32 {",
     "the Click_Cell_Calc body"),
    ("unsafe fn Map_Cell(\n        &mut self,\n        mut cell: i32,\n        mut house: *mut HouseClass,",
     "the Map_Cell body"),
    ("unsafe fn Jam_Cell(&mut self, mut cell: i32, mut house: *mut HouseClass) -> bool {",
     "the Jam_Cell body"),
    ("unsafe fn UnJam_Cell(&mut self, mut cell: i32, mut house: *mut HouseClass) -> bool {",
     "the UnJam_Cell body"),
    ("unsafe fn AI(&mut self, input: *mut i32, mut x: i32, mut y: i32)",
     "the AI body"),
    ("unsafe fn Refresh_Cells(&mut self, mut cell: i32, list: *const i16)",
     "the Refresh_Cells body"),
    ("unsafe fn Set_Map_Dimensions(&mut self, mut x: i32, mut y: i32, w: i32, mut h: i32)",
     "the Set_Map_Dimensions body"),
    ("unsafe fn Set_Tactical_Position(&mut self, coord: u32)",
     "the Set_Tactical_Position body"),
    ("unsafe fn Flag_Cell(&mut self, mut cell: i32)", "the Flag_Cell body"),
    ("unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {",
     "the RTactical Action body"),
)


def publish_members(text: str) -> str:
    for old, what in PUBLISH:
        text = replace_once(text, old, "pub " + old, what)
    return text

def box_zero_static(text: str, name: str, ty: str, must_contain: str, why: str) -> str:
    # Re-home one huge all-zero static behind a Box so its initializer
    # is written in place on the heap. Returning the value by value
    # through OnceLock::get_or_init made every layer of that call in
    # unoptimised builds reserve a full-size stack slot (the tile
    # icons are 589824 bytes), which overflowed the default 2 MiB
    # test-thread stack. The shape is asserted so a translator change
    # that stops the initializer being all-zero fails here loudly.
    # (Angle brackets via chr(60)/chr(62): keeps markup-like literals
    # out of this patch script's own text.)
    lt, gt = chr(60), chr(62)
    pat = re.compile(
        "unsafe fn __static_init_" + name + r"\(\) -> " + name
        + "_SyncCell" + lt + re.escape(ty) + gt + r" \{([\s\S]*?)\n\}")
    m = pat.search(text)
    if not m:
        raise SystemExit("patch_radar_output: __static_init_%s shape missing" % name)
    if must_contain not in m.group(1):
        raise SystemExit(
            "patch_radar_output: __static_init_%s is not the asserted "
            "all-zero initializer (%r not in body)" % (name, must_contain))
    new_init = (
        f"unsafe fn __static_init_{name}() -> {name}_SyncCell{lt}Box{lt}{ty}{gt}{gt} {{\n"
        f"    // {why}\n"
        f"    let mut boxed: Box{lt}std::mem::MaybeUninit{lt}{ty}{gt}{gt} = Box::new_uninit();\n"
        f"    unsafe {{ std::ptr::write_bytes(boxed.as_mut_ptr().cast::{lt}{ty}{gt}(), 0, 1); }}\n"
        f"    {name}_SyncCell(unsafe {{ Box::from_raw(Box::into_raw(boxed) as *mut {ty}) }})\n"
        f"}}")
    text = text[:m.start()] + new_init + text[m.end():]
    old_decl = f"pub static {name}: std::sync::OnceLock{lt}{name}_SyncCell{lt}{ty}{gt}{gt}"
    if text.count(old_decl) != 1:
        raise SystemExit("patch_radar_output: %s static decl shape missing" % name)
    text = text.replace(
        old_decl,
        f"pub static {name}: std::sync::OnceLock{lt}{name}_SyncCell{lt}Box{lt}{ty}{gt}{gt}{gt}", 1)
    old_ty = f"{name}_SyncCell{lt}{ty}{gt}"
    if text.count(old_ty) != 2:
        raise SystemExit(
            "patch_radar_output: %s get_mut cast mentions %d, expected 2"
            % (name, text.count(old_ty)))
    text = text.replace(old_ty, f"{name}_SyncCell{lt}Box{lt}{ty}{gt}{gt}")
    print("patch_radar_output: boxed huge static %s" % name)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("Usage: patch_radar_output.py IN.rs OUT.rs")
        return 2
    inp = Path(sys.argv[1])
    out = Path(sys.argv[2])

    text = inp.read_text()
    assert_shape(text)
    text = flatten_buffer(text)
    text = flatten_radar_display(text)
    text = flatten_map(text)
    text = flatten_rtactical(text)
    text = flatten_objects(text)
    text = fix_static_destructors(text)
    text = fix_statics_touch(text)
    text = cast_display_calls(text)
    text = fix_map_inherent_calls(text)
    text = cast_viewport_calls(text)
    text = fix_crtargs(text)
    text = fix_kills_sprintf(text)
    text = publish_members(text)
    text = box_zero_static(
        text, "CNC_TileIcons_71", "[[u8; 147456]; 4]", "[0_u8; 147456]",
        "Boxed by patch_radar_output.py: the tile icons are 589824 bytes; returning them by value through OnceLock overflowed debug test-thread stacks, so zero-initialise in place on the heap.")
    text = text.rstrip("\n") + "\n" + APPENDIX

    # --- packed RADAR.H bitfield word guards --------------------------------
    # The normalize --bitfields pass (manifest from prepare_radar.py)
    # lowered RADAR.H's three RadarClass flag runs into Bits_* words with
    # get_/set_ accessors; flatten_map copies the word into MapClass and
    # duplicates the accessors. Assert both structs carry the words and
    # neither declares a flag unpacked (DispIsToRedraw is the separate
    # DisplayClass slot, untouched).
    for sname in ("RadarClass", "MapClass"):
        body = struct_body(text, sname)
        for word in ("Bits_IsToRedraw", "Bits_IsPulseActive", "Bits_IsZoomed"):
            if "pub %s: u32," % word not in body and "%s: u32," % word not in body:
                raise SystemExit(
                    "patch_radar_output: %s does not carry %s" % (sname, word))
        for flag in ("IsToRedraw", "RadarCursorRedraw", "DoesRadarExist",
                     "IsRadarActive", "IsRadarActivating", "IsRadarDeactivating",
                     "IsPulseActive", "IsZoomed", "IsPlayerNames", "IsHouseSpy"):
            if re.search(r"\n\s*(?:pub\s+)?%s\s*:" % flag, body):
                raise SystemExit(
                    "patch_radar_output: %s still declares %s unpacked"
                    % (sname, flag))
    for acc in ("get_IsZoomed", "set_IsZoomed", "get_IsRadarActive",
                "set_IsRadarActive", "get_IsPulseActive", "set_IsPulseActive"):
        if text.count("pub fn %s(" % acc) < 2:
            raise SystemExit(
                "patch_radar_output: accessor %s missing on a packed struct" % acc)
    if re.search(r"\(\*Map_20_get_mut\(\)\)\.(?:IsToRedraw|IsZoomed|IsRadarActive|IsPulseActive|IsPlayerNames|IsHouseSpy)\b(?!\s*\()", text):
        raise SystemExit(
            "patch_radar_output: an unpacked Map receiver access survived")

    out.write_text(text)
    print("patch_radar_output: assertions passed, wrote %s" % out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
