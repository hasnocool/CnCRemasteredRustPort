#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/MCI.CPP (cnc_mci).

  * renames the suffixed recorder/free functions to stable names
    (the stub TU is translated first, so definitions and call sites
    share the suffixes);
  * reroutes the stub's four snprintf("%s") sites to cnc_sprintf;
  * resolves the one dwCallback `(Default::default() as u64) as u32` cast.

Usage: patch_mci_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_mci_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Stable recorder/free-function names.
    text = re.sub(r"\b(CNC_MCI_[A-Za-z_]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\b(mciSendCommand)_\d+\b", r"\1", text)

    text = replace_n(text, "((Default::default() as u64) as u32)", "(0_u32)", 1,
                     "Default::default() dwCallback cast")

    # snprintf("%s") sites -> cnc_sprintf (all four stub sites).
    def _sprintf_repl(m):
        return ('cnc_sprintf(%s, c"%%s".as_ptr(), '
                'Box::new([CrtArg::Str(%s)]))' % (m.group(1), m.group(2)))
    text, n = re.subn(
        r"cnc_snprintf\(\s*(.+?),\s*(?:\(if.*?as usize\) as usize|::std::mem::size_of::<\[c_char; \d+\]>\(\) as usize),\s*c\"%s\"\.as_ptr\(\) as \*const c_char,\s*(.+?),\s*\)",
        _sprintf_repl, text, flags=re.S)
    if n != 4:
        raise SystemExit("patch_mci_output: snprintf sites patched %d, want 4" % n)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
