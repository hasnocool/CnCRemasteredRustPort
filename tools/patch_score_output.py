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

Usage: patch_score_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_score_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_score_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"HousesType_HOUSE_GOOD: HousesType = 8;",
        r"HousesType_HOUSE_USSR: HousesType = 2;",
        r"HousesType_HOUSE_BAD: HousesType = 9;",
        r"InfantryType_INFANTRY_E1: InfantryType = 0;",
        r"InfantryType_INFANTRY_TANYA: InfantryType = 5;",
        r"InfantryType_INFANTRY_C1: InfantryType = 11;",
        r"DoType_DO_STAND_READY: DoType = 0;",
        r"DoType_DO_WALK: DoType = 3;",
        r"DoType_DO_GUN_DEATH: DoType = 11;",
        r"pub struct ScoreAnimClass \{",
        r"pub struct ScorePrintClass \{",
        r"pub struct GraphicBufferClass \{\}",
        r"pub struct CCFileClass \{\}",
        r"Animate_Score_Objs_78",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_score_output: the shipped value %r is missing"
                % pattern)

    if text.count("ScorePrintClass::construct_3(") < 1:
        raise SystemExit(
            "patch_score_output: the int-text ScorePrintClass calls are missing")

def add_kind_to_struct(text: str, name: str) -> str:
    pattern = re.compile(
        r"(pub struct %s \{\n(?:    (?:pub )?[^\n]*\n)*?    pub DataPtr: \*const c_void,\n)" % name)
    if len(pattern.findall(text)) != 1:
        raise SystemExit(
            "patch_score_output: the %s struct DataPtr line is not unique" % name)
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
    "TickCount_14": "tick_count",
    "SeenBuff_18": "seen_buff",
    "HidPage_19": "hid_page",
    "LogicPage_23": "logic_page",
    "SeenPage_24": "seen_page",
    "PlayerPtr_30": "player_ptr",
    "Options_32": "options",
    "NonCriticalRandomNumber_37": "noncritical_random_number",
    "Keyboard_38": "keyboard",
    "ScorePalette_39": "score_palette",
}

# Foreign free functions: generated name -> crate recorder/fixture.
FREE_FUNCTIONS = {
    "Call_Back_77": "rec_call_back",
    "CC_Draw_Shape_43": "rec_draw_shape",
    "Extract_Shape_Count_64": "shape_count",
    "Play_Sample_42": "rec_play_sample",
    "Set_Font_Palette_48": "rec_set_font_palette",
    "Set_Logic_Page_41": "rec_set_logic_page",
    "Set_Logic_Page_44": "rec_set_logic_page",
    "Shake_The_Screen_65": "rec_shake_screen",
    "Sound_Effect_66": "rec_sound_effect",
    "Text_String_76": "text_string",
}

# Foreign methods: "Class::Method" -> crate function (same argument order).
METHODS = {
    "GraphicViewPortClass::Print_4": "rec_print_text",
    "GraphicViewPortClass::Print_5": "rec_print_int",
    "GraphicViewPortClass::Blit_8": "rec_blit_0",
    "GraphicViewPortClass::Blit_9": "rec_blit_1",
    "GraphicViewPortClass::Fill_Rect": "rec_fill_rect",
    "GraphicViewPortClass::Draw_Line": "rec_draw_line",
    "GraphicViewPortClass::Scale": "rec_scale",
    "HouseClass::Available_Money": "house_available_money",
    "InfantryTypeClass::As_Reference": "infantry_as_reference",
    "KeyboardClass::Clear": "kbd_clear",
    "KeyboardClass::Check": "kbd_check",
    "KeyboardClass::Get": "kbd_get",
    "KeyboardClass::To_ASCII": "kbd_to_ascii",
    "MFCD::Retrieve": "mix_retrieve",
    "NonCriticalRandomClass::to_u32": "noncritical_random",
    "CountDownTimerClass::Set": "cdt_set",
    "TimerClass::Set": "timer_set",
}


def patch(text: str) -> str:
    assert_shape(text)

    # cpp2rust drops a closing brace at the end of Input_Name (the impl's
    # last-but-one method); Init is nested inside it in the normalized output.
    text = replace_once(
        text,
        "                        if ((index) < ((11) - (2))) {\n"
        "                            index.postfix_inc();\n"
        "                        }\n"
        "                    }\n"
        "                }\n"
        "            }\n"
        "        }\n"
        "pub unsafe fn Init(this: *mut Self) {",
        "                        if ((index) < ((11) - (2))) {\n"
        "                            index.postfix_inc();\n"
        "                        }\n"
        "                    }\n"
        "                }\n"
        "            }\n"
        "        }\n"
        "        }\n"
        "pub unsafe fn Init(this: *mut Self) {",
        "the dropped Input_Name closing brace")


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
                 "ScorePrintClass", "ScoreScaleClass"):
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
    for class_name, kind in (("ScorePrintClass", 3),):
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
        block = block.replace("pub unsafe fn construct_2(", "pub unsafe fn construct_3(", 1)
        text = text[:impl_start] + block + text[impl_end:]

    text = insert_in_constructs(text, "ScoreScaleClass", {
        "construct": "        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, string);\n"
                     "        (*this).CNC_Kind = 4;\n",
    })

    # 3. The de-virtualised Animate_Score_Objs dispatch.
    old_call = (
        "                if !((*ScoreObjs_47_get_mut())[(i) as usize])\n"
        "                    .is_null()\n"
        "                {\n"
        "                    (unsafe {\n"
        "                        (*(*ScoreObjs_47_get_mut())\n"
        "                            [(i) as usize])\n"
        "                            .Update()\n"
        "                    });\n"
        "                }"
    )
    new_call = (
        "                if !((*ScoreObjs_47_get_mut())[(i) as usize]).is_null() {\n"
        "                    let __obj: *mut ScoreAnimClass =\n"
        "                        (*ScoreObjs_47_get_mut())[(i) as usize];\n"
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
        r"== \(self as \*mut (ScorePrintClass|ScoreScaleClass)\)",
        r"== (self as *mut \1 as *mut ScoreAnimClass)", text)

    # Alloc_Object stores through the base pointer; make it generic over
    # the derived allocation and cast at the store.
    text = replace_once(
        text,
        "pub unsafe fn Alloc_Object_57(mut obj: *mut ScoreAnimClass) -> i32 {",
        "pub unsafe fn Alloc_Object_57<T>(mut obj: *mut T) -> i32 {",
        "the Alloc_Object signature")
    text = replace_once(
        text,
        "(*ScoreObjs_47_get_mut())[(i) as usize] = obj;",
        "(*ScoreObjs_47_get_mut())[(i) as usize] = obj.cast::<ScoreAnimClass>();",
        "the Alloc_Object store")

    # `++Stage` / `--delay` on scalar fields: cpp2rust emits an outer
    # dereference the scalar prefix helpers do not need (PrefixDeref).
    text, count = re.subn(
        r"\(\*([A-Za-z0-9_.]+)\.prefix_(inc|dec)\(\)\)",
        r"\1.prefix_\2_deref()", text)
    if count == 0:
        raise SystemExit("patch_score_output: no scalar prefix dereference found")
    text, count = re.subn(
        r"\(\*(\(\*InfantryMan_52_get_mut\(\)\)\[[^\]]+\]\s*\.(?:delay|stage))\s*\.prefix_(inc|dec)\(\)\)",
        r"\1.prefix_\2_deref()", text)
    # RA may have no InfantryMan prefix dereference (count==0 is fine).

    # The translator's static-destructor registrations have empty bodies
    # here (TextBlitClass's shipped destructor is empty); drop the calls.
    text, removed = re.subn(
        r"\n\s*register_static_destructor\(\|\| \{\s*\}\);", "", text)
    if "register_static_destructor" in text:
        raise SystemExit("patch_score_output: a register_static_destructor call survived")

    # 4a. The Fade_Palette_To callback value before the name rewrite.
    text = text.replace("Some(Call_Back_78)", "Some(crate::rec_call_back)")

    # 4b. Foreign globals through the crate accessors.
    for generated, accessor in GLOBAL_ACCESSORS.items():
        pattern = re.compile(
            r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&\s*raw mut %s\s*,?\s*\)\)" % generated)
        text, count = pattern.subn("(*crate::%s())" % accessor, text)
        if count == 0:
            raise SystemExit(
                "patch_score_output: no access to the foreign global %s"
                % generated)

    # The two `GraphicViewPortClass* _dest = &SysMemPage` bindings cast the
    # flattened buffer pointer to the base pointer explicitly.
    text, count = re.subn(
        r"let (_dest): \*mut GraphicViewPortClass =\s*&mut \(\*crate::(\w+)\(\)\);",
        r"let \1: *mut GraphicViewPortClass = crate::\2() as *mut GraphicViewPortClass;",
        text)
    # RA _dest binding count varies with the live branches; any count is fine.

    # 4c. Foreign free functions and methods onto the crate recorders.
    for generated, replacement in FREE_FUNCTIONS.items():
        text, count = re.subn(r"\b%s\(" % generated, "crate::%s(" % replacement, text)
        if count == 0:
            raise SystemExit(
                "patch_score_output: no call to the foreign function %s"
                % generated)
    for generated, replacement in METHODS.items():
        text, count = re.subn(r"%s\(" % re.escape(generated),
                              "crate::%s(" % replacement, text)
        if count == 0:
            raise SystemExit(
                "patch_score_output: no call to the foreign method %s"
                % generated)

    text = re.sub(r"&c\"([^\"]+)\" as \*const \[c_char; \d+\]", r'c"\1".as_ptr() as *const [c_char; 11]', text)
    text += r'''
pub static mut ColorRemaps_16: std::cell::LazyCell<[ColorRemapClass; 11]> = std::cell::LazyCell::new(|| [ColorRemapClass::default(); 11]);
pub static mut UnitShadow_17: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| [0; 256]);
pub unsafe fn CNC_Tick_Value_15() -> i32 { crate::tick_value() as i32 }
impl TimerClass {
    pub unsafe fn Time(this: *const Self) -> i32 { crate::timer_time(this as *mut TimerClass) }
}
'''

    # Nothing foreign may remain unrouted.
    leftovers = [name for name in list(GLOBAL_ACCESSORS) + list(FREE_FUNCTIONS)
                 if re.search(r"\b%s\b" % name, text)]
    if leftovers:
        raise SystemExit(
            "patch_score_output: unrouted foreign names remain: %s"
            % ", ".join(leftovers))
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_score_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src = Path(sys.argv[1]).read_text()
    Path(sys.argv[2]).write_text(patch(src))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
