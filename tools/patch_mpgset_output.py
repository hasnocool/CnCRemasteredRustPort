#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/MPGSET.CPP (cnc_mpgset).

  * flattens RawFileClass over FileClass and TextButtonClass /
    ListClass over GadgetClass (cpp2rust drops base fields;
    flattened layouts match the C++ base-first layout);
  * renames the suffixed recorder/free functions to stable names
    (the stub TU is translated first, so definitions and call
    sites share the suffixes);
  * reroutes the stub's snprintf("%s") sites to cnc_sprintf and
    free_unsafe to cnc_free.

Usage: patch_mpgset_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mpgset_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def struct_fields(text, name):
    m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
    if m is None:
        raise SystemExit("patch_mpgset_output: struct %s not found" % name)
    return m.group(1)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # RawFileClass's flattened [c_char; 256] field cannot derive
    # Default; supply the zeroed manual impl FileClass carries.
    text = replace_n(text,
        "#[derive(Copy, Clone, Default)]\npub struct RawFileClass {",
        "#[derive(Copy, Clone)]\npub struct RawFileClass {",
        1, "RawFileClass derive")
    text = replace_n(text,
        "impl RawFileClass {\n",
        "impl Default for RawFileClass {\n"
        "    fn default() -> Self {\n"
        "        unsafe { std::mem::zeroed() }\n"
        "    }\n"
        "}\n"
        "impl RawFileClass {\n",
        1, "RawFileClass Default impl")
    # RawFileClass::construct dropped its FileClass base-ctor call.
    text = replace_n(text,
        "    pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {\n        (*record_0_get_mut())",
        "    pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {\n        (unsafe { FileClass::construct_1(this as *mut FileClass, filename) });\n        (*record_0_get_mut())",
        1, "RawFileClass base ctor")

    # GadgetClass upcasts in Dialog.
    text = replace_n(text,
        "commands = (&mut okaybtn as *mut TextButtonClass);",
        "commands = (&raw mut okaybtn as *mut GadgetClass);",
        1, "commands upcast")
    text, n = re.subn(
        r"GadgetClass::Add_Tail\(&raw mut (\w+),",
        r"GadgetClass::Add_Tail(&raw mut \1 as *mut GadgetClass,", text)
    if n != 3:
        raise SystemExit("patch_mpgset_output: Add_Tail casts %d, want 3" % n)
    text, n = re.subn(
        r"GadgetClass::(\w+)\(\s*&raw mut \(\*(buttons\[[^\]]*\])\)(\s*,|\s*\))",
        r"GadgetClass::\1(\2 as *mut GadgetClass\3", text)
    if n != 16:
        raise SystemExit("patch_mpgset_output: buttons casts %d, want 16" % n)
    text = replace_n(text,
        "MPGSettings::Save(this, &mut file)",
        "MPGSettings::Save(this, &raw mut file as *mut FileClass)",
        1, "Save upcast")
    # Flatten RawFileClass over FileClass.
    file_fields = struct_fields(text, "FileClass")
    text = replace_n(text,
        "pub struct RawFileClass {}\n",
        "pub struct RawFileClass {\n%s\n}\n" % file_fields,
        1, "RawFileClass flatten")

    # Flatten TextButtonClass / ListClass over GadgetClass.
    gadget = struct_fields(text, "GadgetClass")
    for name in ("TextButtonClass", "ListClass"):
        fields = struct_fields(text, name)
        text = replace_n(text,
            "pub struct %s {\n%s\n}" % (name, fields),
            "pub struct %s {\n%s\n%s\n}" % (name, gadget, fields),
            1, "%s flatten" % name)

    # Stable recorder/free-function names.
    text = re.sub(r"\b(CNC_MPGSET_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Call_Back", "Dialog_Box", "Draw_Caption",
                 "Fancy_Text_Print", "Hide_Mouse", "Load_Title_Page",
                 "Set_Logic_Page", "Show_Mouse", "hash_cstr", "stricmp"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    text = text.replace("free_unsafe(", "cnc_free(")

    # snprintf("%s") sites -> cnc_sprintf (all thirteen stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*(.+?),\s*(?:\(size as usize\) as usize|::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize),\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 13:
        raise SystemExit("patch_mpgset_output: snprintf sites patched %d, want 13" % n)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
