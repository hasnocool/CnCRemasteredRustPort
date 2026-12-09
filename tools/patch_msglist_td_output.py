#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``MessageListClass``
translation needs.

``TIBERIANDAWN/MSGLIST.CPP`` is measured at 358 own live lines: the message
list, its constructor/destructor/``Init``, the duplicate and multi-segment
merge in ``Add_Message``, the edit line, the timeout sweep in ``Manage``, the
key handling in ``Input``, ``Draw``, ``Num_Messages`` and ``Set_Width``. The
gadget closure is supplied by ``msgliststub.h`` (``GadgetClass`` with the
shipped ``LinkClass`` list folded in, ``TextLabelClass``, ``TimerClass``,
``Keyboard::To_ASCII``, the constants) and ``msgliststub.cpp`` (the label
constructor and ``Draw_Me`` body-verbatim from ``TXTLABEL.CPP``, the renderers
as recorders, and ``cnc_draw_one``, the one virtual dispatch the list needs).
That TU is translated with the module, so the Rust side owns the same state.

What the translation still needs:

1. **The constructor and destructor.** cpp2rust lowers both into
   ``DefaultConstructibleUnsafe``/``DestructibleUnsafe`` impls, and the
   normaliser drops those with the rest of its runtime. Both bodies are
   restored from the shipped source (``MSGLIST.CPP:71-89,109-112``), so a
   fresh list marks every static buffer available exactly as shipped and a
   dropped list empties itself through ``Init(0,0,0,0,0)``.
2. **The base is flattened, not dropped.** ``TextLabelClass`` inherits the
   ``GadgetClass`` links and geometry; the normaliser hoists the fields but
   the constructor keeps only the label's own initialisers. The shipped
   ``GadgetClass(x, y, 1, 1, 0, 0)`` base call is restored
   (``TIBERIANDAWN/TXTLABEL.CPP:55-72``, ``GADGET.CPP:101-117``).
3. **The recursive base call.** The translated ``TextLabelClass::Draw_Me``
   calls ``self.Draw_Me(forced)``, which is itself; the shipped call is the
   base body (``TIBERIANDAWN/GADGET.CPP:383-391``).
4. **The raw-pointer upcasts.** cpp2rust leaves ``TextLabelClass *`` where the
   shipped ``GadgetClass *`` parameter is expected: the three ``Remove``
   calls, the five ``Get_Next`` calls, ``Add_Tail`` and ``Draw_All``. Each is
   rebound with the upcast the C++ side performs implicitly.
5. **The empty vararg read.** The edit-line redraw calls
   ``Fancy_Text_Print(TXT_NONE, ...)`` with no vararg (``MSGLIST.CPP:706``);
   the recorder guards the read in ``msgliststub.cpp`` and the translation
   mirrors that guard. The shape is asserted so the empty call can never read
   an empty slice.
6. **Stable names for the ABI.** The translated record and tick statics carry
   per-TU numeric suffixes; the crate wrapper must not depend on them, so
   stable aliases are appended.

Usage: patch_msglist_td_output.py IN.rs OUT.rs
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
        (&raw mut (*this).EditLabel).write(std::ptr::null_mut());
        (&raw mut (*this).EditBuf).write(std::ptr::null_mut());
        (&raw mut (*this).EditCurPos).write(0_i32);
        (&raw mut (*this).EditInitPos).write(0_i32);
        let mut i: i32 = 0_i32;
        (*this).MessageList = std::ptr::null_mut();
        (*this).MessageX = 0;
        (*this).MessageY = 0;
        (*this).MaxMessages = 0;
        (*this).MaxChars = 0;
        (*this).Height = 0;
        (*this).EditLabel = std::ptr::null_mut();
        (*this).EditBuf = std::ptr::null_mut();
        (*this).EditCurPos = 0;
        (*this).EditInitPos = 0;
        i = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                (*BufferAvail_3_get_mut())[(i) as usize] = (1 as c_char);
            }
            i.postfix_inc();
        }
    }
pub unsafe fn destroy(this: *mut Self) {
        (unsafe { MessageListClass::Init(this, 0, 0, 0, 0, 0) });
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
            "patch_msglist_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_n(text: str, old: str, new: str, expected: int, what: str) -> str:
    count = text.count(old)
    if count != expected:
        raise SystemExit(
            "patch_msglist_td_output: %s occurs %d times, expected %d"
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
    raise SystemExit("patch_msglist_td_output: unbalanced block %s" % header)


def make_public(text: str, struct: str, names) -> str:
    start, end = block(text, "impl %s {" % struct)
    body = text[start:end]
    for name in names:
        body, n = re.subn(
            r"(?m)^(?:pub )?unsafe fn %s\(" % re.escape(name),
            "pub unsafe fn %s(" % name, body)
        if n != 1:
            raise SystemExit(
                "patch_msglist_td_output: `%s::%s` is missing or duplicated"
                % (struct, name))
    return text[:start] + body + text[end:]


def make_fields_pub(text: str, struct: str) -> str:
    start, end = block(text, "pub struct %s {" % struct)
    body = text[start:end]
    body = re.sub(r"(?m)^(\s+)(\w+)(\s*:)", r"\1pub \2\3", body)
    body = body.replace("pub pub ", "pub ")
    return text[:start] + body + text[end:]


def assert_shape(text: str) -> None:
    for struct in ("GadgetClass", "TextLabelClass", "CNC_Msg_Record",
                   "MessageListClass"):
        if text.count("pub struct %s {" % struct) != 1:
            raise SystemExit(
                "patch_msglist_td_output: `%s` is missing or duplicated" % struct)

    for needle, count, why in (
            ("pub unsafe fn Init(", 1, "the initialiser"),
            ("pub unsafe fn Add_Message(", 1, "the message add"),
            ("pub unsafe fn Add_Edit(", 1, "the edit add"),
            ("pub unsafe fn Get_Edit_Buf(", 1, "the edit buffer read"),
            ("pub unsafe fn Manage(", 1, "the timeout sweep"),
            ("pub unsafe fn Input(", 1, "the key handling"),
            ("pub unsafe fn Draw(", 1, "the draw"),
            ("pub unsafe fn Num_Messages(", 1, "the count"),
            ("pub unsafe fn Set_Width(", 1, "the width setter"),
            ("pub unsafe fn construct(", 1, "the label constructor"),
            ("unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {", 2,
             "the two draw bodies"),
            ("GadgetClass::Remove(&raw mut (*txtlabel))", 3,
             "the three list removals"),
            ("GadgetClass::Get_Next(&raw const (*txtlabel))", 5,
             "the five list walks"),
            ("GadgetClass::Add_Tail(&raw mut (*txtlabel), "
             "&mut (*(*this).MessageList))", 1, "the tail addition"),
            ("GadgetClass::Draw_All(&raw mut (*(*this).MessageList), true)", 1,
             "the list draw"),
            ("self.Draw_Me(forced)", 1, "the recursive base call"),
            ("(&raw mut (*this).UserData).write(0_u32);", 1,
             "the label constructor body"),
            ("pub static MessageBuffers_2:", 1, "the message buffers"),
            ("pub static BufferAvail_3:", 1, "the buffer availability"),
            ("pub static Record_10:", 1, "the display record"),
            ("pub static TickCount_0:", 1, "the tick"),
            ("arg = args.arg::<*const c_char>();", 1, "the vararg read"),
            ("if !(text).is_null() {", 1, "the empty-vararg guard"),
            ("pub unsafe fn __cpp2rust_init_globals()", 1,
             "the global initialiser")):
        found = text.count(needle)
        if found != count:
            raise SystemExit(
                "patch_msglist_td_output: %s changed (%d, expected %d)"
                % (why, found, count))

    for field, width, shipped in (
            ("UserData", "u32", "unsigned long, pinned to 32 bits"),
            ("Style", "u16", "TextPrintType, unsigned short"),
            ("Text", r"\*mut c_char", "char *"),
            ("Color", "i32", "int"),
            ("PixWidth", "i32", "int"),
            ("Segments", "c_char", "char"),
            ("CRC", "u16", "unsigned short")):
        pattern = r"\n\s*(?:pub\s+)?%s:\s*%s," % (re.escape(field), width)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_msglist_td_output: TextLabelClass::%s is not %s (%s)"
                % (field, width, shipped))

    for needle in ("MessageList: *mut TextLabelClass,",
                   "MessageX: i32,", "MessageY: i32,", "MaxMessages: i32,",
                   "MaxChars: i32,", "Height: i32,",
                   "EditLabel: *mut TextLabelClass,", "EditBuf: *mut c_char,",
                   "EditCurPos: i32,", "EditInitPos: i32,", "Width: i32,"):
        if needle not in text:
            raise SystemExit(
                "patch_msglist_td_output: MessageListClass::%s was dropped"
                % needle.split(":")[0])


def append_stable_names(text: str) -> str:
    names = {}
    for suffix, pattern in (
            ("record_get", r"fn (CNC_Msg_Record_Get_\d+)\("),
            ("record_reset", r"fn (CNC_Msg_Record_Reset_\d+)\("),
            ("record_mut", r"fn (Record_10_get_mut)\("),
            ("tick_mut", r"fn (TickCount_0_get_mut)\(")):
        found = re.findall(pattern, text)
        if len(found) != 1:
            raise SystemExit(
                "patch_msglist_td_output: the `%s` helper is missing or duplicated"
                % suffix)
        names[suffix] = found[0]

    appendix = """
// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `msgliststub.cpp` fills and the
// tick the timeout arithmetic reads.
// ---------------------------------------------------------------------------

pub unsafe fn msglist_record_get() -> *const CNC_Msg_Record {
    %s() as *const CNC_Msg_Record
}

pub unsafe fn msglist_record_reset() {
    %s();
}

pub unsafe fn msglist_set_tick(value: i32) {
    (*%s()).Value = value;
}
""" % (names["record_get"], names["record_reset"], names["tick_mut"])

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
        text, "impl MessageListClass {\npub unsafe fn Init(",
        "impl MessageListClass {\n" + CONSTRUCTOR + "pub unsafe fn Init(",
        "the MessageListClass constructor/destructor")

    # 2. The flattened base constructor.
    text = replace_once(
        text, "        (&raw mut (*this).UserData).write(0_u32);",
        BASE_INIT + "        (&raw mut (*this).UserData).write(0_u32);",
        "the TextLabelClass base constructor")

    # 3. The recursive base call, then publish the two draw bodies.
    text = replace_once(
        text,
        "        if ((unsafe { self.Draw_Me(forced) }) != 0) {",
        "        if ((unsafe { GadgetClass::Draw_Me("
        "&mut *((self as *mut Self) as *mut GadgetClass), forced) }) != 0) {",
        "the recursive TextLabelClass::Draw_Me")
    text = make_public(text, "GadgetClass", ["Draw_Me"])
    text = make_public(text, "TextLabelClass", ["Draw_Me", "Set_Text"])

    # 4. The raw-pointer upcasts.
    text = replace_n(
        text, "GadgetClass::Remove(&raw mut (*txtlabel))",
        "GadgetClass::Remove((&raw mut (*txtlabel)) as *mut GadgetClass)",
        3, "the three list removals")
    text = replace_n(
        text, "GadgetClass::Get_Next(&raw const (*txtlabel))",
        "GadgetClass::Get_Next((&raw const (*txtlabel)) as *const GadgetClass)",
        5, "the five list walks")
    text = replace_n(
        text, "gadg = (*this).MessageList;",
        "gadg = ((*this).MessageList) as *mut GadgetClass;",
        6, "the six list-head assignments")
    text = replace_once(
        text,
        "GadgetClass::Add_Tail(&raw mut (*txtlabel), "
        "&mut (*(*this).MessageList))",
        "GadgetClass::Add_Tail((&raw mut (*txtlabel)) as *mut GadgetClass, "
        "((*this).MessageList) as *mut GadgetClass)",
        "the tail addition")
    text = replace_once(
        text,
        "GadgetClass::Draw_All(&raw mut (*(*this).MessageList), true)",
        "GadgetClass::Draw_All(((*this).MessageList) as *mut GadgetClass, true)",
        "the list draw")

    # 5. The empty-vararg guard is asserted by `assert_shape`; the stub's
    # recorder supplies it and the translation mirrors it.

    # The ABI needs the list's geometry; the fields are private to the module.
    text = make_fields_pub(text, "MessageListClass")

    # 6. Stable names.
    text = append_stable_names(text)

    dest.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
