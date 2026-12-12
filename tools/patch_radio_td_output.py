#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``RadioClass``
translation needs.

``TIBERIANDAWN/RADIO.CPP`` is 79 own live lines: the message table and the four
shipped bodies -- ``Receive_Message``, both ``Transmit_Message`` overloads and
``Limbo``. ``Debug_Dump`` is behind ``#ifdef CHEAT_KEYS``, which nothing defines,
so it is not in the unit. The base ``MissionClass`` is flattened by
``normalize_cpp2rust.py``; ``radiostub.h`` carries the reached surface and the
two inherited bodies (``OBJECT.CPP:1338-1355,1142-1173``).

What cpp2rust leaves for this pass:

1. **The two globals it cannot define.** ``GameActive`` (``FUNCTION.H:176``) and
   ``LParam`` (``FUNCTION.H:177``) are reached as undeclared ``GameActive_0`` /
   ``LParam_1``; the translation asks ``std::cell::LazyCell::force_mut`` for a
   ``&mut`` to each. They are defined here as plain statics and the references
   are lowered to the same ``&mut *&raw mut`` the emitted ``LazyCell`` form
   expanded to. ``LParam`` is the host ``long`` the C++ stub's declaration
   carries, so both sides pass an eight-byte ``param``; nothing in the reached
   bodies writes it -- it is only forwarded.
2. **The upcast the C++ compiler made implicit.** ``Contact_With_Whom`` returns
   ``TechnoClass *``; cpp2rust emits the two classes as unrelated structs, so
   the assignment back to ``RadioClass *`` needs the cast the inherited
   relationship used to supply.
3. **The shipped inline constructor.** The normaliser drops cpp2rust's
   ``DefaultConstructibleUnsafe`` impl, so ``RadioClass(void)`` -- no contact,
   ``LastMessage`` = ``RADIO_STATIC`` -- is re-emitted.
4. **Visibility**: the translator emits the devirtualised methods as private
   ``&mut self`` methods and the two contact fields private. The crate's wrapper
   drives them, so they are made ``pub``.

Before rewriting anything it asserts the shipped shape: the flattened struct and
its seven fields in order, the four methods, the two inherited bodies, the
array bound ``RADIO_COUNT`` = 35 and every enumerator value, and that the
message table carries 33 strings over that bound 35 -- the shipped initialiser
leaves ``RADIO_NEED_REPAIR`` and ``RADIO_ON_DEPOT`` null, which is a real part of
the table and not a transcription slip.

Usage: patch_radio_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = ("Strength", "IsInLimbo", "IsToDisplay", "MarkCalls",
          "LastMessage", "Radio")

CONSTRUCT = '''
// `RadioClass(void)` from the shipped header: no radio contact and
// `LastMessage` at `RADIO_STATIC`. The flattened `MissionClass` fields are the
// zeroing constructor's -- `Strength` 0, both flags clear, no `Mark` calls.
impl RadioClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).LastMessage = RadioMessageType_RADIO_STATIC;
        (*this).Radio = std::ptr::null_mut();
    }
}
'''

GLOBALS = '''
// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
// ---------------------------------------------------------------------------

/// `FUNCTION.H:176`'s `GameActive`, which gates the flattened
/// `ObjectClass::Limbo` guard.
pub static mut GameActive_0: bool = false;

/// `FUNCTION.H:177`'s `LParam`, the default argument of the second
/// `Transmit_Message` overload. The shipped Win32 `long` is four bytes and the
/// host's is eight; nothing in the reached bodies writes it -- it is forwarded
/// by reference and the receiver ignores it -- so the width is not observable.
pub static mut LParam_1: i32 = 0;
'''


def assert_shape(text: str) -> None:
    if "pub struct RadioClass {" not in text:
        raise SystemExit("patch_radio_td_output: the RadioClass struct is missing")

    start = text.index("pub struct RadioClass {")
    end = text.index("\n}", start)
    body = text[start:end]
    found = re.findall(r"\n\s*(?:pub )?(\w+):", body)
    if tuple(found) != FIELDS:
        raise SystemExit(
            "patch_radio_td_output: the flattened struct is %r, expected the "
            "shipped %r (base fields first, then LastMessage, Radio)"
            % (tuple(found), FIELDS))

    # The four devirtualised members, and the two inherited bodies.
    if text.count("unsafe fn Receive_Message(\n        &mut self,") != 1:
        raise SystemExit(
            "patch_radio_td_output: `RadioClass::Receive_Message` is missing or "
            "duplicated")
    for method in ("Transmit_Message_7", "Transmit_Message_8"):
        if text.count("unsafe fn %s(" % method) != 1:
            raise SystemExit(
                "patch_radio_td_output: `%s` is missing or duplicated" % method)
    if text.count("unsafe fn Limbo(&mut self)") != 1:
        raise SystemExit("patch_radio_td_output: `RadioClass::Limbo` is missing")
    if text.count("unsafe fn Receive_Message(\n        this: *mut Self,") != 1:
        raise SystemExit(
            "patch_radio_td_output: the flattened base `Receive_Message` is missing")
    if text.count("unsafe fn Limbo(this: *mut Self)") != 1:
        raise SystemExit(
            "patch_radio_td_output: the flattened base `Limbo` is missing")
    if text.count("pub unsafe fn Mark(") != 1:
        raise SystemExit("patch_radio_td_output: the recorded `Mark` is missing")

    # The enumerator values the live bodies compare against, and the bound.
    values = {"RADIO_STATIC": 0, "RADIO_ROGER": 1, "RADIO_HELLO": 2,
              "RADIO_OVER_OUT": 3, "RADIO_NEGATIVE": 10, "RADIO_REDRAW": 13,
              "RADIO_COUNT": 35}
    for name, value in values.items():
        if "pub const RadioMessageType_%s: RadioMessageType = %d;" % (name, value) not in text:
            raise SystemExit(
                "patch_radio_td_output: `%s` is not the shipped %d"
                % (name, value))
    if "pub const MarkType_MARK_UP: MarkType = 0;" not in text:
        raise SystemExit("patch_radio_td_output: `MARK_UP` is not 0")
    if "pub const MarkType_MARK_CHANGE: MarkType = 2;" not in text:
        raise SystemExit("patch_radio_td_output: `MARK_CHANGE` is not 2")

    # The message table: 35 slots, 33 strings, the last two null. This is the
    # shipped initialiser, not a truncated transcription.
    init = text[text.index("unsafe fn __static_init_Messages_2()"):]
    init = init[:init.index("\n}")]
    if init.count(".as_ptr()") != 33:
        raise SystemExit(
            "patch_radio_td_output: the message table carries %d strings, the "
            "shipped initialiser carries 33" % init.count(".as_ptr()"))
    if init.count("std::ptr::null()") != 2:
        raise SystemExit(
            "patch_radio_td_output: the message table does not end with the "
            "shipped two null slots")
    if '[*const c_char; 35]' not in text:
        raise SystemExit(
            "patch_radio_td_output: the table is not bound at RADIO_COUNT 35")
    if 'c"hisssss"' not in init or 'c"Fancy a little fisticuffs, eh?"' not in init:
        raise SystemExit(
            "patch_radio_td_output: the first or last shipped message is gone")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # The two contact fields, read and written by the crate's wrapper.
    for field in ("LastMessage", "Radio"):
        if re.search(r"\n    %s: " % re.escape(field), text) is None:
            raise SystemExit(
                "patch_radio_td_output: the field `%s` is not in the shipped "
                "position any more" % field)
        text = re.sub(r"\n    %s: " % re.escape(field),
                      "\n    pub %s: " % field, text, count=1)

    # The devirtualised `&mut self` methods are driven from outside
    # `generated`. The flattened base bodies take `this: *mut Self` and are
    # already `pub`; matching on the receiver keeps them untouched.
    rewrites = (
        ("unsafe fn Receive_Message(\n        &mut self,",
         "pub unsafe fn Receive_Message(\n        &mut self,"),
        ("unsafe fn Transmit_Message_7(",
         "pub unsafe fn Transmit_Message_7("),
        ("unsafe fn Transmit_Message_8(",
         "pub unsafe fn Transmit_Message_8("),
        ("unsafe fn Limbo(&mut self)",
         "pub unsafe fn Limbo(&mut self)"),
    )
    for old, new in rewrites:
        if old not in text:
            raise SystemExit(
                "patch_radio_td_output: %r is not in the shape this pass "
                "rewrites" % old)
        text = text.replace(old, new, 1)

    # The implicit upcast the C++ compiler supplied (`TechnoClass` derives
    # `RadioClass` in `TECHNO.H:51`).
    upcast = ("to = (unsafe { RadioClass::Contact_With_Whom("
              "(self as *mut RadioClass).cast_const()) });")
    if upcast not in text:
        raise SystemExit(
            "patch_radio_td_output: the `Contact_With_Whom` assignment is not "
            "the shape this pass casts")
    text = text.replace(
        upcast,
        "to = (unsafe { RadioClass::Contact_With_Whom("
        "(self as *mut RadioClass).cast_const()) }) as *mut RadioClass;", 1)

    # The base bodies take `*mut MissionClass`; the C++ compiler supplied the
    # upcast from the derived `this`, and the flattened struct's prefix is the
    # base, so the cast is layout-preserving.
    base_receive = "MissionClass::Receive_Message((self as *mut RadioClass)"
    if text.count(base_receive) != 2:
        raise SystemExit(
            "patch_radio_td_output: the two base `Receive_Message` calls are not "
            "the shape this pass casts")
    text = text.replace(
        base_receive,
        "MissionClass::Receive_Message((self as *mut RadioClass) as *mut MissionClass",)
    base_limbo = "MissionClass::Limbo((self as *mut RadioClass))"
    if text.count(base_limbo) != 1:
        raise SystemExit(
            "patch_radio_td_output: the base `Limbo` call is not the shape this "
            "pass casts")
    text = text.replace(
        base_limbo,
        "MissionClass::Limbo((self as *mut RadioClass) as *mut MissionClass)")

    # The globals: lower the `LazyCell::force_mut` request to the plain static.
    for name in ("GameActive_0", "LParam_1"):
        old = "std::cell::LazyCell::force_mut(&mut *&raw mut %s)" % name
        if old not in text:
            raise SystemExit(
                "patch_radio_td_output: the translation no longer asks "
                "`force_mut` for `%s`" % name)
        text = text.replace(old, "(&mut *&raw mut %s)" % name)
    # Pinned `long` is i32: the `*mut i32` parameter wants a raw pointer,
    # not the `&mut i32` the generic lowering leaves.
    if "(&mut *&raw mut LParam_1)" not in text:
        raise SystemExit(
            "patch_radio_td_output: the lowered `LParam_1` reference is missing")
    text = text.replace("(&mut *&raw mut LParam_1)", "&raw mut LParam_1")

    # The shipped inline constructor, unless the translation already has one.
    if "fn construct(" not in text:
        text = text.rstrip("\n") + "\n" + CONSTRUCT

    if "pub static mut GameActive_0" not in text:
        text = text.rstrip("\n") + "\n" + GLOBALS

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_radio_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_radio_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
