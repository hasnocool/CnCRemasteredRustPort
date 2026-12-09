#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``ControlClass`` translation
needs.

``REDALERT/CONTROL.CPP`` is measured at 41 own live lines: the normal and copy
constructors, ``Action``, ``Make_Peer``, ``Get_ID`` and ``Draw_Me``. The two
``*Class`` names the unit reaches are ``ControlClass`` (the module) and its base
``GadgetClass``; the base is supplied by ``controlstub.h`` with the shipped
constructors, ``Action``, ``Draw_Me``, ``Sticky_Process`` and ``Get_ID``, and
``controlstub.cpp`` records the ``Peer_To_Peer`` notification.

**The behaviours are the whole risk.** ``Action`` sets the key *before* it
notifies the peer (``CONTROL.CPP:129-143``), ``Draw_Me`` notifies the peer
*before* it consults its own repaint gate (``CONTROL.CPP:219-222``), and the
normal constructor chains the base ``GadgetClass(x, y, w, h, flags, sticky)``
(``CONTROL.CPP:71-76``). A dropped chain or a reordered notification would
compile and still look plausible, which is why each is asserted here.

What cpp2rust leaves for this post-pass:

1. **The base-constructor chain.** The raw ``ControlClass::construct_2`` only
   writes ``ID`` and ``Peer``; the shipped base initialisation is restored.
2. **The qualified base calls.** The raw translation spells the shipped
   ``GadgetClass::Action``/``GadgetClass::Draw_Me`` calls as ``self.Action`` /
   ``self.Draw_Me`` -- infinite recursion once the base is flattened. Both are
   rebound over the identical flattened layout.
3. **The statics.** ``StuckOn`` is defined in ``controlstub.cpp``
   (``GADGET.CPP:65``), so the translation has no definition; it is supplied
   here, and the ``LazyCell`` accessors the normaliser could not rewrite are
   bound to it.
4. **The dropped copy constructors.** ``CopyConstructibleUnsafe`` impls are
   normaliser-dropped runtime traits; the shipped bodies (``CONTROL.CPP:94-99``
   over ``GADGET.CPP:133-145``) are restored as inherent ``copy_construct``.
5. **The empty base notification.** ``GadgetClass::Peer_To_Peer`` is the
   shipped empty base (``GADGET.H:138``); it is the call the module makes, so it
   is recorded with its arguments.

Usage: patch_control_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE_FIELDS = (
    "X", "Y", "Width", "Height",
    "Flags", "IsToRepaint", "IsSticky", "IsDisabled",
)
FIELDS = BASE_FIELDS + ("ID", "Peer")

STUCK_OLD = "(*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_0))"
STUCK_NEW = "StuckOn_0"

CONSTRUCT_OLD = """pub unsafe fn construct_2(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }"""

CONSTRUCT_NEW = """pub unsafe fn construct_2(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        // `CONTROL.CPP:71-76`: the flattened base is
        // `GadgetClass(x, y, w, h, flags, sticky)` over an identical layout.
        GadgetClass::construct_2(this as *mut GadgetClass, x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }"""

DRAW_OLD = "return (unsafe { self.Draw_Me(forced) });"
DRAW_NEW = ("return (unsafe { GadgetClass::Draw_Me("
            "&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });")

ACTION_OLD = "return (unsafe { self.Action(flags, key) });"
ACTION_NEW = ("return (unsafe { GadgetClass::Action("
              "&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });")

APPENDIX = """
// ---------------------------------------------------------------------------
// What the translation cannot spell: the statics defined in
// `controlstub.cpp`, the copy constructors the normaliser dropped with
// cpp2rust's runtime traits, and the base notification the module sends.
// ---------------------------------------------------------------------------

/// `GADGET.CPP:65`'s class-static (`GadgetClass *GadgetClass::StuckOn = 0;`).
static mut StuckOn_0: *mut GadgetClass = std::ptr::null_mut();

impl GadgetClass {
    /// `GADGET.CPP:65`'s class-static, read and cleared for the harness.
    pub unsafe fn stuck_on_get() -> *mut GadgetClass {
        StuckOn_0
    }

    pub unsafe fn stuck_on_clear() {
        StuckOn_0 = std::ptr::null_mut();
    }

    /// `GADGET.CPP:133-145`: every field copied from the source gadget.
    pub unsafe fn copy_construct(this: *mut Self, gadget: *const GadgetClass) {
        (*this).X = (*gadget).X;
        (*this).Y = (*gadget).Y;
        (*this).Width = (*gadget).Width;
        (*this).Height = (*gadget).Height;
        (*this).IsToRepaint = (*gadget).IsToRepaint;
        (*this).IsSticky = (*gadget).IsSticky;
        (*this).IsDisabled = (*gadget).IsDisabled;
        (*this).Flags = (*gadget).Flags;
    }

    /// `GADGET.H:138`'s empty base body; the module's call is what the
    /// harness observes, so the notification is recorded with its arguments.
    pub unsafe fn Peer_To_Peer(&mut self, flags: u32, key: *mut KeyNumType,
                               from: *mut ControlClass) {
        crate::rec_peer_notify(flags, if key.is_null() { -1 } else { *key as i32 },
                               unsafe { (*from).ID });
    }
}

impl ControlClass {
    /// `CONTROL.CPP:94-99`: the base copy, then `ID` and the `Peer` link.
    pub unsafe fn copy_construct(this: *mut Self, control: *const ControlClass) {
        GadgetClass::copy_construct(this as *mut GadgetClass,
                                    control as *const GadgetClass);
        (*this).ID = (*control).ID;
        (*this).Peer = (*control).Peer;
    }
}
"""


def assert_shape(text: str) -> None:
    if "pub type KeyNumType = u32;" not in text:
        raise SystemExit("patch_control_output: KeyNumType is missing")
    if "pub const KeyNumType_KN_NONE: KeyNumType = 0;" not in text:
        raise SystemExit("patch_control_output: KN_NONE is not the shipped 0")
    if "pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;" not in text:
        raise SystemExit("patch_control_output: KN_BUTTON is not the shipped 0x8000")

    if text.count("pub struct GadgetClass {") != 1:
        raise SystemExit("patch_control_output: the GadgetClass struct is missing or duplicated")
    if text.count("pub struct ControlClass {") != 1:
        raise SystemExit("patch_control_output: the ControlClass struct is missing or duplicated")

    start = text.index("pub struct ControlClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field in FIELDS:
        if re.search(r"\n\s*(pub )?%s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_control_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_control_output: ControlClass does not carry exactly the ten "
            "flattened fields")

    if text.count("pub unsafe fn construct_1(") != 2:
        raise SystemExit("patch_control_output: the NoInit constructors changed")
    if text.count("pub unsafe fn construct_2(") != 2:
        raise SystemExit("patch_control_output: the normal constructors changed")

    if text.count("self.Draw_Me(forced)") != 1:
        raise SystemExit(
            "patch_control_output: the base `GadgetClass::Draw_Me` call is "
            "missing or duplicated")
    if text.count("self.Action(flags, key)") != 1:
        raise SystemExit(
            "patch_control_output: the base `GadgetClass::Action` call is "
            "missing or duplicated")
    if text.count("(*self.Peer).Peer_To_Peer(flags, key, _from)") != 1:
        raise SystemExit(
            "patch_control_output: the peer notification is missing or duplicated")
    if text.count("(*self.Peer).Draw_Me((false as i32))") != 1:
        raise SystemExit(
            "patch_control_output: the peer draw notification is missing or duplicated")
    if text.count(STUCK_OLD) != 3:
        raise SystemExit(
            "patch_control_output: the StuckOn access sites changed")
    if text.count(CONSTRUCT_OLD) != 1:
        raise SystemExit(
            "patch_control_output: the ControlClass constructor shape changed")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace(CONSTRUCT_OLD, CONSTRUCT_NEW)
    text = text.replace(DRAW_OLD, DRAW_NEW)
    text = text.replace(ACTION_OLD, ACTION_NEW)
    text = text.replace(STUCK_OLD, STUCK_NEW)

    for old, new in (
            ("unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass)",
             "pub unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass)"),
            ("unsafe fn Get_ID(&self) -> u32", "pub unsafe fn Get_ID(&self) -> u32"),
            ("unsafe fn Draw_Me(&mut self, forced: i32) -> i32",
             "pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32"),
            ("unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32",
             "pub unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32"),
            ("    Peer: *mut GadgetClass,", "    pub Peer: *mut GadgetClass,")):
        if old not in text:
            raise SystemExit(
                "patch_control_output: the shape changed at `%s`" % old)
        text = text.replace(old, new)

    if "self.Draw_Me(forced)" in text or "self.Action(flags, key)" in text:
        raise SystemExit(
            "patch_control_output: a dangling self/base call survived the rewrite")
    if "LazyCell::force_mut" in text:
        raise SystemExit(
            "patch_control_output: a dangling LazyCell access survived the rewrite")

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit(
            "patch_control_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + APPENDIX)

    # Post-state assertions: the shipped shape plus the restored pieces.
    for needle, why in (
            ("GadgetClass::construct_2(this as *mut GadgetClass, x, y, w, h, flags, sticky);",
             "the base constructor chain is missing"),
            ("GadgetClass::Draw_Me(",
             "the qualified base draw call is missing"),
            ("GadgetClass::Action(",
             "the qualified base action call is missing"),
            ("static mut StuckOn_0: *mut GadgetClass",
             "the StuckOn definition is missing"),
            ("pub unsafe fn copy_construct(this: *mut Self, gadget: *const GadgetClass)",
             "the base copy constructor is missing"),
            ("pub unsafe fn copy_construct(this: *mut Self, control: *const ControlClass)",
             "the ControlClass copy constructor is missing"),
            ("crate::rec_peer_notify(flags,",
             "the peer recorder is missing"),
            ("(*this).Peer = (*control).Peer;",
             "the copy constructor does not carry the Peer link")):
        if needle not in text:
            raise SystemExit("patch_control_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_control_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_control_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
