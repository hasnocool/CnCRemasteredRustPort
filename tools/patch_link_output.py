#!/usr/bin/env python3
"""Post-pass the cpp2rust translation of ``REDALERT/LINK.CPP``.

The unit is small and the raw translation is close. What is left is the
translator's mechanical debris, and this pass corrects exactly that, asserting
each shipped shape before rewriting:

1. **The NoInitClass constructor is mislabelled.** The shipped header spells
   ``LinkClass(NoInitClass const &) {}`` -- a constructor that initializes
   nothing, used to load a saved object whose vtable pointer the compiler then
   rewrites. The translation attributed the *default* constructor's
   ``: Next(0), Prev(0)`` member initializers to this signature. The body is
   emptied; the shipped default constructor is re-added separately.
2. **The trait impls are dropped by the normaliser.** ``normalize_cpp2rust.py``
   removes ``DefaultConstructibleUnsafe``, ``CopyConstructibleUnsafe``,
   ``DestructibleUnsafe`` and ``CopyAssignableUnsafe`` because they exist only
   for cpp2rust's runtime. The four bodies are the unit's own shipped code --
   the default constructor's null pointers, the copy constructor's
   ``Add(link)``, the destructor's ``Remove()`` and the assignment operator's
   remove-then-add -- so they are re-emitted as plain methods on
   ``impl LinkClass``, bodies taken verbatim from the translation.
3. **Everything the wrapper and the C ABI call is private.** The methods and
   the four reconstructed constructors become ``pub``; the two fields stay
   private, exactly as the shipped header spells them.

Every removed body is asserted present before the rewrite, so a changed
translation fails loudly instead of silently drifting.

Usage: patch_link_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The methods the translation emits, and their shipped bodies' identifying
# lines. `HEAD`/`TAIL`/`REMOVE` are the shipped scan loops and unlinking.
METHODS = {
    "Zap": ("self.Next = std::ptr::null_mut();\n"
            "        self.Prev = std::ptr::null_mut();"),
    "Get_Next": "return (self.Next);",
    "Get_Prev": "return (self.Prev);",
    "Head_Of_List": "'loop_: while !((*link).Prev).is_null() {",
    "Tail_Of_List": "'loop_: while !((*link).Next).is_null() {",
    "Add": "(*list).Next = (self as *mut LinkClass);",
    "Add_Head": "ptr = (unsafe { (*list).Head_Of_List() });",
    "Add_Tail": "ptr = (unsafe { (*list).Tail_Of_List() });",
    "Remove": "let tail: *mut LinkClass = (unsafe { self.Tail_Of_List() });",
}

# The four constructors/destructors the normaliser dropped, with the shipped
# body each one was translated to. `copy_assign` returns `*mut LinkClass`; the
# `&mut (*this)` returns coerce, the way the raw output spelled them.
RESTORED = '''
impl LinkClass {
    // `LinkClass(void) : Next(0), Prev(0) {}` from `LINK.H:38`; the translator
    // emitted it as `DefaultConstructibleUnsafe::default_constructor`.
    pub unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }

    // `LinkClass::LinkClass(LinkClass const & link) : Next(0), Prev(0)` then
    // `Add((LinkClass &)link)`, from `LINK.CPP:55-66`. The normaliser dropped
    // this as `CopyConstructibleUnsafe::copy_constructor`.
    pub unsafe fn copy_constructor(this: *mut Self, link: *const LinkClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { (*this).Add((link).cast_mut()) });
    }

    // `LinkClass::~LinkClass(void) { Remove(); }` from `LINK.CPP:85-88`. The
    // destructor removes the object from any list it is part of; that side
    // effect is the shipped behaviour and the harness drives it.
    pub unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Remove() });
    }

    // `LinkClass & LinkClass::operator = (LinkClass const & link)` from
    // `LINK.CPP:119-129`: self-assignment is a no-op, otherwise remove from the
    // current list and add after the source.
    pub unsafe fn copy_assign(
        this: *mut Self,
        link: *const LinkClass,
    ) -> *mut LinkClass {
        if ((link) == ((this).cast_const())) {
            return &mut (*this);
        }
        (unsafe { (*this).Remove() });
        (unsafe { (*this).Add((link).cast_mut()) });
        return &mut (*this);
    }
}
'''

NOINIT_BODY = """        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }"""

NOINIT_EMPTY = """        // `LinkClass(NoInitClass const &) {};` -- `LINK.H:37`. Nothing is
        // initialized; the shipped ctor exists only so a loaded object's
        // vtable pointer can be installed. The translation had attributed the
        // default constructor's null-pointer initializers to this signature.
    }"""


def require(text: str, needle: str, what: str, times: int = 1) -> None:
    found = text.count(needle)
    if found != times:
        raise SystemExit(
            "patch_link_output: expected %d %s, found %d" % (times, what, found))


def main(argv):
    if len(argv) != 3:
        raise SystemExit("usage: patch_link_output.py IN.rs OUT.rs")
    text = Path(argv[1]).read_text()

    require(text, "pub struct LinkClass {", "LinkClass declaration")
    require(text, "    Next: *mut LinkClass,", "private Next field")
    require(text, "    Prev: *mut LinkClass,", "private Prev field")
    require(text, "pub unsafe fn construct_1(this: *mut Self, "
                  "_a0: *const NoInitClass)", "the NoInitClass constructor")

    # 1. Empty the mislabelled NoInitClass constructor.
    start = text.index("pub unsafe fn construct_1(")
    if NOINIT_BODY not in text[start:]:
        raise SystemExit(
            "patch_link_output: the NoInitClass constructor no longer carries "
            "the mislabelled default-constructor body")
    at = text.index(NOINIT_BODY, start)
    text = text[:at] + NOINIT_EMPTY + text[at + len(NOINIT_BODY):]

    # 2. Publish the methods; assert every body is still there.
    for name, marker in METHODS.items():
        require(text, marker, "the body of %s" % name)
        old = "unsafe fn %s(" % name
        require(text, old, "%s, private" % name, times=1)
        text = text.replace(old, "pub unsafe fn %s(" % name, 1)

    # 3. Re-add the four constructors/destructor/assignment bodies.
    if "fn default_constructor(" in text or "fn copy_constructor(" in text:
        raise SystemExit(
            "patch_link_output: a constructor survived normalisation; the "
            "normaliser's Drop list and this patch disagree")
    text = text.replace(
        "pub unsafe fn __cpp2rust_init_globals()",
        RESTORED.lstrip("\n") + "\npub unsafe fn __cpp2rust_init_globals()",
        1)

    # The restored block and the emptied constructor are the shape the wrapper
    # and the C ABI need.
    require(text, "pub unsafe fn copy_assign(", "the restored assignment")
    require(text, "pub unsafe fn destroy(this: *mut Self)", "the restored destructor")
    require(text, "pub unsafe fn default_constructor(this: *mut Self)",
            "the restored default constructor")

    Path(argv[2]).write_text(text)
    print("patch_link_output: %s -> %s (%d bytes)" % (argv[1], argv[2],
                                                      len(text)))


if __name__ == "__main__":
    main(sys.argv)
