#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``EXPAND.CPP`` translation
needs.

``TIBERIANDAWN/EXPAND.CPP`` is the two expansion scenario pickers
(``Expansion_Dialog``, ``Bonus_Dialog``), the ``EXPAND.DAT`` probe and the
local ``EListClass`` override. The whole unit sits inside ``#ifdef NEWMENU``,
which ``DEFINES.H:73`` defines in the shipped build; the extraction's own header
carries that define (see ``expand.h``) so 265 own live lines reach cpp2rust.

What cpp2rust gets wrong or leaves open, and this pass repairs:

1. **The flattened layout.** cpp2rust emits each derived class with only its
   own fields: ``ControlClass`` has just ``ID``, ``ToggleClass`` just the three
   flags, ``TextButtonClass`` just its four fields, ``ListClass`` ``ID`` plus
   the list fields, and ``EListClass`` the list fields with no prefix at all.
   The constructors still write the inherited fields, so every struct is
   rebuilt with the full flattened prefix, base first.
2. **The base construction.** The generated constructors drop every base
   initialiser. ``ToggleClass`` must chain ``ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTRELEASE, true)``, ``TextButtonClass`` must chain
   ``ToggleClass``, ``ListClass`` must chain ``ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)``, and ``EListClass`` must chain
   ``ListClass``.
3. **The virtual calls.** The shipped ``GadgetClass::Draw_All`` dispatches
   ``gadget->Draw_Me(forced)``; the shipped ``ListClass::Draw_Me`` gates on the
   base ``GadgetClass::Draw_Me`` and dispatches ``Draw_Entry``. The generated
   code spells all three as self-recursive inherent calls. They are rebound to
   the concrete forms, using the observability ``CNC_Kind`` label (4 = list)
   to select the list's override, exactly as ``cpp/extracted/diallstub`` does
   for its own ``Draw_Me``.
4. **The derived call sites.** ``list.Add_Item``/``Count``/``Get_Item``/
   ``Current_Item`` are emitted against ``ListClass`` while the object is an
   ``EListClass``; the ``EListClass`` impl gets the forwarding surface.
5. **The closure seams.** The file/INI/window/display calls are routed onto the
   crate's recorders and scripted inputs, and ``strcat`` (which the normaliser
   maps to a shim ``cnc_support`` does not carry) onto the crate's own copy.
6. **The extern globals.** ``SeenBuff``, ``HidPage``, ``Palette``,
   ``LogicPage``, ``_ShapeBuffer``, ``InMainLoop``, ``Scenario``,
   ``ScenPlayer``, ``ScenDir``, ``Whom`` and ``AllSurfaces`` are ``extern`` in
   the extraction; cpp2rust leaves them as lazy statics that must be defined.

Every shipped value is asserted before any rewrite: the three constructor
chains, the ``TPF``/gadget flag bits, the colour constants, the text ids, the
gadget kinds, and the presence of both dialogs and the list override.

Usage: patch_expand_td_output.py IN.rs OUT.rs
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
            "patch_expand_td_output: %s occurs %d times, expected once"
            % (why, count))
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_expand_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = open(sys.argv[1], encoding="utf-8").read()

    # ---- shipped values, before any rewrite ------------------------------
    for needle, why in (
            ("pub const anon_0_TPF_6PT_GRAD: anon_0 = 6;", "TPF_6PT_GRAD is not 6"),
            ("pub const anon_0_TPF_NOSHADOW: anon_0 = 16;", "TPF_NOSHADOW is not 16"),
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
            ("pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;",
             "SCEN_PLAYER_GDI is not 0"),
            ("pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;",
             "SCEN_PLAYER_NOD is not 1"),
            ("pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;",
             "SCEN_DIR_EAST is not 0"),
            ("pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;",
             "SCEN_VAR_A is not 0"),
            ("pub const HousesType_HOUSE_GOOD: HousesType = 0;",
             "HOUSE_GOOD is not 0"),
            ("pub const BoxStyleEnum_BOXSTYLE_GREEN_BOX: BoxStyleEnum = 10;",
             "BOXSTYLE_GREEN_BOX is not 10"),
            ("Expansion_Present", "Expansion_Present is absent"),
            ("Expansion_Dialog", "Expansion_Dialog is absent"),
            ("Bonus_Dialog", "Bonus_Dialog is absent"),
            ("140_u8", "CC_GREEN_SHADOW 140 is not passed to Fill_Rect"),
            ("((if (selected != 0) { 11 } else { 15 }) as u32)",
             "the EListClass plain branch is not BLUE 11 / WHITE 15"),
            ("3_u32,", "CC_GREEN 3 is not the gradient foreground"),
            ("200_u32,\n            37,", "the ok button is not id 200 / TXT_OK 37"),
            ("201_u32,\n            27,", "the cancel button is not id 201 / TXT_CANCEL 27"),
            ("749", "TXT_BONUS_MISSIONS 749 is absent"),
            ("750, 751, 752", "the GDI bonus mission ids are not 750..752"),
            ("753, 754", "the NOD bonus mission ids are not 753..754")):
        if needle in ("Expansion_Present", "Expansion_Dialog", "Bonus_Dialog"):
            if not re.search(r"pub unsafe fn %s_\d+\([^)]*\) -> bool" % needle,
                             text):
                raise SystemExit("patch_expand_td_output: " + why)
            continue
        if needle not in text:
            raise SystemExit("patch_expand_td_output: " + why)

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
        //   LEFTPRESS|LEFTRELEASE, true)` from `TOGGLE.CPP:62-67`.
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
unsafe fn Draw_Entry""", """        mut down: *const c_void,
    ) {
        // `EListClass(...) : ListClass(id, x, y, w, h, flags, up, down)`
        // from `EXPAND.CPP:63-66`; the flattened layout is identical.
        ListClass::construct(
            this as *mut ListClass, id, x, y, w, h, flags, up, down,
        );
    }
unsafe fn Draw_Entry""", "the EListClass base constructor")

    # ---- the de-virtualised dispatch ------------------------------------
    text = replace_once(text,
        """            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });""",
        """            // `gadget->Draw_Me(forced)` (`GADGET.CPP`): de-virtualised on the
            // observability kind -- 4 is the list, whose override draws entries.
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
        """        // `GadgetClass::Draw_Me(forced)` (`LIST.CPP:311`), rebound to the base.
        if ((unsafe {
            GadgetClass::Draw_Me(&mut *(self as *mut ListClass as *mut GadgetClass), forced)
        }) != 0) {""",
        "the ListClass draw gate")

    text = replace_once(text,
        """                    self.Draw_Entry(_index, _x, _y, _width, _selected)""",
        """                    // `Draw_Entry(...)` (`LIST.CPP:334`), the EListClass
                    // override this closure instantiates.
                    EListClass::Draw_Entry(
                        &mut *(self as *mut ListClass as *mut EListClass),
                        _index, _x, _y, _width, _selected,
                    )""",
        "the ListClass entry dispatch")

    # ---- the flattened pointer casts ------------------------------------
    # The generated code addresses the base with the derived pointer type;
    # after the layout rebuild the two are the same object.
    text = replace_once(text,
        "GadgetClass::Flag_To_Redraw(this)",
        "GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass as *mut GadgetClass)",
        "the TextButtonClass redraw flag")

    text = replace_once(text,
        "GadgetClass::Flag_To_Redraw((self as *mut ListClass))",
        "GadgetClass::Flag_To_Redraw((self as *mut ListClass as *mut GadgetClass))",
        "the ListClass redraw flag")

    if text.count("buttons = (&mut ok as *mut TextButtonClass);") != 2:
        raise SystemExit(
            "patch_expand_td_output: the button list head occurs %d times, "
            "expected twice" % text.count("buttons = (&mut ok as *mut TextButtonClass);"))
    text = text.replace(
        "buttons = (&mut ok as *mut TextButtonClass);",
        "buttons = (&mut ok as *mut TextButtonClass as *mut GadgetClass);")

    if text.count("GadgetClass::Add(&raw mut cancel, &mut (*buttons))") != 2:
        raise SystemExit(
            "patch_expand_td_output: the cancel link occurs %d times, "
            "expected twice" % text.count(
                "GadgetClass::Add(&raw mut cancel, &mut (*buttons))"))
    text = text.replace(
        "GadgetClass::Add(&raw mut cancel, &mut (*buttons))",
        "GadgetClass::Add(\n            &raw mut cancel as *mut TextButtonClass as *mut GadgetClass,\n"
        "            &mut (*buttons),\n        )")

    if text.count("GadgetClass::Add(&raw mut list, &mut (*buttons))") != 2:
        raise SystemExit(
            "patch_expand_td_output: the list link occurs %d times, "
            "expected twice" % text.count(
                "GadgetClass::Add(&raw mut list, &mut (*buttons))"))
    text = text.replace(
        "GadgetClass::Add(&raw mut list, &mut (*buttons))",
        "GadgetClass::Add(\n            &raw mut list as *mut EListClass as *mut GadgetClass,\n"
        "            &mut (*buttons),\n        )")

    # ---- the EListClass forwarding surface ------------------------------
    text = replace_once(text, """impl EListClass {
pub unsafe fn construct(""", """impl EListClass {
    /// `ListClass::Draw_Me` over the identical flattened layout.
    pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        ListClass::Draw_Me(&mut *(self as *mut EListClass as *mut ListClass), forced)
    }

    /// `ListClass::Add_Item` over the identical flattened layout.
    pub unsafe fn Add_Item(&mut self, text: *const c_char) -> i32 {
        ListClass::Add_Item(
            &mut *(self as *mut EListClass as *mut ListClass), text,
        )
    }

    /// `ListClass::Count` over the identical flattened layout.
    pub unsafe fn Count(this: *mut Self) -> i32 {
        ListClass::Count(this as *mut ListClass)
    }

    /// `ListClass::Current_Item` over the identical flattened layout.
    pub unsafe fn Current_Item(this: *mut Self) -> *const c_char {
        ListClass::Current_Item(this as *mut ListClass)
    }

    /// `ListClass::Get_Item` over the identical flattened layout.
    pub unsafe fn Get_Item(this: *const Self, index: i32) -> *const c_char {
        ListClass::Get_Item(this as *const ListClass, index)
    }

pub unsafe fn construct(""", "the EListClass forwarding surface")

    for old, new in (
            ("ListClass::Count(&raw mut list)", "EListClass::Count(&raw mut list)"),
            ("ListClass::Current_Item(&raw mut list)",
             "EListClass::Current_Item(&raw mut list)"),
            ("ListClass::Get_Item(&raw const list, index)",
             "EListClass::Get_Item(&raw const list, index)")):
        if old not in text:
            raise SystemExit(
                "patch_expand_td_output: the list call `%s` is absent" % old)
        text = text.replace(old, new)

    # ---- the closure seams ----------------------------------------------
    fill_old = """                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        140_u8,
                    )"""
    if text.count(fill_old) not in (1, 2):
        raise SystemExit(
            "patch_expand_td_output: the LogicPage Fill_Rect call occurs %d "
            "times, expected one or two" % text.count(fill_old))
    text = text.replace(fill_old, "crate::fill_rect(_sx, _sy, _dx, _dy, 140);")

    routing = (
        ("CNC_Expand_Push", "crate::push_event(", "the event recorder"),
        ("CNC_File_Is_Available", "crate::file_is_available(", "the file probe"),
        ("CNC_File_Read", "crate::file_read(", "the file read"),
        ("CNC_Next_Input", "crate::next_input(", "the key source"),
        ("CNC_Expand_LineHeight", "crate::line_height(", "the line height"),
        ("CNC_Expand_Font_Height", "crate::font_height(", "the font height"),
        ("CNC_Expand_Font_Spacing", "crate::font_spacing(", "the font spacing"),
        ("CNC_House_Prefix", "crate::house_prefix(", "the house prefix"),
        ("Random_Pick", "crate::random_pick(", "Random_Pick"),
        ("Text_String", "crate::text_string(", "the text lookup"),
        ("String_Pixel_Width", "crate::string_pixel_width(",
         "the pixel-width measurement"),
        ("Hires_Retrieve", "crate::hires_retrieve(", "Hires_Retrieve"),
        ("Set_Logic_Page", "crate::set_logic_page(", "Set_Logic_Page"),
        ("Load_Title_Screen", "crate::load_title_screen(", "Load_Title_Screen"),
        ("Blit_Hid_Page_To_Seen_Buff", "crate::blit_hid_page(",
         "Blit_Hid_Page_To_Seen_Buff"),
        ("Dialog_Box", "crate::dialog_box(", "Dialog_Box"),
        ("Draw_Caption", "crate::draw_caption(", "Draw_Caption"),
        ("Hide_Mouse", "crate::hide_mouse(", "Hide_Mouse"),
        ("Show_Mouse", "crate::show_mouse(", "Show_Mouse"),
        ("Call_Back", "crate::call_back(", "Call_Back"),
        ("Conditional_Hide_Mouse", "crate::conditional_hide_mouse(",
         "Conditional_Hide_Mouse"),
        ("Conditional_Show_Mouse", "crate::conditional_show_mouse(",
         "Conditional_Show_Mouse"),
        ("Draw_Box", "crate::draw_box(", "Draw_Box"),
        ("Conquer_Clip_Text_Print", "crate::print_text(",
         "Conquer_Clip_Text_Print"),
    )
    for base, new, why in routing:
        text, count = re.subn(r"\b" + base + r"_\d+\(", new, text)
        if count == 0:
            raise SystemExit(
                "patch_expand_td_output: %s (`%s_<n>`) is absent" % (why, base))

    # `strcat` is the normaliser's uncarried shim; route it to the crate's copy.
    if "cnc_strcat(" not in text:
        raise SystemExit("patch_expand_td_output: the strcat shim is absent")
    text = text.replace("cnc_strcat(", "crate::strcat(")

    # ---- the item teardown ----------------------------------------------
    free_old = """                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }"""
    if text.count(free_old) != 2:
        raise SystemExit(
            "patch_expand_td_output: the item teardown occurs %d times, "
            "expected twice" % text.count(free_old))
    text = text.replace(free_old, """                if !__p.is_null() {
                    // `delete [] (char *)...`: the matching free for the
                    // translation's leaked allocation.
                    cnc_free(__p as *mut c_void);
                }""")

    # ---- the extern closure globals -------------------------------------
    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit(
            "patch_expand_td_output: __cpp2rust_init_globals is absent")
    globals_text = """// The extern closure globals of `EXPAND.CPP` (`EXTERNS.H:187,201-203,361,363,
// 393`, `WIN32LIB/SHAPE.H:136`, `WIN32LIB/MISC.H:105-127`), supplied here
// because cpp2rust emits them as lazy statics with no definition. They are the
// harness-visible state: `Scenario`, `ScenPlayer`, `ScenDir` and `Whom` are
// what the accept/cancel branches write.
static mut EXPAND_SHAPE_STORAGE: [c_char; 4096] = [0; 4096];

pub static mut SeenBuff_3: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| GraphicViewPortClass {
        Width: 320,
        Height: 200,
    });
pub static mut HidPage_4: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Palette_5: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut LogicPage_6: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
    });
pub static mut _ShapeBuffer_7: std::cell::LazyCell<*mut c_char> =
    std::cell::LazyCell::new(|| unsafe { &raw mut EXPAND_SHAPE_STORAGE as *mut c_char });
pub static mut InMainLoop_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Scenario_9: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ScenPlayer_10: std::cell::LazyCell<c_char> =
    std::cell::LazyCell::new(|| ScenarioPlayerType_SCEN_PLAYER_GDI);
pub static mut ScenDir_11: std::cell::LazyCell<c_char> =
    std::cell::LazyCell::new(|| ScenarioDirType_SCEN_DIR_EAST);
pub static mut Whom_12: std::cell::LazyCell<c_char> =
    std::cell::LazyCell::new(|| HousesType_HOUSE_GOOD);
pub static mut AllSurfaces_13: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| SurfaceMonitorClass { SurfacesRestored: 0 });

"""
    text = text.replace(marker, globals_text + marker, 1)

    # ---- stable entry aliases -------------------------------------------
    names = {}
    for base in ("Expansion_Present", "Expansion_Dialog", "Bonus_Dialog"):
        match = re.search(r"pub unsafe fn (" + base + r"_\d+)\(\) -> bool",
                          text)
        if not match:
            raise SystemExit(
                "patch_expand_td_output: the %s entry is absent" % base)
        names[base] = match.group(1)
    aliases = """// Stable entry aliases: the translator's numeric suffixes shift when the
// closure changes; the wrapper and the parity tests call these names.
pub unsafe fn cnc_expand_td_entry_present() -> bool {
    %s()
}
pub unsafe fn cnc_expand_td_entry_expansion() -> bool {
    %s()
}
pub unsafe fn cnc_expand_td_entry_bonus() -> bool {
    %s()
}

""" % (names["Expansion_Present"], names["Expansion_Dialog"],
       names["Bonus_Dialog"])
    text = text.replace(marker, aliases + marker, 1)

    for name in ("SeenBuff_3", "HidPage_4", "Palette_5", "LogicPage_6",
                 "_ShapeBuffer_7", "InMainLoop_8", "Scenario_9",
                 "ScenPlayer_10", "ScenDir_11", "Whom_12", "AllSurfaces_13"):
        if ("pub static mut " + name) not in text:
            raise SystemExit(
                "patch_expand_td_output: the global %s is absent" % name)

    open(sys.argv[2], "w", encoding="utf-8").write(text)
    print("patch_expand_td_output: flattened 5 classes, restored 4 base "
          "constructors, rebound 3 virtual calls, routed %d seams"
          % len(routing))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
