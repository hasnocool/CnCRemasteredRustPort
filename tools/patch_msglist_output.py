#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``MessageListClass``
translation needs.

``REDALERT/MSGLIST.CPP`` is the multiplayer message list: the constructor,
destructor, ``Init``, ``Reset``, ``Add_Message`` (the shipped body is mostly
``#if (0)``; the live tail calls the remastered ``On_Message`` hook),
``Get_Message``/``Get_Label``, ``Concat_Message``, the edit line, the timeout
sweep in ``Manage``, the key handling in ``Input``, ``Draw``,
``Num_Messages``, ``Set_Width``, ``Trim_Message`` and ``Compute_Y``. The
gadget closure is supplied by ``msgliststub.h`` (``GadgetClass`` with the
shipped ``LinkClass`` list folded in, ``TextLabelClass``, ``TickCount``,
``Keyboard->To_ASCII``, ``ColorRemaps``, the renderers, the constants) and
``msgliststub.cpp`` (the label constructor and ``Draw_Me`` body-verbatim from
``TXTLABEL.CPP``, the recorders, ``cnc_draw_one``, ``On_Message``). That TU is
translated with the module, so the Rust side owns the same state.

What the translation still needs:

1. **The constructor and destructor.** cpp2rust lowers both into
   ``DefaultConstructibleUnsafe``/``DestructibleUnsafe`` impls, and the
   normaliser drops those with the rest of its runtime. Both bodies are
   restored from the shipped source (``MSGLIST.CPP:71-89,109-112``), so a
   fresh list marks every buffer available exactly as shipped and a dropped
   list empties itself through ``Init(0,...,0,640)``.
2. **The base is flattened, not dropped.** ``TextLabelClass`` inherits the
   ``GadgetClass`` links and geometry; the normaliser hoists the fields but
   the constructor keeps only the label's own initialisers. The shipped
   ``GadgetClass(x, y, 1, 1, 0, 0)`` base call is restored
   (``TXTLABEL.CPP:55-72``, ``GADGET.CPP:101-117``).
3. **The recursive base call.** The translated ``TextLabelClass::Draw_Me``
   calls ``self.Draw_Me(forced)``, which is itself; the shipped call is the
   base body (``GADGET.CPP:383-391``).
4. **The raw-pointer upcasts.** cpp2rust leaves ``TextLabelClass *`` where the
   shipped ``GadgetClass *`` parameter is expected: the four ``Remove``
   calls, the seven ``Get_Next`` calls, the five ``Set_Focus`` calls, the two
   ``Has_Focus`` calls and ``Draw_All``. Each is rebound with the upcast the
   C++ side performs implicitly. The three list-head assignments in
   ``Num_Messages``/``Set_Width``/``Compute_Y`` are rebound the same way.
5. **Stable names for the ABI.** The translated record and tick statics carry
   per-TU numeric suffixes; the crate wrapper must not depend on them, so
   stable aliases are appended.
6. **Published state.** The ABI needs the list's geometry and the label's
   fields, so the struct fields are made public.
7. **The overlapping shift is a ``memmove``.** ``Trim_Message`` ends with
   ``memmove(src, src + i, len - i + 1)`` (``MSGLIST.CPP:1359``), which
   overlaps by construction; cpp2rust lowers it to
   ``copy_nonoverlapping``, whose debug UB precondition check aborts.
   It is rebound to ``ptr::copy``. The preceding ``memcpy(dest, src, i)``
   keeps the non-overlapping form: every caller passes a distinct or
   null ``dest``.
8. **Clearing focus before a label is freed.** The shipped
   ``Remove_Edit``/``Init``/``Reset`` delete the edit label (and ``Init``/
   ``Reset``/``Manage``/``Add_Edit`` delete message labels) without clearing
   ``GadgetClass::Focused`` (``MSGLIST.CPP:189-192,287-290,841-843``), so the
   global dangles. The next ``Set_Focus`` then dereferences the freed label
   (``Flag_To_Redraw``/``Clear_Focus`` writes). Each translated label drop is
   preceded by ``GadgetClass::Clear_Focus`` on the label being freed, which
   is a no-op unless it holds focus. This is unobservable against the
   shipped body: ``Has_Edit_Focus`` gates on ``IsEdit``, and the only write
   the dangling dereference would make is the dead label's redraw flag.

Usage: patch_msglist_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

CONSTRUCTOR = """pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).MessageList).write(std::ptr::null_mut());
        (&raw mut (*this).MessageX).write(0_i32);
        (&raw mut (*this).MessageY).write(0_i32);
        (&raw mut (*this).MaxMessages).write(0_i32);
        (&raw mut (*this).MaxChars).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).EnableOverflow).write(0_u32);
        (&raw mut (*this).AdjustEdit).write(0_u32);
        (&raw mut (*this).IsEdit).write(0_u32);
        (&raw mut (*this).EditX).write(0_i32);
        (&raw mut (*this).EditY).write(0_i32);
        (&raw mut (*this).EditLabel).write(std::ptr::null_mut());
        (&raw mut (*this).EditCurPos).write(0_i32);
        (&raw mut (*this).EditInitPos).write(0_i32);
        (&raw mut (*this).CursorChar).write(0);
        (&raw mut (*this).OverflowStart).write(0_i32);
        (&raw mut (*this).OverflowEnd).write(0_i32);
        let mut i: i32 = 0_i32;
        (*this).MessageList = std::ptr::null_mut();
        (*this).MessageX = 0;
        (*this).MessageY = 0;
        (*this).MaxMessages = 0;
        (*this).MaxChars = 0;
        (*this).Height = 0;
        (*this).EnableOverflow = 0;
        (*this).AdjustEdit = 0;
        (*this).IsEdit = 0;
        (*this).EditX = 0;
        (*this).EditY = 0;
        (*this).EditLabel = std::ptr::null_mut();
        (*this).EditBuf[0] = (0 as c_char);
        (*this).OverflowBuf[0] = (0 as c_char);
        (*this).EditCurPos = 0;
        (*this).EditInitPos = 0;
        (*this).CursorChar = (0 as c_char);
        (*this).OverflowStart = 0;
        (*this).OverflowEnd = 0;
        i = 0;
        'loop_: while ((i) < (14)) {
            'for_body: {
                (*this).BufferAvail[(i) as usize] = (1 as c_char);
            }
            i.postfix_inc();
        }
    }
pub unsafe fn destroy(this: *mut Self) {
        (unsafe { MessageListClass::Init(this, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 640) });
    }
"""

BASE_INIT = """        GadgetClass::construct_1(
            this as *mut TextLabelClass as *mut GadgetClass,
            x, y, 1_i32, 1_i32, 0_u32, 0_i32);
"""


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_msglist_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_n(text: str, old: str, new: str, expected: int, what: str) -> str:
    count = text.count(old)
    if count != expected:
        raise SystemExit(
            "patch_msglist_output: %s occurs %d times, expected %d"
            % (what, count, expected))
    return text.replace(old, new)


def block(text: str, header: str) -> tuple:
    start = text.index(header)
    depth = 0
    for i in range(start, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return start, i + 1
    raise SystemExit("patch_msglist_output: unbalanced block %s" % header)


def replace_in_fn(text: str, fn: str, old: str, new: str, what: str) -> str:
    start, end = block(text, "unsafe fn %s(" % fn)
    body = text[start:end]
    count = body.count(old)
    if count != 1:
        raise SystemExit(
            "patch_msglist_output: %s occurs %d times in %s, expected once"
            % (what, count, fn))
    return text[:start] + body.replace(old, new, 1) + text[end:]


def make_fields_pub(text: str, struct: str) -> str:
    start, end = block(text, "pub struct %s {" % struct)
    body = text[start:end]
    body = re.sub(r"(?m)^(\s+)(\w+)(\s*:)", r"\1pub \2\3", body)
    body = body.replace("pub pub ", "pub ")
    return text[:start] + body + text[end:]


def assert_shape(text: str) -> None:
    for struct in ("RemapControlType", "KeyboardClass", "GraphicViewPortClass",
                   "GadgetClass", "TextLabelClass", "CNC_Msg_Record",
                   "MessageListClass"):
        if text.count("pub struct %s {" % struct) != 1:
            raise SystemExit(
                "patch_msglist_output: `%s` is missing or duplicated" % struct)

    for needle, count, why in (
            ("pub unsafe fn Init(", 1, "the initialiser"),
            ("pub unsafe fn Reset(", 1, "the reset"),
            ("pub unsafe fn Add_Message(", 1, "the message add"),
            ("pub unsafe fn Get_Message(", 1, "the message lookup"),
            ("pub unsafe fn Get_Label(", 1, "the label lookup"),
            ("pub unsafe fn Concat_Message(", 1, "the concatenation"),
            ("pub unsafe fn Add_Edit(", 1, "the edit add"),
            ("pub unsafe fn Remove_Edit(", 1, "the edit removal"),
            ("pub unsafe fn Get_Edit_Buf(", 1, "the edit buffer read"),
            ("pub unsafe fn Set_Edit_Color(", 1, "the edit colour"),
            ("pub unsafe fn Manage(", 1, "the timeout sweep"),
            ("pub unsafe fn Input(", 1, "the key handling"),
            ("pub unsafe fn Draw(", 1, "the draw"),
            ("pub unsafe fn Num_Messages(", 1, "the count"),
            ("pub unsafe fn Set_Width(", 1, "the width setter"),
            ("pub unsafe fn Set_Edit_Focus(", 1, "the focus setter"),
            ("pub unsafe fn Has_Edit_Focus(", 1, "the focus query"),
            ("unsafe fn Trim_Message(", 1, "the trimmer"),
            ("unsafe fn Compute_Y(", 1, "the respace"),
            ("unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {", 2,
             "the two draw bodies"),
            ("GadgetClass::Remove(&raw mut (*txtlabel))", 4,
             "the four list removals"),
            ("GadgetClass::Get_Next(&raw const (*txtlabel))", 2,
             "the two label walks"),
            ("GadgetClass::Get_Next(&raw const (*tlabel))", 1,
             "the concatenation walk"),
            ("GadgetClass::Get_Next(&raw const (*gadg))", 2,
             "the two text-label node walks"),
            ("GadgetClass::Get_Next(&raw const (*(gadg).cast_const()))", 3,
             "the three gadget node walks"),
            ("GadgetClass::Set_Focus(&raw mut (*(*this).EditLabel))", 5,
             "the five focus settings"),
            ("GadgetClass::Has_Focus(&raw mut (*(*this).EditLabel))", 2,
             "the two focus queries"),
            ("GadgetClass::Draw_All(&raw mut (*(*this).MessageList), true)", 1,
             "the list draw"),
            ("let mut __p = txtlabel;", 4,
             "the four message-label frees"),
            ("let mut __p = (*this).EditLabel;", 3,
             "the three edit-label frees"),
            ("::std::mem::drop(Box::from_raw(__p))", 7,
             "the seven label drops"),
            ("self.Draw_Me(forced)", 1, "the recursive base call"),
            ("pub static Record_17:", 1, "the display record"),
            ("pub static TickCount_2:", 1, "the tick"),
            ("pub static ColorRemaps_0:", 1, "the remap table"),
            ("pub static LogicPage_3:", 1, "the logic page"),
            ("pub unsafe fn __cpp2rust_init_globals()", 1,
             "the global initialiser")):
        found = text.count(needle)
        if found != count:
            raise SystemExit(
                "patch_msglist_output: %s changed (%d, expected %d)"
                % (why, found, count))

    for field, width, shipped in (
            ("UserData1", "u32", "unsigned long, pinned to 32 bits"),
            ("UserData2", "u32", "unsigned long, pinned to 32 bits"),
            ("Style", "u16", "TextPrintType, unsigned short"),
            ("Text", r"\*mut c_char", "char *"),
            ("Color", r"\*mut RemapControlType", "RemapControlType *"),
            ("PixWidth", "i32", "int")):
        pattern = r"\n\s*(?:pub\s+)?%s:\s*%s," % (re.escape(field), width)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_msglist_output: TextLabelClass::%s is not %s (%s)"
                % (field, width, shipped))

    for needle in ("MessageList: *mut TextLabelClass,",
                   "MessageX: i32,", "MessageY: i32,", "MaxMessages: i32,",
                   "MaxChars: i32,", "Height: i32,",
                   "EnableOverflow: u32,", "IsEdit: u32,", "AdjustEdit: u32,",
                   "EditX: i32,", "EditY: i32,",
                   "EditLabel: *mut TextLabelClass,",
                   "EditBuf: [c_char; 150],", "OverflowBuf: [c_char; 150],",
                   "EditCurPos: i32,", "EditInitPos: i32,",
                   "CursorChar: c_char,", "OverflowStart: i32,",
                   "OverflowEnd: i32,", "Width: i32,",
                   "MessageBuffers: [[c_char; 150]; 14],",
                   "BufferAvail: [c_char; 14],"):
        if needle not in text:
            raise SystemExit(
                "patch_msglist_output: MessageListClass::%s was dropped"
                % needle.split(":")[0])


def append_stable_names(text: str) -> str:
    names = {}
    for suffix, pattern in (
            ("record_get", r"fn (CNC_Msg_Record_Get_\d+)\("),
            ("record_reset", r"fn (CNC_Msg_Record_Reset_\d+)\("),
            ("record_mut", r"fn (Record_\d+_get_mut)\("),
            ("tick_mut", r"fn (TickCount_\d+_get_mut)\("),
            ("color_get", r"fn (ColorRemaps_\d+_get)\("),
            ("color_mut", r"fn (ColorRemaps_\d+_get_mut)\("),
            ("logic_mut", r"fn (LogicPage_\d+_get_mut)\("),
            ("seenbuff_mut", r"fn (SeenBuff_\d+_get_mut)\(")):
        found = re.findall(pattern, text)
        if len(found) != 1:
            raise SystemExit(
                "patch_msglist_output: the `%s` helper is missing or duplicated"
                % suffix)
        names[suffix] = found[0]

    appendix = """
// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `msgliststub.cpp` fills, the tick
// the timeout arithmetic reads, the remap table the labels point into, and
// the logic page the mouse-hide gate compares.
// ---------------------------------------------------------------------------

pub unsafe fn msglist_record_get() -> *const CNC_Msg_Record {
    %s() as *const CNC_Msg_Record
}

pub unsafe fn msglist_record_reset() {
    %s();
}

pub unsafe fn msglist_set_tick(value: u32) {
    *%s() = value;
}

pub unsafe fn msglist_color_remap(index: i32) -> u32 {
    (*%s())[index as usize].Color as u32
}

pub unsafe fn msglist_set_logic_page(visible: bool) {
    if visible {
        *%s() = (&raw mut (*%s()) as *mut GraphicViewPortClass);
    } else {
        *%s() = std::ptr::null_mut();
    }
}
""" % (names["record_get"], names["record_reset"], names["tick_mut"],
       names["color_get"], names["logic_mut"], names["seenbuff_mut"],
       names["logic_mut"])

    return text.rstrip("\n") + "\n" + appendix


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # 1. The constructor and destructor the normaliser dropped.
    text = replace_once(
        text, "impl MessageListClass {\npub unsafe fn Get_Overflow_Buf(",
        "impl MessageListClass {\n" + CONSTRUCTOR
        + "pub unsafe fn Get_Overflow_Buf(",
        "the MessageListClass constructor/destructor")

    # 2. The flattened base constructor.
    text = replace_once(
        text, "        (&raw mut (*this).UserData1).write(0_u32);",
        BASE_INIT + "        (&raw mut (*this).UserData1).write(0_u32);",
        "the TextLabelClass base constructor")

    # 3. The recursive base call.
    text = replace_once(
        text,
        "        if ((unsafe { self.Draw_Me(forced) }) != 0) {",
        "        if ((unsafe { GadgetClass::Draw_Me("
        "&mut *((self as *mut Self) as *mut GadgetClass), forced) }) != 0) {",
        "the recursive TextLabelClass::Draw_Me")

    # 4. The raw-pointer upcasts.
    text = replace_n(
        text, "GadgetClass::Remove(&raw mut (*txtlabel))",
        "GadgetClass::Remove((&raw mut (*txtlabel)) as *mut GadgetClass)",
        4, "the four list removals")
    text = replace_n(
        text, "GadgetClass::Get_Next(&raw const (*txtlabel))",
        "GadgetClass::Get_Next((&raw const (*txtlabel)) as *const GadgetClass)",
        2, "the two label walks")
    text = replace_once(
        text, "GadgetClass::Get_Next(&raw const (*tlabel))",
        "GadgetClass::Get_Next((&raw const (*tlabel)) as *const GadgetClass)",
        "the concatenation walk")
    text = replace_n(
        text, "GadgetClass::Get_Next(&raw const (*gadg))",
        "GadgetClass::Get_Next((&raw const (*gadg)) as *const GadgetClass)",
        2, "the two text-label node walks")
    text = replace_n(
        text, "GadgetClass::Get_Next(&raw const (*(gadg).cast_const()))",
        "GadgetClass::Get_Next("
        "(&raw const (*(gadg).cast_const())) as *const GadgetClass)",
        3, "the three gadget node walks")
    text = replace_n(
        text, "GadgetClass::Set_Focus(&raw mut (*(*this).EditLabel))",
        "GadgetClass::Set_Focus("
        "(&raw mut (*(*this).EditLabel)) as *mut GadgetClass)",
        5, "the five focus settings")
    text = replace_n(
        text, "GadgetClass::Has_Focus(&raw mut (*(*this).EditLabel))",
        "GadgetClass::Has_Focus("
        "(&raw mut (*(*this).EditLabel)) as *mut GadgetClass)",
        2, "the two focus queries")
    text = replace_once(
        text,
        "GadgetClass::Draw_All(&raw mut (*(*this).MessageList), true)",
        "GadgetClass::Draw_All("
        "(&raw mut (*(*this).MessageList)) as *mut GadgetClass, true)",
        "the list draw")
    for fn in ("Num_Messages", "Set_Width", "Compute_Y"):
        text = replace_in_fn(
            text, fn, "gadg = (*this).MessageList;",
            "gadg = ((*this).MessageList) as *mut GadgetClass;",
            "the list-head assignment")

    # 8. Clear focus before a label drop, so GadgetClass::Focused never
    # dangles into freed heap for the next Set_Focus to dereference.
    text = replace_n(
        text,
        "                let mut __p = txtlabel;\n"
        "                if !__p.is_null() {\n"
        "                    ::std::mem::drop(Box::from_raw(__p))",
        "                let mut __p = txtlabel;\n"
        "                if !__p.is_null() {\n"
        "                    (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });\n"
        "                    ::std::mem::drop(Box::from_raw(__p))",
        3, "the three shallow message-label frees")
    text = replace_n(
        text,
        "                    let mut __p = txtlabel;\n"
        "                    if !__p.is_null() {\n"
        "                        ::std::mem::drop(Box::from_raw(__p))",
        "                    let mut __p = txtlabel;\n"
        "                    if !__p.is_null() {\n"
        "                        (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });\n"
        "                        ::std::mem::drop(Box::from_raw(__p))",
        1, "the deep message-label free in Manage")
    text = replace_n(
        text,
        "                let mut __p = (*this).EditLabel;\n"
        "                if !__p.is_null() {\n"
        "                    ::std::mem::drop(Box::from_raw(__p))",
        "                let mut __p = (*this).EditLabel;\n"
        "                if !__p.is_null() {\n"
        "                    (unsafe { GadgetClass::Clear_Focus(__p as *mut GadgetClass) });\n"
        "                    ::std::mem::drop(Box::from_raw(__p))",
        3, "the three edit-label frees")

    # 6. Published state.
    text = make_fields_pub(text, "MessageListClass")

    # The libc shim's `sprintf` takes typed arguments, not `.into()`.
    text = replace_once(
        text, "Box::new([(name).into(), (txt).into()])",
        "Box::new([CrtArg::Str(name), CrtArg::Str(txt)])",
        "the name/text sprintf arguments")

    # The shim spells `strcat` as the bounded `strncat`.
    text, n = re.subn(
        r"cnc_strcat\(([A-Za-z_][A-Za-z0-9_]*), ([A-Za-z_][A-Za-z0-9_]*)\)",
        r"cnc_strncat(\1, \2, usize::MAX)", text)
    if n != 4:
        raise SystemExit(
            "patch_msglist_output: the `strcat` calls changed (%d, expected 4)"
            % n)
    # The overlapping shift in Trim_Message is a memmove
    # (MSGLIST.CPP:1359); ptr::copy is the overlapping copy.
    text = replace_in_fn(
        text, "Trim_Message",
        "::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)",
        "::std::ptr::copy(__tmp_6, __tmp_5, __tmp_7)",
        "the Trim_Message memmove")

    # 5. Stable names.
    text = append_stable_names(text)

    dest.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
