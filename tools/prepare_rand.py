#!/usr/bin/env python3
"""Normalise the ``rand`` extraction for cpp2rust.

``REDALERT/RAND.CPP`` is the deterministic table walk behind ``Sim_Random`` and
the fixed-point range pick behind ``Sim_IRandom``. It includes ``function.h``,
the umbrella that pulls in the whole object model, and ``COORDA.h``, which
declares ``Fixed_To_Cardinal`` with an MSVC ``#pragma aux``.

Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file, the
live functions reach **nothing** from the umbrella and exactly one name from
``COORDA.h`` -- ``Fixed_To_Cardinal``. ``Sim_Random`` is a table walk and needs
nothing at all; ``Sim_IRandom`` is the one call site. So the umbrella is dropped
and the only closure member, ``Fixed_To_Cardinal``, is carried in
``randstub.h``.

**The wall this unit was recorded against is the six-instruction MASM behind
``Fixed_To_Cardinal``, and it is solvable.** The shipped sequence is::

    mul	edx			; EDX:EAX = EAX * EDX, unsigned
    add	eax,080h		; round up by half a fixed unit
    test	eax,0FF000000h		; any bit above the low 24 set?
    jz	ok
    mov	eax,000FFFFFFh		; overflow: clamp to 0xFFFF after the shift
    ok:
    shr	eax,8			; fixed -> cardinal

Every step is a 32-bit unsigned operation, so the whole thing is a pure integer
expression. Two details are not obvious from reading it, and both are pinned by
``tools/patch_rand_output.py``:

  * ``mul edx`` keeps only the **low 32 bits** of the 64-bit product, so a
    product that overflows the 32-bit register is truncated first and only then
    rounded -- ``Fixed_To_Cardinal(0x10000, 0x10000)`` is ``0``, not a clamp.
  * the overflow test runs **after** the ``+0x80``, and clamps to
    ``0x00FFFFFF``, which the trailing ``shr 8`` turns into exactly ``0xFFFF``.

The second non-portable construct is ``((unsigned char&)SimRandIndex)++``: a
reference cast that increments the *low byte* of the 32-bit index. That is
little-endian x86 behaviour, not a portable expression. The extraction keeps the
shipped line -- it is the oracle the harness compares against -- and
``tools/patch_rand_output.py`` re-spells the **Rust** increment as the byte
wrap the reference cast performs.

Idempotent: it asserts the post state and rewrites nothing.

Usage: prepare_rand.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "rand"

# The two functions the shipped source defines, plus the file-scope index.
MEMBERS = ("Sim_Random", "Sim_IRandom", "SimRandIndex")

# The one closure name the live functions reach, and the only definition the
# stub is allowed to carry.
CLOSURE = ("Fixed_To_Cardinal",)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c", str(root / "rand.cpp"),
         "-o", "/tmp/cnc_rand_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def defined_functions(text: str) -> set:
    """The names this header defines, not merely declares.

    A definition is an identifier followed by a parameter list and a `{` rather
    than a `;`. The extraction carries only inline definitions, so this is how
    "exactly the closure the measurement named" is asserted.
    """
    keywords = {"if", "for", "while", "switch", "return", "sizeof", "do"}
    names = set()
    for m in re.finditer(r"\b([A-Za-z_]\w*)\s*\([^;{}]*\)\s*\{", text):
        if m.group(1) not in keywords:
            names.add(m.group(1))
    return names


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_rand: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("rand.cpp", "rand.h", "randstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_rand: %s is missing" % (root / name))

    cpp = root / "rand.cpp"
    header = root / "rand.h"
    stub = root / "randstub.h"
    source = strip_comments(cpp.read_text())

    # 1. The umbrella and `COORDA.h` are gone, routed at the module header.
    for bad in ("function.h", "FUNCTION.H", "COORDA.h", "coorda.h",
                "jshell.h", "JSHELL.H", "conio.h"):
        if ('#include "%s"' % bad) in source or ('#include\t"%s"' % bad) in source:
            raise SystemExit("prepare_rand: rand.cpp still includes %s" % bad)
    if '#include "rand.h"' not in source:
        raise SystemExit("prepare_rand: rand.cpp is not routed at rand.h")

    # 2. Nothing the translation cannot carry survives.
    if "__asm" in source or "#pragma aux" in source:
        raise SystemExit("prepare_rand: an `__asm` or `#pragma aux` survived")
    if "MSVC" in source:
        raise SystemExit("prepare_rand: a vendored spelling survived")

    # 3. Every member is still there.
    for marker in MEMBERS:
        if not re.search(r"\b%s\b" % re.escape(marker), source):
            raise SystemExit("prepare_rand: %r is missing from the source" % marker)
    for fn in ("Sim_Random", "Sim_IRandom"):
        if not re.search(r"\b%s\s*\(" % re.escape(fn), source):
            raise SystemExit("prepare_rand: the function %r is missing" % fn)

    # 4. The extraction compiles to zero errors under the flags the regen
    #    script's compile_commands.json uses.
    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_rand: %d errors remain" % errors)

    # 5. The stub carries exactly the closure the measurement named: the one
    #    definition `Fixed_To_Cardinal`, and nothing extra.
    stub_defs = defined_functions(strip_comments(stub.read_text()))
    if stub_defs != set(CLOSURE):
        raise SystemExit(
            "prepare_rand: the stub defines %s, expected %s"
            % (sorted(stub_defs), sorted(CLOSURE)))
    for name in CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_rand: the source does not reach the stub's %s" % name)
    if '#include "randstub.h"' not in strip_comments(header.read_text()):
        raise SystemExit("prepare_rand: rand.h does not include randstub.h")

    print("prepare_rand: function.h and COORDA.h routed at rand.h; closure is "
          "exactly {Fixed_To_Cardinal}; rand.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
