#!/usr/bin/env python3
"""Normalise the Red Alert ``ipx95`` extraction for cpp2rust.

``REDALERT/IPX95.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured under the shipped build's flags -- the WIN32 verdict
of plan todo 1: ``RedAlert.vcxproj:71`` defines ``WIN32`` on the command line, so
the file's ``#ifdef WIN32`` opens -- the unit is 42 own live lines; umbrella
stripped it is 0 (the whole body is inside that guard). Its only external names
are ``BOOL`` and ``__stdcall``, both spellings, not behaviour. So the closure is
the two words the Tiberian Dawn twin needed, and the module is its
constant-returning stub path, compiled in.

The shipped source defines seventeen functions -- the ten ``extern "C"`` stubs
that stand in for the Win95 IPX API, ``Load_IPX_Dll``/``Unload_IPX_Dll``, and the
five ``IPX_*`` wrappers -- plus the global ``bool WindowsNT = false;``. The dead
``#if (0)`` blocks name ``HINSTANCE``, ``IPXInitialiseType`` and ``LoadLibrary``;
they must stay out of the live output, which is what makes the closure two words
rather than the DLL-loading machinery.

So the pre-pass routes ``function.h`` at ``ipx95stub.h`` (and puts the stub in
front of the header's dead ``#if (0)`` region, because the shipped header has no
include guard and its first ``extern "C"`` block is inside that region), then
asserts: the umbrella is gone from every source; the extraction compiles to zero
errors under the exact flags ``compile_commands.json`` uses; the stub carries
exactly the two-word closure; every shipped function survives the preprocessor;
and the dead blocks' names do not.

Usage: prepare_ipx95_ra.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent / "cpp" / "extracted"
           / "ipx95_ra")

# The exact flags the regen script writes into compile_commands.json. `-DWIN32`
# is the shipped build's symbol (plan todo 1); without it the unit is empty.
FLAGS = ("-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I.")

# The closure the unit reaches, word for word. `__stdcall` is a macro and never
# survives preprocessing, so it is checked in the source; `BOOL` survives.
SPELLINGS = ("BOOL", "__stdcall")

# Every function the shipped source defines live under the shipped flags.
FUNCTIONS = (
    # The ten `extern "C"` stubs.
    "IPX_Initialise",
    "IPX_Get_Outstanding_Buffer95",
    "IPX_Shut_Down95",
    "IPX_Send_Packet95",
    "IPX_Broadcast_Packet95",
    "IPX_Start_Listening95",
    "IPX_Open_Socket95",
    "IPX_Close_Socket95",
    "IPX_Get_Connection_Number95",
    "IPX_Get_Local_Target95",
    # The DLL lifetime pair, which the RA copy carries and the TD twin does not.
    "Load_IPX_Dll",
    "Unload_IPX_Dll",
    # The five `IPX_*` wrappers.
    "IPX_Open_Socket",
    "IPX_Close_Socket",
    "IPX_Get_Connection_Number",
    "IPX_Broadcast_Packet",
    "IPX_Get_Local_Target",
)

# Names that exist only inside the shipped `#if (0)` blocks. If one reaches the
# live output the closure stopped being two words.
DEAD_NAMES = ("HINSTANCE", "IPXInitialiseType", "IPXGetLocalTarget95",
              "LoadLibrary", "FunctionNames")

# The global the RA copy defines; the TD twin has none.
GLOBALS = ("WindowsNT",)


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    """What the compiler sees under the shipped flags -- the only closure truth."""
    out = subprocess.run(
        ["clang"] + list(FLAGS) + ["-E", "-P", str(path.name)],
        cwd=path.parent, capture_output=True, text=True, errors="replace",
        timeout=120)
    if out.returncode != 0:
        raise SystemExit(
            "prepare_ipx95_ra: preprocessing %s failed: %s"
            % (path.name, (out.stderr or "").strip().splitlines()[:1]))
    return out.stdout


def compile_zero_errors(path: Path) -> None:
    """The extraction compiles to 0 errors under the regen's own flags."""
    out = subprocess.run(
        ["clang++"] + list(FLAGS) + ["-c", path.name, "-o", "/dev/null"],
        cwd=path.parent, capture_output=True, text=True, errors="replace",
        timeout=120)
    if out.returncode != 0 or "error:" in out.stderr:
        first = next((l for l in out.stderr.splitlines() if "error:" in l),
                     out.stderr.strip()[:200])
        raise SystemExit(
            "prepare_ipx95_ra: the extraction does not compile clean: %s" % first)


def stub_names(root: Path) -> list[str]:
    """The names the stub itself declares, in source order.

    The include guard is a name too; it is not part of the closure.
    """
    text = strip_comments((root / "ipx95stub.h").read_text(errors="replace"))
    names = re.findall(r"\btypedef\s+[^;]*?\b([A-Za-z_][A-Za-z0-9_]*)\s*;", text)
    names += re.findall(r"^\s*#\s*define\s+([A-Za-z_][A-Za-z0-9_]*)", text,
                        flags=re.M)
    guard = re.search(r"(?m)^#ifndef\s+([A-Za-z_][A-Za-z0-9_]*)", text)
    if guard is not None:
        names = [n for n in names if n != guard.group(1)]
    return names


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_ipx95_ra: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("ipx95.cpp", "ipx95.h", "ipx95stub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_ipx95_ra: %s is missing" % (root / name))

    cpp = root / "ipx95.cpp"
    text = cpp.read_text()

    # Route the umbrella at the stub. Guarded so a second run is a no-op.
    if '#include\t"function.h"' in text:
        text = text.replace('#include\t"function.h"',
                            '#include "ipx95stub.h"', 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"',
                            '#include "ipx95stub.h"', 1)
    if '#include "ipx95stub.h"' not in text:
        raise SystemExit(
            "prepare_ipx95_ra: ipx95.cpp does not include the closure stub")
    # The shipped `#ifdef WIN32` guard stays: the file's whole body lives inside
    # it, and the shipped build defines the symbol (plan todo 1).
    if "#ifdef WIN32" not in text:
        raise SystemExit(
            "prepare_ipx95_ra: the shipped `#ifdef WIN32` guard is gone; the "
            "extraction would no longer be the code the shipped build compiles")
    cpp.write_text(text)

    # The shipped header has no include guard, and its first `extern "C"` block
    # is inside the dead `#if (0)` region. The stub therefore goes in front of
    # that region, never after it. Guarded for idempotency.
    header = root / "ipx95.h"
    htext = header.read_text()
    if '#include "ipx95stub.h"' not in htext:
        anchor = "#if (0)"
        if anchor not in htext:
            raise SystemExit(
                "prepare_ipx95_ra: ipx95.h has no `#if (0)` anchor to place "
                "the stub in front of")
        htext = htext.replace(
            anchor,
            '// The two spellings the umbrella `function.h` used to supply. The\n'
            '// shipped header has no include guard, and its first `extern "C"`\n'
            '// block is inside the dead `#if (0)` region, so the stub goes in\n'
            '// front of that region.\n'
            '#include "ipx95stub.h"\n\n' + anchor, 1)
    anchor_match = re.search(r"(?m)^#if \(0\)", htext)
    if (anchor_match is None
            or htext.index('#include "ipx95stub.h"') > anchor_match.start()):
        raise SystemExit(
            "prepare_ipx95_ra: the stub include sits inside the dead region, so "
            "the live `#if (1)` declarations would have no `BOOL`")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("ipx95.cpp", "ipx95.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H", "windows.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_ipx95_ra: %s still includes %s" % (name, bad))

    compile_zero_errors(root / "ipx95.cpp")

    # The live preprocessed output is the closure truth.
    live = preprocess(root / "ipx95.cpp")
    source = cpp.read_text(errors="replace")

    for name in SPELLINGS:
        haystack = source if name == "__stdcall" else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_ipx95_ra: the spelling `%s` is no longer reached, so "
                "the closure no longer matches the shipped unit" % name)

    missing = [f for f in FUNCTIONS if not re.search(r"\b%s\b" % f, live)]
    if missing:
        raise SystemExit(
            "prepare_ipx95_ra: %d of the 17 functions are missing (%s), so the "
            "unit is not the one the tree ships"
            % (len(missing), ", ".join(missing[:4])))

    missing = [g for g in GLOBALS if not re.search(r"\b%s\b" % g, live)]
    if missing:
        raise SystemExit(
            "prepare_ipx95_ra: the global %s is gone; the Red Alert copy "
            "defines it and the TD twin does not" % ", ".join(missing))

    reached = [n for n in DEAD_NAMES if re.search(r"\b%s\b" % n, live)]
    if reached:
        raise SystemExit(
            "prepare_ipx95_ra: %s reached the live output, so the shipped "
            "`#if (0)` blocks stopped being dead and the closure is no longer "
            "two words" % ", ".join(reached))

    # The stub carries *exactly* the closure, no more.
    declared = stub_names(root)
    if sorted(declared) != sorted(SPELLINGS):
        raise SystemExit(
            "prepare_ipx95_ra: the stub carries %s, but the closure is exactly %s"
            % (declared or "nothing", list(SPELLINGS)))

    print("prepare_ipx95_ra: function.h routed at the two-word closure stub "
          "(%s); all 17 functions and the WindowsNT global survive"
          % ", ".join(SPELLINGS))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
