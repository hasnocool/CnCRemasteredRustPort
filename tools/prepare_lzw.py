#!/usr/bin/env python3
"""Prepare the `lzw` (Red Alert) extraction for cpp2rust.

`REDALERT/LZW.CPP` is the LZW compressor/decompressor: the `LZWEngine` class and
its two free functions `LZW_Compress` / `LZW_Uncompress`. Measured with
`tools/measure_units.py`: **127 own live lines**; the only class name is the
nested `CodeClass` (a value struct, no inheritance).

The engine's closure is the buffer/straw/pipe layer it drives, not the object
model: `Buffer` (`BUFF.CPP`), `Straw`/`Pipe` (`STRAW.CPP`, `PIPE.CPP`), and the
buffer terminators `BufferStraw`/`BufferPipe` (`XSTRAW.CPP`, `XPIPE.CPP`). The
file-backed halves of `XSTRAW.CPP`/`XPIPE.CPP` are trimmed out because they
reach `FileClass`, which is not in this closure; `BufferStraw::Get` and
`BufferPipe::Put` are the shipped bodies verbatim.

What the pre-pass does:

1. asserts the six translation units and their headers are present;
2. asserts no `function.h` spelling survives in any source or header;
3. asserts every LZW entry point is still present, and that the engine's
   closure classes are the shipped ones;
4. compiles all six translation units under the exact flags `regen_lzw.sh` uses
   and requires 0 errors.

Idempotent: there is no rewrite, only assertions on the post state.

Usage: prepare_lzw.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "lzw"
ROOT = Path(__file__).resolve().parent.parent

SOURCES = ("lzw.cpp", "buff.cpp", "straw.cpp", "pipe.cpp", "xstraw.cpp",
           "xpipe.cpp")
HEADERS = ("lzw.h", "buff.h", "straw.h", "pipe.h", "xstraw.h", "xpipe.h")

MEMBERS = (
    "LZWEngine::LZWEngine",
    "LZWEngine::Reset",
    "LZWEngine::Compress",
    "LZWEngine::Uncompress",
    "LZWEngine::Find_Child_Node",
    "LZWEngine::Decode_String",
    "LZWEngine::Make_LZW_Hash",
    "LZW_Compress",
    "LZW_Uncompress",
)

CLASSES = ("class LZWEngine", "class Buffer", "class Straw", "class Pipe",
           "class BufferStraw", "class BufferPipe")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_check(root: Path):
    for name in SOURCES:
        out = Path("/tmp/cnc_lzw_prepare_%s.o" % name.replace(".", "_"))
        proc = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I.", "-c", name, "-o", str(out)],
            cwd=root, capture_output=True, text=True, errors="replace",
            timeout=120)
        if proc.returncode != 0:
            raise SystemExit(
                "prepare_lzw: %s does not compile:\n%s"
                % (name, (proc.stderr or proc.stdout).strip()[:4000]))
        try:
            out.unlink()
        except FileNotFoundError:
            pass


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_lzw: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in SOURCES + HEADERS:
        if not (root / name).exists():
            raise SystemExit("prepare_lzw: %s is missing" % (root / name))

    for name in SOURCES + HEADERS:
        body = strip_comments((root / name).read_text())
        if re.search(r'#\s*include\s*[<"]\s*function\.h\s*[>"]', body, re.I):
            raise SystemExit(
                "prepare_lzw: %s still includes function.h" % name)

    source = strip_comments((root / "lzw.cpp").read_text())
    for member in MEMBERS:
        if not re.search(r"\b%s\s*\(" % re.escape(member), source):
            raise SystemExit(
                "prepare_lzw: `%s` is missing from the source" % member)
    # `Find_Child_Node`/`Decode_String` are static-free members; the shipped
    # engine is table-driven and has no goto, which the translator needs.
    if re.search(r"\bgoto\b", source):
        raise SystemExit("prepare_lzw: the engine carries a goto")

    combined = "\n".join(strip_comments((root / h).read_text())
                         for h in HEADERS)
    for cls in CLASSES:
        if cls not in combined:
            raise SystemExit(
                "prepare_lzw: `%s` is missing from the closure" % cls)
    # The file-backed terminators are not in this closure.
    for absent in ("FileStraw", "FilePipe", "RawFileClass", "FileClass"):
        if absent in combined:
            raise SystemExit(
                "prepare_lzw: `%s` reached the closure -- the file layer is "
                "not part of this module" % absent)

    compile_check(root)
    print("prepare_lzw: %d translation units, the LZW engine plus the "
          "Buffer/Straw/Pipe closure, no function.h, no goto, 0 compile errors"
          % len(SOURCES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
