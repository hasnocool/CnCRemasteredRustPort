#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn score-screen
translation needs.

``TIBERIANDAWN/SCORE.CPP`` is 1233 own live lines (measured): the
``ScoreAnimClass`` hierarchy, ``TextBlitClass``, ``ScoreClass::Presentation``
and its graph/credit/name helpers, the infantry-men helpers,
``Multi_Score_Presentation`` and the hall-of-fame file work.
``scorestub.h`` supplies the de-virtualised closure (graphic pages, timers,
house/logic/infantry tables, the fake hall-of-fame file, options/theme/map/
mouse/keyboard and the window/animation/sound/text free functions).

cpp2rust drops the base-constructor calls of the five ``ScoreAnimClass``
derived classes, renumbers their ``construct_1``/``construct_2`` overloads
to ``construct_4``/``construct_3`` at the call sites, and lowers the
virtual ``Update`` dispatch to a direct base call. This post-pass:

1. flattens ``GraphicBufferClass`` and ``CCFileClass`` (empty derived
   structs) onto their base fields;
2. adds a ``CNC_Kind`` discriminator to ``ScoreAnimClass`` and every
   derived struct, restores the base-constructor call (and the
   ``Text_String`` conversion of the int overloads) in each derived
   constructor, sets the kind there, and renames the two print-class
   constructor definitions to the numbers the call sites use;
3. replaces the ``Animate_Score_Objs`` virtual call with a kind switch
   over the five derived ``Update`` bodies (the base body is empty);
4. routes every foreign global through a crate accessor and every
   foreign function/method onto the crate's recorders/fixtures. Every
   shipped argument expression stays verbatim.

The shipped values are asserted before any rewrite: the house/infantry/
do-type enumerators, the text ids in the constructor calls, the four
``GraphicBufferClass`` allocations, the ``Fade_Palette_To`` callback
shapes and the hall-of-fame file calls.

Usage: patch_score_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_score_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_score_td_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"HousesType_HOUSE_GOOD: HousesType = 0;",
        r"HousesType_HOUSE_BAD: HousesType = 1;",
        r"HousesType_HOUSE_NEUTRAL: HousesType = 2;",
        r"InfantryType_INFANTRY_E1: InfantryType = 0;",
        r"InfantryType_INFANTRY_E5: InfantryType = 4;",
        r"InfantryType_INFANTRY_C1: InfantryType = 7;",
        r"DoType_DO_STAND_READY: DoType = 0;",
        r"DoType_DO_WALK: DoType = 3;",
        r"DoType_DO_GUN_DEATH: DoType = 22;",
        r"pub struct ScoreAnimClass \{",
        r"pub struct ScorePrintClass \{",
        r"pub struct GraphicBufferClass \{\}",
        r"pub struct CCFileClass \{\}",
        r"Animate_Score_Objs_108",
        r"580,", r"581,", r"582,", r"583,",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_score_td_output: the shipped value %r is missing"
                % pattern)

    if text.count("GraphicBufferClass::construct_1(") != 4:
        raise SystemExit(
            "patch_score_td_output: expected exactly four GraphicBufferClass "
            "allocations, found %d" % text.count("GraphicBufferClass::construct_1("))
    if text.count("ScorePrintClass::construct_3(") < 10:
        raise SystemExit(
            "patch_score_td_output: the int-text ScorePrintClass calls are missing")
    if text.count("ScorePrintClass::construct_4(") < 5:
        raise SystemExit(
            "patch_score_td_output: the ptr-text ScorePrintClass calls are missing")
    if "Some(Call_Back_78)" not in text:
        raise SystemExit(
            "patch_score_td_output: the Fade_Palette_To callback call is missing")
    if "file.Is_Available(" not in text or "file.Open(" not in text:
        raise SystemExit(
            "patch_score_td_output: the hall-of-fame file calls are missing")


def add_kind_to_struct(text: str, name: str) -> str:
    pattern = re.compile(
        r"(pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*?    pub DataPtr: \*const c_void,\n)" % name)
    if len(pattern.findall(text)) != 1:
        raise SystemExit(
            "patch_score_td_output: the %s struct DataPtr line is not unique" % name)
    return pattern.sub(r"\1    pub CNC_Kind: i32,\n", text, count=1)


def insert_in_constructs(text: str, class_name: str, inserts: dict) -> str:
    """Insert lines at the top of each named construct in `class_name`'s impl.

    `inserts` maps a construct name (``construct``, ``construct_1`` ...) to
    the code lines to insert right after its opening brace.
    """
    impl_start = text.index("impl %s {" % class_name)
    impl_end = text.index("\nimpl ", impl_start + 1) if "\nimpl " in text[impl_start + 1:] else len(text)
    block = text[impl_start:impl_end]
    for fn_name, code in inserts.items():
        marker = "fn %s(" % fn_name
        fn_at = block.index(marker)
        brace_at = block.index(") {\n", fn_at) + len(") {\n")
        block = block[:brace_at] + code + block[brace_at:]
    return text[:impl_start] + block + text[impl_end:]


# Foreign globals: generated name -> crate accessor returning *mut T (or
# *mut *mut T for the pointer-valued globals).
GLOBAL_ACCESSORS = {
    "GameToPlay_0": "game_to_play",
    "MPlayerScore_1": "mplayer_score",
    "MPlayerCurGame_2": "mplayer_cur_game",
    "BuildLevel_3": "build_level",
    "Scenario_4": "scenario",
    "AreThingiesEnabled_5": "are_thingies_enabled",
    "FontXSpacing_6": "font_x_spacing",
    "ScoreFontPtr_7": "score_font_ptr",
    "TickCount_11": "tick_count",
    "SeenBuff_12": "seen_buff",
    "HidPage_13": "hid_page",
    "VisiblePage_14": "visible_page",
    "HiddenPage_15": "hidden_page",
    "SysMemPage_16": "sysmem_page",
    "LogicPage_17": "logic_page",
    "Palette_18": "palette",
    "BlackPalette_19": "black_palette",
    "GamePalette_20": "game_palette",
    "InterpolationPalette_21": "interpolation_palette",
    "InterpolationPaletteChanged_22": "interpolation_palette_changed",
    "PlayerPtr_23": "player_ptr",
    "Logic_24": "logic",
    "Options_25": "options",
    "Theme_26": "theme",
    "Map_27": "map",
    "Special_28": "special",
    "WWMouse_29": "ww_mouse",
}

# Foreign free functions: generated name -> crate recorder/fixture.
FREE_FUNCTIONS = {
    "Call_Back_78": "rec_call_back",
    "Hide_Mouse_79": "rec_hide_mouse",
    "Show_Mouse_92": "rec_show_mouse",
    "Play_Sample_35": "rec_play_sample",
    "Sound_Effect_96": "rec_sound_effect",
    "Shake_The_Screen_95": "rec_shake_screen",
    "CC_Draw_Shape_36": "rec_draw_shape",
    "Extract_Shape_Count_94": "shape_count",
    "Open_Animation_76": "rec_open_animation",
    "Animate_Frame_80": "rec_animate_frame",
    "Get_Animation_Frame_Count_85": "anim_frame_count",
    "Close_Animation_87": "rec_close_animation",
    "Bit_It_In_Scale_88": "rec_bit_it_in_scale",
    "Interpolate_2X_Scale_83": "rec_interpolate_2x_scale",
    "Blit_Hid_Page_To_Seen_Buff_97": "rec_blit_hid_page_to_seen_buff",
    "Set_Palette_74": "rec_set_palette",
    "Set_Font_77": "rec_set_font",
    "Set_Font_Palette_42": "rec_set_font_palette",
    "Increase_Palette_Luminance_81": "rec_increase_palette_luminance",
    "Fade_Palette_To_84": "rec_fade_palette_to",
    "Read_Interpolation_Palette_82": "rec_read_interpolation_palette",
    "Text_String_107": "text_string",
    "String_Pixel_Width_32": "string_pixel_width",
    "Random_98": "score_random",
    "Check_Key_89": "check_key",
    "Get_Key_110": "get_key",
    "Disable_Uncompressed_Shapes_73": "rec_disable_uncompressed_shapes",
    "Enable_Uncompressed_Shapes_93": "rec_enable_uncompressed_shapes",
    "Set_Logic_Page_33": "rec_set_logic_page",
    "Set_Logic_Page_75": "rec_set_logic_page",
}

# Foreign methods: "Class::Method" -> crate function (same argument order).
METHODS = {
    "GraphicViewPortClass::Print_4": "rec_print_text",
    "GraphicViewPortClass::Print_5": "rec_print_int",
    "GraphicViewPortClass::Blit_8": "rec_blit_0",
    "GraphicViewPortClass::Blit_9": "rec_blit_1",
    "GraphicViewPortClass::Blit_10": "rec_blit_2",
    "GraphicViewPortClass::Clear": "rec_clear_page",
    "GraphicViewPortClass::Fill_Rect": "rec_fill_rect",
    "GraphicViewPortClass::Draw_Line": "rec_draw_line",
    "GraphicViewPortClass::Scale": "rec_scale",
    "GraphicViewPortClass::Get_Buffer": "rec_get_buffer",
    "GraphicViewPortClass::Lock": "rec_lock",
    "GraphicViewPortClass::Unlock": "rec_unlock",
    "CountDownTimerClass::Set": "cdt_set",
    "CountDownTimerClass::Time": "cdt_time",
    "CountDownTimerClass::Start": "cdt_start",
    "TimerClass::Set": "timer_set",
    "TimerClass::Time": "timer_time",
    "HouseClass::As_Pointer": "house_as_pointer",
    "HouseClass::Available_Money": "house_available_money",
    "InfantryTypeClass::As_Reference": "infantry_as_reference",
    "MixFileClass::Retrieve": "mix_retrieve",
    "LogicClass::Count": "logic_count",
    "LogicClass::operator_index": "logic_index",
    "ThemeClass::Queue_Song": "rec_queue_song",
    "MapClass::Override_Mouse_Shape": "rec_override_mouse_shape",
    "MouseClass::Erase_Mouse": "rec_erase_mouse",
    "MouseClass::Draw_Mouse": "rec_draw_mouse",
    "Keyboard::Clear": "kbd_clear",
    "Keyboard::Check": "kbd_check",
    "Keyboard::Down": "kbd_down",
    "GraphicBufferClass::construct_1": "rec_new_buffer",
    "CCFileClass::construct_1": "rec_ccfile_construct",
}


def patch(text: str) -> str:
    assert_shape(text)

    # cpp2rust drops the closing brace of `impl ScoreClass` (the impl's
    # last method is Input_Name; the normalized output ends that impl one
    # brace short, leaving every following item nested inside it).
    text = replace_once(
        text,
        "                        if ((index) < ((12) - (2))) {\n"
        "                            index.postfix_inc();\n"
        "                        }\n"
        "                    }\n"
        "                }\n"
        "            }\n"
        "        }\n"
        "}\n"
        "#[repr(C)]\n"
        "#[derive(Clone)]\n"
        "pub struct ScoreAnimClass {",
        "                        if ((index) < ((12) - (2))) {\n"
        "                            index.postfix_inc();\n"
        "                        }\n"
        "                    }\n"
        "                }\n"
        "            }\n"
        "        }\n"
        "}\n"
        "}\n"
        "#[repr(C)]\n"
        "#[derive(Clone)]\n"
        "pub struct ScoreAnimClass {",
        "the dropped impl ScoreClass closing brace")


    # 1. Flatten the empty derived structs onto their base fields.
    text = replace_once(
        text,
        "pub struct GraphicBufferClass {}",
        "pub struct GraphicBufferClass {\n"
        "    pub Width: i32,\n"
        "    pub Height: i32,\n"
        "    pub CNC_PageId: i32,\n"
        "    pub CNC_Buffer: *mut u8,\n"
        "}",
        "the GraphicBufferClass struct")
    text = replace_once(
        text,
        "pub struct CCFileClass {}",
        "pub struct CCFileClass {\n"
        "    pub CNC_OpenMode: i32,\n"
        "    pub CNC_Pos: i64,\n"
        "    pub CNC_Name: [c_char; 64],\n"
        "}",
        "the CCFileClass struct")

    # 2. The ScoreAnimClass discriminator and the restored base calls.
    for name in ("ScoreAnimClass", "ScoreCredsClass", "ScoreTimeClass",
                 "ScorePrintClass", "MultiStagePrintClass", "ScoreScaleClass"):
        text = add_kind_to_struct(text, name)

    text = replace_once(
        text,
        "        (&raw mut (*this).DataPtr).write(std::ptr::null());\n",
        "        (&raw mut (*this).DataPtr).write(std::ptr::null());\n"
        "        (&raw mut (*this).CNC_Kind).write(0_i32);\n",
        "the ScoreAnimClass::construct DataPtr write")

    text = insert_in_constructs(text, "ScoreCredsClass", {
        "construct": "        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, data);\n"
                     "        (*this).CNC_Kind = 2;\n",
    })
    text = insert_in_constructs(text, "ScoreTimeClass", {
        "construct": "        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, data);\n"
                     "        (*this).CNC_Kind = 1;\n",
    })
    for class_name, kind in (("ScorePrintClass", 3), ("MultiStagePrintClass", 4)):
        text = insert_in_constructs(text, class_name, {
            "construct_1": "        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, string);\n"
                           "        (*this).CNC_Kind = %d;\n" % kind,
            "construct_2": "        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, crate::text_string(string) as *const c_void);\n"
                           "        (*this).CNC_Kind = %d;\n" % kind,
        })
        # The call sites use construct_3 (int overload, defined second) and
        # construct_4 (pointer overload, defined first).
        impl_start = text.index("impl %s {" % class_name)
        impl_end = text.index("\nimpl ", impl_start + 1)
        block = text[impl_start:impl_end]
        block = block.replace("pub unsafe fn construct_1(", "pub unsafe fn construct_4(", 1)
        block = block.replace("pub unsafe fn construct_2(", "pub unsafe fn construct_3(", 1)
        text = text[:impl_start] + block + text[impl_end:]

    text = insert_in_constructs(text, "ScoreScaleClass", {
        "construct": "        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, string);\n"
                     "        (*this).CNC_Kind = 5;\n",
    })

    # 3. The de-virtualised Animate_Score_Objs dispatch.
    old_call = (
        "                if !((*ScoreObjs_39_get_mut())[(i) as usize])\n"
        "                    .is_null()\n"
        "                {\n"
        "                    (unsafe {\n"
        "                        (*(*ScoreObjs_39_get_mut())\n"
        "                            [(i) as usize])\n"
        "                            .Update()\n"
        "                    });\n"
        "                }"
    )
    new_call = (
        "                if !((*ScoreObjs_39_get_mut())[(i) as usize]).is_null() {\n"
        "                    let __obj: *mut ScoreAnimClass =\n"
        "                        (*ScoreObjs_39_get_mut())[(i) as usize];\n"
        "                    match (*__obj).CNC_Kind {\n"
        "                        1 => unsafe {\n"
        "                            ScoreTimeClass::Update(&mut *(__obj as *mut ScoreTimeClass))\n"
        "                        },\n"
        "                        2 => unsafe {\n"
        "                            ScoreCredsClass::Update(&mut *(__obj as *mut ScoreCredsClass))\n"
        "                        },\n"
        "                        3 => unsafe {\n"
        "                            ScorePrintClass::Update(&mut *(__obj as *mut ScorePrintClass))\n"
        "                        },\n"
        "                        4 => unsafe {\n"
        "                            MultiStagePrintClass::Update(\n"
        "                                &mut *(__obj as *mut MultiStagePrintClass),\n"
        "                            )\n"
        "                        },\n"
        "                        5 => unsafe {\n"
        "                            ScoreScaleClass::Update(&mut *(__obj as *mut ScoreScaleClass))\n"
        "                        },\n"
        "                        _ => {}\n"
        "                    }\n"
        "                }"
    )
    text = replace_once(text, old_call, new_call, "the Animate_Score_Objs virtual call")

    # Comparisons of a derived `self` against the base-typed ScoreObjs
    # slots cast to the base pointer (the flattened layout is identical).
    text = re.sub(
        r"== \(self as \*mut (ScorePrintClass|MultiStagePrintClass|ScoreScaleClass)\)",
        r"== (self as *mut \1 as *mut ScoreAnimClass)", text)

    # The three direct `ScoreObjs[i] = new ScoreTimeClass(...)` stores cast
    # the derived allocation to the base pointer.
    text, count = re.subn(
        r"(let mut __p: \*mut ScoreTimeClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\n\s+ScoreTimeClass::construct\([^;]*;\n\s+)__p(\n\s+\};)",
        r"\1__p as *mut ScoreAnimClass\2", text)
    if count != 3:
        raise SystemExit(
            "patch_score_td_output: expected three direct ScoreTimeClass "
            "stores, found %d" % count)

    # Alloc_Object stores through the base pointer; make it generic over
    # the derived allocation and cast at the store.
    text = replace_once(
        text,
        "pub unsafe fn Alloc_Object_59(mut obj: *mut ScoreAnimClass) -> i32 {",
        "pub unsafe fn Alloc_Object_59<T>(mut obj: *mut T) -> i32 {",
        "the Alloc_Object signature")
    text = replace_once(
        text,
        "(*ScoreObjs_39_get_mut())[(i) as usize] = obj;",
        "(*ScoreObjs_39_get_mut())[(i) as usize] = obj.cast::<ScoreAnimClass>();",
        "the Alloc_Object store")

    # `++Stage` / `--delay` on scalar fields: cpp2rust emits an outer
    # dereference the scalar prefix helpers do not need (PrefixDeref).
    text, count = re.subn(
        r"\(\*([A-Za-z0-9_.]+)\.prefix_(inc|dec)\(\)\)",
        r"\1.prefix_\2_deref()", text)
    if count == 0:
        raise SystemExit("patch_score_td_output: no scalar prefix dereference found")
    text, count = re.subn(
        r"\(\*(\(\*InfantryMan_48_get_mut\(\)\)\[[^\]]+\]\s*\.(?:delay|stage))\s*\.prefix_(inc|dec)\(\)\)",
        r"\1.prefix_\2_deref()", text)
    if count == 0:
        raise SystemExit("patch_score_td_output: no InfantryMan prefix dereference found")

    # The translator's static-destructor registrations have empty bodies
    # here (TextBlitClass's shipped destructor is empty); drop the calls.
    text, removed = re.subn(
        r"\n\s*register_static_destructor\(\|\| \{\s*\}\);", "", text)
    if removed == 0:
        raise SystemExit("patch_score_td_output: no register_static_destructor call to remove")
    if "register_static_destructor" in text:
        raise SystemExit("patch_score_td_output: a register_static_destructor call survived")

    # TextBlitClass is not Copy; the init-globals deref only forces it.
    text = replace_once(
        text,
        "    *BlitList_31_get();\n",
        "    let _ = BlitList_31_get();\n",
        "the BlitList init-globals deref")

    # 4a. The Fade_Palette_To callback value before the name rewrite.
    text = text.replace("Some(Call_Back_78)", "Some(crate::rec_call_back)")

    # 4b. Foreign globals through the crate accessors.
    for generated, accessor in GLOBAL_ACCESSORS.items():
        pattern = re.compile(
            r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&\s*raw mut %s\s*,?\s*\)\)" % generated)
        text, count = pattern.subn("(*crate::%s())" % accessor, text)
        if count == 0:
            raise SystemExit(
                "patch_score_td_output: no access to the foreign global %s"
                % generated)

    # The two `GraphicViewPortClass* _dest = &SysMemPage` bindings cast the
    # flattened buffer pointer to the base pointer explicitly.
    text, count = re.subn(
        r"let (_dest): \*mut GraphicViewPortClass =\s*&mut \(\*crate::(\w+)\(\)\);",
        r"let \1: *mut GraphicViewPortClass = crate::\2() as *mut GraphicViewPortClass;",
        text)
    if count != 2:
        raise SystemExit(
            "patch_score_td_output: expected two _dest bindings, found %d" % count)

    # 4c. Foreign free functions and methods onto the crate recorders.
    for generated, replacement in FREE_FUNCTIONS.items():
        text, count = re.subn(r"\b%s\(" % generated, "crate::%s(" % replacement, text)
        if count == 0:
            raise SystemExit(
                "patch_score_td_output: no call to the foreign function %s"
                % generated)
    for generated, replacement in METHODS.items():
        text, count = re.subn(r"%s\(" % re.escape(generated),
                              "crate::%s(" % replacement, text)
        if count == 0:
            raise SystemExit(
                "patch_score_td_output: no call to the foreign method %s"
                % generated)

    # 4d. The hall-of-fame file's method-syntax calls on the local `file`.
    for method, replacement in (("Open", "file_open"), ("Close", "file_close"),
                                ("Read", "file_read"), ("Write", "file_write"),
                                ("Is_Available", "file_is_available")):
        text, count = re.subn(r"\bfile\.%s\(" % method,
                              "crate::%s(&raw mut file, " % replacement, text)
        if count == 0:
            raise SystemExit(
                "patch_score_td_output: no file.%s call" % method)
    # file_close takes no second argument; drop the trailing ", " it gained.
    text = re.sub(r"crate::file_close\(&raw mut file, \)", "crate::file_close(&raw mut file)", text)

    # Nothing foreign may remain unrouted.
    leftovers = [name for name in list(GLOBAL_ACCESSORS) + list(FREE_FUNCTIONS)
                 if re.search(r"\b%s\b" % name, text)]
    if leftovers:
        raise SystemExit(
            "patch_score_td_output: unrouted foreign names remain: %s"
            % ", ".join(leftovers))
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_score_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src = Path(sys.argv[1]).read_text()
    Path(sys.argv[2]).write_text(patch(src))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
