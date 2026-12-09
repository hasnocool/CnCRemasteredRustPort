#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ControlClass``
translation needs.

``TIBERIANDAWN/CONTROL.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is **35 own live lines** -- the
constructor, ``Action``, ``Make_Peer``, ``Get_ID`` and ``Draw_Me`` -- and the
two ``*Class`` names it reaches are ``ControlClass`` (the module) and its base
``GadgetClass``. The base is supplied by ``controlstub.h`` de-virtualised the
way ``checkboxstub.h`` de-virtualises ``ToggleClass`` for the sibling checkbox:
the shipped constructor, ``Action``, ``Draw_Me``, ``Sticky_Process`` and
``Get_ID``, plus the recorded ``Peer_To_Peer`` body and the ``StuckOn``
pointer in ``controlstub.cpp``.

**The flags, the pseudo-key and the notification order are the whole risk.**
``LEFTPRESS`` is 1, ``LEFTRELEASE`` 4, ``RIGHTPRESS`` 16, ``KN_NONE`` 0 and
``KN_BUTTON`` 0x8000. The module notifies its peer *before* it writes the key
(``CONTROL.CPP:106`` precedes ``:108-116``), so the peer sees the incoming
key; a carried-over Red Alert order would still compile and still act, which is
why every value and the order are asserted here and pinned by the harness.

What the translation still needs:

1. **The constructor.** cpp2rust emits ``ControlClass::construct`` as the two
   derived-field initialisations only; the shipped base initialisation
   (``: GadgetClass(x, y, w, h, flags, sticky)`` from ``CONTROL.CPP:70-74``)
   is restored, which in the stub also runs the gadget field initialisation
   and the sticky mask.
2. **The qualified base calls.** The raw translation spells the shipped
   ``GadgetClass::Draw_Me(forced)`` and ``GadgetClass::Action(flags, key)`` as
   unqualified ``self.`` calls inside ``ControlClass``'s own methods --
   infinite recursion once the base is flattened. Both are rebound to the base
   methods over the identical flattened layout.
3. **The Peer field and the methods.** The peer pointer is published so the
   crate wrapper can link a peer, and the five reached methods are made
   ``pub``; the wrapper and the parity tests drive them.
4. **Stable statics.** The lowered ``StuckOn`` and peer-record statics carry
   cpp2rust's per-TU names. Stable helpers are appended so the crate wrapper
   can reset and read them without depending on those names.

Usage: patch_control_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GADGET_FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled",
)

CONTROL_FIELDS = GADGET_FIELDS + ("ID", "Peer")

CONSTRUCT_OLD = """    ) {
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).ID = id;
        (*this).Peer = std::ptr::null_mut();
    }"""

CONSTRUCT_NEW = """    ) {
        // `ControlClass(unsigned id, int x, int y, int w, int h, unsigned
        // flags, int sticky) : GadgetClass(x, y, w, h, flags, sticky)` from
        // `CONTROL.CPP:70-74`; the flattened layout is identical.
        GadgetClass::construct(
            this as *mut ControlClass as *mut GadgetClass,
            x,
            y,
            w,
            h,
            flags,
            sticky,
        );
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).ID = id;
        (*this).Peer = std::ptr::null_mut();
    }"""

BASE_DRAW_OLD = "return (unsafe { self.Draw_Me(forced) });"
BASE_DRAW_NEW = (
    "return (unsafe { GadgetClass::Draw_Me("
    "&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });"
)

BASE_ACTION_OLD = "return (unsafe { self.Action(flags, key) });"
BASE_ACTION_NEW = (
    "return (unsafe { GadgetClass::Action("
    "&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });"
)

APPENDIX = """
// ---------------------------------------------------------------------------
// Stable names for the lowered C++ statics. cpp2rust numbers globals per
// translation unit, and the crate wrapper must not depend on those numbers.
// The state is the shipped `GADGET.CPP:64` sticky pointer and the peer
// notification recorder in `controlstub.cpp`.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_control_peer_get() -> *const CNC_Control_PeerRecord {
    %s()
}

pub unsafe fn cnc_control_peer_reset() {
    %s()
}

pub unsafe fn cnc_control_stuck_reset() {
    %s()
}

pub unsafe fn cnc_control_stuck_get() -> *mut GadgetClass {
    %s() as *mut GadgetClass
}
"""


def struct_body(text: str, name: str) -> str:
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    return text[start:end]


def assert_shape(text: str) -> None:
    for name in ("GadgetClass", "ControlClass", "CNC_Control_PeerRecord"):
        if text.count("pub struct %s {" % name) != 1:
            raise SystemExit(
                "patch_control_td_output: the `%s` struct is missing or duplicated"
                % name)

    body = struct_body(text, "GadgetClass")
    for field in GADGET_FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_control_td_output: the gadget field `%s` is missing" % field)
    if len(re.findall(r"\n\s*pub \w+\s*:", body)) != len(GADGET_FIELDS):
        raise SystemExit(
            "patch_control_td_output: GadgetClass does not carry exactly the "
            "eight flattened fields")

    body = struct_body(text, "ControlClass")
    for field in CONTROL_FIELDS:
        if re.search(r"\n\s*(?:pub )?%s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_control_td_output: the control field `%s` is missing" % field)
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != len(CONTROL_FIELDS):
        raise SystemExit(
            "patch_control_td_output: ControlClass does not carry exactly the "
            "ten flattened fields")

    for needle, why in (
            ("(*key) = (((self.ID) | (32768_u32)) as i32);",
             "KN_BUTTON is not the shipped 0x8000"),
            ("(*key) = 0;", "KN_NONE is not the shipped 0"),
            ("(*this).Flags |= (((1) | (4)) as u32);",
             "the constructor's sticky mask is not LEFTPRESS|LEFTRELEASE"),
            ("((flags) & (1_u32)) != 0", "the LEFTPRESS mask is not the shipped 1"),
            ("((flags) & (4_u32)) != 0", "the LEFTRELEASE mask is not the shipped 4")):
        if needle not in text:
            raise SystemExit("patch_control_td_output: " + why)

    if text.count(CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_control_td_output: the ControlClass constructor shape changed")
    if text.count(BASE_DRAW_OLD) != 1:
        raise SystemExit(
            "patch_control_td_output: the base `GadgetClass::Draw_Me` call is "
            "missing or duplicated")
    if text.count(BASE_ACTION_OLD) != 1:
        raise SystemExit(
            "patch_control_td_output: the base `GadgetClass::Action` call is "
            "missing or duplicated")
    if text.count("(*self.Peer).Peer_To_Peer(") != 1:
        raise SystemExit(
            "patch_control_td_output: the peer notification is missing or duplicated")
    if text.count("CNC_Control_Peer_Notify_") != 2:
        raise SystemExit(
            "patch_control_td_output: the peer recorder is missing or duplicated")

    for pattern, what in (
            (r"pub unsafe fn CNC_Control_Peer_Record_Get_(\d+)\(",
             "the peer record read"),
            (r"pub unsafe fn CNC_Control_Peer_Record_Reset_(\d+)\(",
             "the peer record reset"),
            (r"pub unsafe fn CNC_Control_Stuck_Reset_(\d+)\(",
             "the sticky reset"),
            (r"pub unsafe fn CNC_Control_Stuck_Get_(\d+)\(",
             "the sticky read")):
        if re.search(pattern, text) is None:
            raise SystemExit("patch_control_td_output: " + what + " is missing")


def append_stable_helpers(text: str) -> str:
    peer_get = re.search(
        r"pub unsafe fn (CNC_Control_Peer_Record_Get_\d+)\(", text).group(1)
    peer_reset = re.search(
        r"pub unsafe fn (CNC_Control_Peer_Record_Reset_\d+)\(", text).group(1)
    stuck_reset = re.search(
        r"pub unsafe fn (CNC_Control_Stuck_Reset_\d+)\(", text).group(1)
    stuck_get = re.search(
        r"pub unsafe fn (CNC_Control_Stuck_Get_\d+)\(", text).group(1)

    helper = APPENDIX % (peer_get, peer_reset, stuck_reset, stuck_get)

    if "pub unsafe fn __cpp2rust_init_globals()" not in text:
        raise SystemExit(
            "patch_control_td_output: the global initialiser is missing")
    return text.rstrip("\n") + "\n" + helper


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace(CONSTRUCT_OLD, CONSTRUCT_NEW)
    text = text.replace(BASE_DRAW_OLD, BASE_DRAW_NEW)
    text = text.replace(BASE_ACTION_OLD, BASE_ACTION_NEW)
    text = text.replace("    Peer: *mut GadgetClass,",
                        "    pub Peer: *mut GadgetClass,")
    text = re.sub(
        r"(?m)^unsafe fn (Make_Peer|Draw_Me|Get_ID|Action|Sticky_Process|Peer_To_Peer)\(",
        r"pub unsafe fn \1(", text)

    if "self.Draw_Me(forced)" in text or "self.Action(flags, key)" in text:
        raise SystemExit(
            "patch_control_td_output: a recursive base call survived the rewrite")

    text = append_stable_helpers(text)

    # Post-state assertions: the shipped shape plus the restored base.
    for needle, why in (
            ("this as *mut ControlClass as *mut GadgetClass,",
             "the shipped base constructor is missing"),
            ("GadgetClass::Draw_Me(", "the qualified base draw is missing"),
            ("GadgetClass::Action(", "the qualified base action is missing"),
            ("pub Peer: *mut GadgetClass,", "the peer link is not published"),
            ("pub unsafe fn Make_Peer(", "Make_Peer is not published"),
            ("pub unsafe fn Get_ID(", "Get_ID is not published"),
            ("pub unsafe fn cnc_control_peer_get(", "the peer read helper is missing"),
            ("pub unsafe fn cnc_control_stuck_get(", "the sticky read helper is missing")):
        if needle not in text:
            raise SystemExit("patch_control_td_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_control_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_control_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
