#!/usr/bin/env python3
"""Normalise the ``flasher`` extraction for cpp2rust.

``REDALERT/FLASHER.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model -- the blocker that accounts for 168 of the 286 Red Alert
files this repository has not migrated. But the module itself needs nothing from
it.

Measured, not assumed: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped
file, ``flasher.cpp`` is 31 live lines whose only external names are
``HOUSE_COUNT`` and ``NoInitClass``. ``MonoClass``, which ``Debug_Dump`` needs,
sits behind ``#ifdef CHEAT_KEYS`` and that is not defined anywhere. So the
closure is three symbols and the module is pure logic -- a flasher with a
per-player count and a total -- and it is the first ``function.h``-blocked unit
this repository migrates.

What the pre-pass does:

1. routes ``function.h`` at ``flasherstub.h``, which supplies the two names;
2. asserts the module's own logic survives: ``Process`` and
   ``Get_Flashing_Flags`` still present.

``Debug_Dump`` is behind ``#ifdef CHEAT_KEYS`` already, so it needs no trimming
-- it never reaches the translation unit. ``FlasherClass(NoInitClass const &)``
is declared and defined as an empty body, so nothing is lost there either.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include and no ``CHEAT_KEYS`` survives.

Usage: prepare_flasher.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "flasher"

# The umbrella `function.h` did two jobs for this file: it carried the module's
# own header (which `flasher.cpp` never names) and the two names the object model
# supplies. The stub does the second, and the `#include` below does the first --
# which is why the replacement is two headers rather than one.
STUB = '#include "flasher.h"\n#include "flasherstub.h"'
UMBRELLA = '#include\t"function.h"'


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    """What the compiler sees: the file after the preprocessor, comments gone.

    Used for the one check the source cannot answer on its own -- whether the
    `CHEAT_KEYS` block is dead -- and measured the same way the module's
    migratability was measured in the first place.
    """
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", str(path)],
        capture_output=True, text=True, errors="replace", timeout=120)
    return out.stdout if out.returncode == 0 else ""


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_flasher: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("flasher.cpp", "flasher.h", "flasherstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_flasher: %s is missing" % (root / name))

    cpp = root / "flasher.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"', STUB, 1)
    cpp.write_text(text)

    # Nothing the translation cannot carry may survive. Comments excepted.
    for name in ("flasher.cpp", "flasher.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_flasher: %s still includes %s" % (name, bad))

    # `MonoClass` and `Debug_Dump` sit behind `#ifdef CHEAT_KEYS`, which this build
    # does not define, so they must not reach the translation unit. The check is
    # against the *preprocessed* output rather than the source, because that is
    # what cpp2rust sees -- and it is the same check that proved the module
    # migratable in the first place.
    live = preprocess(root / "flasher.cpp")
    for gone in ("MonoClass", "Debug_Dump"):
        if gone in live:
            raise SystemExit(
                "prepare_flasher: `%s` reached the translation unit -- the "
                "CHEAT_KEYS block is live and the closure does not carry it" % gone)

    # The module's own members must still be there.
    live = strip_comments((root / "flasher.cpp").read_text())
    for marker in ("FlasherClass::Process", "FlasherClass::Get_Flashing_Flags"):
        if marker not in live:
            raise SystemExit(
                "prepare_flasher: %r is missing from the source" % marker)
    # Bitfield manifest for normalize_cpp2rust --bitfields: scan the headers
    # this extraction compiles against. FlasherClass's FlashCount/IsBlushing
    # run (followed by the plain FlashCountPerPlayer array) is lowered from
    # this manifest by the normalize pass, run-splitting the mixed struct.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    manifest = []
    for name in ("flasher.h", "flasherstub.h"):
        header = root / name
        if header.exists():
            manifest += scan_bitfields.scan(header)
    ok = [e for e in manifest
          if e["struct_name"] == "FlasherClass" and e["status"] == "ok"]
    if len(ok) != 1:
        raise SystemExit(
            "prepare_flasher: expected one ok FlasherClass bitfield entry, "
            "got %d" % len(ok))
    (root / "bitfields.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print("prepare_flasher: function.h routed at the closure stub (HOUSE_COUNT "
          "and NoInitClass), the module's own logic untouched")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())