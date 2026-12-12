#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``EXPAND.CPP`` translation
needs.

``REDALERT/EXPAND.CPP`` is the expansion scenario picker: the Counterstrike
probe, the local ``EObjectClass``/``EListClass`` pair, and ``Expansion_Dialog``
-- the gadget construction and layout arithmetic, the ``SCxxEA.INI`` scan into
the list, the redraw pass, the input switch and the item teardown.

What cpp2rust gets wrong or leaves open, and this pass repairs:

1. **The flattened layout.** cpp2rust emits each derived class with only its
   own fields: ``ControlClass`` has just ``ID``, ``ToggleClass`` just the three
   flags, ``TextButtonClass`` just its four fields, ``ListClass`` ``ID`` plus
   the list fields, and ``EListClass`` the list fields with no prefix at all.
   Every struct is rebuilt with the full flattened prefix, base first.
2. **The base construction.** ``ToggleClass`` must chain ``ControlClass(id, x,
   y, w, h, LEFTPRESS|LEFTRELEASE, true)``, ``TextButtonClass`` must chain
   ``ToggleClass``, ``ListClass`` must chain ``ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)``, and ``EListClass`` must chain
   ``ListClass``.
3. **The virtual calls.** ``GadgetClass::Draw_All`` dispatches
   ``gadget->Draw_Me(forced)``; ``ListClass::Draw_Me`` gates on the base and
   dispatches ``Draw_Entry``. The generated code spells them as self-recursive
   inherent calls; they are rebound to the concrete forms, using the
   observability ``CNC_Kind`` label (4 = list).
4. **The derived call sites.** ``EListClass``'s own ``Add_Item``/``Count``/
   ``Get_Item``/``Current_Item`` forward to ``ListClass`` over the identical
   flattened layout.
5. **The closure seams.** The file/INI/window/display calls are routed onto the
   crate's recorders and scripted inputs, and ``cnc_strcat`` (which
   ``cnc_support`` does not carry) onto the crate's own copy.
6. **The extern globals.** ``SeenBuff``, ``LogicPage``, ``_ShapeBuffer``,
   ``CNC_ColorScheme``, ``AllSurfaces``, ``CCPalette``, ``Scen`` and ``Whom``
   are ``extern`` in the extraction; cpp2rust leaves them as lazy statics with
   no definition.

Every shipped value is asserted before any rewrite.

Usage: patch_expand_output.py IN.rs OUT.rs
"""
import re
import sys


GADGET_PREFIX = """    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
"""

GADGET_PREFIX_LIST = """    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut ListClass,
    pub Prev: *mut ListClass,
    pub CNC_Kind: u32,
"""

LIST_FIELDS = """    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,
"""


def replace_once(text: str, old: str, new: str, why: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_expand_output: %s occurs %d times, expected once"
            % (why, count))
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_expand_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = open(sys.argv[1], encoding="utf-8").read()

    # ---- shipped values, before any rewrite ------------------------------
    for needle, why in (
            ("pub const anon_0_TPF_6PT_GRAD: anon_0 = 6;", "TPF_6PT_GRAD is not 6"),
            ("pub const anon_0_TPF_NOSHADOW: anon_0 = 16;", "TPF_NOSHADOW is not 16"),
            ("pub const anon_0_TPF_CENTER: anon_0 = 256;", "TPF_CENTER is not 0x100"),
            ("pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;",
             "TPF_MEDIUM_COLOR is not 0x1000"),
            ("pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;",
             "TPF_BRIGHT_COLOR is not 0x2000"),
            ("pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;",
             "TPF_USE_GRAD_PAL is not 0x4000"),
            ("pub const anon_1_LEFTPRESS: anon_1 = 1;", "LEFTPRESS is not 1"),
            ("pub const anon_1_LEFTRELEASE: anon_1 = 4;", "LEFTRELEASE is not 4"),
            ("pub const anon_1_RIGHTPRESS: anon_1 = 16;", "RIGHTPRESS is not 0x10"),
            ("pub const anon_1_KEYBOARD: anon_1 = 256;", "KEYBOARD is not 0x100"),
            ("pub type ScenarioPlayerType = c_char;",
             "ScenarioPlayerType is not a char enum"),
            ("pub const ScenarioPlayerType_SCEN_PLAYER_SPAIN: ScenarioPlayerType = 0;",
             "SCEN_PLAYER_SPAIN is not 0"),
            ("pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;",
             "SCEN_DIR_EAST is not 0"),
            ("pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;",
             "SCEN_VAR_A is not 0"),
            ("pub const HousesType_HOUSE_GOOD: HousesType = 8;",
             "HOUSE_GOOD is not 8"),
            ("pub const HousesType_HOUSE_BAD: HousesType = 9;",
             "HOUSE_BAD is not 9"),
            ("pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;",
             "BOXSTYLE_BOX is not 4"),
            ("Expansion_CS_Present", "Expansion_CS_Present is absent"),
            ("Expansion_Dialog", "Expansion_Dialog is absent"),
            ("1_u8", "the selected entry's Fill_Rect colour 1 is absent"),
            ("200_u32,\n            37,", "the ok button is not id 200 / TXT_OK 37"),
            ("201_u32,\n            27,", "the cancel button is not id 201 / TXT_CANCEL 27"),
            ("362,", "TXT_NEW_MISSIONS 362 is absent"),
            ("473", "TXT_ALLIES 473 is absent"),
            ("474", "TXT_SOVIET 474 is absent")):
        if needle in ("Expansion_CS_Present", "Expansion_Dialog"):
            if not re.search(r"pub unsafe fn %s_\d+\([^)]*\) -> bool" % needle,
                             text):
                raise SystemExit("patch_expand_output: " + why)
            continue
        if needle not in text:
            raise SystemExit("patch_expand_output: " + why)

    # ---- the flattened structs ------------------------------------------
    text = replace_once(text, """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
    pub ID: u32,
}""", """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
""" + GADGET_PREFIX + """    pub ID: u32,
}""", "the ControlClass layout")

    text = replace_once(text, """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}""", """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
""" + GADGET_PREFIX + """    pub ID: u32,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}""", "the ToggleClass layout")

    text = replace_once(text, """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub String: *const c_char,
    pub PrintFlags: u16,
    pub IsBlackBorder: u32,
    pub TextID: i32,
}""", """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
""" + GADGET_PREFIX + """    pub ID: u32,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub String: *const c_char,
    pub PrintFlags: u16,
    pub IsBlackBorder: u32,
    pub TextID: i32,
}""", "the TextButtonClass layout")

    text = replace_once(text, """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ListClass {
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,
}""", """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ListClass {
""" + GADGET_PREFIX_LIST + LIST_FIELDS + """}""", "the ListClass layout")

    # Pinned: EListClass now carries the ListClass `ID` field (pre-pin
    # cpp2rust dropped it), so its layout matches ListClass verbatim.
    text = replace_once(text, """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct EListClass {
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,
}""", """#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct EListClass {
""" + GADGET_PREFIX_LIST + LIST_FIELDS + """}""", "the EListClass layout")

    # ---- the base construction chains -----------------------------------
    text = replace_once(text, """        (&raw mut (*this).IsPressed).write((false as u32));""",
        """        // `ToggleClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS|LEFTRELEASE, true)` from `TOGGLE.CPP:62-68`.
        ControlClass::construct(
            this as *mut ControlClass, id, x, y, w, h,
            ((anon_1_LEFTPRESS as u32) | (anon_1_LEFTRELEASE as u32)), true as i32,
        );
        (&raw mut (*this).IsPressed).write((false as u32));""",
        "the ToggleClass base constructor")

    text = replace_once(text, """        (&raw mut (*this).String).write(std::ptr::null());""",
        """        // `TextButtonClass(...) : ToggleClass(id, x, y, w, h)`
        // from `TEXTBTN.CPP:140-158`.
        ToggleClass::construct(this as *mut ToggleClass, id, x, y, w, h);
        (&raw mut (*this).String).write(std::ptr::null());""",
        "the TextButtonClass base constructor")

    text = replace_once(text, """        (&raw mut (*this).TextFlags).write(0_u16);""",
        """        // `ListClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)` from `LIST.CPP:79-80`.
        ControlClass::construct(
            this as *mut ControlClass, id as u32, x, y, w, h,
            (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32))
                | (anon_1_KEYBOARD as i32)) as u32,
            false as i32,
        );
        (&raw mut (*this).TextFlags).write(0_u16);""",
        "the ListClass base constructor")

    text = replace_once(text, """        mut down: *const c_void,
    ) {
    }
unsafe fn Add_Object""", """        mut down: *const c_void,
    ) {
        // `EListClass(...) : ListClass(id, x, y, w, h, flags, up, down)`
        // from `EXPAND.CPP:330-333`; the flattened layout is identical.
        ListClass::construct(
            this as *mut ListClass, id, x, y, w, h, flags, up, down,
        );
    }
unsafe fn Add_Object""", "the EListClass base constructor")

    # ---- the de-virtualised dispatch ------------------------------------
    text = replace_once(text,
        """            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });""",
        """            // `gadget->Draw_Me(forced)` (`GADGET.CPP:452`): de-virtualised on
            // the observability kind -- 4 is the list, whose override draws
            // entries.
            let mut redrew: i32 = if (*gadget).CNC_Kind == 4 {
                (unsafe {
                    EListClass::Draw_Me(&mut *(gadget as *mut EListClass), forced as i32)
                })
            } else {
                (unsafe { GadgetClass::Draw_Me(&mut *gadget, forced as i32) })
            };""",
        "the Draw_All dispatch")

    text = replace_once(text,
        """        if ((unsafe { self.Draw_Me(forced) }) != 0) {""",
        """        // `GadgetClass::Draw_Me(forced)` (`LIST.CPP:358`), rebound to the base.
        if ((unsafe {
            GadgetClass::Draw_Me(&mut *(self as *mut ListClass as *mut GadgetClass), forced)
        }) != 0) {""",
        "the ListClass draw gate")

    text = replace_once(text,
        """                                    self.Draw_Entry(_index, _x, _y, _width, _selected)""",
        """                                    // `Draw_Entry(...)` (`LIST.CPP:379`), the
                                    // EListClass override this closure instantiates.
                                    EListClass::Draw_Entry(
                                        &mut *(self as *mut ListClass as *mut EListClass),
                                        _index, _x, _y, _width, _selected,
                                    )""",
        "the ListClass entry dispatch")

    # ---- the flattened pointer casts ------------------------------------
    text = replace_once(text,
        "GadgetClass::Flag_To_Redraw((self as *mut ListClass))",
        "GadgetClass::Flag_To_Redraw((self as *mut ListClass as *mut GadgetClass))",
        "the ListClass redraw flag")

    if text.count("buttons = (&mut ok as *mut TextButtonClass);") != 1:
        raise SystemExit(
            "patch_expand_output: the button list head occurs %d times, "
            "expected once" % text.count("buttons = (&mut ok as *mut TextButtonClass);"))
    text = text.replace(
        "buttons = (&mut ok as *mut TextButtonClass);",
        "buttons = (&mut ok as *mut TextButtonClass as *mut GadgetClass);")

    text = replace_once(text,
        "GadgetClass::Add(&raw mut cancel, &mut (*buttons))",
        "GadgetClass::Add(\n            &raw mut cancel as *mut TextButtonClass as *mut GadgetClass,\n"
        "            &mut (*buttons),\n        )",
        "the cancel link")

    text = replace_once(text,
        "GadgetClass::Add(&raw mut list, &mut (*buttons))",
        "GadgetClass::Add(\n            &raw mut list as *mut EListClass as *mut GadgetClass,\n"
        "            &mut (*buttons),\n        )",
        "the list link")

    # ---- the EListClass forwarding surface ------------------------------
    text = replace_once(text, """impl EListClass {
pub unsafe fn construct(""", """impl EListClass {
    /// `ListClass::Draw_Me` over the identical flattened layout.
    pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        ListClass::Draw_Me(&mut *(self as *mut EListClass as *mut ListClass), forced)
    }

    /// `ListClass::Count` over the identical flattened layout.
    pub unsafe fn Count(this: *mut Self) -> i32 {
        ListClass::Count(this as *mut ListClass)
    }

    /// `ListClass::Add_Item(char const *)` over the identical flattened layout.
    pub unsafe fn Add_Item_2(this: *mut Self, text: *const c_char) -> i32 {
        ListClass::Add_Item_2(&mut *(this as *mut ListClass), text)
    }

    /// `ListClass::Add_Item(int)` over the identical flattened layout.
    pub unsafe fn Add_Item_3(this: *mut Self, text: i32) -> i32 {
        ListClass::Add_Item_3(&mut *(this as *mut ListClass), text)
    }

pub unsafe fn construct(""", "the EListClass forwarding surface")

    for old, new in (
            ("self.Add_Item_2((obj as *const c_char))",
             "EListClass::Add_Item_2(self, (obj as *const c_char))"),
            ("self.Add_Item_2(text)", "EListClass::Add_Item_2(self, text)"),
            ("self.Add_Item_3(text)", "EListClass::Add_Item_3(self, text)"),
            ("ListClass::Count(&raw mut list)", "EListClass::Count(&raw mut list)")):
        if old not in text:
            raise SystemExit(
                "patch_expand_output: the list call `%s` is absent" % old)
        text = text.replace(old, new)

    # The EListClass base calls receive the derived pointer; after the layout
    # rebuild the two are the same object, but the pointer type must be spelled.
    for old, new in (
            ("ListClass::Get_Item((self as *const EListClass).cast_const(), index)",
             "ListClass::Get_Item(self as *const EListClass as *const ListClass, index)"),
            ("ListClass::Current_Item((self as *mut EListClass).cast_const())",
             "ListClass::Current_Item(self as *mut EListClass as *const ListClass)"),
            ("ListClass::Current_Item((self as *const EListClass).cast_const())",
             "ListClass::Current_Item(self as *const EListClass as *const ListClass)")):
        text = text.replace(old, new)

    # ---- the closure seams ----------------------------------------------
    text, fill_count = re.subn(
        r"GraphicViewPortClass::Fill_Rect\(\s*"
        r"&raw mut \(\*\(\*std::cell::LazyCell::force_mut"
        r"\(&mut \*&raw mut LogicPage_4\)\)\),\s*"
        r"_sx,\s*_sy,\s*_dx,\s*_dy,\s*1_u8,\s*\)",
        "crate::fill_rect(_sx, _sy, _dx, _dy, 1)", text)
    if fill_count < 1:
        raise SystemExit(
            "patch_expand_output: the LogicPage Fill_Rect call is absent")

    # The text button's `Set_Text` flags the redraw through the base; the
    # generated call passes the derived pointer.
    text = replace_once(text,
        "GadgetClass::Flag_To_Redraw(this)",
        "GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass as *mut GadgetClass)",
        "the TextButtonClass redraw flag")

    # `buffer[0] == NULL` was lowered as an integer null test.
    text = replace_once(text,
        "if (buffer[(0) as usize] as i64).is_null() {",
        "if buffer[0] == 0 {", "the empty-name break")

    # `EListClass::Draw_Entry` writes the formatted label into its local
    # buffer; cpp2rust dropped the `mut`.
    text = replace_once(text,
        "let buffer: [c_char; 128] = [(0 as c_char); 128];",
        "let mut buffer: [c_char; 128] = [(0 as c_char); 128];",
        "the Draw_Entry buffer binding")

    routing = (
        ("CNC_Expand_Push", "crate::push_event(", "the event recorder"),
        ("CNC_File_Is_Available", "crate::file_is_available(", "the file probe"),
        ("CNC_File_Read", "crate::file_read(", "the file read"),
        ("CNC_Next_Input", "crate::next_input(", "the key source"),
        ("CNC_Expand_LineHeight", "crate::line_height(", "the line height"),
        ("CNC_Expand_Font_Height", "crate::font_height(", "the font height"),
        ("CNC_Expand_Font_Spacing", "crate::font_spacing(", "the font spacing"),
        ("Text_String", "crate::text_string(", "the text lookup"),
        ("String_Pixel_Width", "crate::string_pixel_width(",
         "the pixel-width measurement"),
        ("Conditional_Hide_Mouse", "crate::conditional_hide_mouse(",
         "Conditional_Hide_Mouse"),
        ("Conditional_Show_Mouse", "crate::conditional_show_mouse(",
         "Conditional_Show_Mouse"),
        ("Draw_Box", "crate::draw_box(", "Draw_Box"),
        ("Conquer_Clip_Text_Print", "crate::print_text(",
         "Conquer_Clip_Text_Print"),
        ("Is_Counterstrike_Installed", "crate::cs_installed(",
         "Is_Counterstrike_Installed"),
        ("Set_Logic_Page", "crate::set_logic_page(", "Set_Logic_Page"),
        ("Load_Title_Page", "crate::load_title_page(", "Load_Title_Page"),
        ("Dialog_Box", "crate::dialog_box(", "Dialog_Box"),
        ("Draw_Caption", "crate::draw_caption(", "Draw_Caption"),
        ("Hide_Mouse", "crate::hide_mouse(", "Hide_Mouse"),
        ("Show_Mouse", "crate::show_mouse(", "Show_Mouse"),
        ("Call_Back", "crate::call_back(", "Call_Back"),
    )
    for base, new, why in routing:
        text, count = re.subn(r"\b" + base + r"_\d+\(", new, text)
        if count == 0:
            raise SystemExit(
                "patch_expand_output: %s (`%s_<n>`) is absent" % (why, base))

    # `cnc_support::libcshim::CrtArg` has no `From<*const c_char>`; the
    # `sprintf("%s: %s", ...)` arguments must be spelled as `CrtArg::Str`.
    text = replace_once(text, """                    (unsafe { crate::text_string(text) }).into(),
                    ((*(unsafe { self.Get_Object(index) })).Name.as_mut_ptr()).into(),""",
        """                    crate::libcshim::CrtArg::Str(unsafe { crate::text_string(text) }),
                    crate::libcshim::CrtArg::Str(
                        (*(unsafe { self.Get_Object(index) })).Name.as_mut_ptr(),
                    ),""", "the sprintf string arguments")

    # The remaining seam calls are methods.
    text, count = re.subn(r"ScenarioClass::Set_Scenario_Name\(",
                          "crate::set_scenario_name(", text)
    if count != 1:
        raise SystemExit(
            "patch_expand_output: Set_Scenario_Name occurs %d times, expected once"
            % count)
    text, count = re.subn(r"MFCD::Retrieve\(", "crate::mfcd_retrieve(", text)
    if count != 2:
        raise SystemExit(
            "patch_expand_output: MFCD::Retrieve occurs %d times, expected twice"
            % count)
    text, count = re.subn(
        r"PaletteClass::Set\(\s*&raw const \(\*std::cell::LazyCell::force_mut"
        r"\(&mut \*&raw mut CCPalette_8\)\),\s*0,\s*None,\s*\)",
        "crate::palette_set(0)", text)
    if count != 1:
        raise SystemExit(
            "patch_expand_output: PaletteClass::Set occurs %d times, expected once"
            % count)

    # `cnc_strcat` is the normaliser's uncarried shim; route it to the crate.
    if "cnc_strcat(" not in text:
        raise SystemExit("patch_expand_output: the strcat shim is absent")
    text = text.replace("cnc_strcat(", "crate::strcat(")

    # ---- the extern closure globals -------------------------------------
    marker = "pub unsafe fn __cpp2rust_init_globals() {"
    if marker not in text:
        raise SystemExit(
            "patch_expand_output: __cpp2rust_init_globals is absent")
    globals_text = """// The extern closure globals of `EXPAND.CPP` (`EXTERNS.H`, `SCENARIO.H`),
// supplied here because cpp2rust emits them as lazy statics with no
// definition. They are the harness-visible state: `Scenario`, `ScenarioName`
// and `Whom` are what the accept/cancel branches write.
static mut EXPAND_SHAPE_STORAGE: [c_char; 4096] = [0; 4096];

pub static mut SeenBuff_2: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| GraphicViewPortClass {
        Width: 320,
        Height: 200,
    });
pub static mut LogicPage_4: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
    });
pub static mut _ShapeBuffer_5: std::cell::LazyCell<*mut c_char> =
    std::cell::LazyCell::new(|| unsafe { &raw mut EXPAND_SHAPE_STORAGE as *mut c_char });
pub static mut CNC_ColorScheme_6: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| RemapControlType::default());
pub static mut AllSurfaces_7: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| SurfaceMonitorClass { SurfacesRestored: 0 });
pub static mut CCPalette_8: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| PaletteClass {});
pub static mut Scen_13: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| ScenarioClass {
        Scenario: 0,
        ScenarioName: [0; 256],
    });
pub static mut Whom_14: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| HousesType_HOUSE_GOOD);

"""
    text = text.replace(marker, globals_text + marker, 1)

    # ---- stable entry aliases -------------------------------------------
    names = {}
    for base in ("Expansion_CS_Present", "Expansion_Dialog"):
        match = re.search(r"pub unsafe fn (" + base + r"_\d+)\(\) -> bool", text)
        if not match:
            raise SystemExit(
                "patch_expand_output: the %s entry is absent" % base)
        names[base] = match.group(1)
    aliases = """// Stable entry aliases: the translator's numeric suffixes shift when the
// closure changes; the wrapper and the parity tests call these names.
pub unsafe fn cnc_expand_entry_present() -> bool {
    %s()
}
pub unsafe fn cnc_expand_entry_dialog() -> bool {
    %s()
}

""" % (names["Expansion_CS_Present"], names["Expansion_Dialog"])
    text = text.replace(marker, aliases + marker, 1)

    for name in ("SeenBuff_2", "LogicPage_4", "_ShapeBuffer_5",
                 "CNC_ColorScheme_6", "AllSurfaces_7", "CCPalette_8",
                 "Scen_13", "Whom_14"):
        if ("pub static mut " + name) not in text:
            raise SystemExit(
                "patch_expand_output: the global %s is absent" % name)

    open(sys.argv[2], "w", encoding="utf-8").write(text)
    print("patch_expand_output: flattened 5 classes, restored 4 base "
          "constructors, rebound 3 virtual calls, routed %d seams"
          % len(routing))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
