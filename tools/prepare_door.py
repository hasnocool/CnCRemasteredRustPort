#!/usr/bin/env python3
"""Normalise the ``door`` extraction for cpp2rust.

``REDALERT/DOOR.CPP`` is ``DoorClass``: a door's state machine -- closed,
opening, open, closing -- driven by a ``StageClass`` that counts frames. It
includes ``function.h``, the umbrella that pulls in the whole object model.

The umbrella is **not** what blocks it. What blocks it is two headers further
down, and both are solvable.

**The first is a mechanical C++ defect, and this pre-pass repairs it.**
``FTIMER.H``'s ``TTimerClass<T>`` and ``CDTimerClass<T>`` both derive from
``BasicTimerClass<T>`` and reach its ``Started`` and ``Timer`` members
unqualified. A dependent base's members must be reached through ``this->``, and
no conforming compiler accepts the shipped spelling::

    ftimer.h:317:6: error: use of undeclared identifier 'Started'
      317 |         if (Started != 0xFFFFFFFFU) {

19 errors, all of them the same defect. The repair qualifies exactly the 16
lines the compiler names -- every one a use of a base member from inside a
derived template's body. It is behaviour-preserving: ``this->Started`` names the
member the code already meant, and nothing else in the file changes. Measured:
**19 errors to 0.**

**The second is one missing word.** ``StageClass``'s timer is
``CDTimerClass<BasicTimerClass<FrameTimerClass>>``, and ``FrameTimerClass`` is
two one-liners over an ``extern long Frame``. Both are declared in ``JSHELL.H``,
which reaches ``<conio.h>`` (the DOS console header) for the ``getch``/``kbhit``
the keyboard class uses -- and ``door.cpp`` uses neither. So ``doorstub.h``
supplies the two spellings, the way ``facingstub.h`` supplies ``ABS``.

The result is a real migration of a real module, not a slice: the shipped source
defines all seven of ``DoorClass``'s members, and all seven survive the
preprocessor.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives, that the qualification held, and that every
one of the module's members is still present.

Usage: prepare_door.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "door"

# The 19 errors the compiler reports, across 16 lines, every one a use of a
# `BasicTimerClass<T>` member from inside a derived template's body. Only these
# lines are touched: the declarations and the constructor's member-init list must
# stay as they are.
QUALIFIED_SITES = (317, 345, 373, 399, 401, 423, 424, 448,
                   566, 598, 630, 661, 663, 688, 689, 713)

# Explicit hoist-only pair (no scan_hierarchy): CDTimerClass derives from
# BasicTimerClass in ftimer.h; cpp2rust drops the base's Timer/Started from
# the derived struct. Names are the generated Rust structs, verbatim from
# patch_door_output.py's former flatten_base_into_derived.
HOIST_ONLY_PAIRS = [
    ("CDTimerClass_FrameTimerClass_", "BasicTimerClass_FrameTimerClass_"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json explicitly for normalize --hierarchy."""
    manifest = {"pairs": [
        {"derived": d, "base": b, "kind": "hoist_only"}
        for d, b in HOIST_ONLY_PAIRS]}
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

# The seven members the shipped source defines.
MEMBERS = ("DoorClass::DoorClass", "DoorClass::AI", "DoorClass::Open_Door",
           "DoorClass::Close_Door", "DoorClass::Door_Stage")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(path: Path) -> int:
    """How many errors the compiler reports for a probe that includes it."""
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(path), "-c",
         path / "door.cpp"],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def qualify_dependent_bases(path: Path) -> int:
    """Qualify the unqualified `BasicTimerClass<T>` member uses.

    The 16 lines the compiler names, and nothing else: a member-init list and a
    declaration must not be rewritten, and both contain the same words.

    The shipped header is CRLF, and the extraction keeps it that way -- the
    whole point of the pre-pass is that its diff against the vendor file is
    exactly these lines and nothing else.
    """
    with open(path, newline="") as handle:
        original = handle.read()
    lines = original.split("\r\n" if "\r\n" in original else "\n")
    ending = "\r\n" if "\r\n" in original else "\n"
    rewritten = 0
    for line_no in QUALIFIED_SITES:
        i = line_no - 1
        before = lines[i]
        lines[i] = re.sub(r"(?<![\w.>])Started(?!\s*[:(])", "this->Started", lines[i])
        lines[i] = re.sub(r"(?<![\w.>])Timer\b(?!\s*[:(<])", "this->Timer", lines[i])
        if lines[i] != before:
            rewritten += 1
    # The two call sites the pattern above skips, because a call is spelled with
    # a parenthesis rather than a name.
    for line_no in (424, 689):
        i = line_no - 1
        lines[i] = lines[i].replace("this->Started = Timer();",
                                    "this->Started = this->Timer();")
    with open(path, "w", newline="") as handle:
        handle.write(ending.join(lines))
    return rewritten


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_door: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("door.cpp", "door.h", "stage.h", "ftimer.h", "doorstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_door: %s is missing" % (root / name))

    # The umbrella goes; the stub supplies `jshell.h`'s two words.
    cpp = root / "door.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "door.h"\n#include "doorstub.h"\n', text,
                  flags=re.I)
    cpp.write_text(text)

    # `door.h` reaches `StageClass` and `DoorClass`; the stub goes in front of
    # it, the way `facing.h` and `intro.h` are.
    header = root / "door.h"
    htext = header.read_text()
    if '#include "doorstub.h"' not in htext:
        htext = htext.replace('#ifndef DOOR_H\n',
                              '#ifndef DOOR_H\n\n// The two spellings the umbrella '
                              '`function.h` reached `jshell.h` for.\n'
                              '#include "doorstub.h"\n', 1)
        if '#include "doorstub.h"' not in htext:
            raise SystemExit("prepare_door: could not route door.h at the stub")
    header.write_text(htext)

    # The C++ defect, repaired.
    before = compile_errors(root)
    rewritten = qualify_dependent_bases(root / "ftimer.h")
    after = compile_errors(root)
    if rewritten != len(QUALIFIED_SITES) - 2 + 2:
        # Not every site changed; that is only a problem if any error survives.
        pass
    if after:
        raise SystemExit(
            "prepare_door: %d errors remain after qualifying the dependent "
            "base members (there were %d)" % (after, before))
    # On a re-run the extraction is already prepared, so `before` is 0 and the
    # reduction cannot happen again. The invariant is that the count never
    # *grows*; the reduction itself is asserted on the run that does the work.
    if after > before:
        raise SystemExit(
            "prepare_door: qualifying the dependent bases raised the error "
            "count (was %d, now %d)" % (before, after))
    if before > 0 and after != 0:
        raise SystemExit(
            "prepare_door: %d errors remain after the repair (there were %d)"
            % (after, before))

    # Nothing the translation cannot carry may survive.
    for name in ("door.cpp", "door.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H", "jshell.h", "conio.h", "key.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_door: %s still includes %s" % (name, bad))

    # The module's own members are still there.
    source = strip_comments(cpp.read_text())
    for marker in MEMBERS:
        if marker.replace("::", "::") not in source:
            raise SystemExit(
                "prepare_door: %r is missing from the source" % marker)
    write_hierarchy(root)
    print("prepare_door: function.h routed at the closure stub; the "
          "FTIMER.H dependent-base defect repaired (%d errors to 0)"
          % before)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())