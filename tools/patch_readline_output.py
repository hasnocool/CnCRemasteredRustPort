#!/usr/bin/env python3
"""Bind the READLINE translation to the port's two stream abstractions.

The shipped file has three members:

* `strtrimcpp` -- pure pointer arithmetic, translated as `strtrimcpp_0`;
* `Read_Line(Straw &, ...)` -- translated as `Read_Line_4`, but cpp2rust leaves
  the virtual call as a static `(*file).Get(...)` on a class it only saw a
  declaration of. The port routes it through `crate::GetSource`, the same
  mechanism the crate's Rust tests use for a memory straw;
* `Read_Line(FileClass &, ...)` -- translated as `Read_Line_3`, which builds a
  `FileStraw` and delegates. `FileStraw::Get` is translated from XSTRAW.CPP,
  but cpp2rust does not translate the destructor, so the close-on-scope-exit
  half is re-spelled as `FileStraw::destruct` and called at the same point.

It also fixes cpp2rust's bare `*mut FileClass` trait spellings to
`*mut dyn FileClass` (the 2021 edition rejects bare trait objects) and drops the
unused `Straw` impl whose `Get_From_3` was never translated.

Usage: patch_readline_output.py SRC DEST
"""
import re
import sys
from pathlib import Path


def impl_block(text, ty):
    """Return the (open, close) brace indexes of `impl <ty> { ... }`."""
    for m in re.finditer(
            r"impl(?:\s*<[^>]*>)?\s+" + re.escape(ty) + r"(?:\s*<[^>]*>)?\s*\{",
            text):
        start = m.end() - 1
        depth = 0
        for i in range(start, len(text)):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    return start, i
        break
    raise SystemExit("patch_readline_output: no impl block for " + ty)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for member in ("strtrimcpp_0", "Read_Line_3", "Read_Line_4",
                   "unsafe fn Get(", "unsafe trait FileClass"):
        if member not in text:
            raise SystemExit("patch_readline_output: translation lost " + member)
    if text.count("pub unsafe fn Read_Line_4") != 1:
        raise SystemExit("patch_readline_output: expected one stream Read_Line")
    # The 2021 edition rejects bare trait objects; both surviving spellings are
    # the twice-declared FileClass reference.
    text = text.replace("pub struct FileStraw {", "pub struct FileStraw<'a> {")
    text = text.replace(
        "    File: *mut dyn FileClass,",
        "    File: *mut (dyn FileClass + 'a),")
    text = text.replace("impl FileStraw {", "impl<'a> FileStraw<'a> {")
    text = text.replace(
        "pub unsafe fn construct_1(this: *mut Self, mut file: *mut dyn FileClass)",
        "pub unsafe fn construct_1(this: *mut Self, mut file: *mut (dyn FileClass + 'a))")
    text = text.replace(
        "pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass)",
        "pub unsafe fn construct_2(this: *mut Self, file: *mut (dyn FileClass + 'a))")
    text = text.replace(
        "    file: *mut FileClass,\n    mut buffer: *mut c_char,",
        "    file: *mut (dyn FileClass + '_),\n    mut buffer: *mut c_char,")
    # C++'s FileStraw constructor runs Straw() first, which nulls both chain
    # links. cpp2rust drops that base call.
    for ctor, param in (
        ("construct_1", "mut file: *mut (dyn FileClass + 'a)"),
        ("construct_2", "file: *mut (dyn FileClass + 'a)"),
    ):
        old = ("pub unsafe fn %s(this: *mut Self, %s) {\n"
               % (ctor, param))
        new = (old +
               "        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());\n"
               "        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());\n")
        if old not in text:
            raise SystemExit("patch_readline_output: %s signature drifted" % ctor)
        text = text.replace(old, new)

    text = text.replace("unsafe fn Get(&mut self", "pub unsafe fn Get(&mut self")
    if "*mut FileClass" in text:
        raise SystemExit("patch_readline_output: bare FileClass trait survived")

    # cpp2rust adds `to_pconstlibcc_char`, an associated function with no
    # receiver. An associated function makes the trait not dyn compatible, and
    # nothing in this unit uses it.
    m = re.search(r"\n    unsafe fn to_pconstlibcc_char\(", text)
    if not m:
        raise SystemExit("patch_readline_output: conversion helper not found")
    start = m.start()
    depth = 0
    end = -1
    for i in range(m.end(), len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                end = i + 1
                break
    if end < 0:
        raise SystemExit("patch_readline_output: conversion helper braces")
    text = text[:start] + text[end:]

    # The base `Straw` impl forwards to `Get_From_3`, which lives in STRAW.CPP
    # and is not part of this closure. The struct stays (FileStraw's hoisted
    # prefix names it; hoist_only pair (FileStraw, Straw) in
    # prepare_readline.py via hierarchy.json); the one-method impl goes.
    m = re.search(r"impl\s+Straw\s*\{", text)
    if not m:
        raise SystemExit("patch_readline_output: no Straw impl to drop")
    _, e = impl_block(text, "Straw")
    text = text[:m.start()] + text[e + 1:]
    text = text.replace("\n\n\n", "\n\n")

    # The destructor cpp2rust does not emit, re-spelled from XSTRAW.CPP.
    fs, fe = impl_block(text, "FileStraw")
    destruct = '''
    /// `FileStraw::~FileStraw`: close the file if this straw opened it.
    pub unsafe fn destruct(this: *mut Self) {
        if (unsafe { FileStraw::Valid_File(this) }) && ((*this).HasOpened) {
            (unsafe { (*(*this).File).Close() });
            (*this).HasOpened = false;
        }
    }
'''
    text = text[:fe] + destruct + text[fe:]
    if "pub unsafe fn destruct(this: *mut Self)" not in text:
        raise SystemExit("patch_readline_output: destructor was not installed")

    # The stream overload gets the crate's callback-backed source instead of a
    # C++ `Straw` object it cannot lay out.
    stream_sig = (
        "pub unsafe fn Read_Line_4(\n"
        "    file: *mut Straw,\n"
        "    mut buffer: *mut c_char,")
    if stream_sig not in text:
        raise SystemExit("patch_readline_output: stream Read_Line signature drifted")
    text = text.replace(
        stream_sig,
        "pub unsafe fn Read_Line_4(\n"
        "    file: *mut (dyn crate::GetSource + '_),\n"
        "    mut buffer: *mut c_char,")
    if "(*file).Get(_buffer, _slen)" not in text:
        raise SystemExit("patch_readline_output: stream dispatch call drifted")
    text = text.replace("(*file).Get(_buffer, _slen)",
                        "(*file).get(_buffer, _slen)")

    # The file overload constructs FileStraw, delegates to the stream overload
    # through the GetSource adapter, then runs the destructor at the point the
    # temporary's scope ends in C++.
    old_body = (
        "    let mut straw: FileStraw = std::mem::zeroed();\n"
        "    FileStraw::construct_2(&raw mut straw, file);\n"
        "    return (unsafe { Read_Line_4(&mut straw, buffer, len, eof) });")
    if old_body not in text:
        raise SystemExit("patch_readline_output: file adaptor body drifted")
    new_body = (
        "    let mut straw = std::mem::MaybeUninit::<FileStraw<'_>>::uninit();\n"
        "    FileStraw::construct_2(straw.as_mut_ptr(), file);\n"
        "    let result = (unsafe {\n"
        "        Read_Line_4(\n"
        "            (straw.as_mut_ptr() as *mut (dyn crate::GetSource + '_)),\n"
        "            buffer,\n"
        "            len,\n"
        "            eof,\n"
        "        )\n"
        "    });\n"
        "    (unsafe { FileStraw::destruct(straw.as_mut_ptr()) });\n"
        "    return result;")
    text = text.replace(old_body, new_body)

    for bad in ("Get_From_3", "*mut FileClass", "LazyCell", "libcc2rs::"):
        if bad in text:
            raise SystemExit("patch_readline_output: %s survived" % bad)
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_readline_output: braces are unbalanced")
    dest.write_text(text)
    print("patch_readline_output: strtrim + both Read_Line overloads pinned; "
          "FileStraw destructor re-spelled -> %s" % dest)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
