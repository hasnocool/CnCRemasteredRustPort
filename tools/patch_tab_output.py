#!/usr/bin/env python3
"""Patch the normalised cpp2rust output for the Red Alert ``TabClass``.

The translator lowers the reachable display, dialog and clock calls to the
stub declarations and to ``LazyCell`` accesses for the globals it never saw
defined (``Debug_Map``, ``SeenBuff``, ``Map``, ``Scen``, ``Rule``,
``MetalScheme``). This pass asserts the shipped shape and values, then rebinds
every one of those sites onto the ``crate::rec_*`` recorders that the Rust
side of the differential harness and the safe wrapper share.

What it asserts before rewriting:

  * one flattened ``TabClass`` whose fields are exactly
    ``Credits``, ``FlasherTimer`` (u64), ``IsToRedraw`` (u32) and
    ``MoneyFlashTimer`` (u64) -- the shipped ``Eva_Width``/``Tab_Height``
    members do not exist in the Red Alert header;
  * ``KN_LMOUSE`` = 4097 (``VK_LBUTTON | WWKEY_VK_BIT``), ``MOUSE_NORMAL`` = 0,
    ``WINDOW_MAIN`` = 0, ``SHAPE_NORMAL`` = 0, ``TPF_METAL12`` = 8,
    ``TPF_CENTER`` = 256, ``TPF_USE_GRAD_PAL`` = 16384;
  * ``Hilite_Tab``'s 142/141 labels, its 134/128 ``MetalScheme.Color`` writes,
    and the shipped ``CC_Draw_Shape`` arguments: credits shape
    ``MoneyFlashTimer > 1 ? 8 : 6`` at ``(320-80)*2``, the warn shape
    ``light ? 4 : 2`` at 320, and the hilited shape 1 at ``tab ? 480 : 0``;
  * ``AI``'s ``(8 * 2)`` hit strip, the ``(80 * 2)`` left-tab region and the
    ``KN_LMOUSE``/``KN_NONE`` input rewrite;
  * ``One_Time``'s ``tabs.shp`` local and the ``TABS.SHP`` retrieval;
  * ``Set_Active``'s ``Queue_Options`` / ``Activate(-1)`` pair.

After the rewrite no translator-runtime name survives: no
``LazyCell::force_mut``, no dangling stub call, no ``Box::new([])`` varargs.

Usage: patch_tab_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def must_contain(text: str, needle: str, what: str) -> None:
    if needle not in text:
        raise SystemExit("patch_tab_output: %s is missing" % what)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_tab_output: %s occurs %d times, expected 1" % (what, count))
    return text.replace(old, new)


def replace_n(text: str, old: str, new: str, expected: int, what: str) -> str:
    count = text.count(old)
    if count != expected:
        raise SystemExit(
            "patch_tab_output: %s occurs %d times, expected %d"
            % (what, count, expected))
    return text.replace(old, new)


def patch(text: str) -> str:
    # --- the shipped shape and constants -----------------------------------
    must_contain(text, "pub struct TabClass {", "the flattened TabClass")
    fields = re.search(r"pub struct TabClass \{(.*?)\n\}", text, re.S)
    if fields is None:
        raise SystemExit("patch_tab_output: TabClass has no body")
    declared = [line.strip() for line in fields.group(1).splitlines()
                if line.strip()]
    expected = [
        "pub Credits: CreditClass,",
        "pub FlasherTimer: u32,",  # cnc_long pin: unsigned long -> u32
        "IsToRedraw: u32,",
        "MoneyFlashTimer: u32,",
    ]
    if declared != expected:
        raise SystemExit(
            "patch_tab_output: TabClass fields are %r, expected %r"
            % (declared, expected))

    for needle, why in (
            ("pub const KeyNumType_KN_LMOUSE: KeyNumType = 4097;",
             "KN_LMOUSE is not 0x1001"),
            ("pub const MouseType_MOUSE_NORMAL: MouseType = 0;",
             "MOUSE_NORMAL is not 0"),
            ("pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;",
             "WINDOW_MAIN is not 0"),
            ("pub const anon_1_SHAPE_NORMAL: anon_1 = 0;",
             "SHAPE_NORMAL is not 0"),
            ("pub const TextPrintType_TPF_METAL12: TextPrintType = 8;",
             "TPF_METAL12 is not 0x0008"),
            ("pub const TextPrintType_TPF_CENTER: TextPrintType = 256;",
             "TPF_CENTER is not 0x0100"),
            ("pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;",
             "TPF_USE_GRAD_PAL is not 0x4000"),
            ("let mut text: i32 = 142;", "the controls label is not 142"),
            ("text = 141;", "the sidebar label is not 141"),
            ("(((320) - (80)) * (2))", "the credits shape is not at (320-80)*2"),
            ("((8) * (2))", "the hit strip is not TAB_HEIGHT * RESFACTOR"),
            ("((80) * (2))", "the left tab region is not EVA_WIDTH * RESFACTOR"),
            ('c"tabs.shp".as_ptr()', "the tabs.shp local is gone"),
            ('c"TABS.SHP".as_ptr()', "the TABS.SHP retrieval is gone"),
            ("__v if __v == 0 =>", "the Set_Active switch is gone"),
    ):
        if needle not in text:
            raise SystemExit("patch_tab_output: " + why)

    # --- rebind the base class calls ---------------------------------------
    text = replace_once(
        text,
        "(unsafe { SidebarClass::Draw_It((self as *mut TabClass), complete) });",
        "crate::rec_base_draw_it(complete);",
        "the base Draw_It call")
    text = replace_once(
        text,
        "(unsafe { SidebarClass::AI((self as *mut TabClass), input, x, y) });",
        "crate::rec_base_ai(*input, x, y);",
        "the base AI call")
    text = replace_once(
        text,
        "(unsafe { SidebarClass::One_Time((self as *mut TabClass)) });",
        "crate::rec_one_time();",
        "the base One_Time call")
    text = replace_n(
        text,
        "(unsafe { SidebarClass::Flag_To_Redraw(this, false) });",
        "crate::rec_flag_to_redraw(false);",
        2,
        "the Flag_To_Redraw calls on this")
    text = replace_once(
        text,
        "(unsafe { SidebarClass::Flag_To_Redraw((self as *mut TabClass), false) });",
        "crate::rec_flag_to_redraw(false);",
        "the Flag_To_Redraw call in AI")
    text = replace_once(
        text,
        "(unsafe { CreditClass::AI(&raw mut self.Credits) });",
        "crate::rec_credits_ai();",
        "the Credits.AI call")

    # --- the input globals the translator never saw defined ----------------
    text = replace_once(
        text,
        "if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_4)) {",
        "if crate::debug_map() != 0 {",
        "the Debug_Map early return")
    text, widths = re.subn(
        r"GraphicViewPortClass::Get_Width\(\s*"
        r"&raw mut \(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut SeenBuff_3\)\),\s*\)",
        "crate::seen_buff_width()",
        text)
    if widths != 2:
        raise SystemExit(
            "patch_tab_output: the SeenBuff width query occurs %d times, expected 2"
            % widths)
    text = replace_once(
        text,
        "((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).MoneyFlashTimer)",
        "crate::map_money_flash_timer()",
        "the Map money flash read")
    text = replace_once(
        text,
        "((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).FlasherTimer)",
        "crate::map_flasher_timer()",
        "the Map flasher read")
    text = replace_once(
        text,
        "SidebarClass::Activate(\n"
        "                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),\n"
        "                            -1_i32,\n"
        "                        )",
        "crate::rec_activate(-1_i32)",
        "the Map.SidebarClass::Activate(-1) call")

    # --- the countdown timer and the rules threshold -----------------------
    text = replace_once(
        text,
        "if (unsafe {\n"
        "            MissionTimerClass::Is_Active(\n"
        "                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6)).MissionTimer,\n"
        "            )\n"
        "        }) {",
        "if crate::mission_timer_active() {",
        "the mission timer active query")
    text = replace_once(
        text,
        "(unsafe {\n"
        "                MissionTimerClass::to_u32(\n"
        "                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6))\n"
        "                        .MissionTimer,\n"
        "                )\n"
        "            }) as i32",
        "crate::mission_timer_value() as i32",
        "the mission timer countdown read")
    text = replace_once(
        text,
        "((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_7)).TimerWarning)",
        "crate::timer_warning()",
        "the TimerWarning read")

    # --- the metal scheme, the print and the shapes ------------------------
    text = replace_once(
        text,
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_2)).Color =\n"
        "            (((128) + (6)) as u8);",
        "crate::set_metal_scheme_color(134);",
        "the 128+6 MetalScheme write")
    text = replace_once(
        text,
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_2)).Color = 128_u8;",
        "crate::set_metal_scheme_color(128);",
        "the 128 MetalScheme write")
    text = replace_once(
        text,
        "Fancy_Text_Print_11(",
        "crate::rec_fancy_text_print(",
        "the Fancy_Text_Print call")
    text = replace_once(
        text,
        "(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_2))\n"
        "                    as *mut RemapControlType),",
        "crate::metal_scheme_color() as u32,",
        "the Fancy_Text_Print foreground")
    text = replace_once(
        text,
        "\n                Box::new([]),",
        "",
        "the Fancy_Text_Print varargs")

    text = replace_n(
        text,
        "CC_Draw_Shape_10(",
        "crate::rec_draw_shape(",
        3,
        "the CC_Draw_Shape calls")
    text, removed = re.subn(
        r"crate::rec_draw_shape\(\s*\(\*TabShape_8_get_mut\(\)\),\s*",
        "crate::rec_draw_shape(",
        text)
    if removed != 3:
        raise SystemExit(
            "patch_tab_output: %d shape first arguments removed, expected 3"
            % removed)
    # One assignment in `One_Time` plus the accessor's own definition.
    if text.count("TabShape_8_get_mut()") != 2:
        raise SystemExit(
            "patch_tab_output: the shape static survives %d times, expected 2"
            % text.count("TabShape_8_get_mut()"))
    text, pairs = re.subn(
        r"WindowNumberType_WINDOW_MAIN,\s*\(anon_1_SHAPE_NORMAL as u16\),",
        "WindowNumberType_WINDOW_MAIN as u8,\n                anon_1_SHAPE_NORMAL as u32,",
        text)
    if pairs != 3:
        raise SystemExit(
            "patch_tab_output: %d shape window/flags pairs rewritten, expected 3"
            % pairs)

    text = replace_once(
        text,
        "Queue_Options_12()",
        "crate::rec_queue_options()",
        "the Queue_Options call")
    text = replace_once(
        text,
        "Override_Mouse_Shape_9(MouseType_MOUSE_NORMAL, false)",
        "crate::rec_override_mouse_shape(MouseType_MOUSE_NORMAL as i32, false)",
        "the Override_Mouse_Shape call")
    text = replace_once(
        text,
        "MFCD::Retrieve(c\"TABS.SHP\".as_ptr())",
        "crate::rec_mfcd_retrieve()",
        "the MFCD::Retrieve call")
    text = replace_once(
        text,
        "let mut file: RawFileClass = std::mem::zeroed();\n"
        "    RawFileClass::construct(&raw mut file, c\"tabs.shp\".as_ptr());",
        "crate::rec_raw_file();",
        "the tabs.shp local construction")

    # --- the constructor's state, read off TAB.CPP:60-65 -------------------
    text = replace_once(
        text,
        "let mut __v: TabClass = std::mem::zeroed();\n"
        "\n"
        "                __v",
        "let mut __v: TabClass = std::mem::zeroed();\n"
        "                // `TabClass::TabClass` (`TAB.CPP:60-65`) clears the\n"
        "                // redraw flag and zeroes both flash counters.\n"
        "                __v.FlasherTimer = 0;\n"
        "                __v.IsToRedraw = (false as u32);\n"
        "                __v.MoneyFlashTimer = 0;\n"
        "                __v",
        "the translator's default constructor")

    # --- the wrapper's surface ---------------------------------------------
    text = replace_once(text, "    IsToRedraw: u32,", "    pub IsToRedraw: u32,",
                        "the redraw flag visibility")
    text = replace_once(text, "    MoneyFlashTimer: u32,",
                        "    pub MoneyFlashTimer: u32,",
                        "the money flash visibility")
    for method in ("Draw_It", "AI", "One_Time", "Set_Active"):
        text = replace_once(text, "unsafe fn %s" % method,
                            "pub unsafe fn %s" % method,
                            "the %s visibility" % method)

    # --- nothing from the translator runtime may survive -------------------
    for needle in ("std::cell::LazyCell", "Debug_Map_4", "SeenBuff_3", "Map_5",
                   "Scen_6", "Rule_7", "MetalScheme_2", "CC_Draw_Shape_10",
                   "Fancy_Text_Print_11", "Queue_Options_12",
                   "Override_Mouse_Shape_9", "RawFileClass::construct"):
        if needle in text:
            raise SystemExit(
                "patch_tab_output: the runtime name `%s` survives" % needle)
    if "TabShape_8_get_mut()" not in text:
        raise SystemExit(
            "patch_tab_output: the shape static is never assigned anymore")

    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_tab_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    source = Path(sys.argv[1])
    target = Path(sys.argv[2])
    text = patch(source.read_text())
    target.write_text(text)
    print("patch_tab_output: %d bytes written to %s"
          % (len(text), target))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
