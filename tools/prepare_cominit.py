#!/usr/bin/env python3
"""Normalise the ``cominit`` extraction for cpp2rust.

``REDALERT/COMINIT.CPP`` is the COM initialiser: one object, ``ComInit``, whose
constructor calls ``OleInitialize(NULL)`` and whose destructor calls
``OleUninitialize()``, plus the file-scope instance ``Global_COM_Initializer``
that makes those calls happen at load and unload. It includes ``cominit.h`` (its
own header) and ``<objbase.h>``.

Measured: the unit is **9 own live lines** and its ``*Class`` set is empty. With
the shipped preprocessor definitions (``TRUE_FALSE_DEFINED ENGLISH WIN32 NDEBUG
_WINDOWS _USRDLL REDALERT_EXPORTS``) the whole of ``<objbase.h>`` expands to
nothing -- the measurement protocol stubs it, and the win32shim is measured to
carry neither ``HRESULT`` nor either function -- so the closure the live code
reaches is exactly four SDK spellings: ``HRESULT``, ``OleInitialize``,
``OleUninitialize``, ``NULL``.

What the pre-pass does:

1. routes ``<objbase.h>`` at the module's own ``cominitstub.h``, which spells
   those four names the way the SDK spells them (``HRESULT`` is
   ``winerror.h``'s ``typedef long HRESULT;``, and the two functions are
   ``ole2.h``'s, which ``objbase.h`` includes) and *declares* them, with
   ``cominitstub.cpp`` defining them under those exact names and counting each
   call so the harness can see the constructor and destructor paths;
2. expects ``cominit.h`` to include the stub after its guard (the recipe's K1
   step -- that header needs the two spellings too, because it is what the
   constructor's declaration compiles against);
3. asserts the file-scope instance survives, that both members are still
   defined in the source, and that the extraction compiles with **0 errors**
   against the shipped preprocessor definitions.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_cominit.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "cominit"

SHIPPED_DEFINES = ("TRUE_FALSE_DEFINED", "ENGLISH", "WIN32", "NDEBUG",
                   "_WINDOWS", "_USRDLL", "REDALERT_EXPORTS")

# The four SDK spellings the nine live lines reach -- the whole closure.
CLOSURE = ("HRESULT", "OleInitialize", "OleUninitialize", "NULL")

# The two members and the file-scope instance the shipped file defines.
MEMBERS = ("ComInit::ComInit", "ComInit::~ComInit", "Global_COM_Initializer")

# The three names the closure is, for the shim assertion below.
SHIM_NAMES = ("OleInitialize", "OleUninitialize", "HRESULT")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w"]
    cmd += ["-D" + d for d in SHIPPED_DEFINES]
    cmd += ["-I", str(root), "-isystem", str(root.parent.parent / "win32shim"),
            "-c", str(root / "cominit.cpp"), "-o", "/tmp/cominit.o"]
    out = subprocess.run(cmd, capture_output=True, text=True,
                         errors="replace", timeout=180)
    return out.stderr.count("error:")


def stub_errors(root: Path) -> int:
    """The second TU compiles: the stub is where the module's calls resolve."""
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w"]
    cmd += ["-D" + d for d in SHIPPED_DEFINES]
    cmd += ["-I", str(root), "-isystem", str(root.parent.parent / "win32shim"),
            "-c", str(root / "cominitstub.cpp"),
            "-o", "/tmp/cominitstub.o"]
    out = subprocess.run(cmd, capture_output=True, text=True,
                         errors="replace", timeout=180)
    return out.stderr.count("error:")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_cominit: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("cominit.cpp", "cominit.h", "cominitstub.h",
                 "cominitstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_cominit: %s is missing" % (root / name))

    cpp = root / "cominit.cpp"
    header = root / "cominit.h"

    text = cpp.read_text()
    if "#include <objbase.h>" in text:
        text = text.replace("#include <objbase.h>",
                            '#include "cominitstub.h"', 1)
    elif '#include "cominitstub.h"' not in text:
        raise SystemExit("prepare_cominit: cominit.cpp reaches no COM header")
    cpp.write_text(text)

    head = header.read_text()
    guard = "#define COMINIT_HEADER\n"
    if guard not in head:
        raise SystemExit("prepare_cominit: cominit.h lost its guard")
    if '#include "cominitstub.h"' not in head:
        head = head.replace(guard, guard + '#include "cominitstub.h"\n', 1)
    header.write_text(head)

    # Nothing the translation cannot carry may survive.
    source = strip_comments(cpp.read_text())
    for bad in ("objbase.h", "OLE.H", "ole2.h"):
        if ("#include <%s>" % bad) in source or ('#include "%s"' % bad) in source:
            raise SystemExit("prepare_cominit: cominit.cpp still includes %s" % bad)
    for member in MEMBERS:
        if member not in source:
            raise SystemExit(
                "prepare_cominit: %r is missing from the source" % member)

    # The stub is exactly the closure: all four names defined or spelled, and
    # both functions declared.
    stub = strip_comments((root / "cominitstub.h").read_text())
    stub_body = strip_comments((root / "cominitstub.cpp").read_text())
    for fn in ("OleInitialize", "OleUninitialize"):
        if not re.search(r"\b%s\s*\(" % fn, stub_body):
            raise SystemExit(
                "prepare_cominit: cominitstub.cpp does not define `%s`" % fn)
    for name in CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_cominit: the stub does not spell `%s`" % name)
    for fn in ("OleInitialize", "OleUninitialize"):
        if not re.search(r"\b%s\s*\(" % fn, stub):
            raise SystemExit(
                "prepare_cominit: the stub does not declare `%s`" % fn)

    # The win32shim carries none of the three -- which is *why* the closure is a
    # stub rather than the shim's. Asserted rather than assumed, because that is
    # the claim the stub's spelling rests on.
    shim = root.parent.parent / "win32shim"
    shim_text = "\n".join(p.read_text(errors="replace")
                          for p in shim.iterdir() if p.is_file())
    for name in SHIM_NAMES:
        if re.search(r"\b%s\b" % name, shim_text):
            raise SystemExit(
                "prepare_cominit: the win32shim now carries %s; the stub's "
                "spelling must follow the shim instead" % name)

    after = compile_errors(root)
    if after:
        raise SystemExit(
            "prepare_cominit: %d errors remain after the pre-pass" % after)
    stub_err = stub_errors(root)
    if stub_err:
        raise SystemExit(
            "prepare_cominit: cominitstub.cpp does not compile (%d errors)"
            % stub_err)
    print("prepare_cominit: <objbase.h> routed at cominitstub.h -- the closure "
          "is HRESULT, OleInitialize, OleUninitialize and NULL -- %d errors, "
          "both members and the file-scope instance present" % after)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
