#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/INICODE.CPP (cnc_inicode).

  * renames the suffixed stub/free functions to stable names (the
    stub TU is translated first, so definitions and call sites
    share the suffixes);
  * reroutes the stub's five snprintf("%s") sites to cnc_sprintf
    and free_unsafe to cnc_free;
  * restores the dropped SHAEngine default constructor
    (HashValue = 5381) at its one construction site;
  * strips the NDEBUG assert (the shipped build defines NDEBUG).

Usage: patch_inicode_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_inicode_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Stable recorder/free-function names.
    text = re.sub(r"\b(CNC_INICODE_[A-Za-z_]+?)_\d+\b", r"\1", text)
    for name in ("Add_CRC", "Alloc", "Assign_Houses", "Call_Back",
                 "Cardinal_To_Fixed", "Fixed_To_Cardinal", "Free",
                 "Get_Scenario_Digest", "Ini_Binary_Version",
                 "Print_Error_End_Exit", "Read_Scenario_INI_Write_INB",
                 "WWGetPrivateProfileInt", "WWGetPrivateProfileString",
                 "WWMessageBox", "Write_Bin_Init", "Write_Bin_Length",
                 "Write_Bin_Num", "Write_Bin_String", "bin_cursor",
                 "bin_set_cursor", "ci_equal", "hash_cstr",
                 "ini_find_value"):
        text = re.sub(r"\b(%s)_\d+\b" % name, r"\1", text)

    text = text.replace("free_unsafe(", "cnc_free(")

    # snprintf("%s") sites -> cnc_sprintf (all six stub sites).
    text = text.replace("malloc_unsafe(", "cnc_malloc(")
    text = replace_n(text, "Box::new([(root).into()])",
                     "Box::new([CrtArg::Str(root)])", 2, "root sprintf args")
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*(.+?),\s*(?:\(size as usize\) as usize|::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize),\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 6:
        raise SystemExit("patch_inicode_output: snprintf sites patched %d, want 6" % n)

    # SHAEngine default constructor (cpp2rust drops it): HashValue=5381.
    text = replace_n(text,
        "impl SHAEngine {\n",
        "impl SHAEngine {\n"
        "pub unsafe fn construct(this: *mut Self) {\n"
        "        (&raw mut (*this).HashValue).write(5381_u64);\n"
        "    }\n",
        1, "SHAEngine construct")
    text = replace_n(text,
        "    let mut digest_engine: SHAEngine = std::mem::zeroed();\n",
        "    let mut digest_engine: SHAEngine = std::mem::zeroed();\n"
        "    (unsafe { SHAEngine::construct(&raw mut digest_engine) });\n",
        1, "SHAEngine construct site")

    # Shipped NDEBUG: C assert() is a no-op in the shipped binary.
    text, n = re.subn(r"(?m)^[ \t]*assert!\(.*\);[ \t]*\n", "", text)
    if n != 1:
        raise SystemExit("patch_inicode_output: assert sites stripped %d, want 1" % n)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
