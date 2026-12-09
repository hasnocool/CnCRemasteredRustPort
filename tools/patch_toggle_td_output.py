#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ToggleClass``
translation needs.

``TIBERIANDAWN/TOGGLE.CPP`` is pure gadget logic. Measured: 53 own live lines --
the constructor, ``Turn_On``, ``Turn_Off`` and the overridden ``Action``. Its
base ``ControlClass`` is supplied by ``togglestub.h`` de-virtualised, with the
shipped constructor, ``Flag_To_Redraw``, ``Sticky_Process`` and the ``Peer``-less
``Action`` transcribed; the forced-call path reaches the cursor through
``Get_Mouse_X``/``Get_Mouse_Y``.

**The flags and the key are the whole risk.** ``LEFTPRESS`` is 1,
``LEFTRELEASE`` 4, ``KN_NONE`` 0 and ``KN_BUTTON`` 0x8000, and ``ControlClass``'s
reduced ``Action`` sets ``key = ID | KN_BUTTON`` only when ``flags`` is non-zero.
A carried-over Red Alert spelling would still compile and still act, which is why
every value is asserted here before any rewrite and the harness pins the returned
key and flags on both sides.

What the translation still needs:

1. **The constructor.** cpp2rust emits ``ToggleClass::construct`` as the three
   derived-field initialisations only; the shipped base initialisation
   (``ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)`` from
   ``TOGGLE.CPP:62-67``) is restored, which in the stub also runs the
   ``Gadget`` field initialisation and the ID assignment.
2. **The flattened base calls.** The normaliser flattens ``ToggleClass``'s own
   fields into the struct but leaves ``ControlClass``'s methods on that type, so
   the translated ``self.Flag_To_Redraw()`` / ``self.Sticky_Process(flags)`` do
   not resolve. Two forwarding methods over the identical prefix are emitted.
3. **The qualified base call.** The raw translation spells the shipped
   ``ControlClass::Action(flags, key)`` as ``self.Action(flags, key)`` inside
   ``ToggleClass``'s own ``Action`` -- infinite recursion once the base is
   flattened. Both call sites are rebound to the base method.
4. **The published methods.** ``Turn_On``, ``Turn_Off`` and ``Action`` are made
   ``pub``; the wrapper and the parity tests drive them.
5. **Stable statics.** The lowered ``StuckOn`` and cursor globals carry
   cpp2rust's per-TU numeric suffixes. Stable helpers are appended so the crate
   wrapper can place the cursor and read the sticky pointer without depending
   on those numbers.

Usage: patch_toggle_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = (
    "ID", "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled",
    "IsPressed", "IsOn", "IsToggleType",
)

CONSTRUCT_OLD = (
    "    ) {\n"
    "        (&raw mut (*this).IsPressed).write(0_u32);"
)
CONSTRUCT_NEW = """    ) {
        // `ToggleClass(unsigned id, int x, int y, int w, int h)`
        //   : ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)
        // from `TOGGLE.CPP:62-67`; the flattened layout is identical.
        ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, 5_u32, 1);
        (&raw mut (*this).IsPressed).write(0_u32);"""

SELF_ACTION_OLD = "(unsafe { self.Action(flags, key) });"
SELF_ACTION_NEW = (
    "(unsafe { ControlClass::Action("
    "&mut *(self as *mut ToggleClass as *mut ControlClass), flags, key) });"
)

FORWARDERS = """
impl ToggleClass {
    // The flattened base's two methods, reached over the identical prefix --
    // `GADGET.CPP:668-671` and `GADGET.CPP:691-700` through the stub.
    unsafe fn Flag_To_Redraw(&mut self) {
        ControlClass::Flag_To_Redraw(&mut *(self as *mut ToggleClass as *mut ControlClass));
    }

    unsafe fn Sticky_Process(&mut self, flags: u32) {
        ControlClass::Sticky_Process(
            &mut *(self as *mut ToggleClass as *mut ControlClass),
            flags,
        );
    }
}
"""


def assert_shape(text: str) -> None:
    if text.count("pub struct ControlClass {") != 1:
        raise SystemExit("patch_toggle_td_output: the ControlClass struct is missing or duplicated")
    if text.count("pub struct ToggleClass {") != 1:
        raise SystemExit("patch_toggle_td_output: the ToggleClass struct is missing or duplicated")

    start = text.index("pub struct ToggleClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field in FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_toggle_td_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*pub \w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_toggle_td_output: ToggleClass does not carry exactly the "
            "twelve flattened fields")

    for needle, why in (
            ("(1_u32)) != 0)", "the LEFTPRESS mask is not the shipped 1"),
            ("(4_u32)) != 0)", "the LEFTRELEASE mask is not the shipped 4"),
            ("flags &= (!1 as u32);", "the LEFTPRESS clear is missing"),
            ("flags &= (!4 as u32);", "the LEFTRELEASE clear is missing"),
            ("(*key) = (((self.ID) | (32768_u32)) as i32);",
             "KN_BUTTON is not the shipped 0x8000"),
            ("(*key) = 0;", "KN_NONE is not the shipped 0"),
            ("(*this).Flags |= (((1) | (4)) as u32);",
             "the constructor's sticky mask is not LEFTPRESS|LEFTRELEASE"),
            ("self.IsOn = (((self.IsOn as i32) == (false as i32)) as u32);",
             "the toggle is not the shipped IsOn == false")):
        if needle not in text:
            raise SystemExit("patch_toggle_td_output: " + why)

    if text.count(CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_toggle_td_output: the ToggleClass constructor shape changed")
    if text.count(SELF_ACTION_OLD) != 2:
        raise SystemExit(
            "patch_toggle_td_output: the qualified base `Action` call is "
            "missing or duplicated")
    if text.count("self.Flag_To_Redraw()") != 5:
        raise SystemExit(
            "patch_toggle_td_output: the base `Flag_To_Redraw` calls changed")
    if text.count("self.Sticky_Process(flags)") != 2:
        raise SystemExit(
            "patch_toggle_td_output: the base `Sticky_Process` call changed")

    statics = re.findall(r"pub static (\w+): std::sync::OnceLock", text)
    for prefix in ("StuckOn_", "CNC_Toggle_MouseX_", "CNC_Toggle_MouseY_"):
        if len([s for s in statics if s.startswith(prefix)]) != 1:
            raise SystemExit(
                "patch_toggle_td_output: the `%s` static is missing or duplicated"
                % prefix)


def append_stable_statics(text: str) -> str:
    stuck = re.search(r"pub static (StuckOn_\d+): std::sync::OnceLock", text).group(1)
    mouse_x = re.search(
        r"pub static (CNC_Toggle_MouseX_\d+): std::sync::OnceLock", text).group(1)
    mouse_y = re.search(
        r"pub static (CNC_Toggle_MouseY_\d+): std::sync::OnceLock", text).group(1)

    appendix = """
// ---------------------------------------------------------------------------
// Stable names for the lowered C++ statics. cpp2rust numbers globals per
// translation unit, and the crate wrapper must not depend on those numbers.
// The state is the shipped `GADGET.CPP:64` sticky pointer and the cursor the
// forced-call path reads through `WIN32LIB/MOUSE.H:114-117`.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_toggle_mouse_set(mouse_x: i32, mouse_y: i32) {
    *%s_get_mut() = mouse_x;
    *%s_get_mut() = mouse_y;
}

pub unsafe fn cnc_toggle_stuck_get() -> *mut ControlClass {
    *%s_get_mut()
}

pub unsafe fn cnc_toggle_stuck_reset() {
    *%s_get_mut() = std::ptr::null_mut();
}
""" % (mouse_x, mouse_y, stuck, stuck)

    if "pub unsafe fn __cpp2rust_init_globals()" not in text:
        raise SystemExit(
            "patch_toggle_td_output: the global initialiser is missing")
    return text.rstrip("\n") + "\n" + appendix


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace(CONSTRUCT_OLD, CONSTRUCT_NEW)
    text = text.replace(SELF_ACTION_OLD, SELF_ACTION_NEW)
    text = re.sub(r"(?m)^unsafe fn (Turn_On|Turn_Off)\(",
                  r"pub unsafe fn \1(", text)
    text = re.sub(
        r"(?m)^unsafe fn Action\(&mut self, mut flags: u32, key: \*mut i32\)",
        "pub unsafe fn Action(&mut self, mut flags: u32, key: *mut i32)", text)

    if "self.Action(flags, key)" in text:
        raise SystemExit(
            "patch_toggle_td_output: the recursive base call survived the rewrite")

    # The forwarding methods must land after the constructor edit and the
    # merged ToggleClass impl, so append them beside the statics appendix.
    text = text.rstrip("\n") + "\n" + FORWARDERS
    text = append_stable_statics(text)

    for needle, why in (
            ("ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, 5_u32, 1);",
             "the shipped sticky 5-flags constructor is missing"),
            ("ControlClass::Action(", "the qualified base call is missing"),
            ("pub unsafe fn Turn_On(", "Turn_On is not published"),
            ("pub unsafe fn Turn_Off(", "Turn_Off is not published"),
            ("pub unsafe fn Action(&mut self", "Action is not published"),
            ("pub unsafe fn cnc_toggle_mouse_set(", "the cursor helper is missing"),
            ("pub unsafe fn cnc_toggle_stuck_get(", "the sticky helper is missing")):
        if needle not in text:
            raise SystemExit("patch_toggle_td_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_toggle_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_toggle_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
