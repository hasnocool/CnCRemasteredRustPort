#!/usr/bin/env python3
"""Validate the ``xpipe`` extraction for cpp2rust. Idempotent.

`REDALERT/XPIPE.CPP` is `BufferPipe`/`FilePipe` over a `Buffer` and a
`FileClass`. The standalone `cnc_xpipe` crate carries the same closure
`cnc_xstraw` uses (`pipe.cpp`, `buff.cpp`, `xstub.h`), minus the straw
halves. The extraction in `cpp/extracted/xpipe/` is verbatim apart
from the routing `tools/prepare_xstraw.py` already applied there:
`FUNCTION.H` dropped from the source, `wwfile.h` routed at `xstub.h`
in the header, `long` pinned in the `xstraw`/`xpipe` stems.

The shared `buff.*` copies were the gap: `prepare_xstraw.py` pins only
the two module stems, so `buff.h`/`buff.cpp` arrived verbatim with the
shipped Win32 `long` intact -- 64-bit on this host, which cpp2rust
lowered to `i64`. This pre-pass therefore rewrites `buff.*` in place,
pinning `long`/`unsigned long` to `int32_t`/`uint32_t`, and validates
the result against the pristine `BUFF.*`.

What the pre-pass asserts:

1. `xpipe.cpp` is the pristine `XPIPE.CPP` apart from that routing;
2. `xpipe.h` is the pristine `XPIPE.H` apart from that routing, with
   both pipe classes present;
3. `buff.h`/`buff.cpp` are the pristine `BUFF.*` apart from the
   `long` pin above (rewritten in place, idempotently);
4. the remaining shared closure files (`pipe.*`, `xstub.h`) are
   byte-identical to the `cnc_xstraw` extraction's copies;
5. no `function.h`/`wwfile.h` include survives;
6. all three translation units compile clean under the exact flags
   `regen_xpipe.sh` uses.

Usage: prepare_xpipe.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
from cnc_long import ws_eq

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "xpipe"
XSTRAW_DIR = ROOT / "cpp" / "extracted" / "xstraw"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "XPIPE.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "XPIPE.H"
PRISTINE_BUFF_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "BUFF.H"
PRISTINE_BUFF_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "BUFF.CPP"

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED",
]

MEMBERS = (
    "int BufferPipe::Put(void const * source, int slen)",
    "FilePipe::~FilePipe(void)",
    "int FilePipe::End(void)",
    "int FilePipe::Put(void const * source, int slen)",
)


def pin_long(text: str) -> str:
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    return text


def expect_cpp(text: str) -> str:
    text = text.replace('#include\t"xpipe.h"', '#include "xpipe.h"')
    text = text.replace('#include\t"XPIPE.H"', '#include "xpipe.h"')
    text = re.sub(r'#include\s*"function\.h"\s*\n', "", text, flags=re.I)
    return pin_long(text)


def expect_buff_header(text: str) -> str:
    text = pin_long(text)
    if "stdint.h" not in text:
        text = text.replace("#define CCBUFF_H\n",
                            "#define CCBUFF_H\n\n#include \x3cstdint.h\x3e\n", 1)
    return text


def expect_buff_cpp(text: str) -> str:
    return pin_long(text)


def expect_header(text: str) -> str:
    text = text.replace('#include\t"wwfile.h"', '#include "xstub.h"', 1)
    text = text.replace('#include "wwfile.h"', '#include "xstub.h"', 1)
    if "#include <stdint.h>" not in text:
        text = text.replace('#include "xstub.h"',
                            '#include "xstub.h"\n#include <stdint.h>', 1)
    return text


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_xpipe_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_xpipe: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_xpipe: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("xpipe.cpp", "xpipe.h", "pipe.cpp", "pipe.h",
                 "buff.cpp", "buff.h", "xstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_xpipe: %s is missing" % (root / name))

    # Rewrite buff.* in place (idempotent): prepare_xstraw.py pins only
    # the xstraw/xpipe stems, so the shared buff copies still carried
    # the shipped Win32 `long` -- 64-bit here, lowered by cpp2rust to
    # `i64`. Pinning here makes the extracted ABI match BUFF.H.
    for name, expect in (("buff.h", expect_buff_header),
                         ("buff.cpp", expect_buff_cpp)):
        path = root / name
        text = path.read_text()
        pinned = expect(text)
        if pinned != text:
            path.write_text(pinned)
    if not ws_eq((root / "buff.h").read_text(), expect_buff_header(PRISTINE_BUFF_H.read_text())):
        raise SystemExit("prepare_xpipe: buff.h is not verbatim apart from the long pin")
    if not ws_eq((root / "buff.cpp").read_text(), expect_buff_cpp(PRISTINE_BUFF_CPP.read_text())):
        raise SystemExit("prepare_xpipe: buff.cpp is not verbatim apart from the long pin")
    for name in ("buff.h", "buff.cpp"):
        if re.search(r"\blong\b", (root / name).read_text()):
            raise SystemExit("prepare_xpipe: %s still has an unpinned `long`" % name)

    if not ws_eq((root / "xpipe.cpp").read_text(), expect_cpp(PRISTINE_CPP.read_text())):
        raise SystemExit("prepare_xpipe: xpipe.cpp is not verbatim apart from routing")
    if not ws_eq((root / "xpipe.h").read_text(), expect_header(PRISTINE_H.read_text())):
        raise SystemExit("prepare_xpipe: xpipe.h is not verbatim apart from routing")

    cpp = (root / "xpipe.cpp").read_text()
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit(f"prepare_xpipe: missing live body {member!r}")
    header = (root / "xpipe.h").read_text()
    for marker in ("class BufferPipe : public Pipe", "class FilePipe : public Pipe"):
        if marker not in header:
            raise SystemExit(f"prepare_xpipe: {marker!r} is missing from XPIPE.H")
    for name in ("xpipe.cpp", "xpipe.h"):
        body = (root / name).read_text()
        if '#include "function.h"' in body or '#include "wwfile.h"' in body:
            raise SystemExit(f"prepare_xpipe: {name} still includes a routed header")

    for name in ("pipe.cpp", "pipe.h", "xstub.h"):
        if not ws_eq((root / name).read_bytes(), (XSTRAW_DIR / name).read_bytes()):
            raise SystemExit(
                f"prepare_xpipe: {name} differs from the xstraw extraction copy")

    for name in ("buff.cpp", "pipe.cpp", "xpipe.cpp"):
        compile_check(root, name)
    print("prepare_xpipe: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
