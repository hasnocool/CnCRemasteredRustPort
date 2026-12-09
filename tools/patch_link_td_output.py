#!/usr/bin/env python3
"""Post-pass the cpp2rust translation of ``TIBERIANDAWN/LINK.CPP``.

The unit is small and the raw translation is close, but the TD cut of the file
leaves four things to correct, each asserted before it is rewritten:

1. **The overload numbering is half-holed.** The shipped header spells two
   ``Head_Of_List``/``Tail_Of_List`` overloads: the ``const`` scans, defined
   in ``LINK.CPP:227-244``/``253-270``, and the inline non-const delegates of
   ``LINK.H:54-58``/``60-64``. cpp2rust numbers the set -- ``_8``/``_10`` for
   the scans, ``_9``/``_11`` for the delegates -- but emits only the scans;
   every call to the delegates (``Add``/``Add_Head``/``Add_Tail``/``Remove``
   all go through ``_9``, ``Add_Tail`` also through ``_11``) is left
   dangling. The delegates are re-emitted with the shipped inline bodies: the
   const scan through the same const cast, ``LINK.H:55-57`` and ``61-63``.
2. **The trait impls are dropped by the normaliser.** The default
   constructor (``LINK.CPP:67-70``, ``{ Zap(); }``) and the destructor
   (``LINK.CPP:110-113``, ``{ Remove(); }``) existed only as
   ``DefaultConstructibleUnsafe``/``DestructibleUnsafe`` impls, which
   ``normalize_cpp2rust.py`` removes; both are re-emitted as plain methods
   over the same shipped bodies. The copy constructor and the assignment
   operator survived as ``copy_from``/``copy_assign``; the copy constructor is
   renamed to ``copy_constructor`` to match its twin crate.
3. **The TD assignment is the shipped one.** ``operator=`` (``LINK.CPP:162-166``)
   has **no** self-assignment check and returns the *source* -- the
   translation kept that, and the pass asserts it, because the Red Alert
   twin's shape (self-check, ``return *this``) would silently pass a struct
   that is not this unit.
4. **Everything the wrapper and the C ABI call is private.** The methods and
   the two re-emitted constructors become ``pub``; the two fields stay
   private, exactly as the shipped header spells them.

Usage: patch_link_td_output.py IN.rs OUT.rs
"""
import sys
from pathlib import Path

# What the raw translation must carry, with the counts the shipped file fixes.
REQUIRE = [
    ("pub struct LinkClass {", 1),
    ("    Next: *mut LinkClass,", 1),
    ("    Prev: *mut LinkClass,", 1),
    ("pub unsafe fn copy_from(this: *mut Self, mut link: *mut LinkClass) {", 1),
    ("pub unsafe fn copy_assign(this: *mut Self, mut link: *mut LinkClass) "
     "-> *mut LinkClass {", 1),
    # The TD assignment's shipped body: remove, add, return the source. No
    # self-assignment check -- `LINK.CPP:164-166`.
    ("(unsafe { (*this).Remove() });", 1),
    ("(unsafe { (*this).Add(link) });", 2),
    ("return &mut (*link);", 1),
    # The scan loops carry the safety checks (`LINK.CPP:232,258`).
    ("if ((link) == (self as *const LinkClass)) {", 2),
]

# Private methods to publish, exactly once each.
PUBLISH = ("Zap", "Get_Next", "Get_Prev", "Add", "Add_Head", "Add_Tail",
           "Remove")

# Overload renumbering: the const scans and the missing delegates, renamed to
# the names the shipped header spells (the wrapper and the C ABI use those).
# The counts are the shipped call sites: `Add`, `Add_Head`, `Add_Tail` and
# `Remove` go through the non-const head delegate five times, `Add_Tail` and
# `Remove` through the tail delegate twice.
RENAMES = [
    ("unsafe fn Head_Of_List_8(&self) -> *const LinkClass",
     "pub unsafe fn Head_Of_List_const(&self) -> *const LinkClass", 1),
    ("unsafe fn Tail_Of_List_10(&self) -> *const LinkClass",
     "pub unsafe fn Tail_Of_List_const(&self) -> *const LinkClass", 1),
    ("Head_Of_List_9()", "Head_Of_List()", 5),
    ("Tail_Of_List_11()", "Tail_Of_List()", 2),
    ("pub unsafe fn copy_from(", "pub unsafe fn copy_constructor(", 1),
]

# The re-emitted bodies: the missing delegates with the shipped inline bodies,
# and the two constructors the normaliser dropped, over their shipped bodies.
RESTORED = '''
impl LinkClass {
    // `virtual LinkClass & Head_Of_List(void)` (`LINK.H:54-58`): the inline
    // overload, delegating to the const scan (`LINK.CPP:227-244`) through the
    // same const cast the shipped spelling uses. cpp2rust numbered this
    // overload `_9` and emitted only the calls; the body is the header's.
    pub unsafe fn Head_Of_List(&mut self) -> *mut LinkClass {
        let cself: *const LinkClass = (self as *const LinkClass);
        let found: *const LinkClass = (unsafe { (*cself).Head_Of_List_const() });
        return found as *mut LinkClass;
    }

    // `virtual LinkClass & Tail_Of_List(void)` (`LINK.H:60-64`), the same
    // shape over the const scan (`LINK.CPP:253-270`).
    pub unsafe fn Tail_Of_List(&mut self) -> *mut LinkClass {
        let cself: *const LinkClass = (self as *const LinkClass);
        let found: *const LinkClass = (unsafe { (*cself).Tail_Of_List_const() });
        return found as *mut LinkClass;
    }

    // `LinkClass::LinkClass(void) { LinkClass::Zap(); }` from
    // `LINK.CPP:67-70`; the translator emitted it as
    // `DefaultConstructibleUnsafe::default_constructor`, which the normaliser
    // dropped.
    pub unsafe fn default_constructor(this: *mut Self) {
        (unsafe { (*this).Zap() });
    }

    // `LinkClass::~LinkClass(void) { Remove(); }` from `LINK.CPP:110-113`.
    // The destructor removes the object from any list it is part of; that
    // side effect is the shipped behaviour and the harness drives it.
    pub unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Remove() });
    }
}
'''


def require(text: str, needle: str, what: str, times: int = 1) -> None:
    found = text.count(needle)
    if found != times:
        raise SystemExit(
            "patch_link_td_output: expected %d %s, found %d" % (times, what, found))


def main(argv):
    if len(argv) != 3:
        raise SystemExit("usage: patch_link_td_output.py IN.rs OUT.rs")
    text = Path(argv[1]).read_text()

    for needle, times in REQUIRE:
        require(text, needle, needle[:60], times)
    # The dangling delegates: called, never defined. If a definition shows up,
    # the translator changed and this patch's re-emit would collide.
    require(text, "unsafe fn Head_Of_List_9", "a Head_Of_List_9 definition", 0)
    require(text, "unsafe fn Tail_Of_List_11", "a Tail_Of_List_11 definition", 0)

    for name in PUBLISH:
        old = "unsafe fn %s(" % name
        require(text, old, "%s, private" % name, times=1)
        text = text.replace(old, "pub unsafe fn %s(" % name, 1)

    for old, new, times in RENAMES:
        require(text, old, old[:60], times)
        text = text.replace(old, new)

    if "fn default_constructor(" in text or "fn destroy(" in text:
        raise SystemExit(
            "patch_link_td_output: a constructor survived normalisation; the "
            "normaliser's Drop list and this patch disagree")
    text = text.replace(
        "pub unsafe fn __cpp2rust_init_globals()",
        RESTORED.lstrip("\n") + "\npub unsafe fn __cpp2rust_init_globals()",
        1)

    # The restored block is the shape the wrapper and the C ABI need.
    for needle in ("pub unsafe fn Head_Of_List(&mut self)",
                   "pub unsafe fn Tail_Of_List(&mut self)",
                   "pub unsafe fn default_constructor(this: *mut Self)",
                   "pub unsafe fn destroy(this: *mut Self)"):
        require(text, needle, needle[:60], 1)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_link_td_output: braces unbalanced by %d" % depth)

    Path(argv[2]).write_text(text)
    print("patch_link_td_output: %s -> %s (%d bytes)" % (argv[1], argv[2],
                                                         len(text)))


if __name__ == "__main__":
    main(sys.argv)
