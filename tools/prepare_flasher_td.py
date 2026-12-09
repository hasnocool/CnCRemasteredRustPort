#!/usr/bin/env python3
"""Normalise the ``flasher_td`` extraction for cpp2rust.

``TIBERIANDAWN/FLASHER.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over
the shipped file, the unit's live lines reach exactly **one** external name,
``HOUSE_COUNT``. ``MonoClass``, which ``Debug_Dump`` needs, sits behind
``#ifdef CHEAT_KEYS`` and that is not defined anywhere, so it never reaches the
translation unit.

The Red Alert twin's header also declares ``FlasherClass(NoInitClass const &)``,
which is why *that* closure carries ``NoInitClass``. The Tiberian Dawn header
does not declare that constructor, so this closure carries only ``HOUSE_COUNT``
-- re-derived from this file, not copied from the RA crate.

``HOUSE_COUNT`` is the count of ``HousesType``'s enumerators in ``DEFINES.H``,
and in Tiberian Dawn that enum runs ``HOUSE_GOOD=0`` through ``HOUSE_MULTI6=9``,
so ``HOUSE_COUNT`` is **10**, not Red Alert's 20. It is the array bound and both
loop bounds; ``patch_flasher_td_output.py`` asserts the shipped 10.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``flasher.h``), and routes
   ``flasher.h`` at ``flasherstub.h`` right after its ``#ifndef`` guard;
2. asserts the umbrella is gone from both source and header;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses;
4. asserts every closure member still survives (``HOUSE_COUNT`` reached in the
   preprocessed output, the two methods in the source) and that the stub carries
   exactly that closure -- no ``NoInitClass``, no ``MonoClass``.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_flasher_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "flasher_td"

STUB = '#include "flasher.h"'
UMBRELLA = '#include\t"function.h"'
UMBRELLA2 = '#include "function.h"'

CLOSURE = {"HOUSE_COUNT": "DEFINES.H"}
MACROS = {"HOUSE_COUNT"}
MEMBERS = ("FlasherClass::Process", "FlasherClass::Get_Flashing_Flags")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(path.parent), str(path)],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_flasher_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def compile_extraction(root: Path) -> None:
    """Zero errors under the flags ``compile_commands.json`` uses."""
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", "flasher.cpp", "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_flasher_td: extraction does not compile to 0 "
                         "errors: %s" % result.stderr.strip())


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_flasher_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("flasher.cpp", "flasher.h", "flasherstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_flasher_td: %s is missing" % (root / name))

    cpp = root / "flasher.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
    elif UMBRELLA2 in text:
        text = text.replace(UMBRELLA2, STUB, 1)
    cpp.write_text(text)

    header = root / "flasher.h"
    htext = header.read_text()
    if '#include "flasherstub.h"' not in htext:
        htext = htext.replace(
            "#ifndef FLASHER_H\n",
            "#ifndef FLASHER_H\n\n// The one name the umbrella `function.h` "
            "used to supply.\n#include \"flasherstub.h\"\n", 1)
        if '#include "flasherstub.h"' not in htext:
            raise SystemExit("prepare_flasher_td: could not route flasher.h at the stub")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("flasher.cpp", "flasher.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_flasher_td: %s still includes %s" % (name, bad))

    # `CHEAT_KEYS` is defined nowhere, so `MonoClass`/`Debug_Dump` must not reach
    # the translation unit. Check the preprocessed output, which is what cpp2rust
    # sees -- and the same check that proved the module migratable.
    live = preprocess(cpp)
    for gone in ("MonoClass", "Debug_Dump"):
        if re.search(r"\b%s\b" % gone, live):
            raise SystemExit(
                "prepare_flasher_td: `%s` reached the translation unit -- the "
                "CHEAT_KEYS block is live and the closure does not carry it" % gone)

    # The closure still matches what the shipped unit used: every name reached,
    # and the stub carrying exactly those names.
    source = cpp.read_text(errors="replace")
    for name in CLOSURE:
        haystack = source if name in MACROS else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_flasher_td: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches the shipped unit"
                % (name, CLOSURE[name]))
    stub_body = strip_comments((root / "flasherstub.h").read_text())
    for extra in ("NoInitClass", "MonoClass", "function.h"):
        if re.search(r"\b%s\b" % re.escape(extra), stub_body):
            raise SystemExit(
                "prepare_flasher_td: the stub carries `%s`, which this unit does "
                "not reach -- the closure must be exactly HOUSE_COUNT" % extra)
    m = re.search(r"HOUSE_COUNT\s*=\s*(\d+)", stub_body)
    if m is None:
        raise SystemExit("prepare_flasher_td: the stub does not define HOUSE_COUNT")
    if m.group(1) != "10":
        raise SystemExit(
            "prepare_flasher_td: the stub spells HOUSE_COUNT as %s, but the "
            "Tiberian Dawn `HousesType` enum makes it 10" % m.group(1))

    # The shipped bit widths are constants too: `FlashCount:7` and `IsBlushing:1`.
    # The translation flattens them to `u32`; the wrapper applies the 7-bit
    # truncation and the harness pins the wrap on both sides.
    hsource = header.read_text(errors="replace")
    for decl in ("unsigned FlashCount:7;", "unsigned IsBlushing:1;",
                 "FlashCountPerPlayer[HOUSE_COUNT]"):
        if decl not in hsource:
            raise SystemExit(
                "prepare_flasher_td: the shipped declaration %r is missing" % decl)

    # The module's own members must still be there.
    for marker in MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_flasher_td: %r is missing from the source" % marker)

    compile_extraction(root)
    print("prepare_flasher_td: function.h routed at the one-name closure stub "
          "(HOUSE_COUNT=10, not Red Alert's NoInitClass/20); extraction compiles "
          "to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
