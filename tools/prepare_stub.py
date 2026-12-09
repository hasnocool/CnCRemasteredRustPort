#!/usr/bin/env python3
"""Prepare the ``stub`` extraction for cpp2rust.

``REDALERT/STUB.CPP`` is the shipped placeholder program: it includes
``<stdlib.h>`` and ``<stdio.h>`` and its whole body is one ``printf``. Measured
with ``tools/measure_units.py --defines shipped``: **4 own live lines, zero
``*Class`` names**, no header closure at all -- the two includes are the C
library.

The one shipped spelling a conforming compiler rejects is the return type::

    void main(void)

Clang reports ``error: 'main' must return 'int'``, and there is no flag that
turns that into a warning. MSVC accepted ``void main``; C++ never did. The
pre-pass changes the return type to ``int`` and adds the explicit ``return 0;``
the shipped fall-through meant.

The explicit return is not cosmetic: the differential harness compiles the body
under a renamed symbol (a harness cannot link a second ``main``), and a
non-``main`` function that falls off the end of a non-void body is undefined --
Clang emits ``ud2``, which is exactly the ``SIGILL`` the first harness run
caught. The observable behaviour (print one line, return zero) is the shipped
one. This is the same class of mechanical conformance fix as
``fix_template_specialization.py``.

Idempotent: the rewrite is guarded on the shipped spelling and every assertion
checks the post state.

Usage: prepare_stub.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "stub"

MESSAGE = 'printf("Run C&C.COM.\\n");'


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_check(root: Path) -> None:
    out = Path("/tmp/cnc_stub_prepare.o")
    proc = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I.", "-c", "stub.cpp", "-o", str(out)],
        cwd=root, capture_output=True, text=True, errors="replace", timeout=120)
    if proc.returncode != 0:
        raise SystemExit("prepare_stub: extraction does not compile:\n"
                         + (proc.stderr or proc.stdout).strip()[:4000])
    try:
        out.unlink()
    except FileNotFoundError:
        pass


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_stub: %s is not a directory" % root, file=sys.stderr)
        return 1
    cpp = root / "stub.cpp"
    if not cpp.exists():
        raise SystemExit("prepare_stub: %s is missing" % cpp)

    text = cpp.read_text()
    if "void main(void)" in text:
        text = text.replace("void main(void)", "int main(void)", 1)
    body = '\tprintf("Run C&C.COM.\\n");\n}'
    if body in text:
        text = text.replace(body, '\tprintf("Run C&C.COM.\\n");\n\treturn 0;\n}', 1)
    cpp.write_text(text)

    source = strip_comments(cpp.read_text())
    if "int main(void)" not in source:
        raise SystemExit(
            "prepare_stub: `main` is not the conforming `int main(void)`")
    if "void main" in source:
        raise SystemExit("prepare_stub: the shipped `void main` survives")
    if source.count("int main(void)") != 1:
        raise SystemExit("prepare_stub: more than one `main` definition")

    # The unit is the one call: nothing else may have been added.
    if MESSAGE not in source:
        raise SystemExit(
            "prepare_stub: the `printf(\"Run C&C.COM.\\n\")` body is missing")
    if "return 0;" not in source:
        raise SystemExit(
            "prepare_stub: `main` has no explicit `return 0;` -- under the "
            "harness's renamed symbol the fall-through is undefined")
    if re.search(r"\b\w+Class\b", source):
        raise SystemExit(
            "prepare_stub: a `*Class` name reached the source -- the closure is "
            "wider than the measurement")
    for umbrella in ("function.h", "FUNCTION.H"):
        if umbrella in source:
            raise SystemExit(
                "prepare_stub: the source includes the umbrella `%s`" % umbrella)

    compile_check(root)
    print("prepare_stub: `void main` rewritten to `int main`, the one printf "
          "call unchanged, 0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
