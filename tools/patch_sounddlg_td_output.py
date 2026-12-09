#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``SoundControlsClass``
translation needs.

``TIBERIANDAWN/SOUNDDLG.CPP`` is 205 own live lines: ``SoundControlsClass::Init``,
``SoundControlsClass::Process`` and ``MusicListClass::Draw_Entry``, with
``MusicListClass : ListClass`` declared in the unit itself. The class itself is
plain; the work is the eleven-gadget list the dialog builds, the theme list it
fills, the redraw/input loop and the list-entry renderer.

cpp2rust emits the derived structs with only their own fields and drops the
base-constructor calls, so this post-pass performs the shipped flatten at the
Rust level and restores what the translator cannot see:

1. **The flattened prefixes, in shipped base-then-owned order.**
   ``ControlClass`` gets ``GadgetClass``; ``ToggleClass`` gets ``ControlClass``;
   ``TextButtonClass``/``ShapeButtonClass`` get ``ToggleClass``; ``GaugeClass``
   gets ``ControlClass``; ``SliderClass`` gets ``GaugeClass``; ``ListClass``
   gets ``ControlClass``; ``MusicListClass`` gets ``ListClass``.
2. **The base initialisers**, with the shipped flags and sticky bits.
3. **The qualified base calls.** Every ``Add_Tail``, ``Turn_On/Off``,
   ``Get_Value``, the ListClass item calls on the ``MusicListClass`` local and
   the Slider/Gauge base calls cast the derived pointer to the base pointer.
4. **The closure.** ``SeenBuff``, ``AllSurfaces``, ``Options``, ``Theme``,
   ``GameToPlay``, ``LogicPage`` and the font globals are crate statics; the
   window layer, the printers, the theme/option shims, the shape lookup and the
   scripted input source are routed onto the crate's recorders. Every shipped
   argument expression stays verbatim.
5. **The shipped 100-byte item buffer.** The extraction pins
   ``new char [100]`` (the shipped ``sizeof(100)`` is the 4-byte ``int`` size
   and under-allocates the ``sprintf`` result); the Rust allocation is the same
   100-byte C-heap block and the ``delete []`` is the matching ``free``.
6. **The function-local static tabs.** The shipped ``static int _tabs[]`` is
   initialised from the run-time ``factor`` on first use; the translation
   cannot express a run-time static initialiser, so the callback is replaced by
   ``crate::set_tabs(factor)``, which fills the crate's pinned array.

Usage: patch_sounddlg_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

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

SHAPEBUTTON_FIELDS = TOGGLE_FIELDS + (
    "    pub ReflectButtonState: u32,\n"
    "    pub ShapeData: *const c_void,\n"
)

GAUGE_FIELDS = CONTROL_FIELDS + (
    "    pub IsColorized: u32,\n"
    "    pub HasThumb: u32,\n"
    "    pub IsHorizontal: u32,\n"
    "    pub MaxValue: i32,\n"
    "    pub CurValue: i32,\n"
    "    pub ClickDiff: i32,\n"
)

SLIDER_FIELDS = GAUGE_FIELDS + (
    "    pub Thumb: i32,\n"
    "    pub ThumbSize: i32,\n"
    "    pub ThumbStart: i32,\n"
    "    pub BelongToList: u32,\n"
)

LIST_FIELDS = CONTROL_FIELDS + (
    "    pub TextFlags: u16,\n"
    "    pub Tabs: *const i32,\n"
    "    pub List: DynamicVectorClass,\n"
    "    pub LineHeight: i32,\n"
    "    pub LineCount: i32,\n"
    "    pub IsScrollActive: u32,\n"
    "    pub SelectedIndex: i32,\n"
    "    pub CurrentTopIndex: i32,\n"
)

MUSICLIST_FIELDS = LIST_FIELDS

SOUNDCONTROLS_FIELDS = (
    "    pub Option_Width: i32,\n"
    "    pub Option_Height: i32,\n"
    "    pub Option_X: i32,\n"
    "    pub Option_Y: i32,\n"
    "    pub Listbox_X: i32,\n"
    "    pub Listbox_Y: i32,\n"
    "    pub Listbox_W: i32,\n"
    "    pub Listbox_H: i32,\n"
    "    pub Button_Width: i32,\n"
    "    pub Button_X: i32,\n"
    "    pub Button_Y: i32,\n"
    "    pub Stop_X: i32,\n"
    "    pub Stop_Y: i32,\n"
    "    pub Play_X: i32,\n"
    "    pub Play_Y: i32,\n"
    "    pub OnOff_Width: i32,\n"
    "    pub Shuffle_X: i32,\n"
    "    pub Shuffle_Y: i32,\n"
    "    pub Repeat_X: i32,\n"
    "    pub Repeat_Y: i32,\n"
    "    pub MSlider_X: i32,\n"
    "    pub MSlider_Y: i32,\n"
    "    pub MSlider_W: i32,\n"
    "    pub MSlider_Height: i32,\n"
    "    pub FXSlider_X: i32,\n"
    "    pub FXSlider_Y: i32,\n"
    "    pub FXSlider_W: i32,\n"
    "    pub FXSlider_Height: i32,\n"
)

RECORDER_ROUTES = (
    (r"CNC_Record_FillRect_\d+", "crate::rec_fill_rect"),
    (r"CNC_Record_AddTail_\d+", "crate::rec_add_tail"),
    (r"CNC_Record_DrawAll_\d+", "crate::rec_draw_all"),
    (r"CNC_Record_DrawVisit_\d+", "crate::rec_draw_visit"),
    (r"CNC_Record_Input_\d+", "crate::rec_input"),
    (r"CNC_Record_Options_\d+", "crate::rec_options"),
    (r"CNC_Record_Theme_\d+", "crate::rec_theme"),
    (r"CNC_Record_SetTabs_\d+", "crate::rec_set_tabs"),
    (r"CNC_Record_SetSelected_\d+", "crate::rec_set_selected"),
    (r"CNC_Record_Item_\d+", "crate::rec_item"),
    (r"CNC_Record_Freed_\d+", "crate::rec_freed"),
    (r"CNC_Next_Input_\d+", "crate::next_input"),
    (r"Set_Logic_Page_\d+", "crate::set_logic_page"),
    (r"Call_Back_\d+", "crate::rec_call_back"),
    (r"Main_Loop_\d+", "crate::main_loop"),
    (r"Hide_Mouse_\d+", "crate::rec_hide_mouse"),
    (r"Dialog_Box_\d+", "crate::rec_dialog_box"),
    (r"Draw_Caption_\d+", "crate::rec_caption"),
    (r"Fancy_Text_Print_\d+", "crate::rec_fancy"),
    (r"Show_Mouse_\d+", "crate::rec_show_mouse"),
    (r"Conquer_Clip_Text_Print_\d+", "crate::rec_clip"),
    (r"String_Pixel_Width_\d+", "crate::string_pixel_width"),
    (r"Text_String_\d+", "crate::text_string"),
    (r"Get_Build_Frame_Width_\d+", "crate::build_frame_width"),
    (r"Get_Build_Frame_Height_\d+", "crate::build_frame_height"),
    (r"MixFileClass::Retrieve", "crate::mixfile_retrieve"),
)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"anon_1_THEME_NONE: anon_1 = -1;",
        r"anon_1_THEME_FIRST: anon_1 = 0;",
        r"anon_1_THEME_COUNT: anon_1 = 37;",
        r"BUTTON_STOP:\s*\n?\s*[^=]*= 605;",
        r"BUTTON_PLAY:\s*\n?\s*[^=]*= 606;",
        r"BUTTON_SHUFFLE:\s*\n?\s*[^=]*= 607;",
        r"BUTTON_REPEAT:\s*\n?\s*[^=]*= 608;",
        r"BUTTON_OPTIONS:\s*\n?\s*[^=]*= 609;",
        r"SLIDER_MUSIC:\s*\n?\s*[^=]*= 610;",
        r"SLIDER_SOUND:\s*\n?\s*[^=]*= 611;",
        r"BUTTON_LISTBOX:\s*\n?\s*[^=]*= 612;",
        r"292", r"146", r"55", r"72", r"90",
        r"__v == 4123",
        r"__v == 32",
        r"\| \(32768\)",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_sounddlg_td_output: the shipped value %r is missing"
                % pattern)

    if text.count("GadgetClass::Add_Tail(") != 9:
        raise SystemExit(
            "patch_sounddlg_td_output: expected nine Add_Tail calls, found %d"
            % text.count("GadgetClass::Add_Tail("))
    if text.count("GadgetClass::Draw_All(") != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly one Draw_All call")
    if text.count("GadgetClass::Input(") != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly one Input call")
    if text.count("ListClass::Set_Tabs(") != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly one Set_Tabs call")
    if text.count("ListClass::Set_Selected_Index(") != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: expected exactly one Set_Selected_Index call")
    for text_id in (60, 182, 185, 186, 187, 188, 189, 190):
        if not re.search(r"\b%d\b" % text_id, text):
            raise SystemExit(
                "patch_sounddlg_td_output: text id %d is missing" % text_id)


def flatten_structs(text: str) -> str:
    text = replace_struct(text, "ControlClass", CONTROL_FIELDS)
    text = replace_struct(text, "ToggleClass", TOGGLE_FIELDS)
    text = replace_struct(text, "TextButtonClass", TEXTBUTTON_FIELDS)
    text = replace_struct(text, "ShapeButtonClass", SHAPEBUTTON_FIELDS)
    text = replace_struct(text, "GaugeClass", GAUGE_FIELDS)
    text = replace_struct(text, "SliderClass", SLIDER_FIELDS)
    text = replace_struct(text, "ListClass", LIST_FIELDS)
    text = replace_struct(text, "MusicListClass", MUSICLIST_FIELDS)
    text = replace_struct(text, "SoundControlsClass", SOUNDCONTROLS_FIELDS)
    return text


def restore_base_constructors(text: str) -> str:
    text = replace_once(
        text,
        "        (&raw mut (*this).ID).write(id);",
        "        GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,\n"
        "            x, y, w, h, flags, sticky);\n"
        "        (&raw mut (*this).ID).write(id);",
        "the ControlClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 5_u32, 1_i32);\n"
        "        (&raw mut (*this).IsPressed).write((false as u32));",
        "the ToggleClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));",
        "the TextButtonClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).ReflectButtonState).write((false as u32));",
        "        ToggleClass::construct(this as *mut ShapeButtonClass as *mut ToggleClass,\n"
        "            id, x, y, 0, 0);\n"
        "        (&raw mut (*this).ReflectButtonState).write((false as u32));",
        "the ShapeButtonClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).IsColorized).write(0_u32);",
        "        ControlClass::construct(this as *mut GaugeClass as *mut ControlClass,\n"
        "            id, x, y, w, h, 7_u32, 1_i32);\n"
        "        (&raw mut (*this).IsColorized).write(0_u32);",
        "the GaugeClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).Thumb).write(0_i32);",
        "        GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,\n"
        "            id, x, y, w, h);\n"
        "        (&raw mut (*this).Thumb).write(0_i32);",
        "the SliderClass field initialisers")

    text = replace_once(
        text,
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "        ControlClass::construct(this as *mut ListClass as *mut ControlClass,\n"
        "            id as u32, x, y, w, h, 261_u32, 0_i32);\n"
        "        (*this).List.ActiveCount = 0;\n"
        "        (&raw mut (*this).TextFlags).write(0_u16);",
        "the ListClass field initialisers")

    text = replace_once(
        text,
        "        mut h: i32,\n    ) {\n    }\n",
        "        mut h: i32,\n    ) {\n"
        "        ListClass::construct(this as *mut MusicListClass as *mut ListClass,\n"
        "            id, x, y, w, h, 22_u16, std::ptr::null(), std::ptr::null());\n"
        "    }\n",
        "the MusicListClass empty constructor")
    return text


def flatten_calls(text: str) -> str:
    # The ListClass methods receive the MusicListClass pointer as its base.
    text = re.sub(
        r"(?<![A-Za-z])ListClass::(\w+)\(\s*&raw (mut|const) listbox",
        lambda m: "ListClass::%s((&raw %s listbox).cast::<ListClass>()"
        % (m.group(1), m.group(2)),
        text)

    # Toggle state changes on the two text buttons.
    text = re.sub(
        r"ToggleClass::(Turn_On|Turn_Off)\(&raw mut (shufflebtn|repeatbtn)\)",
        lambda m: "ToggleClass::%s((&raw mut %s).cast::<ToggleClass>())"
        % (m.group(1), m.group(2)),
        text)

    # Gauge accessors on the two sliders.
    text = re.sub(
        r"GaugeClass::Get_Value\(&raw const (music|sound)\)",
        lambda m: "GaugeClass::Get_Value((&raw const %s).cast::<GaugeClass>())"
        % m.group(1),
        text)

    # The Slider overrides call the Gauge implementation with a base pointer.
    text = text.replace(
        "GaugeClass::Set_Maximum(this, value)",
        "GaugeClass::Set_Maximum(this.cast::<GaugeClass>(), value)")
    text = text.replace(
        "GaugeClass::Set_Value(this, value)",
        "GaugeClass::Set_Value(this.cast::<GaugeClass>(), value)")

    # Every Add_Tail attaches a derived gadget to the options button.
    for name in ("listbox", "stopbtn", "playbtn", "shufflebtn", "repeatbtn",
                 "music", "sound", "ctrl"):
        old = "GadgetClass::Add_Tail(&raw mut %s, &mut (*optionsbtn))" % name
        new = ("GadgetClass::Add_Tail((&raw mut %s).cast::<GadgetClass>(),"
               " &mut (*optionsbtn))" % name)
        if text.count(old) != 1:
            raise SystemExit(
                "patch_sounddlg_td_output: the %s Add_Tail occurs %d times"
                % (name, text.count(old)))
        text = text.replace(old, new)
    if text.count("GadgetClass::Add_Tail(&raw mut area, &mut (*optionsbtn))") != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: the area Add_Tail is missing")

    text = replace_once(
        text,
        "let mut optionsbtn: *mut GadgetClass = (&mut returnto as *mut TextButtonClass);",
        "let mut optionsbtn: *mut GadgetClass = "
        "(&mut returnto as *mut TextButtonClass as *mut GadgetClass);",
        "the flattened options button pointer")
    text = text.replace("(fullname).into(),", "CrtArg::Str(fullname),")
    if "(fullname).into()," in text:
        raise SystemExit(
            "patch_sounddlg_td_output: the fullname format argument is missing")
    return text


def patch_tabs(text: str) -> str:
    start = text.find("/// `Send + Sync` wrapper for a lowered C++ static's value.")
    end = text.find("pub unsafe fn __cpp2rust_init_globals()", start)
    if start < 0 or end < 0:
        raise SystemExit(
            "patch_sounddlg_td_output: the static tabs block is missing")
    text = text[:start] + text[end:]

    text, count = re.subn(
        r"\(\(\*_tabs_\d+_get_mut\(\)\)\.as_mut_ptr\(\)\)\s*\.cast_const\(\)",
        "crate::set_tabs(factor)", text)
    if count != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: the static tabs use occurs %d times"
            % count)
    return text


def patch_buffer(text: str) -> str:
    text, count = re.subn(
        r"\(\(\{ let mut __v: ::std::vec::Vec<c_char> = "
        r"::std::vec::from_elem\(\(0 as c_char\), "
        r"\(0\.\.100_usize\)\.count\(\)\); let __p = __v\.as_mut_ptr\(\); "
        r"::std::mem::forget\(__v\); __p \}\)\s*as \*mut c_void\)",
        "cnc_malloc(100)", text, count=1, flags=re.S)
    if count != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: the 100-byte item allocation is missing")

    text, count = re.subn(
        r"\{\n\s*let mut __p = \(ptr as \*mut c_void\);\n\s*if !__p\.is_null\(\) \{\n"
        r"\s*::std::mem::drop\(Box::from_raw\(::std::slice::from_raw_parts_mut\(\n"
        r"\s*__p,\n\s*cnc_malloc_usable_size\(__p as \*mut c_void\)\n"
        r"\s*/ ::std::mem::size_of::<\(\)>\(\),\n\s*\)\)\)\n\s*\}\n\s*\};",
        "{\n                let __p = (ptr as *mut c_void);\n"
        "                if !__p.is_null() {\n                    cnc_free(__p);\n"
        "                }\n            };",
        text, count=1)
    if count != 1:
        raise SystemExit(
            "patch_sounddlg_td_output: the delete[] block is missing")
    return text


def route_closure(text: str) -> str:
    for pattern, replacement in RECORDER_ROUTES:
        text = re.sub(pattern, replacement, text)

    # The display page and the surface monitor.
    text = re.sub(
        r"&raw mut \(\*\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut LogicPage_\d+\)\)\)",
        "crate::logic_page()", text)
    text = re.sub(
        r"&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut SeenBuff_\d+\)\)",
        "crate::seen_buff()", text)
    text = re.sub(
        r"&mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut SeenBuff_\d+\)\)",
        "&mut (*crate::seen_buff())", text)
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut AllSurfaces_\d+\)\)",
        "crate::ALL_SURFACES", text)
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut GameToPlay_\d+\)\)",
        "crate::GAME_TO_PLAY", text)

    # The two closure objects.
    text = re.sub(
        r"&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Options_\d+\)\)",
        "&raw mut crate::OPTIONS", text)
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Options_\d+\)\)",
        "crate::OPTIONS", text)
    text = re.sub(
        r"&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Theme_\d+\)\)",
        "&raw mut crate::THEME", text)
    text = re.sub(
        r"&raw const \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Theme_\d+\)\)",
        "&raw const crate::THEME", text)
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Theme_\d+\)\)",
        "crate::THEME", text)

    # The same expressions can be line-broken around the force_mut call.
    text = re.sub(
        r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Options_\d+,\s*\)\)",
        "&raw mut crate::OPTIONS", text, flags=re.S)
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Options_\d+,\s*\)\)",
        "crate::OPTIONS", text, flags=re.S)
    text = re.sub(
        r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Theme_\d+,\s*\)\)",
        "&raw mut crate::THEME", text, flags=re.S)
    text = re.sub(
        r"&raw const \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Theme_\d+,\s*\)\)",
        "&raw const crate::THEME", text, flags=re.S)

    # The fixed font metrics.
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut FontHeight_\d+\)\)",
        "(crate::FONT_HEIGHT)", text)
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut FontYSpacing_\d+\)\)",
        "(crate::FONT_Y_SPACING)", text)

    for leftover in ("Options_", "Theme_", "SeenBuff_", "AllSurfaces_",
                     "GameToPlay_", "LogicPage_", "FontHeight_",
                     "FontYSpacing_", "CNC_Record_", "CNC_Next_Input_",
                     "Set_Logic_Page_", "Call_Back_", "Main_Loop_",
                     "Hide_Mouse_", "Dialog_Box_", "Draw_Caption_",
                     "Fancy_Text_Print_", "Show_Mouse_",
                     "Conquer_Clip_Text_Print_", "String_Pixel_Width_",
                     "Text_String_", "Get_Build_Frame_Width_",
                     "Get_Build_Frame_Height_", "MixFileClass::Retrieve",
                     "_tabs_"):
        if leftover in text:
            raise SystemExit(
                "patch_sounddlg_td_output: the closure name %r was not routed"
                % leftover)
    return text


def publish(text: str) -> str:
    text = replace_once(
        text,
        "unsafe fn Draw_Entry(&mut self,",
        "pub unsafe fn Draw_Entry(&mut self,",
        "the MusicListClass renderer")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_sounddlg_td_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = flatten_structs(text)
    text = restore_base_constructors(text)
    text = flatten_calls(text)
    text = patch_tabs(text)
    text = patch_buffer(text)
    text = route_closure(text)
    text = publish(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_sounddlg_td_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
