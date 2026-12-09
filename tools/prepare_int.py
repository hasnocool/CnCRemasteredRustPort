#!/usr/bin/env python3
"""Prepare the ``int`` extraction for cpp2rust.

``REDALERT/INT.CPP`` is the four static-member definitions ``int.h`` declares on
the ``Int<PRECISION>`` template, spelled through the ``bignum`` typedef::

    int bignum::Error = 0;
    bool bignum::Carry = false;
    bool bignum::Borrow = false;
    bignum bignum::Remainder;

Measured with ``tools/measure_units.py --defines shipped``: **4 own live lines,
zero ``*Class`` names**. The header closure is ``int.h`` (which includes
``mp.h`` and ``straw.h``), and the definitions reach exactly one out-of-unit
function: ``Int<MAX_UNIT_PRECISION>::Int(void)`` calls ``XMP_Init`` from
``MP.CPP``, which zeroes the 64 digits.

The shipped spelling is MSVC-era C++ that Clang rejects, so this pre-pass
applies the same three mechanical fixes the ``ini`` closure needed, plus the
two closure trims:

1. ``tools/fix_template_specialization.py`` adds the ``template<>`` prefix the
   four definitions need to define a template specialization's static members.
2. ``tools/fix_friend_defaults.py`` strips the default argument from the two
   ``friend`` declarations ``int.h`` carries (Clang: "friend declaration
   specifying a default argument must be a definition").
3. ``tools/fix_dependent_typename.py`` adds the ``typename`` ``T::RemainderTable``
   needs.
4. ``straw.h`` is replaced by a forward declaration. The template names
   ``Straw`` only by reference (the ``Randomize``/``Generate_Prime`` parameters),
   and none of those bodies are instantiated by the four definitions, so the
   complete ``Straw`` class is not in this unit's closure.
5. ``mp.h``'s ``digit`` is pinned to ``uint32_t``, as ``cpp/extracted/ini`` does:
   the shipped ``unsigned long`` is four bytes on Win32 and eight on this host,
   and a ``bignum`` that changed width would change every static's layout.

Idempotent: every rewrite is guarded on the shipped spelling and every
assertion checks the post state.

Usage: prepare_int.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "int"
ROOT = Path(__file__).resolve().parent.parent

MEMBERS = (
    "template<> int bignum::Error = 0;",
    "template<> bool bignum::Carry = false;",
    "template<> bool bignum::Borrow = false;",
    "template<> bignum bignum::Remainder = bignum();",
)

FORWARD = "class Straw;  // `straw.h` is not in this unit: only references to Straw survive"


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def rewrite(path: Path, old: str, new: str) -> None:
    text = path.read_text()
    if old in text:
        path.write_text(text.replace(old, new, 1))


def compile_check(root: Path) -> None:
    out = Path("/tmp/cnc_int_prepare.o")
    proc = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I.", "-c", "int.cpp", "-o", str(out)],
        cwd=root, capture_output=True, text=True, errors="replace", timeout=120)
    if proc.returncode != 0:
        raise SystemExit("prepare_int: extraction does not compile:\n"
                         + (proc.stderr or proc.stdout).strip()[:4000])
    try:
        out.unlink()
    except FileNotFoundError:
        pass


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_int: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("int.cpp", "int.h", "mp.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_int: %s is missing" % (root / name))

    # The three mechanical fixes the shipped spelling needs. All are idempotent
    # and shared with the `ini` closure, which carries the same translation unit.
    for tool, target in (("fix_template_specialization.py", "int.cpp"),
                         ("fix_friend_defaults.py", "int.h"),
                         ("fix_dependent_typename.py", "int.h")):
        subprocess.run([sys.executable, str(ROOT / "tools" / tool),
                        str(root / target)], check=True,
                       capture_output=True, text=True)

    # The closure trims: `Straw` by reference only, and the 32-bit digit.
    int_h = root / "int.h"
    rewrite(int_h, '#include\t"straw.h"', FORWARD)
    mp_h = root / "mp.h"
    rewrite(mp_h, '#include\t"straw.h"', FORWARD + "\n#include <stdint.h>")
    rewrite(mp_h, "#define\tdigit\tunsigned long", "#define\tdigit\tuint32_t")
    rewrite(mp_h, "#define\tsigneddigit\tsigned long",
            "#define\tsigneddigit\tint32_t")
    rewrite(mp_h, "int XMP_DER_Length_Encode(unsigned long length",
            "int XMP_DER_Length_Encode(uint32_t length")

    # An explicit specialization of a static data member is a *definition* only
    # if its declaration carries an initializer ([temp.expl.spec]); without one,
    # `template<> bignum bignum::Remainder;` is a declaration and Clang emits no
    # storage, which is what the first link of this unit caught. `bignum()` is
    # value-initialisation, which for this class calls the same `Int(void)`
    # default constructor the shipped definition calls -- the value is still 64
    # zero digits.
    cpp = root / "int.cpp"
    rewrite(cpp, "template<> bignum bignum::Remainder;",
            "template<> bignum bignum::Remainder = bignum();")

    # The four definitions are the whole unit, and each is now the spelling
    # Clang needs.
    source = strip_comments(cpp.read_text())
    for member in MEMBERS:
        if member not in source:
            raise SystemExit(
                "prepare_int: `%s` is missing from the source" % member)
    if re.search(r"\b\w+Class\b", source):
        raise SystemExit(
            "prepare_int: a `*Class` name reached the source -- the closure is "
            "wider than the measurement")
    for umbrella in ("function.h", "FUNCTION.H"):
        if umbrella in source:
            raise SystemExit(
                "prepare_int: the source includes the umbrella `%s`" % umbrella)

    # `straw.h` is not in the closure: both headers name Straw only by
    # reference, and the full class is gone.
    for name, path in (("int.h", int_h), ("mp.h", mp_h)):
        body = strip_comments(path.read_text())
        if "straw.h" in body:
            raise SystemExit(
                "prepare_int: %s still includes straw.h" % name)
        if "class Straw;" not in body:
            raise SystemExit(
                "prepare_int: %s does not forward-declare Straw" % name)
    if (root / "straw.h").exists():
        raise SystemExit(
            "prepare_int: straw.h is still in the extraction, so the closure "
            "is wider than the unit")

    # The width pin is the one thing a host change would silently break.
    mp = strip_comments(mp_h.read_text())
    if "#define\tdigit\tuint32_t" not in mp:
        raise SystemExit("prepare_int: `digit` is not pinned to uint32_t")
    if "unsigned long" in mp:
        raise SystemExit(
            "prepare_int: `unsigned long` survives in mp.h -- on this 64-bit "
            "host it is eight bytes and every `bignum` would change width")

    # The dependent typename and the friend declarations must be the fixed
    # spelling, not the shipped one.
    int_body = strip_comments(int_h.read_text())
    if "typename T::RemainderTable" not in int_body:
        raise SystemExit(
            "prepare_int: `T::RemainderTable` is not qualified with typename")
    if re.search(r"friend[^;]*=\s*0\s*\)", int_body):
        raise SystemExit(
            "prepare_int: a friend declaration still carries a default argument")

    compile_check(root)
    print("prepare_int: 4 static definitions over the 64-digit `bignum`, "
          "Straw reduced to a forward declaration, `digit` pinned to uint32_t, "
          "0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
