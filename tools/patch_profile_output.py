#!/usr/bin/env python3
"""Apply the closure-specific fixes the `PROFILE.CPP` (Red Alert) translation
needs, and assert its shipped shape first.

The unit is the standalone INI scanner plus the in-memory binary serialisation
helpers: no classes. The one OO function, `Read_Private_Config_Struct`, was
carved out by `prepare_profile.py` and stays in the C++ core. cpp2rust
translates the remainder faithfully except for four C-library names it cannot
lower on its own:

  * `strncasecmp` (the body of MSVC's `memicmp`) has no entry in
    `cnc_support::libcshim`, so the patch supplies the same byte-for-byte
    comparison glibc's `strncasecmp` performs on the C++ side;
  * `sscanf("%x", &card)` -- the patch spells the hexadecimal parse out, because
    the shim has no variadic scanner. The shipped call ignores the return value,
    so only `card` has to agree;
  * `strcspn(offset, "\\n")` -- one call site, spelled out over the same bytes;
  * `strcat` has no shim entry, so the one append site is spelled out.

The two shipped erase sites use `strcpy` on **overlapping** ranges. The stub
routes `strcpy` at a forward byte copy (what the shipped MSVC runtime did);
cpp2rust translates that loop as `profile_strcpy_N` and both call sites resolve
to it, so the patch leaves it alone but asserts it is still there.

The assertions are the shipped shape, checked before any rewrite: all nineteen
functions, the two fixed buffer sizes (16 and 250), the '0' fill, the four
formats, and the eight static globals. Usage:
patch_profile_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

MEMBERS = (
    "WWGetPrivateProfileHex",
    "WWGetPrivateProfileInt",
    "WWWritePrivateProfileInt",
    "WWGetPrivateProfileString",
    "WWWritePrivateProfileString",
    "Read_Bin_Buffer",
    "Read_Bin_Init",
    "Read_Bin_Length",
    "Read_Bin_Num",
    "Read_Bin_Pos",
    "Read_Bin_PosSet",
    "Read_Bin_String",
    "Write_Bin_Buffer",
    "Write_Bin_Init",
    "Write_Bin_Length",
    "Write_Bin_Num",
    "Write_Bin_Pos",
    "Write_Bin_PosSet",
    "Write_Bin_String",
)

STATICS = (
    "WriteBinBuffer_5", "WriteBinBufferLen_6", "WriteBinBufferPos_7",
    "WriteBinBufferMax_8", "ReadBinBuffer_9", "ReadBinBufferLen_10",
    "ReadBinBufferPos_11", "ReadBinBufferMax_12",
)

HELPERS = r'''
// ---------------------------------------------------------------------------
// The C-library calls the shim does not carry.
//
// They are the closure's own helper seam, not the module's API: the C++ side
// resolves the same names to glibc, and the differential harness drives both
// through the same buffers. `strncasecmp` stops at a NUL byte, so the
// comparison does too -- that is the glibc behaviour the C++ side gets, and a
// loop that kept reading past NUL would compare bytes the shipped code never
// saw.
// ---------------------------------------------------------------------------
unsafe fn profile_strncasecmp(
    mut a: *const c_char,
    mut b: *const c_char,
    n: usize,
) -> i32 {
    let mut i = 0usize;
    while i < n {
        let ca = *a.add(i) as u8;
        let cb = *b.add(i) as u8;
        if ca == 0 && cb == 0 {
            return 0;
        }
        let la = ca.to_ascii_lowercase();
        let lb = cb.to_ascii_lowercase();
        if la != lb {
            return (la as i32) - (lb as i32);
        }
        i += 1;
    }
    0
}

/// `sscanf(source, "%x", &value)`: skip white space, take an optional sign and
/// an optional `0x` prefix, then hexadecimal digits. Returns 1 when a
/// conversion happened and 0 when there were no digits -- the shipped call
/// ignores the answer, but the shape has to stay the same.
unsafe fn profile_sscanf_hex(source: *const c_char, out: *mut u32) -> i32 {
    let mut p = source as *const u8;
    while cnc_isspace(*p as i32) != 0 {
        p = p.add(1);
    }
    let mut negative = false;
    if *p == b'+' || *p == b'-' {
        negative = *p == b'-';
        p = p.add(1);
    }
    if *p == b'0' && (*p.add(1) == b'x' || *p.add(1) == b'X') {
        p = p.add(2);
    }
    let mut value: u64 = 0;
    let mut any = false;
    loop {
        let digit = match *p {
            d @ b'0'..=b'9' => (d - b'0') as u64,
            d @ b'a'..=b'f' => (d - b'a' + 10) as u64,
            d @ b'A'..=b'F' => (d - b'A' + 10) as u64,
            _ => break,
        };
        any = true;
        value = value.wrapping_mul(16).wrapping_add(digit);
        p = p.add(1);
    }
    if !any {
        return 0;
    }
    *out = if negative {
        (0u64.wrapping_sub(value)) as u32
    } else {
        value as u32
    };
    1
}

/// `strcspn(s, reject)`: the number of leading bytes that are not in `reject`.
unsafe fn profile_strcspn(s: *const c_char, reject: *const c_char) -> usize {
    let mut n = 0usize;
    while *s.add(n) != 0 {
        let mut r = reject;
        let mut hit = false;
        while *r != 0 {
            if *r == *s.add(n) {
                hit = true;
                break;
            }
            r = r.add(1);
        }
        if hit {
            break;
        }
        n += 1;
    }
    n
}

/// `strcat(dest, src)`: append `src`'s bytes, NUL included, at `dest`'s end.
unsafe fn profile_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut end = dest;
    while *end != 0 {
        end = end.add(1);
    }
    let mut p = src;
    loop {
        *end = *p;
        if *p == 0 {
            break;
        }
        end = end.add(1);
        p = p.add(1);
    }
    dest
}

/// `memmove` for the one insertion site whose ranges overlap: making room for
/// the new entry shifts the tail to the right, so cpp2rust's usual
/// `copy_nonoverlapping` lowering is wrong there (and the debug profile's
/// precondition check aborts on it).
unsafe fn profile_memmove(dest: *mut c_char, src: *const c_char, n: usize) -> *mut c_char {
    std::ptr::copy(src, dest, n);
    dest
}
'''


def discovered(text: str):
    """The per-function numeric suffixes cpp2rust assigned this run."""
    suffixes = {}
    for base in MEMBERS + ("strtrim", "profile_strcpy"):
        m = re.search(r"pub unsafe fn %s_(\d+)\(" % re.escape(base), text)
        if m is None:
            raise SystemExit(
                "patch_profile_output: `%s` is missing from the translation"
                % base)
        suffixes[base] = m.group(1)
    return suffixes


def sscanf_pattern(name: str):
    return re.compile(
        r"\(unsafe\s*\{\s*" + re.escape(name) + r"\(\s*"
        r"\(buffer\.as_mut_ptr\(\)\)\.cast_const\(\),\s*"
        r"c\"%x\"\.as_ptr\(\),\s*"
        r"Box::new\(\[\(&mut card as \*mut u32\)\.into\(\)\]\),\s*"
        r"\)\s*\}\);", re.S)


# cpp2rust lowers `memmove` to `copy_nonoverlapping`, which is wrong at the one
# site where the ranges overlap: `memmove(offset+strlen(buffer), offset,
# strlen(offset)+1)` shifts the section tail right to make room for the entry.
MEMMOVE_INSERT = re.compile(
    r"\{\s*"
    r"let mut __tmp_\d+ = \{\s*"
    r"\(\(offset as \*mut c_char\)\s*"
    r"\.offset\(\(cnc_strlen\(\(buffer\.as_mut_ptr\(\)\)\.cast_const\(\)\)\)"
    r" as isize\)\s*as \*mut c_void\)\s*\};\s*"
    r"let mut __tmp_\d+ = \{ \(offset as \*const c_void\) \};\s*"
    r"let mut __tmp_\d+ = \{ \(cnc_strlen\(offset\)\)\.wrapping_add\(1_usize\) \};\s*"
    r"if __tmp_\d+ != 0 \{\s*"
    r"::std::ptr::copy_nonoverlapping\(__tmp_\d+, __tmp_\d+, __tmp_\d+\)\s*"
    r"\}\s*"
    r"__tmp_\d+\s*\};", re.S)


MEMMOVE_CALL = (
    "(unsafe { profile_memmove(((offset as *mut c_char).offset("
    "(cnc_strlen((buffer.as_mut_ptr()).cast_const())) as isize)), offset, "
    "(cnc_strlen(offset)).wrapping_add(1)); });"
)


def shapes(text: str, names: dict):
    for member in MEMBERS:
        if not re.search(r"pub unsafe fn %s_\d+\(" % re.escape(member), text):
            raise SystemExit("patch_profile_output: `%s` is missing" % member)
    for static in STATICS:
        if "pub static %s:" % static not in text:
            raise SystemExit(
                "patch_profile_output: the static `%s` is missing" % static)
    # The shipped buffer sizes, the '0' filler and the formats are the answers'
    # shape.
    for needle, what in (
        ("[c_char; 16]", "the 16-byte integer staging buffer"),
        ("[c_char; 250]", "the 250-byte working buffer"),
        ("for offset in 0..::std::mem::size_of::<[c_char; 16]>()",
         "the 16-byte '0' fill"),
        ("c\"[%s]\"", "the section-name format"),
        ("c\"\\r\\n[%s]\\r\\n\"", "the appended-section format"),
        ("c\"%s=%s\\r\\n\"", "the appended-entry format"),
    ):
        if needle not in text:
            raise SystemExit("patch_profile_output: missing %s (%r)"
                             % (what, needle))
    reader = "WWGetPrivateProfileString_" + names["WWGetPrivateProfileString"]
    if text.count(reader + "(") != 6:
        raise SystemExit(
            "patch_profile_output: expected 5 reader call sites plus the "
            "definition, found %d" % text.count(reader + "("))
    trim = "strtrim_" + names["strtrim"]
    if text.count("(unsafe { %s(" % trim) != 2:
        raise SystemExit(
            "patch_profile_output: expected 2 strtrim sites, found %d"
            % text.count("(unsafe { %s(" % trim))
    copy = "profile_strcpy_" + names["profile_strcpy"]
    if text.count(copy + "(") != 3:
        raise SystemExit(
            "patch_profile_output: expected two overlapping-copy call "
            "sites plus the definition, found %d" % text.count(copy + "("))


def rewrite(text: str, names: dict) -> str:
    if len(MEMMOVE_INSERT.findall(text)) != 1:
        raise SystemExit(
            "patch_profile_output: expected one overlapping memmove site, "
            "found %d" % len(MEMMOVE_INSERT.findall(text)))
    text = MEMMOVE_INSERT.sub(lambda _match: MEMMOVE_CALL, text, count=1)
    scan_name = re.search(r"\bsscanf_(\d+)\(", text)
    if scan_name is None:
        raise SystemExit("patch_profile_output: the %x sscanf call is absent")
    scan = sscanf_pattern(scan_name.group(0)[:-1])
    if scan.search(text) is None:
        raise SystemExit("patch_profile_output: the %x sscanf site is absent")
    text = scan.sub(
        "(unsafe { profile_sscanf_hex((buffer.as_mut_ptr()).cast_const(), "
        "&mut card); });", text, count=1)
    cmp_name = re.search(r"\bstrncasecmp_(\d+)\(", text)
    if cmp_name is None or text.count(cmp_name.group(0)) != 1:
        raise SystemExit("patch_profile_output: expected one strncasecmp call")
    text = text.replace(cmp_name.group(0), "profile_strncasecmp(")
    if text.count("libc::strcspn(") != 1:
        raise SystemExit("patch_profile_output: expected one strcspn call")
    text = text.replace("libc::strcspn(", "profile_strcspn(")

    # `cnc_sprintf` takes `CrtArg::Str` for `%s`; the translator's `.into()` is
    # only defined for the numeric arguments.
    if text.count("Box::new([(section).into()])") != 2:
        raise SystemExit(
            "patch_profile_output: expected two section %%s arguments")
    text = text.replace("Box::new([(section).into()])",
                        "Box::new([CrtArg::Str(section)])")
    if text.count("Box::new([(entry).into(), (string).into()])") != 1:
        raise SystemExit(
            "patch_profile_output: expected one entry/string %%s pair")
    text = text.replace("Box::new([(entry).into(), (string).into()])",
                        "Box::new([CrtArg::Str(entry), CrtArg::Str(string)])")
    if text.count("cnc_strcat(") != 1:
        raise SystemExit("patch_profile_output: expected one strcat call")
    text = text.replace("cnc_strcat(", "profile_strcat(")
    return text


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_profile_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    names = discovered(text)
    shapes(text, names)
    text = rewrite(text, names)

    anchor = "pub unsafe fn __cpp2rust_init_globals"
    if text.count(anchor) != 1:
        raise SystemExit(
            "patch_profile_output: the init-globals anchor is not unique")
    text = text.replace(anchor, HELPERS + "\n" + anchor, 1)

    for gone, pattern in (
        ("sscanf call", r"\bsscanf_\d+\("),
        ("strncasecmp call", r"\bstrncasecmp_\d+\("),
    ):
        if re.search(pattern, text):
            raise SystemExit(
                "patch_profile_output: %s survived the rewrite" % gone)
    for gone in ("libc::strcspn", "cnc_strcat("):
        if gone in text:
            raise SystemExit(
                "patch_profile_output: `%s` survived the rewrite" % gone)
    for wired in ("profile_strncasecmp(", "profile_sscanf_hex(",
                  "profile_strcspn(", "profile_strcat(",
                  "profile_memmove("):
        if wired not in text:
            raise SystemExit(
                "patch_profile_output: `%s` is not wired" % wired)
    if MEMMOVE_INSERT.search(text):
        raise SystemExit(
            "patch_profile_output: the overlapping copy survived")
    if "profile_strcpy_" not in text:
        raise SystemExit(
            "patch_profile_output: the overlap-safe forward copy is gone")
    # Pin the unit's own entry points under stable names: the numeric suffix
    # cpp2rust assigns shifts whenever the closure gains a function, and the
    # wrapper should not churn with it.
    for base in MEMBERS:
        text, count = re.subn(r"\b%s_\d+\b" % re.escape(base), base, text)
        if count < 1:
            raise SystemExit(
                "patch_profile_output: `%s` was not renamed (%d sites)"
                % (base, count))
        if re.search(r"\b%s_\d+\b" % re.escape(base), text):
            raise SystemExit(
                "patch_profile_output: a `%s` suffix survived" % base)
    if "Box::new([(section).into()])" in text \
            or "Box::new([(entry).into(), (string).into()])" in text:
        raise SystemExit(
            "patch_profile_output: a char-pointer sprintf argument survived")
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_profile_output: braces are unbalanced")

    Path(sys.argv[2]).write_text(text)
    print("patch_profile_output: shipped shape asserted; memicmp, %%x, "
          "strcspn, strcat and the overlapping memmove spelled out; "
          "forward-copy erase kept; braces balanced")


if __name__ == "__main__":
    raise SystemExit(main())
