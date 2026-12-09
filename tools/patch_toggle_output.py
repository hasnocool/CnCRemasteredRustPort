#!/usr/bin/env python3
"""Post-pass the cpp2rust translation of ``REDALERT/TOGGLE.CPP``.

``tools/normalize_cpp2rust.py`` already flattens ``ControlClass``'s fields into
``ToggleClass`` and drops the duplicate trait impl. What is left is the
translator's mechanical debris, and this pass corrects exactly that, asserting
each shipped shape and value before rewriting:

1. the static ``StuckOn`` pointer has no definition in the raw output, and its
   uses are wrapped for a lazy initialiser this model does not have; define a
   plain ``static mut`` and rebind the three uses;
2. the flattened ``ToggleClass::construct`` initialises only its own three
   bits, because the base constructor body is a separate translation item;
   restore the shipped ``ControlClass(id, x, y, w, h,
   LEFTPRESS|LEFTRELEASE, true)`` call;
3. base calls pass a ``*mut ToggleClass`` where ``*mut ControlClass`` is
   required; add the explicit cast the flattening made necessary;
4. ``ControlClass::Action`` passes a pointer to a dereference to
   ``Peer_To_Peer``; pass the peer pointer itself;
5. the two mouse accessors are external in the raw output; route them onto the
   crate's recorded cursor;
6. ``Action`` is emitted private, but the wrapper and the C ABI call it.

Every shipped constant and every branch of ``Action`` is asserted verbatim
before the output is written.
"""
import re
import sys
from pathlib import Path

STUCK = "pub static mut StuckOn_1: *mut ControlClass = std::ptr::null_mut();"

BASE_CONSTRUCT = """        ControlClass::construct(
            this as *mut ToggleClass as *mut ControlClass,
            id,
            x,
            y,
            w,
            h,
            ((anon_0_LEFTPRESS as u32) | (anon_0_LEFTRELEASE as u32)),
            (true) as i32,
        );
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));"""

ACTION_SIGNATURE = ("pub unsafe fn Action(&mut self, mut flags: u32, "
                    "key: *mut KeyNumType) -> i32 {")


def count(text: str, needle: str) -> int:
    return text.count(needle)


def require(text: str, needle: str, what: str, times: int | None = None) -> None:
    found = count(text, needle)
    if found == 0:
        raise SystemExit("patch_toggle_output: the output is missing %s" % what)
    if times is not None and found != times:
        raise SystemExit(
            "patch_toggle_output: %s appears %d times, expected %d"
            % (what, found, times))


def fail(what: str) -> None:
    raise SystemExit("patch_toggle_output: %s" % what)


def main() -> int:
    source = Path(sys.argv[1])
    target = Path(sys.argv[2])
    text = source.read_text()

    # --- The shipped values, read off the stub and KEY.H. -------------------
    for constant in (
        "pub const anon_0_LEFTPRESS: anon_0 = 1;",
        "pub const anon_0_LEFTRELEASE: anon_0 = 4;",
        "pub const KeyNumType_KN_NONE: KeyNumType = 0;",
        "pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;",
    ):
        require(text, constant, repr(constant), 1)

    # --- The flattened layouts. --------------------------------------------
    base_fields = (
        "    pub X: i32,", "    pub Y: i32,",
        "    pub Width: i32,", "    pub Height: i32,",
        "    pub Flags: u32,",
        "    pub IsToRepaint: u32,", "    pub IsSticky: u32,",
        "    pub IsDisabled: u32,",
    )
    base = re.search(r"pub struct ControlClass \{(.*?)\n\}", text, re.S)
    toggle = re.search(r"pub struct ToggleClass \{(.*?)\n\}", text, re.S)
    if base is None or toggle is None:
        fail("the two class layouts are not both present")
    for field in base_fields + ("    pub ID: u32,", "    pub Peer: *mut ControlClass,"):
        require(base.group(1), field, "ControlClass field %r" % field.strip(), 1)
    for field in base_fields + (
            "    pub ID: u32,", "    pub Peer: *mut ControlClass,",
            "    pub IsPressed: u32,", "    pub IsOn: u32,",
            "    pub IsToggleType: u32,"):
        require(toggle.group(1), field, "ToggleClass field %r" % field.strip(), 1)
    if count(toggle.group(1), "    pub ") != 13:
        fail("the flattened ToggleClass does not have exactly 13 fields")
    if count(base.group(1), "    pub ") != 10:
        fail("ControlClass does not have exactly 10 fields")

    # --- The shipped Action, branch by branch. ------------------------------
    for shipped in (
        "let overbutton: bool = ((((unsafe { Get_Mouse_X_2() }) - (self.X)) < (self.Width))",
        "&& (((unsafe { Get_Mouse_Y_3() }) - (self.Y)) < (self.Height)));",
        "if !(flags != 0) {",
        "self.IsPressed = (true as u32);",
        "self.IsPressed = (false as u32);",
        "flags &= (!(anon_0_LEFTPRESS as i32) as u32);",
        "flags &= (!(anon_0_LEFTRELEASE as i32) as u32);",
        "(*key) = KeyNumType_KN_NONE;",
        "self.IsOn = (((self.IsOn as i32) == (false as i32)) as u32);",
        "return ((true) as i32);",
        "return ((false) as i32);",
    ):
        require(text, shipped, "shipped Action text %r" % shipped)
    if count(text, "ControlClass::Action(") != 2:
        fail("Action does not call the base exactly twice")
    if count(text, "ControlClass::Sticky_Process(") != 2:
        fail("Sticky_Process is not called by Action and the base Action")

    # 1. Define the sticky pointer and drop the lazy-initialiser wrapper.
    if "StuckOn_1" not in text:
        fail("the raw output does not carry StuckOn_1")
    replace = "(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_1))"
    if count(text, replace) != 3:
        fail("the StuckOn_1 uses are not the expected three lazy initialisers")
    text = text.replace(replace, "StuckOn_1")
    marker = "pub type KeyNumType = u32;"
    require(text, marker, "the KeyNumType alias", 1)
    text = text.replace(
        marker,
        marker + "\n" + STUCK,
        1)

    # 2. Restore the base constructor call.
    old_construct = """        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));"""
    require(text, old_construct, "the own-bit initialisation", 1)
    text = text.replace(old_construct, BASE_CONSTRUCT, 1)

    # 3. The flattened base calls need the explicit base pointer.
    if count(text, "(self as *mut ToggleClass)") != 7:
        fail("the flattened base calls are not the expected seven")
    text = text.replace("(self as *mut ToggleClass)",
                        "(self as *mut ToggleClass as *mut ControlClass)")
    if count(text, "(unsafe { ControlClass::Flag_To_Redraw(this) });") != 2:
        fail("Turn_On/Turn_Off do not call Flag_To_Redraw on the base pointer")
    text = text.replace(
        "(unsafe { ControlClass::Flag_To_Redraw(this) });",
        "(unsafe { ControlClass::Flag_To_Redraw(this as *mut ControlClass) });")

    # 4. Peer_To_Peer takes the peer pointer, not a pointer to a dereference.
    require(text,
            "ControlClass::Peer_To_Peer(&raw mut (*(*this).Peer), flags, key, _arg2)",
            "the peer call", 1)
    text = text.replace(
        "ControlClass::Peer_To_Peer(&raw mut (*(*this).Peer), flags, key, _arg2)",
        "ControlClass::Peer_To_Peer((*this).Peer, flags, key, _arg2)")

    # 5. Route the two mouse accessors onto the crate's recorded cursor.
    for call, routed in (("Get_Mouse_X_2()", "crate::get_mouse_x()"),
                         ("Get_Mouse_Y_3()", "crate::get_mouse_y()")):
        require(text, call, "the %s call" % call, 1)
        text = text.replace(call, routed)

    # 6. Action is part of the crate's surface.
    private = "unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {"
    require(text, private, "the Action definition", 1)
    text = text.replace(private, ACTION_SIGNATURE, 1)

    # --- No debris survives. ------------------------------------------------
    for banned in ("LazyCell", "Get_Mouse_X_2", "Get_Mouse_Y_3",
                   "unsafe impl ControlClass", "std::cell::"):
        if banned in text:
            fail("%s survived the post-pass" % banned)
    if count(text, "pub unsafe fn Action(&mut self") != 1:
        fail("Action is not exactly one public method")
    if "ControlClass::construct(" not in text:
        fail("the restored base constructor call is absent")
    if STUCK not in text:
        fail("the sticky pointer definition is absent")

    target.write_text(text)
    print("patch_toggle_output: %s -> %s (%d bytes)"
          % (source, target, len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
