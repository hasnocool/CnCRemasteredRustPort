#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``ConfirmationClass`` translation needs.

``REDALERT/CONFDLG.CPP`` is 5 own live lines whose only definition is
``ConfirmationClass::Process(int)``. The shipped body is::

    text;
    return true;

-- it reads no member, writes no member and calls nothing. The string overload
``ConfirmationClass::Process(char const *)`` is inside ``#if (0)``
(``CONFDLG.CPP:48-243``) and is not part of this build. ``ConfirmationClass``
itself (``CONFDLG.H:39-51``) has no base class, no fields and an empty
constructor, so there is no base prefix to flatten and no closure to route.

The translation is therefore nearly verbatim. This post-pass:

1. **Asserts the shipped shape** before touching anything: the private enum is
   ``BUTTON_YES = 1`` / ``BUTTON_NO = 2`` (``CONFDLG.H:42-45``); the translated
   class is empty; the one definition is
   ``Process_3(this: *mut Self, mut text: i32) -> bool``; and its body is
   exactly the shipped no-op followed by ``return true;``.
2. **Keeps the no-op without a warning.** Rust's ``path_statements`` lint fires
   on the bare ``text;``; the same spelling ``let _ = text;`` is the repo's
   existing convention for a translated discarded expression and does not
   change behaviour. The literal ``text`` operand survives, so the shipped
   "evaluate the argument and drop it" stays visible.

The enum constants are the whole risk here -- the class has no other data --
and they are asserted, not rewritten.

Usage: patch_confdlg_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_confdlg_output: %s appears %d times, expected 1" % (what, count))
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_confdlg_output.py IN.rs OUT.rs")
    src = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = src.read_text()

    # --- the shipped shape, asserted before any rewrite --------------------

    # `CONFDLG.H:42-45`: BUTTON_YES=1, BUTTON_NO.
    replace_once(
        text,
        "ConfirmationClass_ConfirmationClassEnum_BUTTON_YES:\n"
        "    ConfirmationClass_ConfirmationClassEnum = 1;",
        "ConfirmationClass_ConfirmationClassEnum_BUTTON_YES:\n"
        "    ConfirmationClass_ConfirmationClassEnum = 1;",
        "the shipped BUTTON_YES = 1")
    replace_once(
        text,
        "ConfirmationClass_ConfirmationClassEnum_BUTTON_NO:\n"
        "    ConfirmationClass_ConfirmationClassEnum = 2;",
        "ConfirmationClass_ConfirmationClassEnum_BUTTON_NO:\n"
        "    ConfirmationClass_ConfirmationClassEnum = 2;",
        "the shipped BUTTON_NO = 2 (the next enumerator)")

    # `CONFDLG.H:39-51`: no base, no fields.
    replace_once(text, "pub struct ConfirmationClass {}",
                 "pub struct ConfirmationClass {}", "the empty class")

    # `CONFDLG.CPP:41`: the one live definition.
    replace_once(
        text,
        "pub unsafe fn Process_3(this: *mut Self, mut text: i32) -> bool {",
        "pub unsafe fn Process_3(this: *mut Self, mut text: i32) -> bool {",
        "the int-text Process definition")
    replace_once(
        text,
        "pub unsafe fn Process_3(this: *mut Self, mut text: i32) -> bool {\n"
        "        text;\n"
        "        return true;",
        "pub unsafe fn Process_3(this: *mut Self, mut text: i32) -> bool {\n"
        "        text;\n"
        "        return true;",
        "the shipped `text; return true;` body")

    # The compiled-out overload must not have been translated into a body.
    if re.search(r"string:\s*\*const c_char", text):
        raise SystemExit(
            "patch_confdlg_output: the #if (0) string overload was translated")
    if text.count("pub unsafe fn Process_3(") != 1:
        raise SystemExit(
            "patch_confdlg_output: Process_3 is not the single definition")
    if text.count("return true;") != 1:
        raise SystemExit(
            "patch_confdlg_output: the shipped single `return true;` is not unique")

    # --- the one rewrite ----------------------------------------------------

    # Keep the shipped discarded argument, without the path statement lint.
    text = replace_once(text, "        text;\n", "        let _ = text;\n",
                        "the shipped discarded argument")

    # --- the post state -----------------------------------------------------

    if "\n        text;\n" in text:
        raise SystemExit(
            "patch_confdlg_output: the bare path statement survived")
    if "let _ = text;" not in text:
        raise SystemExit(
            "patch_confdlg_output: the shipped argument was dropped")
    if text.count("let _ = text;") != 1:
        raise SystemExit(
            "patch_confdlg_output: the shipped argument rewrite is not unique")

    # cpp2rust's runtime names must all be gone.
    for bad in ("libcc2rs", "ZeroInitializationUnsafe", "DefaultConstructibleUnsafe",
                "TriviallyCopyableUnsafe", "libc::"):
        if bad in text:
            raise SystemExit(
                "patch_confdlg_output: `%s` survived the normaliser" % bad)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(
            "patch_confdlg_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_confdlg_output: %d bytes written to %s (enum 1/2, empty class, "
          "shipped no-op body)" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
