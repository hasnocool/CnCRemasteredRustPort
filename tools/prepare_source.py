#!/usr/bin/env python3
"""Prepare a C&C Remastered source tree for clang/Cpp2Rust.

The original tree is built with 1990s MSVC on a case-insensitive filesystem and
contains DOS artefacts.  clang on Linux rejects it for reasons that have nothing
to do with C++ semantics.  This script produces a shadow tree that clang can
parse, applying only *mechanical* fixes; it never changes behaviour.

Transformations:
  1. lowercase every path component and every project-local #include
  2. strip DOS EOF bytes (0x1A)
  3. rename the project's DDE.H so it does not shadow MinGW's <dde.h>
  4. fix two MSVC-only constructs in vector.h (COUNT shadowing and
     non-dependent lookup of template base members)

Usage:
    python3 tools/prepare_source.py --game TIBERIANDAWN --out /tmp/cnc/td
"""

import argparse
import os
import re
import shutil
import sys
from pathlib import Path

HEADER_EXT = {".h", ".hpp", ".inc"}
SOURCE_EXT = {".c", ".cpp"}
TEXT_EXT = HEADER_EXT | SOURCE_EXT

INCLUDE_RE = re.compile(r'(#\s*include\s*[<"])([^">]+)([">])')


def copy_lowercased(src: Path, dst: Path) -> int:
    """Copy the tree, lowercasing each path component (Windows semantics)."""
    count = 0
    if dst.exists():
        shutil.rmtree(dst)
    for path in src.rglob("*"):
        if not path.is_file():
            continue
        rel = path.relative_to(src)
        out = dst.joinpath(*[part.lower() for part in rel.parts])
        out.parent.mkdir(parents=True, exist_ok=True)
        if out.exists():
            print(f"warning: case collision, keeping first: {out}", file=sys.stderr)
            continue
        shutil.copy2(path, out)
        count += 1
    return count


def strip_dos_eof(root: Path) -> int:
    count = 0
    for path in root.rglob("*"):
        if not path.is_file():
            continue
        data = path.read_bytes()
        if b"\x1a" in data:
            path.write_bytes(data.replace(b"\x1a", b""))
            count += 1
    return count


def lowercase_includes(root: Path, sysdirs: list[Path]) -> int:
    names = {p.name.lower() for p in root.rglob("*") if p.is_file()}
    for sysdir in sysdirs:
        if sysdir.is_dir():
            names |= {p.name.lower() for p in sysdir.iterdir() if p.is_file()}
    changed = 0
    for path in root.rglob("*"):
        if path.suffix.lower() not in TEXT_EXT or not path.is_file():
            continue
        text = path.read_text(errors="replace")

        def repl(match: re.Match) -> str:
            nonlocal changed
            quoted = match.group(2)
            lowered = quoted.lower()
            if lowered in names and lowered != quoted:
                changed += 1
                return match.group(1) + lowered + match.group(3)
            return match.group(0)

        updated = INCLUDE_RE.sub(repl, text)
        if updated != text:
            path.write_text(updated)
    return changed


def declash_dde(root: Path) -> None:
    """Project DDE.H shadows MinGW <dde.h>, which windows.h needs."""
    path = root / "dde.h"
    if not path.exists():
        return
    path.rename(root / "proj_dde.h")
    for name in ("ccdde.h", "dde.cpp"):
        target = root / name
        if not target.exists():
            continue
        text = target.read_text(errors="replace")
        text = re.sub(r'(#\s*include\s*)"dde\.h"', r'\1"proj_dde.h"', text)
        target.write_text(text)


def fix_vector_h(root: Path) -> list[str]:
    """MSVC accepts these two constructs; clang does not."""
    path = root / "vector.h"
    if not path.exists():
        return []
    text = path.read_text(errors="replace")
    notes: list[str] = []

    if "static const int COUNT = COUNT;" in text:
        text = text.replace(
            "template<class T, int COUNT, int FIRST = 0, int DEFAULT = FIRST>",
            "template<class T, int COUNT_T, int FIRST = 0, int DEFAULT = FIRST>",
        ).replace("static const int COUNT = COUNT;", "static const int COUNT = COUNT_T;")
        notes.append("renamed shadowing template parameter COUNT -> COUNT_T")

    # Out-of-class DynamicVectorClass methods rely on MSVC's permissive lookup
    # of members inherited from VectorClass<T>.  clang requires this->.
    marker = "int DynamicVectorClass<T>::Resize"
    start = text.find(marker)
    if start != -1:
        head, tail = text[:start], text[start:]
        for member in ("Length", "IsAllocated", "VectorMax", "ActiveCount", "GrowthStep"):
            tail = re.sub(rf"(?<![>.\w]){member}\b", f"this->{member}", tail)
        tail = tail.replace("VectorClass<T>::this->", "VectorClass<T>::")
        if tail != text[start:]:
            notes.append("qualified inherited members with this->")
        text = head + tail

    if notes:
        path.write_text(text)
    return notes


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--game", default="TIBERIANDAWN", help="TIBERIANDAWN or REDALERT")
    parser.add_argument("--out", required=True, help="destination shadow tree")
    parser.add_argument("--root", default=None, help="C&C source root (auto-detected)")
    parser.add_argument("--mingw", default=None,
                        help="MinGW sysroot; lets <WINDOWS.H> be matched case-insensitively")
    args = parser.parse_args()

    root = Path(args.root) if args.root else Path(__file__).resolve().parents[1]
    src = root / "CnC_Remastered_Collection" / args.game
    if not src.is_dir():
        print(f"error: {src} not found", file=sys.stderr)
        return 1

    dst = Path(args.out)
    sysdirs: list[Path] = []
    if args.mingw:
        sysdirs.append(Path(args.mingw) / "usr" / "i686-w64-mingw32" / "include")
    copied = copy_lowercased(src, dst)
    eof = strip_dos_eof(dst)
    incs = lowercase_includes(dst, sysdirs)
    declash_dde(dst)
    notes = fix_vector_h(dst)

    print(f"game:            {args.game}")
    print(f"files copied:    {copied}")
    print(f"DOS EOF cleaned: {eof}")
    print(f"includes fixed:  {incs}")
    for note in notes:
        print(f"vector.h:        {note}")
    print(f"shadow tree:     {dst}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
